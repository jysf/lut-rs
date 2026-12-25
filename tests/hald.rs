//! `lut_from_hald` (SPEC-033): the pixels become the table bit for bit with red fastest, the
//! level, count and non-finite errors in their order, a round trip through a written Hald image,
//! and one cross-platform digest.
//!
//! Every comparison of table entries is on bits (`to_bits()`), so `-0.0` against `0.0` cannot
//! hide. Every test reads no file, so all run under wasm32 except T1b, which builds 16.7 million
//! pixels and is native only.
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
    clippy::print_stdout,
    reason = "test code over small, fixed-size inputs"
)]

use lut_rs::{Domain, HaldError, Lut3d, lut_from_hald};

// ---- helpers ---------------------------------------------------------------------------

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

fn bits(v: [f32; 3]) -> [u32; 3] {
    v.map(f32::to_bits)
}

/// `level^6` as the test computes it.
fn pixels_for(level: usize) -> usize {
    level.pow(6)
}

/// Where node `(r, g, b)` sits in the `L^3` by `L^3` image, as (column, row): the 2D formula
/// of P-07, written out here and not taken from the library.
fn position(level: usize, r: usize, g: usize, b: usize) -> (usize, usize) {
    let n = level * level;
    (r + n * (g % level), g / level + level * b)
}

// ---- T1: entries are pixels, red fastest -----------------------------------------------

fn t1_pixel(i: usize) -> [f32; 3] {
    [
        i as f32 / 4.0,
        -(i as f32) * 3.0,
        if i == 0 { -0.0 } else { 1.0e30 / i as f32 },
    ]
}

#[test]
fn hald_entries_are_pixels_red_fastest() {
    for level in 2_usize..=7 {
        let n = level * level;
        let w = level * level * level;
        let pixels: Vec<[f32; 3]> = (0..pixels_for(level)).map(t1_pixel).collect();
        let lut = lut_from_hald(level as u16, &pixels).unwrap();
        assert_eq!(usize::from(lut.size()), n, "size at level {level}");
        assert_eq!(lut.domain(), Domain::UNIT, "domain at level {level}");
        assert_eq!(lut.table().len(), n * n * n, "length at level {level}");
        for b in 0..n {
            for g in 0..n {
                for r in 0..n {
                    let i = r + n * g + n * n * b;
                    assert_eq!(
                        bits(lut.table()[i]),
                        bits(pixels[i]),
                        "level {level} entry {i} is not pixel {i}"
                    );
                    // The 2D position of the node, read row-major, is pixel `i` again.
                    let (x, y) = position(level, r, g, b);
                    assert!(x < w && y < w, "level {level} node ({r},{g},{b}) off image");
                    assert_eq!(
                        y * w + x,
                        i,
                        "level {level} node ({r},{g},{b}) sits at pixel {}",
                        y * w + x
                    );
                    assert_eq!(bits(pixels[y * w + x]), bits(lut.table()[i]));
                }
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn hald_level_16_accepted() {
    let count = pixels_for(16);
    assert_eq!(count, 16_777_216);
    let pixels: Vec<[f32; 3]> = (0..count)
        .map(|i| [i as f32 / 16_777_216.0, 0.0, 1.0])
        .collect();
    let lut = lut_from_hald(16, &pixels).unwrap();
    assert_eq!(lut.size(), 256);
    assert_eq!(lut.domain(), Domain::UNIT);
    for i in [0_usize, 1, 255, 256, 65_536, 16_777_215] {
        assert_eq!(bits(lut.table()[i]), bits(pixels[i]), "entry {i}");
    }
}

// ---- T2: the level, checked first ------------------------------------------------------

#[test]
fn hald_level_out_of_range() {
    let nan = f32::NAN;
    let cases: [(u16, usize, f32); 10] = [
        (0, 0, 0.5),
        (1, 1, 0.5),
        (1, 0, 0.5),
        (17, 0, 0.5),
        (17, 64, 0.5),
        (255, 0, 0.5),
        (256, 0, 0.5),
        (65535, 0, 0.5),
        (0, 64, nan),
        (1, 64, nan),
    ];
    for (level, count, value) in cases {
        let pixels = vec![[value; 3]; count];
        assert_eq!(
            lut_from_hald(level, &pixels).unwrap_err(),
            HaldError::Level {
                level,
                min: 2,
                max: 16
            },
            "level {level} with {count} pixels"
        );
    }
    let message = lut_from_hald(17, &[]).unwrap_err().to_string();
    assert_eq!(
        message,
        "Hald level 17 is outside the supported range 2 to 16"
    );
}

// ---- T3: the pixel count, before the values --------------------------------------------

#[test]
fn hald_pixel_count() {
    for level in 2_usize..=5 {
        let full = pixels_for(level);
        let counts = [
            0,
            full - 1,
            full + 1,
            pixels_for(level - 1),
            pixels_for(level + 1),
        ];
        for count in counts {
            let pixels = vec![[0.5_f32; 3]; count];
            assert_eq!(
                lut_from_hald(level as u16, &pixels).unwrap_err(),
                HaldError::Length {
                    expected: full,
                    found: count
                },
                "level {level} with {count} pixels"
            );
        }
    }
    for count in [0_usize, 4_096] {
        let pixels = vec![[0.5_f32; 3]; count];
        assert_eq!(
            lut_from_hald(16, &pixels).unwrap_err(),
            HaldError::Length {
                expected: 16_777_216,
                found: count
            }
        );
    }
    // The count is checked before the values: 63 NaN pixels at level 2 are a Length error.
    let nan = vec![[f32::NAN; 3]; 63];
    let err = lut_from_hald(2, &nan).unwrap_err();
    assert_eq!(
        err,
        HaldError::Length {
            expected: 64,
            found: 63
        }
    );
    assert_eq!(
        err.to_string(),
        "Hald image has 63 pixels but 64 are required"
    );
}

// ---- T4: the first non-finite value, in pixel then channel order -----------------------

#[test]
fn hald_non_finite_reports_first() {
    let base = || vec![[0.5_f32; 3]; 729];
    let first = |pixels: &[[f32; 3]]| lut_from_hald(3, pixels).unwrap_err();

    let mut a = base();
    a[0][0] = f32::NAN;
    assert_eq!(
        first(&a),
        HaldError::NonFinite {
            index: 0,
            channel: 0
        }
    );

    let mut b = base();
    b[728][2] = f32::INFINITY;
    assert_eq!(
        first(&b),
        HaldError::NonFinite {
            index: 728,
            channel: 2
        }
    );

    let mut c = base();
    c[500] = [1.0, f32::NEG_INFINITY, f32::NAN];
    c[700][0] = f32::NAN;
    let err = first(&c);
    assert_eq!(
        err,
        HaldError::NonFinite {
            index: 500,
            channel: 1
        }
    );
    assert_eq!(
        err.to_string(),
        "Hald pixel 500 has a non-finite value in channel 1"
    );

    let mut d = base();
    d[499][2] = f32::NAN;
    d[500][0] = f32::NAN;
    assert_eq!(
        first(&d),
        HaldError::NonFinite {
            index: 499,
            channel: 2
        }
    );
}

// ---- T5: a table written as a Hald image reads back exactly ----------------------------

/// Writes `lut` (size `L^2`) into a `W` by `W` image by the 2D formula, then flattens it row
/// by row, as an image decoder would hand it over.
fn write_hald(level: usize, lut: &Lut3d) -> Vec<[f32; 3]> {
    let n = level * level;
    let w = level * level * level;
    let mut image = vec![vec![[0.0_f32; 3]; w]; w];
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                let (x, y) = position(level, r, g, b);
                image[y][x] = lut.table()[r + n * g + n * n * b];
            }
        }
    }
    image.into_iter().flatten().collect()
}

#[test]
fn hald_round_trip_through_image() {
    for level in 2_usize..=6 {
        let n = level * level;
        let mut rng = XorShift(0x5EED_C033);
        let mut table: Vec<[f32; 3]> = (0..n * n * n)
            .map(|_| {
                [
                    rng.unit() * 1.5 - 0.25,
                    rng.unit() * 1.5 - 0.25,
                    rng.unit() * 1.5 - 0.25,
                ]
            })
            .collect();
        table[0][1] = -0.0;
        let random = Lut3d::from_table(n as u16, Domain::UNIT, table.into_boxed_slice()).unwrap();
        for (name, lut) in [
            ("random", random),
            ("identity", Lut3d::identity(n as u16).unwrap()),
        ] {
            let image = write_hald(level, &lut);
            let back = lut_from_hald(level as u16, &image).unwrap();
            assert_eq!(back.size(), lut.size(), "{name} level {level} size");
            assert_eq!(back.domain(), lut.domain(), "{name} level {level} domain");
            for (i, (got, want)) in back.table().iter().zip(lut.table()).enumerate() {
                assert_eq!(bits(*got), bits(*want), "{name} level {level} entry {i}");
            }
        }
    }
}

// ---- T6: the cross-platform digest -----------------------------------------------------

/// FNV-1a 64 over the little-endian bytes of each entry's bits.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xCBF2_9CE4_8422_2325)
    }

    fn push(&mut self, lut: &Lut3d) {
        for entry in lut.table() {
            for v in entry {
                for byte in v.to_bits().to_le_bytes() {
                    self.0 ^= u64::from(byte);
                    self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
                }
            }
        }
    }
}

/// The pinned hash of every entry below. One literal for every platform: a mismatch anywhere
/// is a contract failure, never a reason to pin a per-platform value.
const HALD_DIGEST: u64 = 0x5E3F_0834_D926_2A45;

#[test]
fn hald_digest() {
    let mut rng = XorShift(0x5EED_D033);
    let mut hash = Fnv::new();
    for level in [2_usize, 3, 5] {
        let pixels: Vec<[f32; 3]> = (0..pixels_for(level))
            .map(|_| {
                let r = rng.unit() * 1.5 - 0.25;
                let g = rng.unit() * 1.5 - 0.25;
                let b = rng.unit() * 1.5 - 0.25;
                [r, g, b]
            })
            .collect();
        hash.push(&lut_from_hald(level as u16, &pixels).unwrap());
    }
    println!("T6 digest = {:#018X}", hash.0);
    assert_eq!(hash.0, HALD_DIGEST);
}
