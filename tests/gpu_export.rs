//! GPU export (SPEC-022, DEC-008): `Lut3d::to_rgba_f32`, `to_rgba_f16_bits` and
//! `to_rgba_f16_bits_saturating`, the `F16Overflow` error, and the addressing and parity
//! tolerance a shader needs, checked by `f64` CPU models of two ways of sampling the exported
//! buffer (not a GPU, and not a software GPU adapter).
//!
//! The binary16 conversion itself is private and is checked by the unit tests in `src/gpu.rs`.
//! Here it is seen through the exports, with expected bits written out by hand.
//!
//! The corpus files for the digest and the 1e37 case are embedded with `include_bytes!`, so
//! they run under wasmtime too; the models walk the corpus directories, which wasmtime does
//! not allow, so those two tests are gated off on WASI.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::cast_lossless,
    clippy::indexing_slicing,
    clippy::needless_range_loop,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code over small, fixed-size inputs"
)]

use lut_rs::{Body, Domain, F16Overflow, Lut3d, ParseOptions, parse};

// ---- helpers ---------------------------------------------------------------------------

fn lut(n: u16, domain: Domain, table: Vec<[f32; 3]>) -> Lut3d {
    Lut3d::from_table(n, domain, table.into_boxed_slice()).expect("test table is valid")
}

/// A table whose entry at `(r, g, b)` is `f(r, g, b)`, built red fastest.
fn build(n: u16, f: impl Fn(usize, usize, usize) -> [f32; 3]) -> Lut3d {
    let n = usize::from(n);
    let mut table = Vec::new();
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                table.push(f(r, g, b));
            }
        }
    }
    lut(n as u16, Domain::UNIT, table)
}

/// The refusal of an export as `(index, channel, value bits)`, or `None` if it succeeded. The
/// error is `#[non_exhaustive]`, so a test outside the crate cannot build one to compare with.
fn refused<T>(result: Result<T, F16Overflow>) -> Option<(usize, u8, u32)> {
    result
        .err()
        .map(|e| (e.index, e.channel, e.value.to_bits()))
}

/// The tier-1 3D table of a corpus file, read lenient (the 3D table alone for a shaped file).
fn table_of(bytes: &[u8]) -> Option<Lut3d> {
    let parsed = parse(bytes, &ParseOptions::default()).ok()?;
    match parsed.cube.body {
        Body::D3(lut) | Body::Shaped { lut, .. } => Some(lut),
        Body::D1(_) => None,
    }
}

/// FNV-1a 64 over bytes.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xCBF2_9CE4_8422_2325)
    }

    fn push(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
}

/// The test's own pseudo-random generator: xorshift64, seeded with a literal.
struct XorShift(u64);

impl XorShift {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// A float in [0, 1) with 24 random bits (exact in f32).
    fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }
}

// ---- layout ------------------------------------------------------------------------------

/// The `f32` values at each position, distinct everywhere, with a negative zero and a
/// subnormal in the mix.
fn distinct(r: usize, g: usize, b: usize) -> [f32; 3] {
    let base = (r + 10 * g + 100 * b) as f32;
    let mut v = [base + 0.25, -base - 0.5, base * 2.0 + 0.125];
    if (r, g, b) == (1, 0, 2) {
        v[1] = -0.0;
    }
    if (r, g, b) == (2, 2, 0) {
        v[2] = f32::from_bits(1);
    }
    v
}

#[test]
fn rgba_f32_layout_red_fastest_alpha_one() {
    let n = 3;
    let l = build(3, distinct);
    let buf = l.to_rgba_f32();
    assert_eq!(buf.len(), 4 * 27);
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                // Texel (r, g, b) starts at 4 * (r + N*g + N*N*b), red first, alpha last.
                let at = 4 * (r + n * g + n * n * b);
                let want = distinct(r, g, b);
                for c in 0..3 {
                    assert_eq!(
                        buf[at + c].to_bits(),
                        want[c].to_bits(),
                        "texel ({r}, {g}, {b}) channel {c}"
                    );
                }
                assert_eq!(
                    buf[at + 3].to_bits(),
                    1.0_f32.to_bits(),
                    "alpha at ({r}, {g}, {b})"
                );
            }
        }
    }
    // The special entries came through as bits.
    assert_eq!(buf[4 * (1 + 2 * 9) + 1].to_bits(), 0x8000_0000);
    assert_eq!(buf[4 * (2 + 3 * 2) + 2].to_bits(), 1);
}

/// `(f32 value, binary16 bits)` pairs the layout test places across the table.
const PAIRS: [(f32, u16); 11] = [
    (0.0, 0x0000),
    (-0.0, 0x8000),
    (1.0, 0x3C00),
    (-2.0, 0xC000),
    (0.5, 0x3800),
    (0.25, 0x3400),
    (3.0, 0x4200),
    (65504.0, 0x7BFF),
    (-65504.0, 0xFBFF),
    (-0.125, 0xB000),
    (1024.0, 0x6400),
];

fn pair(r: usize, g: usize, b: usize, c: usize) -> (f32, u16) {
    PAIRS[(r + 3 * g + 5 * b + 7 * c) % PAIRS.len()]
}

#[test]
fn rgba_f16_layout_matches_f32_layout() {
    let n = 3;
    let l = build(3, |r, g, b| {
        [pair(r, g, b, 0).0, pair(r, g, b, 1).0, pair(r, g, b, 2).0]
    });
    let f16 = l.to_rgba_f16_bits().expect("every value is in range");
    let f32s = l.to_rgba_f32();
    assert_eq!(f16.len(), 4 * 27);
    assert_eq!(f16.len(), f32s.len());
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                let at = 4 * (r + n * g + n * n * b);
                for c in 0..3 {
                    assert_eq!(
                        f16[at + c],
                        pair(r, g, b, c).1,
                        "texel ({r}, {g}, {b}) channel {c}"
                    );
                    assert_eq!(f32s[at + c].to_bits(), pair(r, g, b, c).0.to_bits());
                }
                assert_eq!(f16[at + 3], 0x3C00, "alpha at ({r}, {g}, {b})");
            }
        }
    }
    // The saturating export has the same layout and the same bits when nothing overflows.
    assert_eq!(l.to_rgba_f16_bits_saturating(), f16);
}

// ---- overflow ----------------------------------------------------------------------------

/// A 2x2x2 table of 0.5 with `v` at entry 3, channel 1.
fn with_value(v: f32) -> Lut3d {
    let mut table = vec![[0.5_f32; 3]; 8];
    table[3][1] = v;
    lut(2, Domain::UNIT, table)
}

#[test]
fn f16_overflow_boundary_both_signs() {
    // The largest f32 below 65520 and its negative export; 65504 and a value between rounds
    // to 65504 as well.
    for (v, bits) in [
        (f32::from_bits(0x477F_EFFF), 0x7BFF_u16),
        (f32::from_bits(0xC77F_EFFF), 0xFBFF),
        (65504.0, 0x7BFF),
        (-65504.0, 0xFBFF),
        (65510.0, 0x7BFF),
        (-65510.0, 0xFBFF),
    ] {
        let out = with_value(v)
            .to_rgba_f16_bits()
            .unwrap_or_else(|e| panic!("{v} must export, got {e}"));
        assert_eq!(out[4 * 3 + 1], bits, "value {v}");
    }
    // 65520 is the first magnitude that rounds to infinity, so it is an error.
    for v in [
        65520.0_f32,
        -65520.0,
        f32::from_bits(0x477F_F001),
        70000.0,
        -1e30,
        f32::MAX,
    ] {
        assert_eq!(
            refused(with_value(v).to_rgba_f16_bits()),
            Some((3, 1, v.to_bits())),
            "value {v}"
        );
    }
}

#[test]
fn f16_overflow_reports_first_entry() {
    let mut table = vec![[0.5_f32; 3]; 8];
    // The earlier entry, in the highest channel, and a later one in channel 0.
    table[2][2] = 1.0e6;
    table[5][0] = -7.0e4;
    let l = lut(2, Domain::UNIT, table);
    assert_eq!(
        refused(l.to_rgba_f16_bits()),
        Some((2, 2, 1.0e6_f32.to_bits()))
    );

    // Within one entry the lowest channel is reported.
    let mut table = vec![[0.5_f32; 3]; 8];
    table[4] = [0.5, 65520.0, 99999.0];
    let l = lut(2, Domain::UNIT, table);
    assert_eq!(
        refused(l.to_rgba_f16_bits()),
        Some((4, 1, 65520.0_f32.to_bits()))
    );

    // The error carries the entry's value, not what rounding would make of it.
    let err = with_value(1.0e37).to_rgba_f16_bits().unwrap_err();
    assert_eq!(err.value.to_bits(), 1.0e37_f32.to_bits());
}

#[test]
fn f16_overflow_display_and_error() {
    let mut table = vec![[0.5_f32; 3]; 8];
    table[7][2] = -123_456.0;
    let err = lut(2, Domain::UNIT, table).to_rgba_f16_bits().unwrap_err();
    let text = err.to_string();
    assert!(!text.contains('\n'), "one line: {text:?}");
    for part in ["7", "2", "-123456", "binary16"] {
        assert!(text.contains(part), "{part:?} missing from {text:?}");
    }
    let as_error: &dyn core::error::Error = &err;
    assert!(as_error.source().is_none());
    let copy = err;
    assert_eq!(copy, err);
}

#[test]
fn f16_saturating_matches_and_clamps() {
    // Overflowing entries of both signs, values in (65504, 65520) which round and do not
    // overflow, and ordinary values around them.
    let mut table = vec![[0.5_f32; 3]; 8];
    table[0] = [65520.0, -65520.0, 65510.0];
    table[1] = [-65510.0, 1.0e37, -1.0e37];
    table[2] = [f32::MAX, f32::MIN, -0.0];
    table[3] = [0.25, -2.0, 65504.0];
    let l = lut(2, Domain::UNIT, table.clone());
    let sat = l.to_rgba_f16_bits_saturating();
    assert_eq!(sat.len(), 32);
    assert_eq!(&sat[0..4], &[0x7BFF, 0xFBFF, 0x7BFF, 0x3C00]);
    assert_eq!(&sat[4..8], &[0xFBFF, 0x7BFF, 0xFBFF, 0x3C00]);
    assert_eq!(&sat[8..12], &[0x7BFF, 0xFBFF, 0x8000, 0x3C00]);
    assert_eq!(&sat[12..16], &[0x3400, 0xC000, 0x7BFF, 0x3C00]);
    // No infinity and no NaN anywhere: the exponent field is never all ones.
    assert!(sat.iter().all(|h| h & 0x7C00 != 0x7C00));

    // The same table with each overflowing entry replaced by the value it saturates to gives
    // the same bits from the erroring export: the two agree wherever the erroring one works.
    let mut clamped = table;
    for entry in &mut clamped {
        for v in entry.iter_mut() {
            if v.abs() >= 65520.0 {
                *v = 65504.0_f32.copysign(*v);
            }
        }
    }
    let exact = lut(2, Domain::UNIT, clamped)
        .to_rgba_f16_bits()
        .expect("clamped values are in range");
    assert_eq!(sat, exact);
}

const NUMBER_1E37: &[u8] = include_bytes!("corpus/tier1/number_1e37.cube");

#[test]
fn f16_overflow_corpus_1e37() {
    let l = table_of(NUMBER_1E37).expect("number_1e37.cube holds a 3D table");
    // The first overflowing entry, found by scanning the table in order.
    let mut first = None;
    'scan: for (index, entry) in l.table().iter().enumerate() {
        for (channel, &value) in entry.iter().enumerate() {
            if value.abs() >= 65520.0 {
                first = Some((index, channel as u8, value));
                break 'scan;
            }
        }
    }
    let (index, channel, value) = first.expect("the file has a value above 65520");
    assert_eq!(
        refused(l.to_rgba_f16_bits()),
        Some((index, channel, value.to_bits()))
    );

    let sat = l.to_rgba_f16_bits_saturating();
    assert_eq!(sat.len(), 4 * l.table().len());
    assert!(
        sat.iter().all(|h| h & 0x7C00 != 0x7C00),
        "no infinity or NaN"
    );
    assert_eq!(sat[4 * index + usize::from(channel)], 0x7BFF);
    // The f32 export keeps the value.
    assert_eq!(
        l.to_rgba_f32()[4 * index + usize::from(channel)].to_bits(),
        value.to_bits()
    );
}

// ---- the sampling models -----------------------------------------------------------------

/// The decoded value of a binary16 pattern, from the format's definition.
#[cfg(not(target_os = "wasi"))]
fn decode_f16(h: u16) -> f64 {
    let e = i32::from((h >> 10) & 0x1F);
    let m = f64::from(h & 0x3FF);
    let pow2 = |k: i32| f64::from_bits(((k + 1023) as u64) << 52);
    let magnitude = match e {
        0 => m * pow2(-24),
        31 => {
            if m == 0.0 {
                f64::INFINITY
            } else {
                f64::NAN
            }
        }
        _ => (1.0 + m / 1024.0) * pow2(e - 15),
    };
    if h & 0x8000 != 0 {
        -magnitude
    } else {
        magnitude
    }
}

/// An exported RGBA buffer, decoded to `f64`, as a shader reads it.
struct Buffer {
    n: usize,
    values: Vec<f64>,
}

impl Buffer {
    fn texel(&self, r: usize, g: usize, b: usize) -> [f64; 3] {
        let at = 4 * (r + self.n * g + self.n * self.n * b);
        [self.values[at], self.values[at + 1], self.values[at + 2]]
    }

    /// Linear steps `(a * (1 - f)) + (b * f)`: red first, then green, then blue, between the
    /// texels at `lo` and at `hi` (per axis).
    fn trilinear(&self, lo: [usize; 3], hi: [usize; 3], f: [f64; 3]) -> [f64; 3] {
        let step =
            |a: [f64; 3], b: [f64; 3], f: f64| [0, 1, 2].map(|c| a[c] * (1.0 - f) + b[c] * f);
        let t = |r: usize, g: usize, b: usize| self.texel(r, g, b);
        let c00 = step(t(lo[0], lo[1], lo[2]), t(hi[0], lo[1], lo[2]), f[0]);
        let c10 = step(t(lo[0], hi[1], lo[2]), t(hi[0], hi[1], lo[2]), f[0]);
        let c01 = step(t(lo[0], lo[1], hi[2]), t(hi[0], lo[1], hi[2]), f[0]);
        let c11 = step(t(lo[0], hi[1], hi[2]), t(hi[0], hi[1], hi[2]), f[0]);
        let c0 = step(c00, c10, f[1]);
        let c1 = step(c01, c11, f[1]);
        step(c0, c1, f[2])
    }
}

/// DEC-006's domain mapping, in `f64`: `t = (x - lo) / (hi - lo)` clamped to [0, 1].
fn map_f64(x: f32, lo: f32, hi: f32) -> f64 {
    let t = (f64::from(x) - f64::from(lo)) / (f64::from(hi) - f64::from(lo));
    t.clamp(0.0, 1.0)
}

/// The unfiltered path: pick the cell, fetch the eight texels by integer index, interpolate.
fn unfiltered(buf: &Buffer, l: &Lut3d, x: [f32; 3]) -> [f64; 3] {
    let n = buf.n;
    let mut lo = [0; 3];
    let mut f = [0.0; 3];
    for c in 0..3 {
        let t = map_f64(x[c], l.domain().lo()[c], l.domain().hi()[c]);
        let s = t * (n - 1) as f64;
        let i = (s as usize).min(n - 2);
        lo[c] = i;
        f[c] = s - i as f64;
    }
    buf.trilinear(lo, [lo[0] + 1, lo[1] + 1, lo[2] + 1], f)
}

/// Hardware-filtered sampling, as an exact (unquantised) trilinear filter: the coordinate
/// `t * (N - 1) / N + 1 / (2N)`, texel space `u = coord * N - 0.5`, clamp to edge.
fn filtered(buf: &Buffer, l: &Lut3d, x: [f32; 3]) -> [f64; 3] {
    let n = buf.n;
    let nf = n as f64;
    let mut lo = [0; 3];
    let mut hi = [0; 3];
    let mut f = [0.0; 3];
    for c in 0..3 {
        let t = map_f64(x[c], l.domain().lo()[c], l.domain().hi()[c]);
        let coord = t * (nf - 1.0) / nf + 1.0 / (2.0 * nf);
        let u = (coord * nf - 0.5).clamp(0.0, nf - 1.0);
        let i = u as usize;
        lo[c] = i;
        hi[c] = (i + 1).min(n - 1);
        f[c] = u - i as f64;
    }
    buf.trilinear(lo, hi, f)
}

/// The published parity metric (DEC-008): `|a - b| / max(|b|, 0.1)`. A NaN or an infinity in
/// either value is an infinite error.
fn metric(a: f64, b: f64) -> f64 {
    if !a.is_finite() || !b.is_finite() {
        return f64::INFINITY;
    }
    (a - b).abs() / b.abs().max(0.1)
}

/// The inputs of one table: every node, every cell centre and 4096 seeded random points.
fn model_inputs(l: &Lut3d, rng: &mut XorShift) -> Vec<[f32; 3]> {
    let n = usize::from(l.size());
    let (lo, hi) = (l.domain().lo(), l.domain().hi());
    let at = |c: usize, k: f64| lo[c] + (hi[c] - lo[c]) * (k / (n - 1) as f64) as f32;
    let mut v = Vec::new();
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                v.push([at(0, r as f64), at(1, g as f64), at(2, b as f64)]);
                if r + 1 < n && g + 1 < n && b + 1 < n {
                    v.push([
                        at(0, r as f64 + 0.5),
                        at(1, g as f64 + 0.5),
                        at(2, b as f64 + 0.5),
                    ]);
                }
            }
        }
    }
    for _ in 0..4096 {
        v.push([0, 1, 2].map(|c| lo[c] + (hi[c] - lo[c]) * rng.unit()));
    }
    v
}

/// The worst metric of the unfiltered and the filtered model over `inputs`, against
/// `Lut3d::eval` (trilinear), reading `buf`.
fn worst(buf: &Buffer, l: &Lut3d, inputs: &[[f32; 3]]) -> (f64, f64) {
    let (mut worst_unfiltered, mut worst_filtered) = (0.0_f64, 0.0_f64);
    for &x in inputs {
        let want = l.eval(x, lut_rs::Interp::Trilinear);
        let u = unfiltered(buf, l, x);
        let f = filtered(buf, l, x);
        for c in 0..3 {
            let b = f64::from(want[c]);
            worst_unfiltered = worst_unfiltered.max(metric(u[c], b));
            worst_filtered = worst_filtered.max(metric(f[c], b));
        }
    }
    (worst_unfiltered, worst_filtered)
}

/// The 3D tables of every `.cube` file under the corpus directories, in a fixed order, with
/// the file name for messages.
#[cfg(not(target_os = "wasi"))]
fn corpus_tables() -> Vec<(String, Lut3d)> {
    use std::path::Path;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    let mut out = Vec::new();
    for tier in ["tier1", "tier2", "tier3"] {
        let mut names: Vec<_> = std::fs::read_dir(root.join(tier))
            .expect("corpus directory is readable")
            .map(|e| e.expect("directory entry").path())
            .filter(|p| p.extension().is_some_and(|e| e == "cube"))
            .collect();
        names.sort();
        for path in names {
            let bytes = std::fs::read(&path).expect("corpus file is readable");
            if let Some(l) = table_of(&bytes) {
                let name = format!("{tier}/{}", path.file_name().unwrap().to_string_lossy());
                out.push((name, l));
            }
        }
    }
    out
}

#[cfg(not(target_os = "wasi"))]
#[test]
fn filtered_and_unfiltered_models_match_eval_f32() {
    let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
    let (mut max_u, mut max_f, mut tables) = (0.0_f64, 0.0_f64, 0);
    for (name, l) in corpus_tables() {
        let n = usize::from(l.size());
        let buf = Buffer {
            n,
            values: l.to_rgba_f32().iter().map(|&v| f64::from(v)).collect(),
        };
        assert_eq!(buf.values.len(), 4 * n * n * n, "{name}: export length");
        let (u, f) = worst(&buf, &l, &model_inputs(&l, &mut rng));
        assert!(u <= 1e-5, "{name}: unfiltered model off by {u:e}");
        assert!(f <= 1e-5, "{name}: filtered model off by {f:e}");
        max_u = max_u.max(u);
        max_f = max_f.max(f);
        tables += 1;
    }
    assert!(tables >= 20, "only {tables} 3D tables found");
    eprintln!("f32 export, {tables} tables: unfiltered max {max_u:e}, filtered max {max_f:e}");
}

/// Tables whose binary16 export is known to exceed the published tolerance under a model, by
/// the table's own values and not by a fault in either (question `f16-shaped-table-parity`,
/// decided 2026-12-10). binary16 keeps 11 significant bits; this file's 3D table alone (the 1D
/// shaper is not exported) holds entries from -2030 to 12, and an output near zero comes from
/// cancelling large corners, so the 0.1 floor of the metric does not absorb the rounding. Each
/// entry must still exceed 0.002 (checked in `filtered_and_unfiltered_models_within_tolerance_f16`), so one that stops
/// being needed fails the test.
#[cfg(not(target_os = "wasi"))]
const F16_TOLERANCE_EXCLUSIONS: [&str; 1] = ["tier2/resolve_shaper_3d_17.cube"];

/// Binary16's relative rounding error, 2^-11.
#[cfg(not(target_os = "wasi"))]
const F16_PRECISION: f64 = 1.0 / 2048.0;

/// The largest magnitude among the eight `f32` corners of the cell `x` falls in.
#[cfg(not(target_os = "wasi"))]
fn max_corner(l: &Lut3d, x: [f32; 3]) -> f64 {
    let n = usize::from(l.size());
    let mut lo = [0; 3];
    for c in 0..3 {
        let t = map_f64(x[c], l.domain().lo()[c], l.domain().hi()[c]);
        lo[c] = ((t * (n - 1) as f64) as usize).min(n - 2);
    }
    let mut m = 0.0_f64;
    for db in 0..2 {
        for dg in 0..2 {
            for dr in 0..2 {
                let at = (lo[0] + dr) + n * (lo[1] + dg) + n * n * (lo[2] + db);
                for v in l.table()[at] {
                    m = m.max(f64::from(v).abs());
                }
            }
        }
    }
    m
}

/// For both models on a binary16 buffer, the worst `|a - b|` as a fraction of the derived
/// bound `2^-11 * max|corner| + 2^-24 + 1e-5 * max(|b|, 0.1)`. At most 1 is within the bound.
#[cfg(not(target_os = "wasi"))]
fn derived_ratio(buf: &Buffer, l: &Lut3d, inputs: &[[f32; 3]]) -> f64 {
    let mut worst_ratio = 0.0_f64;
    for &x in inputs {
        let want = l.eval(x, lut_rs::Interp::Trilinear);
        let corner = max_corner(l, x);
        for got in [unfiltered(buf, l, x), filtered(buf, l, x)] {
            for c in 0..3 {
                let b = f64::from(want[c]);
                let allowed = F16_PRECISION * corner + 1.0 / 16_777_216.0 + 1e-5 * b.abs().max(0.1);
                let diff = (got[c] - b).abs();
                let ratio = if diff.is_finite() {
                    diff / allowed
                } else {
                    f64::INFINITY
                };
                worst_ratio = worst_ratio.max(ratio);
            }
        }
    }
    worst_ratio
}

#[cfg(not(target_os = "wasi"))]
#[test]
fn filtered_and_unfiltered_models_within_tolerance_f16() {
    let mut rng = XorShift(0x2545_F491_4F6C_DD1D);
    let (mut max_u, mut max_f, mut max_ratio) = (0.0_f64, 0.0_f64, 0.0_f64);
    let (mut tables, mut skipped) = (0, 0);
    let mut seen_exclusions = Vec::new();
    for (name, l) in corpus_tables() {
        let Ok(bits) = l.to_rgba_f16_bits() else {
            // Overflows binary16 (number_1e37.cube): the erroring export is the right answer.
            skipped += 1;
            continue;
        };
        let n = usize::from(l.size());
        let buf = Buffer {
            n,
            values: bits.iter().map(|&h| decode_f16(h)).collect(),
        };
        let inputs = model_inputs(&l, &mut rng);
        let (u, f) = worst(&buf, &l, &inputs);
        // Every table, excluded or not, is within what binary16's rounding allows.
        let ratio = derived_ratio(&buf, &l, &inputs);
        assert!(
            ratio <= 1.0,
            "{name}: derived bound exceeded, ratio {ratio}"
        );
        max_ratio = max_ratio.max(ratio);
        if F16_TOLERANCE_EXCLUSIONS.contains(&name.as_str()) {
            assert!(
                u > 0.002 || f > 0.002,
                "{name} is excluded but meets 0.002 (unfiltered {u:e}, filtered {f:e}): remove it from the list"
            );
            eprintln!("excluded {name}: unfiltered {u:e}, filtered {f:e}");
            seen_exclusions.push(name);
            continue;
        }
        assert!(u <= 0.002, "{name}: unfiltered model off by {u:e}");
        assert!(f <= 0.002, "{name}: filtered model off by {f:e}");
        max_u = max_u.max(u);
        max_f = max_f.max(f);
        tables += 1;
    }
    // Every listed exclusion was found, exported and checked.
    assert_eq!(
        seen_exclusions.len(),
        F16_TOLERANCE_EXCLUSIONS.len(),
        "{seen_exclusions:?}"
    );
    assert!(tables >= 20, "only {tables} 3D tables found");
    assert!(skipped >= 1, "number_1e37.cube should overflow");
    eprintln!(
        "binary16 export, {tables} tables within 0.002 ({skipped} overflow, {} excluded): unfiltered max {max_u:e}, filtered max {max_f:e}; derived-bound worst ratio {max_ratio} (headroom {}x)",
        seen_exclusions.len(),
        1.0 / max_ratio
    );
}

/// The two models are not vacuous: a filtered model that skips the texel-centre correction
/// (`coord = t`), or one that uses `1 / (2(N - 1))` as the offset, is far outside the f32
/// bound on a table that is not linear, so the bound above can tell the right formula from
/// those. (A linear table would not: it is the same under any affine shift of the lookup.)
#[test]
fn wrong_addressing_is_outside_the_bound() {
    let l = build(5, |r, g, b| {
        let k = |v: usize| (v * v) as f32 / 16.0;
        [k(r), k(g) + 0.25 * k(b), k(b)]
    });
    let buf = Buffer {
        n: 5,
        values: l.to_rgba_f32().iter().map(|&v| f64::from(v)).collect(),
    };
    let mut rng = XorShift(0x1234_5678_9ABC_DEF1);
    let inputs = model_inputs(&l, &mut rng);
    let (right_u, right_f) = worst(&buf, &l, &inputs);
    assert!(
        right_u <= 1e-5 && right_f <= 1e-5,
        "{right_u:e} {right_f:e}"
    );

    for offset_kind in 0..2 {
        let mut worst_wrong = 0.0_f64;
        for &x in &inputs {
            let want = l.eval(x, lut_rs::Interp::Trilinear);
            let n = 5usize;
            let nf = 5.0_f64;
            let mut lo = [0; 3];
            let mut hi = [0; 3];
            let mut f = [0.0; 3];
            for c in 0..3 {
                let t = map_f64(x[c], 0.0, 1.0);
                let coord = if offset_kind == 0 {
                    t
                } else {
                    t * (nf - 1.0) / nf + 1.0 / (2.0 * (nf - 1.0))
                };
                let u = (coord * nf - 0.5).clamp(0.0, nf - 1.0);
                let i = u as usize;
                lo[c] = i;
                hi[c] = (i + 1).min(n - 1);
                f[c] = u - i as f64;
            }
            let got = buf.trilinear(lo, hi, f);
            for c in 0..3 {
                worst_wrong = worst_wrong.max(metric(got[c], f64::from(want[c])));
            }
        }
        assert!(
            worst_wrong > 1e-3,
            "wrong addressing {offset_kind} is not caught: {worst_wrong:e}"
        );
    }
}

// ---- the cross-platform digest -----------------------------------------------------------

/// The corpus files the export digests cover: identities, analytic transforms, a
/// non-unit domain, negative zero, an out-of-range file, the 1e37 file, a shaped Resolve
/// file, a tool-generated 17-point file and a third-party file.
const DIGEST_FILES: [(&str, &[u8]); 13] = [
    ("identity_2", include_bytes!("corpus/tier1/identity_2.cube")),
    (
        "identity_17",
        include_bytes!("corpus/tier1/identity_17.cube"),
    ),
    ("gamma2_17", include_bytes!("corpus/tier1/gamma2_17.cube")),
    ("invert_17", include_bytes!("corpus/tier1/invert_17.cube")),
    ("swap_rb_17", include_bytes!("corpus/tier1/swap_rb_17.cube")),
    (
        "saturation_half_17",
        include_bytes!("corpus/tier1/saturation_half_17.cube"),
    ),
    (
        "domain_and_range",
        include_bytes!("corpus/tier1/domain_and_range.cube"),
    ),
    (
        "number_negative_zero",
        include_bytes!("corpus/tier1/number_negative_zero.cube"),
    ),
    (
        "out_of_range",
        include_bytes!("corpus/tier1/out_of_range.cube"),
    ),
    (
        "number_1e37",
        include_bytes!("corpus/tier1/number_1e37.cube"),
    ),
    ("shaper_3d", include_bytes!("corpus/tier1/shaper_3d.cube")),
    (
        "resolve_3d_acescg_to_srgb_17",
        include_bytes!("corpus/tier2/resolve_3d_acescg_to_srgb_17.cube"),
    ),
    (
        "green_to_white",
        include_bytes!("corpus/tier3/green_to_white.cube"),
    ),
];

/// FNV-1a over the little-endian bytes of the `f32` export of every table in
/// `DIGEST_FILES`, each preceded by its size as a `u16`. One literal for every platform.
const EXPORT_F32_DIGEST: u64 = 0xCE2F_49D9_64F6_B749;

/// The same over the saturating binary16 export (little-endian `u16`s).
const EXPORT_F16_DIGEST: u64 = 0xCFC4_F182_AE51_E8A6;

#[test]
fn export_digests_pinned() {
    let (mut f32_hash, mut f16_hash) = (Fnv::new(), Fnv::new());
    for (name, bytes) in DIGEST_FILES {
        let l = table_of(bytes).unwrap_or_else(|| panic!("{name} holds no 3D table"));
        f32_hash.push(&l.size().to_le_bytes());
        for v in l.to_rgba_f32() {
            f32_hash.push(&v.to_bits().to_le_bytes());
        }
        f16_hash.push(&l.size().to_le_bytes());
        let sat = l.to_rgba_f16_bits_saturating();
        for h in &sat {
            f16_hash.push(&h.to_le_bytes());
        }
        // Wherever the erroring export works it gives the saturating export's bits.
        match l.to_rgba_f16_bits() {
            Ok(exact) => assert_eq!(exact, sat, "{name}"),
            Err(e) => assert_eq!(name, "number_1e37", "{name} overflowed: {e}"),
        }
    }
    eprintln!("f32 {:#018x} f16 {:#018x}", f32_hash.0, f16_hash.0);
    assert_eq!(f32_hash.0, EXPORT_F32_DIGEST, "f32 export digest");
    assert_eq!(f16_hash.0, EXPORT_F16_DIGEST, "binary16 export digest");
}
