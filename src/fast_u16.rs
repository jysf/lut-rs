//! The fast `u16` path of `Cube::apply_u16` (SPEC-035).
//!
//! Every step before the interpolation reads one channel, and a `u16` channel has 65,536 values,
//! so those steps can be computed once per call into per-channel tables and looked up per pixel.
//! The tables are about 1 MiB, too large for the stack and for the fastest cache, so they live
//! on the heap, are built per call and are dropped before the call returns. They call the same
//! functions the general path does (`Sample::load`, `Lut1d::eval_channel`,
//! `Lut3d::locate_channel`, `Lut3d::interpolate`, the blend and the quantiser), in the same
//! order, so the result is the general path's bit for bit (DEC-006). The per-pixel loop is the
//! `u8` path's (`fast_u8::run`, or `fast_u8::drive` for rows).
//!
//! The tables pay for themselves only on large buffers, and not for every body on every CPU:
//! `tables_pay` says which (1D tables everywhere; shaped tables and plain 3D tables under
//! tetrahedral interpolation on Apple targets only), from same-job measurements (SPEC-035,
//! `docs/benchmarks.md`). The rest take the general path.

use crate::apply::{Apply, Layout, Rows, Sample, Strength, blend, check, clamp_strength};
use crate::error::ApplyError;
use crate::eval::Interp;
use crate::fast_u8::drive;
use crate::model::{Body, Cube, Lut1d, Lut3d};
use alloc::vec::Vec;

/// The smallest buffer, in pixels, that gets tables: 2^18 (a 512 x 512 image).
///
/// Design probe (SPEC-035), fast over general on random pixels at strength 1, tetrahedral:
///
/// | Pixels | 8,000 | 32,000 | 128,000 | 256,000 |
/// |---|---|---|---|---|
/// | `D3` | 0.26 | 0.65 | 0.91 | 0.98 |
/// | `D1` | 0.14 | 0.53 | 1.80 | 2.83 |
/// | `Shaped` | 0.18 | 0.73 | 1.38 | 1.50 |
///
/// One threshold keeps every body at or above about break-even. The fuzz target tiles its
/// buffer to exactly this many pixels (`min_pixels_reached_by_the_fuzz_tile`).
pub(crate) const MIN_PIXELS: usize = 1 << 18;

/// Entries in a per-channel table: one per `u16` value.
const LEN: usize = 1 << 16;

/// A table of `LEN` entries, `fill(v)` for `v` in `0..=u16::MAX`, or `None` if the memory cannot
/// be reserved or `fill` gives `None`.
fn table<T>(mut fill: impl FnMut(u16) -> Option<T>) -> Option<Vec<T>> {
    let mut entries = Vec::new();
    entries.try_reserve_exact(LEN).ok()?;
    for v in 0..=u16::MAX {
        entries.push(fill(v)?);
    }
    Some(entries)
}

/// One table per channel, `fill(c, v)` for channel `c` and sample value `v`.
fn per_channel<T>(mut fill: impl FnMut(usize, u16) -> Option<T>) -> Option<[Vec<T>; 3]> {
    Some([
        table(|v| fill(0, v))?,
        table(|v| fill(1, v))?,
        table(|v| fill(2, v))?,
    ])
}

/// The 3D steps' tables: for each channel and each sample value, the cell's low index (at most
/// `Lut3d::MAX_SIZE - 2`, so a byte) and the fraction inside it.
struct Cells {
    at: [Vec<u8>; 3],
    f: [Vec<f32>; 3],
}

impl Cells {
    /// The cell tables of `lut`; with a `shaper`, of its output (the shaper runs first).
    fn build(lut: &Lut3d, shaper: Option<&Lut1d>) -> Option<Cells> {
        let mut cells = Cells {
            at: [Vec::new(), Vec::new(), Vec::new()],
            f: [Vec::new(), Vec::new(), Vec::new()],
        };
        let channels = cells.at.iter_mut().zip(cells.f.iter_mut()).enumerate();
        for (c, (at, f)) in channels {
            at.try_reserve_exact(LEN).ok()?;
            f.try_reserve_exact(LEN).ok()?;
            for v in 0..=u16::MAX {
                let x = <u16 as Sample>::load(v);
                let level = match shaper {
                    Some(shaper) => shaper.eval_channel(c, x),
                    None => x,
                };
                let (a, frac) = lut.locate_channel(c, level);
                at.push(u8::try_from(a).ok()?);
                f.push(frac);
            }
        }
        Some(cells)
    }
}

/// A `D1` body's output for each channel and sample value, before any blend.
fn curve_y(lut: &Lut1d) -> Option<[Vec<f32>; 3]> {
    per_channel(|c, v| Some(lut.eval_channel(c, <u16 as Sample>::load(v))))
}

/// A `D1` body's whole result at the clamped strength `s`: the quantised blend of the curve into
/// the input, as one `u16` per channel and sample value.
fn curve_out(lut: &Lut1d, s: f32) -> Option<[Vec<u16>; 3]> {
    per_channel(|c, v| {
        let x = <u16 as Sample>::load(v);
        Some(<u16 as Sample>::store(blend(x, lut.eval_channel(c, x), s)))
    })
}

/// `Cube::apply_u16`: the checks, then the general path or the tables.
pub(crate) fn apply(
    cube: &Cube,
    px: &mut [u16],
    layout: Layout,
    opts: &Apply<'_>,
) -> Result<(), ApplyError> {
    check(px, layout, opts)?;
    let pixels = px.chunks_exact(usize::from(layout.channels())).len();
    apply_rows(cube, px, pixels, None, layout, opts);
    Ok(())
}

/// The general path or the tables for a checked buffer: all of it (`rows` is `None`) or each row
/// of a strided one (SPEC-036). `pixels` is the image's pixel count, which decides the table path
/// (the buffer's for a contiguous call, `width * height` for a strided one); the tables are built
/// once either way.
pub(crate) fn apply_rows(
    cube: &Cube,
    px: &mut [u16],
    pixels: usize,
    rows: Option<Rows>,
    layout: Layout,
    opts: &Apply<'_>,
) {
    // Strength 0 writes nothing and needs no table.
    if let Strength::Uniform(s) = opts.strength
        && clamp_strength(s) == 0.0
    {
        return;
    }
    if pixels < MIN_PIXELS
        || !tables_pay(cube, opts.interp)
        || !with_tables(cube, px, rows, layout, opts)
    {
        match rows {
            None => cube.apply_line(px, layout, opts.strength, opts.interp),
            Some(rows) => cube.apply_rows(px, rows, layout, opts),
        }
    }
}

/// Whether the tables were measured faster than the general path for this body and
/// interpolation on the target (SPEC-035, `docs/benchmarks.md`, same-job A/B on 2^20 random
/// pixels). Either way the result is the same bits; this decides speed only.
///
/// - `D1`: faster on every CPU measured (1.8x to 7.0x: Apple M4 Pro, AMD EPYC 9V74,
///   Neoverse-N2).
/// - `Shaped`, and a plain `D3` under tetrahedral interpolation: faster on the Apple M4 Pro (1.41x
///   to 1.64x shaped, 1.04x to 1.07x plain), slower on a Neoverse-N2 (0.80x to 0.87x shaped, 0.52x
///   plain) and mixed on x86_64 (1.31x to 1.58x shaped on an EPYC 9V74, 0.92x plain on an EPYC
///   7763). The 960 KiB of cell tables are read next to the cube's own table, which likely
///   overflows a 1 MiB per-core L2 but not Apple's large shared L2. So on Apple targets only.
/// - A plain `D3` under trilinear interpolation: slower on every buffer in the design probe.
fn tables_pay(cube: &Cube, interp: Interp) -> bool {
    let apple = cfg!(target_vendor = "apple");
    match &cube.body {
        Body::D1(_) => true,
        Body::Shaped { .. } => apple,
        Body::D3(_) => apple && interp == Interp::Tetrahedral,
    }
}

/// The entry of a 65,536-entry table for a sample value. A `u16` is always in range, so the
/// default is never returned; `get` keeps the lookup free of a panic path.
fn look<T: Copy + Default>(table: &[T], v: u16) -> T {
    table.get(usize::from(v)).copied().unwrap_or_default()
}

/// The table path for any body, interpolation, strength and buffer size. `false` if a table
/// cannot be allocated or a cell index does not fit a byte, before anything is written.
///
/// The buffer has passed `check`.
fn with_tables(
    cube: &Cube,
    px: &mut [u16],
    rows: Option<Rows>,
    layout: Layout,
    opts: &Apply<'_>,
) -> bool {
    match &cube.body {
        Body::D1(lut) => d1(lut, px, rows, layout, opts.strength),
        Body::D3(lut) => d3(lut, None, px, rows, layout, opts),
        Body::Shaped { shaper, lut } => d3(lut, Some(shaper), px, rows, layout, opts),
    }
}

/// A 3D table, with the shaper in front of it if there is one: the cells are tabled, the
/// interpolation and the blend are per pixel, and the conversion `v / 65535.0` is too (a table
/// of it was measured slower).
fn d3(
    lut: &Lut3d,
    shaper: Option<&Lut1d>,
    px: &mut [u16],
    rows: Option<Rows>,
    layout: Layout,
    opts: &Apply<'_>,
) -> bool {
    let Some(cells) = Cells::build(lut, shaper) else {
        return false;
    };
    let interp = opts.interp;
    drive(px, rows, layout, opts.strength, |rgb, s| {
        let [r, g, b] = rgb;
        let xs = [
            <u16 as Sample>::load(r),
            <u16 as Sample>::load(g),
            <u16 as Sample>::load(b),
        ];
        let at = [
            u32::from(look(&cells.at[0], r)),
            u32::from(look(&cells.at[1], g)),
            u32::from(look(&cells.at[2], b)),
        ];
        let f = [
            look(&cells.f[0], r),
            look(&cells.f[1], g),
            look(&cells.f[2], b),
        ];
        // The fallback is unreachable (see `Lut3d::interpolate`); it is the 3D table's input,
        // as in `Cube::eval`.
        let y = lut
            .interpolate(at, f, interp)
            .unwrap_or_else(|| match shaper {
                Some(shaper) => shaper.eval(xs),
                None => xs,
            });
        let [x0, x1, x2] = xs;
        let [y0, y1, y2] = y;
        [
            <u16 as Sample>::store(blend(x0, y0, s)),
            <u16 as Sample>::store(blend(x1, y1, s)),
            <u16 as Sample>::store(blend(x2, y2, s)),
        ]
    });
    true
}

/// A 1D table: every channel is its own curve. Under a uniform strength above 0 the whole
/// result is a `u16` table; under a per-pixel strength the blend and the quantiser run per pixel
/// on the tabled curve.
fn d1(
    lut: &Lut1d,
    px: &mut [u16],
    rows: Option<Rows>,
    layout: Layout,
    strength: Strength<'_>,
) -> bool {
    match strength {
        Strength::Uniform(s) => {
            let s = clamp_strength(s);
            // Strength 0 writes nothing: no table is needed.
            if s == 0.0 {
                return true;
            }
            let Some(out) = curve_out(lut, s) else {
                return false;
            };
            // The closure holds the slices, not references to the `Vec`s, so it is `Copy` and a
            // by-value row loop keeps the table pointers in registers (docs/benchmarks.md
            // "After SPEC-036").
            let [out0, out1, out2] = &out;
            let (out0, out1, out2) = (out0.as_slice(), out1.as_slice(), out2.as_slice());
            drive(px, rows, layout, strength, move |rgb, _| {
                let [r, g, b] = rgb;
                [look(out0, r), look(out1, g), look(out2, b)]
            });
        }
        Strength::PerPixel(_) => {
            // The `u16` table is for one strength, so there is none here.
            let Some(y) = curve_y(lut) else {
                return false;
            };
            drive(px, rows, layout, strength, |rgb, s| {
                let [r, g, b] = rgb;
                [
                    <u16 as Sample>::store(blend(<u16 as Sample>::load(r), look(&y[0], r), s)),
                    <u16 as Sample>::store(blend(<u16 as Sample>::load(g), look(&y[1], g), s)),
                    <u16 as Sample>::store(blend(<u16 as Sample>::load(b), look(&y[2], b), s)),
                ]
            });
        }
    }
    true
}

#[cfg(test)]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::assertions_on_constants,
    reason = "test code over fixed-size inputs"
)]
mod tests {
    extern crate std;

    use super::*;
    use crate::model::Domain;
    use alloc::{format, string::String, vec};

    /// The test's own generator: xorshift64 from a literal seed.
    struct XorShift(u64);

    impl XorShift {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }

        /// A value in [-0.75, 1.75): entries and strengths outside [0, 1] included.
        fn entry(&mut self) -> f32 {
            (self.next() >> 40) as f32 / 16_777_216.0 * 2.5 - 0.75
        }
    }

    /// A domain with different bounds on each channel.
    fn domain() -> Domain {
        Domain::new([-0.25, 0.125, 0.0], [1.25, 0.875, 2.0]).unwrap()
    }

    fn lut3d(size: u16, rng: &mut XorShift) -> Lut3d {
        let len = usize::from(size).pow(3);
        let table: Vec<[f32; 3]> = (0..len)
            .map(|_| [rng.entry(), rng.entry(), rng.entry()])
            .collect();
        Lut3d::from_table(size, domain(), table.into_boxed_slice()).unwrap()
    }

    fn lut1d(size: u32, rng: &mut XorShift) -> Lut1d {
        let table: Vec<[f32; 3]> = (0..size)
            .map(|_| [rng.entry(), rng.entry(), rng.entry()])
            .collect();
        Lut1d::from_table(size, domain(), table.into_boxed_slice()).unwrap()
    }

    /// `D3` and `Shaped` cubes at sizes 2, 17 and 33, `D1` cubes of 9 and 1,024 entries, and
    /// (last) a 3D table whose entries are all `f32::MAX`, whose tetrahedral output overflows to
    /// `inf` (PATCH-004) at the pixel [13107, 13107, 0], which `fast_equals_apply_samples` plants
    /// in every buffer.
    fn cubes() -> Vec<Cube> {
        let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
        let mut cubes = Vec::new();
        // 65 nodes puts cell indices above 32 and up to 63, so an index truncated to fewer bits
        // than `u8` holds is caught (verify round 1, mutant O3b).
        for size in [2_u16, 17, 33, 65] {
            cubes.push(Cube::new(Body::D3(lut3d(size, &mut rng))));
            cubes.push(Cube::new(Body::Shaped {
                shaper: lut1d(5, &mut rng),
                lut: lut3d(size, &mut rng),
            }));
        }
        cubes.push(Cube::new(Body::D1(lut1d(9, &mut rng))));
        cubes.push(Cube::new(Body::D1(lut1d(1_024, &mut rng))));
        // Size 2 over [0, 1] x [0, 2] x [0, 1]: 13,107 / 65,535 is 0.2, so the pixel
        // [13107, 13107, 0] maps to (0.2, 0.1, 0.0), where the all-`f32::MAX` table overflows
        // under tetrahedral interpolation (PATCH-004).
        let overflow = Domain::new([0.0; 3], [1.0, 2.0, 1.0]).unwrap();
        let table = vec![[f32::MAX; 3]; 8].into_boxed_slice();
        let lut = Lut3d::from_table(2, overflow, table).unwrap();
        cubes.push(Cube::new(Body::D3(lut)));
        cubes
    }

    /// Every table of `cube` against the general step on all 65,536 values of each channel, bits
    /// compared. Returns the number of entries compared.
    fn check_tables(cube: &Cube, name: &str) -> usize {
        let mut compared = 0;
        match &cube.body {
            Body::D3(lut) | Body::Shaped { lut, .. } => {
                let shaper = match &cube.body {
                    Body::Shaped { shaper, .. } => Some(shaper),
                    _ => None,
                };
                let cells = Cells::build(lut, shaper).unwrap();
                for v in 0..=u16::MAX {
                    let x = <u16 as Sample>::load(v);
                    let input = shaper.map_or([x; 3], |s| s.eval([x; 3]));
                    let (at, f) = lut.locate(input);
                    let i = usize::from(v);
                    for c in 0..3 {
                        assert_eq!(u32::from(cells.at[c][i]), at[c], "{name}: at[{c}][{v}]");
                        assert_eq!(
                            cells.f[c][i].to_bits(),
                            f[c].to_bits(),
                            "{name}: f[{c}][{v}]"
                        );
                        compared += 2;
                    }
                }
            }
            Body::D1(lut) => {
                let y = curve_y(lut).unwrap();
                for v in 0..=u16::MAX {
                    let want = lut.eval([<u16 as Sample>::load(v); 3]);
                    for c in 0..3 {
                        assert_eq!(
                            y[c][usize::from(v)].to_bits(),
                            want[c].to_bits(),
                            "{name}: y[{c}][{v}]"
                        );
                        compared += 1;
                    }
                }
                // The whole result at a strength, against one pixel [v; 3] through the general
                // path.
                for s in [0.37_f32, 1.0] {
                    let out = curve_out(lut, s).unwrap();
                    let mut buf: Vec<u16> = (0..=u16::MAX).flat_map(|v| [v; 3]).collect();
                    let opts = Apply {
                        interp: Interp::Trilinear,
                        strength: Strength::Uniform(s),
                    };
                    cube.apply_samples(&mut buf, Layout::Rgb, &opts).unwrap();
                    for v in 0..=u16::MAX {
                        for c in 0..3 {
                            let i = usize::from(v);
                            assert_eq!(out[c][i], buf[i * 3 + c], "{name}: out[{c}][{v}] at {s}");
                            compared += 1;
                        }
                    }
                }
            }
        }
        compared
    }

    /// T2: each table entry is the general step for that value, on synthetic tables with a
    /// different domain per channel.
    #[test]
    fn tables_equal_the_general_steps() {
        let mut checked = 0;
        for (k, cube) in cubes().iter().enumerate() {
            checked += check_tables(cube, &format!("cube {k}"));
        }
        assert!(checked > 3_000_000, "only {checked}");
    }

    /// T3: the same on every accepted corpus table, for all 65,536 values of each channel.
    /// Release only, like `tests/apply_u16_corpus.rs`.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[cfg_attr(debug_assertions, ignore = "release only: ci/gates.sh test runs it")]
    fn corpus_tables_equal_the_general_steps() {
        use crate::{ParseOptions, parse};
        use std::collections::BTreeMap;
        use std::path::{Path, PathBuf};

        fn corpus_dir(tier: &str) -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests")
                .join("corpus")
                .join(tier)
        }

        fn cube_names(tier: &str) -> Vec<String> {
            let mut names: Vec<String> = std::fs::read_dir(corpus_dir(tier))
                .unwrap()
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".cube"))
                .collect();
            names.sort();
            names
        }

        // The `lenient` column of `tier1/MANIFEST.tsv` by file name.
        let text = std::fs::read_to_string(corpus_dir("tier1").join("MANIFEST.tsv")).unwrap();
        let mut manifest = BTreeMap::new();
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols[0] == "file" {
                continue;
            }
            assert!(
                manifest
                    .insert(String::from(cols[0]), String::from(cols[2]))
                    .is_none(),
                "MANIFEST names {} twice",
                cols[0]
            );
        }
        let tier1 = cube_names("tier1");
        for row in manifest.keys() {
            assert!(tier1.contains(row), "MANIFEST row {row} names no file");
        }

        let (mut tables, mut d1, mut d3, mut shaped) = (0_usize, 0_usize, 0_usize, 0_usize);
        let mut entries = 0_usize;
        for tier in ["tier1", "tier2", "tier3"] {
            for name in cube_names(tier) {
                let bytes = std::fs::read(corpus_dir(tier).join(&name)).unwrap();
                let parsed = parse(&bytes, &ParseOptions::default());
                if tier == "tier1" {
                    let lenient = manifest
                        .get(&name)
                        .unwrap_or_else(|| panic!("tier1/{name} has no MANIFEST row"));
                    let accepted = matches!(lenient.as_str(), "accept" | "accept+warn");
                    assert!(
                        matches!(lenient.as_str(), "accept" | "accept+warn" | "error"),
                        "tier1/{name}: unknown lenient value {lenient}"
                    );
                    assert_eq!(
                        parsed.is_ok(),
                        accepted,
                        "tier1/{name}: the reader and the MANIFEST ({lenient}) disagree"
                    );
                } else {
                    assert!(parsed.is_ok(), "{tier}/{name} must be accepted");
                }
                let Ok(parsed) = parsed else { continue };
                match parsed.cube.body {
                    Body::D1(_) => d1 += 1,
                    Body::D3(_) => d3 += 1,
                    Body::Shaped { .. } => shaped += 1,
                }
                tables += 1;
                entries += check_tables(&parsed.cube, &format!("{tier}/{name}"));
            }
        }
        assert_eq!(
            (tables, d1, d3, shaped),
            (58, 5, 48, 5),
            "the corpus list is not 58 tables (D1 5, D3 48, Shaped 5)"
        );
        let line = format!("U16_TABLES tables={tables} entries={entries} mismatches=0");
        std::println!("{line}");
        // 53 3D tables x 6 tables of 65,536, 5 1D tables x 9 (the curve, and the result at two
        // strengths, for each channel).
        assert_eq!(line, "U16_TABLES tables=58 entries=23789568 mismatches=0");
    }

    /// T4: the table path's samples equal `apply_samples::<u16>`'s, seeded random pixels per
    /// layout, with the overflow pixel planted first.
    #[test]
    fn fast_equals_apply_samples() {
        let mut rng = XorShift(0x0123_4567_89AB_CDEF);
        let mut compared = 0;
        for cube in cubes() {
            for layout in [Layout::Rgb, Layout::Rgba, Layout::Bgra] {
                let step = usize::from(layout.channels());
                let pixels = 4_096;
                let mut input: Vec<u16> = (0..pixels * step).map(|_| rng.next() as u16).collect();
                // The first pixel is the overflow pixel (B, G, R order for Bgra).
                let planted = if layout == Layout::Bgra {
                    [0, 13_107, 13_107]
                } else {
                    [13_107, 13_107, 0]
                };
                input[..3].copy_from_slice(&planted);
                let cycle = [f32::NAN, -1.0, 0.0, 0.25, 0.5, 1.0, 2.0, 0.9];
                let per_pixel: Vec<f32> = (0..pixels).map(|i| cycle[i % cycle.len()]).collect();
                let strengths = [
                    Strength::Uniform(0.0),
                    Strength::Uniform(1.0),
                    Strength::Uniform(0.37),
                    Strength::Uniform(2.0),
                    Strength::Uniform(-0.5),
                    Strength::PerPixel(&per_pixel),
                ];
                for interp in [Interp::Trilinear, Interp::Tetrahedral] {
                    for strength in strengths {
                        let opts = Apply { interp, strength };
                        let mut want = input.clone();
                        cube.apply_samples(&mut want, layout, &opts).unwrap();
                        let mut got = input.clone();
                        assert!(
                            with_tables(&cube, &mut got, None, layout, &opts),
                            "{layout:?} {interp:?} {strength:?}: no tables"
                        );
                        assert_eq!(got, want, "{layout:?} {interp:?} {strength:?}");
                        compared += pixels;
                    }
                }
            }
        }
        assert!(compared > 400_000, "only {compared}");
    }

    /// The fuzz target tiles its buffer to 2^18 pixels (`fuzz/fuzz_targets/apply.rs`) to reach
    /// the table path; a threshold above that would leave the path unfuzzed.
    #[test]
    fn min_pixels_reached_by_the_fuzz_tile() {
        assert!(MIN_PIXELS <= 1 << 18);
    }

    /// The routing is a speed decision no bit test sees and the bench has no `D1` or `Shaped`
    /// path, so it is pinned here: a change to it must change this test and `docs/benchmarks.md`.
    #[test]
    fn tables_pay_as_measured() {
        let mut rng = XorShift(7);
        let d1 = Cube::new(Body::D1(lut1d(9, &mut rng)));
        let d3 = Cube::new(Body::D3(lut3d(5, &mut rng)));
        let shaped = Cube::new(Body::Shaped {
            shaper: lut1d(5, &mut rng),
            lut: lut3d(5, &mut rng),
        });
        let apple = cfg!(target_vendor = "apple");
        for interp in [Interp::Trilinear, Interp::Tetrahedral] {
            assert!(tables_pay(&d1, interp), "D1 {interp:?}");
            assert_eq!(tables_pay(&shaped, interp), apple, "Shaped {interp:?}");
        }
        assert_eq!(tables_pay(&d3, Interp::Tetrahedral), apple);
        assert!(!tables_pay(&d3, Interp::Trilinear));
    }
}
