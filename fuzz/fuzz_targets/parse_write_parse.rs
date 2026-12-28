//! Fuzz target: parse, write, parse (SPEC-011). The first input byte picks the route.
//!
//! - Even, the text route: `generate` makes a `.cube`-shaped file from the other bytes; if it
//!   parses in lenient mode (sizes up to 256 and 65 536), the cube is written in its own
//!   dialect with `RoundTrip` and with `Fixed(6)` and both are checked (W1 to W4).
//! - Odd, the cube route: `generate_cube` makes a cube and write options from the other bytes,
//!   and `check_write` decides.
//!
//! Both routes then check the canonical bytes of the cube (K1 to K4, SPEC-037).
#![no_main]

use libfuzzer_sys::fuzz_target;
use lut_rs::{ParseOptions, Precision, parse};
use lut_rs_fuzz::check::{check_canonical, check_canonical_with, check_write, check_write_with};
use lut_rs_fuzz::generate::{generate, generate_cube};
use std::sync::OnceLock;

/// The gate's test-only hook (`ci/gates-selftest.sh`), read once from `LUT_RS_FUZZ_FAULT`:
/// `write` makes the target change one byte of the written text before it is read back, so
/// W1 must fire. Any other value does nothing here. It exists only in the targets; `check` and
/// `generate` never read the environment.
fn write_fault() -> bool {
    fault("write")
}

/// `canonical` makes the target compare K3 against the other-text clone's bytes with their last
/// byte flipped (SPEC-037), so K3 must fire. It is read here, never in `check`.
fn canonical_fault() -> bool {
    fault("canonical")
}

fn fault(name: &str) -> bool {
    static FAULT: OnceLock<Option<String>> = OnceLock::new();
    FAULT
        .get_or_init(|| std::env::var("LUT_RS_FUZZ_FAULT").ok())
        .as_deref()
        == Some(name)
}

/// The bytes with the last one flipped, so they cannot equal the cube's own.
fn flip_last(mut bytes: Vec<u8>) -> Vec<u8> {
    if let Some(last) = bytes.last_mut() {
        *last ^= 0xFF;
    }
    bytes
}

/// K1 to K4 on every cube the target builds, after the W checks.
fn run_canonical(cube: &lut_rs::Cube) {
    if canonical_fault() {
        if let Err(message) = check_canonical_with(cube, &flip_last) {
            panic!("canonical property failed: {message}");
        }
    } else {
        check_canonical(cube);
    }
}

/// The written text with its final LF replaced, so the read-back cannot be the cube.
fn tamper(mut text: String) -> String {
    text.pop();
    text.push('X');
    text
}

fn run(cube: &lut_rs::Cube, dialect: lut_rs::Dialect, precision: Precision) {
    if write_fault() {
        if let Err(message) = check_write_with(cube, dialect, precision, &tamper) {
            panic!("write property failed: {message}");
        }
    } else {
        check_write(cube, dialect, precision);
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((route, rest)) = data.split_first() else {
        return;
    };
    if route % 2 == 0 {
        let file = generate(rest);
        let options = ParseOptions {
            strict: false,
            max_3d_size: 256,
            max_1d_size: 65_536,
        };
        if let Ok(parsed) = parse(&file, &options) {
            let cube = parsed.cube;
            run(&cube, cube.dialect, Precision::RoundTrip);
            run(&cube, cube.dialect, Precision::Fixed(6));
            run_canonical(&cube);
        }
    } else {
        let (cube, options) = generate_cube(rest);
        run(&cube, options.dialect, options.precision);
        run_canonical(&cube);
    }
});
