//! The fast `u8` path of `Cube::apply_u8` (SPEC-034).
//!
//! Every step before the interpolation reads one channel, and a `u8` channel has 256 values, so
//! those steps are computed once per call into tables on the stack (about 7 KiB, no allocation)
//! and looked up per pixel. The tables call the same functions the general path does
//! (`Sample::load`, `Lut1d::eval_channel`, `Lut3d::locate_channel`, `Lut3d::interpolate`, the
//! blend and the quantiser), in the same order, so the result is the general path's bit for bit
//! (DEC-006); `tests/apply_u8_exhaustive.rs` checks it on all 2^24 RGB inputs for every accepted
//! corpus table.

use crate::apply::{Apply, Layout, Rows, Sample, Strength, blend, check, clamp_strength, for_rows};
use crate::error::ApplyError;
use crate::model::{Body, Cube, Lut1d, Lut3d};

/// The 3D steps' tables: for each channel and each sample value, the cell's low index and the
/// fraction inside it.
struct Cells {
    at: [[u32; 256]; 3],
    f: [[f32; 256]; 3],
}

/// The sample values as the `f32` the cube is evaluated on, `v / 255.0`: the general path's own
/// conversion, not a copy of it.
fn levels() -> [f32; 256] {
    let mut x = [0.0_f32; 256];
    for (v, slot) in (0..=u8::MAX).zip(x.iter_mut()) {
        *slot = <u8 as Sample>::load(v);
    }
    x
}

impl Cells {
    /// The cell tables of `lut`; with a `shaper`, of its output (the shaper runs first).
    fn build(lut: &Lut3d, shaper: Option<&Lut1d>, x: &[f32; 256]) -> Cells {
        let mut cells = Cells {
            at: [[0; 256]; 3],
            f: [[0.0; 256]; 3],
        };
        let channels = cells.at.iter_mut().zip(cells.f.iter_mut()).enumerate();
        for (c, (at, f)) in channels {
            for ((&x, at), f) in x.iter().zip(at.iter_mut()).zip(f.iter_mut()) {
                let level = match shaper {
                    Some(shaper) => shaper.eval_channel(c, x),
                    None => x,
                };
                (*at, *f) = lut.locate_channel(c, level);
            }
        }
        cells
    }
}

/// A `D1` body's tables: `y`, each channel's output for each sample value, and `out`, the
/// quantised blend of `y` into the input at one strength (all 0 when no strength is given).
struct Curves {
    y: [[f32; 256]; 3],
    out: [[u8; 256]; 3],
}

impl Curves {
    /// The tables of `lut`, with `out` for the clamped strength `s` if there is one.
    fn build(lut: &Lut1d, x: &[f32; 256], s: Option<f32>) -> Curves {
        let mut curves = Curves {
            y: [[0.0; 256]; 3],
            out: [[0; 256]; 3],
        };
        let channels = curves.y.iter_mut().zip(curves.out.iter_mut()).enumerate();
        for (c, (y, out)) in channels {
            for ((&x, y), out) in x.iter().zip(y.iter_mut()).zip(out.iter_mut()) {
                *y = lut.eval_channel(c, x);
                if let Some(s) = s {
                    *out = <u8 as Sample>::store(blend(x, *y, s));
                }
            }
        }
        curves
    }
}

/// The entry of a 256-entry table for a sample value. A `u8` is always in range, so the default
/// is never returned; `get` keeps the lookup free of a panic path.
fn look<T: Copy + Default>(table: &[T; 256], v: u8) -> T {
    table.get(usize::from(v)).copied().unwrap_or_default()
}

/// One pixel, as `Cube::apply_pixel`: the colour samples are `chunk`'s first three (read as
/// B, G, R for `Bgra`), a pixel with clamped strength 0 is left alone, and samples past the third
/// are never read or written. `pixel` maps the colour in R, G, B order and the strength to the
/// result in the same order. Generic over the sample type: `src/fast_u16.rs` shares it.
//
// `one` and `run` are `#[inline(always)]` (SPEC-035): without it the `u8` and `u16` instances sit
// in this module's codegen unit and share one copy of `Lut3d::corners`, which then has two call
// sites and is no longer inlined (cost 500, threshold 325); `trilinear_u8_rgb` lost 15%, and on Apple the
// `tetrahedral_u16_rgb` gain went with it (0.99 of the merge base). Inlined into `d3` here
// and `d3` in `fast_u16`, each has its own copy with one call site. The bench gate is what checks
// this; see docs/benchmarks.md "After SPEC-035".
#[inline(always)]
pub(crate) fn one<T: Copy>(
    chunk: &mut [T],
    bgr: bool,
    s: f32,
    pixel: &impl Fn([T; 3], f32) -> [T; 3],
) {
    if s == 0.0 {
        return;
    }
    let Some([c0, c1, c2]) = chunk.first_chunk_mut::<3>() else {
        return;
    };
    let (r, b) = if bgr { (c2, c0) } else { (c0, c2) };
    let [out_r, out_g, out_b] = pixel([*r, *c1, *b], s);
    *r = out_r;
    *c1 = out_g;
    *b = out_b;
}

/// The loop of `Cube::apply_samples`, over `u8` or `u16` pixels, with the per-pixel work in
/// `pixel`.
#[inline(always)]
pub(crate) fn run<T: Copy>(
    px: &mut [T],
    layout: Layout,
    strength: Strength<'_>,
    pixel: impl Fn([T; 3], f32) -> [T; 3],
) {
    let step = usize::from(layout.channels());
    let bgr = layout.is_bgr();
    let chunks = px.chunks_exact_mut(step);
    match strength {
        Strength::Uniform(s) => {
            let s = clamp_strength(s);
            for chunk in chunks {
                one(chunk, bgr, s, &pixel);
            }
        }
        Strength::PerPixel(m) => {
            for (chunk, &s) in chunks.zip(m) {
                one(chunk, bgr, clamp_strength(s), &pixel);
            }
        }
    }
}

/// The pixel loop for a contiguous buffer (`rows` is `None`) or a strided one: `run`, or
/// `run_rows`, which calls it once per row (SPEC-036).
#[inline(always)]
pub(crate) fn drive<T: Copy>(
    px: &mut [T],
    rows: Option<Rows>,
    layout: Layout,
    strength: Strength<'_>,
    pixel: impl Fn([T; 3], f32) -> [T; 3] + Copy,
) {
    match rows {
        None => run(px, layout, strength, pixel),
        Some(rows) => run_rows(px, rows, layout, strength, pixel),
    }
}

/// `run` on each row of a checked strided buffer. `pixel` is passed by value (the closures
/// capture shared references and slices only, so they are `Copy`): through a `&` the table
/// pointers were reloaded for every lookup, which made the `u16` 1D path 1.05 to 1.24 times as slow
/// as the contiguous call (SPEC-036 rework).
//
// Not inlined, on purpose: the row loop in its own function leaves `run`'s code generation
// alone; one row loop for every call cost the tetrahedral integer paths 4% to 5%
// (docs/benchmarks.md "After SPEC-036").
#[inline(never)]
fn run_rows<T: Copy>(
    px: &mut [T],
    rows: Rows,
    layout: Layout,
    strength: Strength<'_>,
    pixel: impl Fn([T; 3], f32) -> [T; 3] + Copy,
) {
    for_rows(px, rows, layout, strength, |row, strength| {
        run(row, layout, strength, pixel);
    });
}

/// `Cube::apply_u8`: the checks, the tables, then the pixels.
pub(crate) fn apply(
    cube: &Cube,
    px: &mut [u8],
    layout: Layout,
    opts: &Apply<'_>,
) -> Result<(), ApplyError> {
    check(px, layout, opts)?;
    apply_rows(cube, px, None, layout, opts);
    Ok(())
}

/// The tables, then the pixels of a checked buffer: all of it (`rows` is `None`) or each row of a
/// strided one (SPEC-036). The tables are built once either way.
pub(crate) fn apply_rows(
    cube: &Cube,
    px: &mut [u8],
    rows: Option<Rows>,
    layout: Layout,
    opts: &Apply<'_>,
) {
    let x = levels();
    match &cube.body {
        Body::D1(lut) => d1(lut, &x, px, rows, layout, opts.strength),
        Body::D3(lut) => d3(lut, None, &x, px, rows, layout, opts),
        Body::Shaped { shaper, lut } => d3(lut, Some(shaper), &x, px, rows, layout, opts),
    }
}

/// A 3D table, with the shaper in front of it if there is one: the cells are tabled, the
/// interpolation and the blend are per pixel.
fn d3(
    lut: &Lut3d,
    shaper: Option<&Lut1d>,
    x: &[f32; 256],
    px: &mut [u8],
    rows: Option<Rows>,
    layout: Layout,
    opts: &Apply<'_>,
) {
    let cells = Cells::build(lut, shaper, x);
    let interp = opts.interp;
    drive(px, rows, layout, opts.strength, |rgb, s| {
        let [r, g, b] = rgb;
        let xs = [look(x, r), look(x, g), look(x, b)];
        let at = [
            look(&cells.at[0], r),
            look(&cells.at[1], g),
            look(&cells.at[2], b),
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
            <u8 as Sample>::store(blend(x0, y0, s)),
            <u8 as Sample>::store(blend(x1, y1, s)),
            <u8 as Sample>::store(blend(x2, y2, s)),
        ]
    });
}

/// A 1D table: every channel is its own curve. Under a uniform strength above 0 the whole
/// result is a byte table; under a per-pixel strength the blend and the quantiser run per pixel
/// on the tabled `y`.
fn d1(
    lut: &Lut1d,
    x: &[f32; 256],
    px: &mut [u8],
    rows: Option<Rows>,
    layout: Layout,
    strength: Strength<'_>,
) {
    match strength {
        Strength::Uniform(s) => {
            let s = clamp_strength(s);
            // Strength 0 writes nothing: no table is needed.
            if s == 0.0 {
                return;
            }
            let curves = Curves::build(lut, x, Some(s));
            drive(px, rows, layout, strength, |rgb, _| {
                let [r, g, b] = rgb;
                [
                    look(&curves.out[0], r),
                    look(&curves.out[1], g),
                    look(&curves.out[2], b),
                ]
            });
        }
        Strength::PerPixel(_) => {
            // The byte table is for one strength, so there is none here.
            let curves = Curves::build(lut, x, None);
            drive(px, rows, layout, strength, |rgb, s| {
                let [r, g, b] = rgb;
                [
                    <u8 as Sample>::store(blend(look(x, r), look(&curves.y[0], r), s)),
                    <u8 as Sample>::store(blend(look(x, g), look(&curves.y[1], g), s)),
                    <u8 as Sample>::store(blend(look(x, b), look(&curves.y[2], b), s)),
                ]
            });
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    reason = "test code over small, fixed-size inputs"
)]
mod tests {
    use super::*;
    use crate::apply::Strength;
    use crate::eval::Interp;
    use crate::model::{Body, Domain};
    use alloc::{vec, vec::Vec};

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

    fn lut3d(size: u16, rng: &mut XorShift, fill: Option<f32>) -> Lut3d {
        let len = usize::from(size).pow(3);
        let table: Vec<[f32; 3]> = (0..len)
            .map(|_| match fill {
                Some(v) => [v; 3],
                None => [rng.entry(), rng.entry(), rng.entry()],
            })
            .collect();
        Lut3d::from_table(size, domain(), table.into_boxed_slice()).unwrap()
    }

    fn lut1d(size: u32, rng: &mut XorShift) -> Lut1d {
        let table: Vec<[f32; 3]> = (0..size)
            .map(|_| [rng.entry(), rng.entry(), rng.entry()])
            .collect();
        Lut1d::from_table(size, domain(), table.into_boxed_slice()).unwrap()
    }

    /// `D3` and `Shaped` cubes at sizes 2, 17 and 33, a `D1` cube, and (last) a 3D table whose
    /// entries are all `f32::MAX`, whose tetrahedral output overflows to `inf` (PATCH-004) at the
    /// pixel [51, 51, 0], which `fast_equals_apply_samples` plants in every buffer.
    fn cubes() -> Vec<Cube> {
        let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
        let mut cubes = Vec::new();
        for size in [2_u16, 17, 33] {
            cubes.push(Cube::new(Body::D3(lut3d(size, &mut rng, None))));
            cubes.push(Cube::new(Body::Shaped {
                shaper: lut1d(5, &mut rng),
                lut: lut3d(size, &mut rng, None),
            }));
        }
        cubes.push(Cube::new(Body::D1(lut1d(9, &mut rng))));
        // Size 2 over [0, 1] x [0, 2] x [0, 1]: the pixel [51, 51, 0] maps to (0.2, 0.1, 0.0), where
        // the all-`f32::MAX` table overflows under tetrahedral interpolation (PATCH-004).
        let overflow = Domain::new([0.0; 3], [1.0, 2.0, 1.0]).unwrap();
        let table = vec![[f32::MAX; 3]; 8].into_boxed_slice();
        let lut = Lut3d::from_table(2, overflow, table).unwrap();
        cubes.push(Cube::new(Body::D3(lut)));
        cubes
    }

    /// T3a: each table entry is the general step for that value.
    #[test]
    fn tables_equal_the_general_steps() {
        let x = levels();
        for (v, &x) in (0..=u8::MAX).zip(x.iter()) {
            assert_eq!(x.to_bits(), <u8 as Sample>::load(v).to_bits(), "x[{v}]");
        }
        let mut checked = 0;
        for cube in cubes() {
            match &cube.body {
                Body::D3(lut) | Body::Shaped { lut, .. } => {
                    let shaper = match &cube.body {
                        Body::Shaped { shaper, .. } => Some(shaper),
                        _ => None,
                    };
                    let cells = Cells::build(lut, shaper, &x);
                    for (v, &x) in (0..=u8::MAX).zip(x.iter()) {
                        let input = shaper.map_or([x; 3], |s| s.eval([x; 3]));
                        let (at, f) = lut.locate(input);
                        for c in 0..3 {
                            let i = usize::from(v);
                            assert_eq!(cells.at[c][i], at[c], "at[{c}][{v}]");
                            assert_eq!(cells.f[c][i].to_bits(), f[c].to_bits(), "f[{c}][{v}]");
                            checked += 1;
                        }
                    }
                }
                Body::D1(lut) => {
                    let s = 0.37_f32;
                    let curves = Curves::build(lut, &x, Some(s));
                    for (v, &x) in (0..=u8::MAX).zip(x.iter()) {
                        let y = lut.eval([x; 3]);
                        let mut one = [v; 3];
                        let opts = Apply {
                            interp: Interp::Trilinear,
                            strength: Strength::Uniform(s),
                        };
                        cube.apply_samples(&mut one, Layout::Rgb, &opts).unwrap();
                        for c in 0..3 {
                            let i = usize::from(v);
                            assert_eq!(curves.y[c][i].to_bits(), y[c].to_bits(), "y[{c}][{v}]");
                            assert_eq!(curves.out[c][i], one[c], "out[{c}][{v}]");
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(checked > 5_000, "only {checked}");
    }

    /// T3b: the fast path's bytes equal `apply_samples::<u8>`'s, seeded random pixels per layout.
    #[test]
    fn fast_equals_apply_samples() {
        let mut rng = XorShift(0x0123_4567_89AB_CDEF);
        let mut compared = 0;
        for cube in cubes() {
            for layout in [Layout::Rgb, Layout::Rgba, Layout::Bgra] {
                let step = usize::from(layout.channels());
                let pixels = 4_096;
                let mut input: Vec<u8> = (0..pixels * step).map(|_| rng.next() as u8).collect();
                // The first pixel is the overflow pixel (B, G, R order for Bgra).
                let planted = if layout == Layout::Bgra {
                    [0, 51, 51]
                } else {
                    [51, 51, 0]
                };
                input[..3].copy_from_slice(&planted);
                let cycle = [f32::NAN, -1.0, 0.0, 0.25, 0.5, 1.0, 2.0, 0.9];
                let per_pixel: Vec<f32> = (0..pixels).map(|i| cycle[i % cycle.len()]).collect();
                let strengths = [
                    Strength::Uniform(0.0),
                    Strength::Uniform(1.0),
                    Strength::Uniform(0.37),
                    Strength::PerPixel(&per_pixel),
                ];
                for interp in [Interp::Trilinear, Interp::Tetrahedral] {
                    for strength in strengths {
                        let opts = Apply { interp, strength };
                        let mut want = input.clone();
                        cube.apply_samples(&mut want, layout, &opts).unwrap();
                        let mut got = input.clone();
                        apply(&cube, &mut got, layout, &opts).unwrap();
                        assert_eq!(got, want, "{layout:?} {interp:?} {strength:?}");
                        compared += pixels;
                    }
                }
            }
        }
        assert!(compared > 100_000, "only {compared}");
    }
}
