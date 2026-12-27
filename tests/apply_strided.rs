//! `Cube::apply_f32_strided`, `apply_u16_strided` and `apply_u8_strided` (SPEC-036).
//!
//! A strided call on a buffer of `height` rows of `width` pixels, each row starting `stride`
//! samples after the one before, must equal the contiguous `apply_*` on each row's slice in turn
//! (with that row's slice of a per-pixel strength), bit for bit, and must never read or write the
//! padding or the samples after the last row. The reference here is that loop, written from the
//! spec: it calls the library's contiguous forms, which `tests/apply_int.rs` and
//! `tests/apply_f32.rs` pin against the definition.
//!
//! - T1 `strided_equals_rows`: 3,600 cases (types, cubes, layouts, interpolations, strengths and
//!   shapes), sentinels in the padding and after the last row.
//! - T2 `strided_u16_tables`: a 513 x 512 image, above the `u16` table threshold as a whole and
//!   below it per row (release only).
//! - T3 `strided_checks`: each error, its fields and order, the zero cases, the overflow cases and
//!   both `Display` lines.
//! - T4 `strided_stride_is_row`: a stride equal to the row is the contiguous call.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::cast_lossless,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::type_complexity,
    reason = "test code over small, fixed-size inputs"
)]

use lut_rs::{Apply, ApplyError, Body, Cube, Domain, Interp, Layout, Lut1d, Lut3d, Rows, Strength};

const LAYOUTS: [Layout; 3] = [Layout::Rgb, Layout::Rgba, Layout::Bgra];
const INTERPS: [Interp; 2] = [Interp::Trilinear, Interp::Tetrahedral];

// ---- helpers (the file's own copies of `tests/apply_int.rs`'s) ---------------------------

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

    /// A value in [-0.25, 1.25).
    fn unit_ish(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0 * 1.5 - 0.25
    }
}

fn domain(lo: [f32; 3], hi: [f32; 3]) -> Domain {
    Domain::new(lo, hi).expect("test domain is valid")
}

fn lut3(n: u32, dom: Domain, mut f: impl FnMut(u32, u32, u32) -> [f32; 3]) -> Lut3d {
    let mut table = Vec::new();
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                table.push(f(r, g, b));
            }
        }
    }
    Lut3d::from_table(n as u16, dom, table.into_boxed_slice()).expect("test table is valid")
}

/// A table whose three output channels differ, depend on all three indices, are not monotone,
/// and include negative values.
fn nonsep_lut(n: u32, dom: Domain) -> Lut3d {
    let d = (n - 1) as f32;
    lut3(n, dom, |r, g, b| {
        [
            ((r * 7 + g * 3 + b) % n) as f32 / d,
            0.5 - ((b * 5 + r) % n) as f32 / d,
            ((g * 11 + b * 2) % n) as f32 / d,
        ]
    })
}

/// Entries outside [0, 1] of both signs, and zeros of both signs.
fn wild_lut() -> Lut3d {
    lut3(3, Domain::UNIT, |r, g, b| {
        let k = (r + 3 * g + 9 * b) as f32;
        [
            if (r + g) % 2 == 0 { -0.0 } else { 1.0 + k },
            if (g + b) % 2 == 0 { -1.5 - k } else { 0.0 },
            k * 0.125 - 1.0,
        ]
    })
}

fn d1_table() -> Vec<[f32; 3]> {
    vec![
        [-0.5, 1.5, 0.25],
        [0.25, 0.75, -0.25],
        [0.5, -0.5, 1.75],
        [1.25, 0.125, 0.5],
        [1.5, 0.625, -1.0],
    ]
}

fn d1_cube() -> Cube {
    let lut = Lut1d::from_table(5, Domain::UNIT, d1_table().into_boxed_slice()).unwrap();
    Cube::new(Body::D1(lut))
}

fn shaped_cube() -> Cube {
    Cube::new(Body::Shaped {
        shaper: Lut1d::from_table(5, Domain::UNIT, d1_table().into_boxed_slice()).unwrap(),
        lut: nonsep_lut(5, Domain::UNIT),
    })
}

fn cubes() -> Vec<Cube> {
    vec![
        Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT))),
        Cube::new(Body::D3(wild_lut())),
        Cube::new(Body::D3(nonsep_lut(
            4,
            domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]),
        ))),
        d1_cube(),
        shaped_cube(),
    ]
}

fn channels(layout: Layout) -> usize {
    match layout {
        Layout::Rgb => 3,
        _ => 4,
    }
}

// ---- the three sample types --------------------------------------------------------------

/// What the tests need of `f32`, `u16` and `u8`: the contiguous and strided calls, random input,
/// the planted extremes, the padding sentinels and the bits to compare.
trait Smp: Copy + std::fmt::Debug {
    const NAME: &'static str;
    fn apply(cube: &Cube, px: &mut [Self], layout: Layout, o: &Apply<'_>)
    -> Result<(), ApplyError>;
    fn strided(
        cube: &Cube,
        px: &mut [Self],
        rows: Rows,
        layout: Layout,
        o: &Apply<'_>,
    ) -> Result<(), ApplyError>;
    fn random(rng: &mut XorShift) -> Self;
    /// Values planted at the start of the buffer: the extremes of the type.
    fn planted() -> Vec<Self>;
    fn sentinel(i: usize) -> Self;
    fn bits(self) -> u32;
    fn splat(v: u8) -> Self;
}

impl Smp for f32 {
    const NAME: &'static str = "f32";
    fn apply(c: &Cube, px: &mut [f32], l: Layout, o: &Apply<'_>) -> Result<(), ApplyError> {
        c.apply_f32(px, l, o)
    }
    fn strided(
        c: &Cube,
        px: &mut [f32],
        rows: Rows,
        l: Layout,
        o: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        c.apply_f32_strided(px, rows, l, o)
    }
    fn random(rng: &mut XorShift) -> f32 {
        rng.unit_ish()
    }
    fn planted() -> Vec<f32> {
        vec![
            f32::NAN,
            -0.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            0.0,
            1.0,
            f32::from_bits(0xFFC0_0007),
        ]
    }
    fn sentinel(i: usize) -> f32 {
        f32::from_bits(0x7FC0_1234 + i as u32)
    }
    fn bits(self) -> u32 {
        self.to_bits()
    }
    fn splat(v: u8) -> f32 {
        f32::from(v)
    }
}

impl Smp for u16 {
    const NAME: &'static str = "u16";
    fn apply(c: &Cube, px: &mut [u16], l: Layout, o: &Apply<'_>) -> Result<(), ApplyError> {
        c.apply_u16(px, l, o)
    }
    fn strided(
        c: &Cube,
        px: &mut [u16],
        rows: Rows,
        l: Layout,
        o: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        c.apply_u16_strided(px, rows, l, o)
    }
    fn random(rng: &mut XorShift) -> u16 {
        (rng.next_u64() >> 20) as u16
    }
    fn planted() -> Vec<u16> {
        vec![0, u16::MAX, 1, 65534, 0, u16::MAX]
    }
    fn sentinel(i: usize) -> u16 {
        0xABCD ^ (i as u16)
    }
    fn bits(self) -> u32 {
        u32::from(self)
    }
    fn splat(v: u8) -> u16 {
        u16::from(v)
    }
}

impl Smp for u8 {
    const NAME: &'static str = "u8";
    fn apply(c: &Cube, px: &mut [u8], l: Layout, o: &Apply<'_>) -> Result<(), ApplyError> {
        c.apply_u8(px, l, o)
    }
    fn strided(
        c: &Cube,
        px: &mut [u8],
        rows: Rows,
        l: Layout,
        o: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        c.apply_u8_strided(px, rows, l, o)
    }
    fn random(rng: &mut XorShift) -> u8 {
        (rng.next_u64() >> 24) as u8
    }
    fn planted() -> Vec<u8> {
        vec![0, u8::MAX, 1, 254, 0, u8::MAX]
    }
    fn sentinel(i: usize) -> u8 {
        0xA5 ^ (i as u8)
    }
    fn bits(self) -> u32 {
        u32::from(self)
    }
    fn splat(v: u8) -> u8 {
        v
    }
}

fn bits_of<T: Smp>(buf: &[T]) -> Vec<u32> {
    buf.iter().map(|&v| v.bits()).collect()
}

/// The strengths of T1: four uniform, one per pixel. `case` is 0 to 4.
fn strength_case(case: usize, m: &[f32]) -> Strength<'_> {
    match case {
        0 => Strength::Uniform(1.0),
        1 => Strength::Uniform(0.37),
        2 => Strength::Uniform(0.0),
        3 => Strength::Uniform(f32::NAN),
        _ => Strength::PerPixel(m),
    }
}

/// `m[i]` cycles through ends, mid values and out-of-range values; each in-range value gets
/// `i * 1e-4`, so no two pixels of a row share one.
fn per_pixel_strengths(n: usize) -> Vec<f32> {
    let cycle = [0.0_f32, 1.0, 0.37, 0.8, -1.0, 2.0, f32::NAN];
    (0..n)
        .map(|i| {
            let v = cycle[i % cycle.len()];
            if (0.0..=1.0).contains(&v) {
                v + i as f32 * 1e-4
            } else {
                v
            }
        })
        .collect()
}

/// A buffer of `len` samples: random input, extremes planted at the start, and a sentinel at
/// every sample outside the rows of the shape.
fn make_buffer<T: Smp>(
    rng: &mut XorShift,
    rows: Rows,
    row: usize,
    len: usize,
) -> (Vec<T>, Vec<bool>) {
    let mut in_rows = vec![false; len];
    for r in 0..rows.height {
        for slot in in_rows.iter_mut().skip(r * rows.stride).take(row) {
            *slot = true;
        }
    }
    let mut buf: Vec<T> = (0..len).map(|_| T::random(rng)).collect();
    for (slot, v) in buf.iter_mut().zip(T::planted()) {
        *slot = v;
    }
    for (i, slot) in buf.iter_mut().enumerate() {
        if !in_rows[i] {
            *slot = T::sentinel(i);
        }
    }
    (buf, in_rows)
}

/// The definition of a strided call: the contiguous form on each row's slice in turn, with the
/// row's slice of a per-pixel strength.
fn row_by_row<T: Smp>(
    cube: &Cube,
    buf: &mut [T],
    rows: Rows,
    layout: Layout,
    interp: Interp,
    strength: Strength<'_>,
) {
    let row = rows.width * channels(layout);
    for r in 0..rows.height {
        let s = match strength {
            Strength::PerPixel(m) => Strength::PerPixel(&m[r * rows.width..(r + 1) * rows.width]),
            other => other,
        };
        let o = Apply {
            interp,
            strength: s,
        };
        let start = r * rows.stride;
        T::apply(cube, &mut buf[start..start + row], layout, &o).unwrap();
    }
}

// ---- T1 ----------------------------------------------------------------------------------

/// `(width, height, pad, tail)`: `stride = width * channels + pad`, and the buffer holds
/// `(height - 1) * stride + width * channels + tail` samples.
const SHAPES: [(usize, usize, usize, usize); 8] = [
    (1, 1, 0, 0),
    (7, 5, 0, 0),
    (7, 5, 1, 0),
    (7, 5, 5, 3),
    (13, 4, 2, 0),
    (3, 9, 7, 1),
    (4, 3, 2, 20),
    (1, 6, 1, 0),
];

fn equals_rows<T: Smp>(rng: &mut XorShift) -> usize {
    let mut cases = 0;
    for (ci, cube) in cubes().iter().enumerate() {
        for layout in LAYOUTS {
            for interp in INTERPS {
                for strength_idx in 0..5 {
                    for (si, &(width, height, pad, tail)) in SHAPES.iter().enumerate() {
                        let row = width * channels(layout);
                        let rows = Rows {
                            width,
                            height,
                            stride: row + pad,
                        };
                        let len = (height - 1) * rows.stride + row + tail;
                        let m = per_pixel_strengths(width * height);
                        let strength = strength_case(strength_idx, &m);
                        let (input, in_rows) = make_buffer::<T>(rng, rows, row, len);

                        let mut want = input.clone();
                        row_by_row(cube, &mut want, rows, layout, interp, strength);

                        let mut got = input.clone();
                        let o = Apply { interp, strength };
                        T::strided(cube, &mut got, rows, layout, &o).unwrap();

                        let what = format!(
                            "{} cube {ci} {layout:?} {interp:?} strength {strength_idx} shape {si}",
                            T::NAME
                        );
                        assert_eq!(bits_of(&got), bits_of(&want), "{what}");
                        // Outside the rows nothing moved: the padding and the tail.
                        for (i, &inside) in in_rows.iter().enumerate() {
                            if !inside {
                                assert_eq!(got[i].bits(), input[i].bits(), "{what}: sample {i}");
                            }
                        }
                        cases += 1;
                    }
                }
            }
        }
    }
    cases
}

#[test]
fn strided_equals_rows() {
    let started = std::time::Instant::now();
    let mut rng = XorShift(0x5EED_0036_0000_0001);
    let cases =
        equals_rows::<f32>(&mut rng) + equals_rows::<u16>(&mut rng) + equals_rows::<u8>(&mut rng);
    println!("STRIDED cases={cases}");
    println!("STRIDED time={:?}", started.elapsed());
    assert_eq!(cases, 3600);
}

// ---- T2 ----------------------------------------------------------------------------------

/// 513 x 512 pixels is 262,656, above the `u16` table threshold (2^18) for the image and below
/// it for each row of 513 pixels. The strided call decides on the image, so the `D1` body (table
/// path on every target) and the shaped body (table path on Apple) take the tables, and the
/// row-by-row reference takes the general path: the bits must agree.
#[test]
#[cfg_attr(debug_assertions, ignore = "release only: 262,656 pixels per case")]
fn strided_u16_tables() {
    let (width, height, pad) = (513_usize, 512_usize, 5_usize);
    let rows = Rows {
        width,
        height,
        stride: width * 3 + pad,
    };
    let row = width * 3;
    let len = (height - 1) * rows.stride + row;
    let mut rng = XorShift(0x5EED_0036_0000_0002);
    let (input, in_rows) = make_buffer::<u16>(&mut rng, rows, row, len);
    let m = per_pixel_strengths(width * height);
    for cube in [d1_cube(), shaped_cube()] {
        for interp in INTERPS {
            for case in [0_usize, 1, 4] {
                let strength = strength_case(case, &m);
                let mut want = input.clone();
                row_by_row(&cube, &mut want, rows, Layout::Rgb, interp, strength);
                let mut got = input.clone();
                let o = Apply { interp, strength };
                cube.apply_u16_strided(&mut got, rows, Layout::Rgb, &o)
                    .unwrap();
                assert!(got == want, "{interp:?} strength {case}");
                for (i, &inside) in in_rows.iter().enumerate() {
                    if !inside {
                        assert_eq!(got[i], input[i], "padding sample {i}");
                    }
                }
            }
        }
    }
}

// ---- T3 ----------------------------------------------------------------------------------

fn checks<T: Smp>() {
    let cube = Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT)));
    let uniform = Apply {
        interp: Interp::Tetrahedral,
        strength: Strength::Uniform(1.0),
    };
    let m3 = [0.5_f32; 3];
    let per_pixel = Apply {
        interp: Interp::Tetrahedral,
        strength: Strength::PerPixel(&m3),
    };
    let fresh = |n: usize| -> Vec<T> { vec![T::splat(7); n] };
    let run = |rows: Rows, o: &Apply<'_>, n: usize| -> (Result<(), ApplyError>, Vec<T>, Vec<T>) {
        let mut buf = fresh(n);
        let before = buf.clone();
        let res = T::strided(&cube, &mut buf, rows, Layout::Rgb, o);
        (res, before, buf)
    };
    let rows = |width, height, stride| Rows {
        width,
        height,
        stride,
    };
    let name = T::NAME;

    // (rows, options, buffer length, expected error)
    let stride_err = ApplyError::Stride { stride: 8, row: 9 };
    let errors: Vec<(Rows, &Apply<'_>, usize, ApplyError)> = vec![
        (rows(3, 2, 8), &uniform, 20, stride_err.clone()),
        // The stride is checked for every height, 1 and 0 included (M3).
        (rows(3, 1, 8), &uniform, 20, stride_err.clone()),
        (rows(3, 0, 8), &uniform, 20, stride_err.clone()),
        (
            rows(3, 3, 9),
            &uniform,
            20,
            ApplyError::RowsLength {
                len: 20,
                needed: 27,
            },
        ),
        // Both wrong: the stride first (M5).
        (rows(3, 9, 8), &uniform, 20, stride_err.clone()),
        (
            rows(2, 2, 10),
            &per_pixel,
            20,
            ApplyError::StrengthLength {
                pixels: 4,
                found: 3,
            },
        ),
        // Length and slice both wrong: the length first.
        (
            rows(2, 3, 10),
            &per_pixel,
            20,
            ApplyError::RowsLength {
                len: 20,
                needed: 26,
            },
        ),
        // Overflow (M8): `width * 3` overflows, so the row is `usize::MAX`.
        (
            rows(usize::MAX, 2, usize::MAX),
            &uniform,
            20,
            ApplyError::Stride {
                stride: usize::MAX,
                row: usize::MAX,
            },
        ),
        (
            rows(usize::MAX / 2, 2, usize::MAX),
            &uniform,
            20,
            ApplyError::Stride {
                stride: usize::MAX,
                row: usize::MAX,
            },
        ),
        (
            rows(1, usize::MAX, 3),
            &uniform,
            20,
            ApplyError::RowsLength {
                len: 20,
                needed: usize::MAX,
            },
        ),
    ];
    for (i, (r, o, n, want)) in errors.into_iter().enumerate() {
        let (res, before, after) = run(r, o, n);
        assert_eq!(res, Err(want), "{name} error case {i}: {r:?}");
        assert_eq!(bits_of(&after), bits_of(&before), "{name} case {i} wrote");
    }

    // Ok and nothing written: no pixels.
    for (i, (r, n)) in [(rows(0, 5, 0), 20), (rows(4, 0, 12), 0)]
        .into_iter()
        .enumerate()
    {
        let (res, before, after) = run(r, &uniform, n);
        assert_eq!(res, Ok(()), "{name} zero case {i}");
        assert_eq!(
            bits_of(&after),
            bits_of(&before),
            "{name} zero case {i} wrote"
        );
    }

    // The last row unpadded: 15 samples are exactly what 3 rows of 3 at stride 6 need (M4).
    let (res, before, after) = run(rows(1, 3, 6), &uniform, 15);
    assert_eq!(res, Ok(()), "{name} unpadded last row");
    for pad in [3, 4, 5, 9, 10, 11] {
        assert_eq!(
            after[pad].bits(),
            before[pad].bits(),
            "{name} padding {pad}"
        );
    }
    // And one sample short is an error.
    let (res, _, _) = run(rows(1, 3, 6), &uniform, 14);
    assert_eq!(
        res,
        Err(ApplyError::RowsLength {
            len: 14,
            needed: 15
        }),
        "{name}"
    );
}

#[test]
fn strided_checks() {
    checks::<u16>();
    checks::<f32>();
    checks::<u8>();
    assert_eq!(
        ApplyError::Stride { stride: 8, row: 9 }.to_string(),
        "row stride 8 is shorter than a row of 9 samples"
    );
    assert_eq!(
        ApplyError::RowsLength {
            len: 20,
            needed: 27
        }
        .to_string(),
        "pixel buffer length 20 is shorter than the 27 samples its rows need"
    );
}

// ---- T4 ----------------------------------------------------------------------------------

fn stride_is_row<T: Smp>(rng: &mut XorShift) {
    let (width, height) = (5_usize, 4_usize);
    let cubes = [d1_cube(), Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT)))];
    let m = per_pixel_strengths(width * height);
    for cube in &cubes {
        for layout in [Layout::Rgb, Layout::Bgra] {
            let row = width * channels(layout);
            let rows = Rows {
                width,
                height,
                stride: row,
            };
            let input: Vec<T> = (0..row * height).map(|_| T::random(rng)).collect();
            for interp in INTERPS {
                for strength in [Strength::Uniform(0.37), Strength::PerPixel(&m)] {
                    let o = Apply { interp, strength };
                    let mut want = input.clone();
                    T::apply(cube, &mut want, layout, &o).unwrap();
                    let mut got = input.clone();
                    T::strided(cube, &mut got, rows, layout, &o).unwrap();
                    assert_eq!(
                        bits_of(&got),
                        bits_of(&want),
                        "{} {layout:?} {interp:?} {strength:?}",
                        T::NAME
                    );
                }
            }
        }
    }
}

#[test]
fn strided_stride_is_row() {
    let mut rng = XorShift(0x5EED_0036_0000_0004);
    stride_is_row::<f32>(&mut rng);
    stride_is_row::<u16>(&mut rng);
    stride_is_row::<u8>(&mut rng);
}
