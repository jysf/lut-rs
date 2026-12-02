//! Float canaries: single-precision results must have identical bits on every
//! supported target (host, the MSRV toolchain and wasm32). `black_box` stops the
//! compiler folding the arithmetic away at compile time, so the target's own
//! float unit is what produces the value.

use core::hint::black_box;

#[test]
fn f32_sum_bits_are_identical_everywhere() {
    let sum = black_box(0.1f32) + black_box(0.2f32);
    assert_eq!(sum.to_bits(), 0x3E99_999A);
}

#[test]
fn f32_division_bits_are_identical_everywhere() {
    let quotient = black_box(1.0f32) / black_box(3.0f32);
    assert_eq!(quotient.to_bits(), 0x3EAA_AAAB);
}
