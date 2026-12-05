//! The golden cube of SPEC-011, shared by `tests/write.rs` and `examples/write_samples.rs`.
#![allow(dead_code, reason = "each user takes only what it needs")]

use lut_rs::__test_support::MAX_MAGNITUDE;
use lut_rs::{Body, Cube, Domain, Lut3d};

/// The 9^3 golden cube: a 32-bit xorshift seeded with `0x2545F491`; each bit pattern is kept
/// if finite and at most `MAX_MAGNITUDE`, otherwise its sign and exponent bits are cleared;
/// every 16th value (the 16th, 32nd, ...) is replaced, cycling through `-0.0`, the smallest
/// subnormal, `f32::MIN_POSITIVE`, `MAX_MAGNITUDE` and `-MAX_MAGNITUDE`.
pub fn golden_cube() -> Cube {
    let mut x: u32 = 0x2545_F491;
    let edges = [
        -0.0_f32,
        f32::from_bits(1),
        f32::MIN_POSITIVE,
        MAX_MAGNITUDE,
        -MAX_MAGNITUDE,
    ];
    let mut flat = Vec::new();
    for k in 0..(729 * 3) {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        let mut v = f32::from_bits(x);
        if !v.is_finite() || v.abs() > MAX_MAGNITUDE {
            v = f32::from_bits(x & 0x007F_FFFF);
        }
        if k % 16 == 15 {
            v = edges[(k / 16) % edges.len()];
        }
        flat.push(v);
    }
    let table: Vec<[f32; 3]> = flat.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    Cube::new(Body::D3(
        Lut3d::from_table(9, Domain::UNIT, table.into_boxed_slice()).unwrap(),
    ))
}
