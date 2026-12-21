//! The lut-rs side of the compose check against `ociobakelut --lut F --lut G --cubesize M` (SPEC-032).
//!
//!     cargo run --release --example oracle_compose -- <first> <then> <size> <out.f32>
//!
//! Reads the two `.cube` files (lenient mode). If `first`'s input domain is not `Domain::UNIT`
//! (the table's domain for a 1D or 3D body, the shaper's for a shaped one), it prints
//! `reason=domain` on stderr and exits 2: `ociobakelut` bakes over [0, 1], so the result would
//! not compare. Otherwise it writes lut-rs's tetrahedral `compose(first, then, size)` to
//! `<out.f32>` as little-endian `f32`, red fastest, and prints `ok size=<size>`. `ociobakelut` has no
//! interpolation option and bakes tetrahedrally, so tetrahedral is the only interpolation checked.
//!
//! The environment variable `LUT_RS_ORACLE_FAULT` selects a fault for the comparison's self-test
//! (`oracle/compose.sh --selftest`) and nothing else; unset or empty means none:
//!
//! - `compose-trilinear`: the tables are composed with trilinear interpolation;
//! - `compose-swap`: `then` is composed before `first`;
//! - `compose-bump=<x>`: entry `(M/2, M/2, M/2)`, channel 0, becomes `v + x * max(1, |v|)`.
//!
//! Exit codes: 0 done, 2 a usage, input, domain or fault error (message on stderr).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::arithmetic_side_effects,
    reason = "example code, as in oracle_resample.rs"
)]

use lut_rs::{Body, Cube, Domain, Interp, ParseOptions, compose, parse};
use std::process::exit;

/// The fault selected by `LUT_RS_ORACLE_FAULT`.
#[derive(Debug, Clone, PartialEq)]
enum Fault {
    None,
    Trilinear,
    Swap,
    Bump(f64),
}

fn fail(message: &str) -> ! {
    eprintln!("oracle_compose: {message}");
    exit(2)
}

fn parse_fault() -> Fault {
    let raw = std::env::var("LUT_RS_ORACLE_FAULT").unwrap_or_default();
    if raw.is_empty() {
        return Fault::None;
    }
    if raw == "compose-trilinear" {
        return Fault::Trilinear;
    }
    if raw == "compose-swap" {
        return Fault::Swap;
    }
    if let Some(x) = raw.strip_prefix("compose-bump=") {
        return Fault::Bump(
            x.parse::<f64>()
                .unwrap_or_else(|_| fail(&format!("bad bump amount in LUT_RS_ORACLE_FAULT={raw}"))),
        );
    }
    fail(&format!("unknown LUT_RS_ORACLE_FAULT={raw}"))
}

fn read_cube(path: &str) -> Cube {
    let bytes = std::fs::read(path).unwrap_or_else(|e| fail(&format!("cannot read {path}: {e}")));
    match parse(&bytes, &ParseOptions::default()) {
        Ok(parsed) => parsed.cube,
        Err(e) => fail(&format!("{path} does not parse: {e}")),
    }
}

/// The domain a cube's input is read over: the shaper's for a shaped body.
fn input_domain(cube: &Cube) -> Domain {
    match &cube.body {
        Body::D1(lut) => lut.domain(),
        Body::D3(lut) => lut.domain(),
        Body::Shaped { shaper, .. } => shaper.domain(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [first_path, then_path, size, out] = args.as_slice() else {
        fail("usage: oracle_compose <first> <then> <size> <out.f32>");
    };
    let size: u16 = size
        .parse()
        .unwrap_or_else(|_| fail(&format!("bad size {size}")));
    let fault = parse_fault();

    let first = read_cube(first_path);
    let then = read_cube(then_path);
    if input_domain(&first) != Domain::UNIT {
        fail("reason=domain the first table's input domain is not [0, 1]");
    }

    let interp = if fault == Fault::Trilinear {
        Interp::Trilinear
    } else {
        Interp::Tetrahedral
    };
    let composed = if fault == Fault::Swap {
        compose(&then, &first, size, interp)
    } else {
        compose(&first, &then, size, interp)
    }
    .unwrap_or_else(|e| fail(&format!("compose to {size} failed: {e}")));
    let mut table = composed.table().to_vec();
    if let Fault::Bump(x) = fault {
        let m = usize::from(size);
        let h = m / 2;
        let entry = &mut table[h + m * h + m * m * h];
        let v = f64::from(entry[0]);
        entry[0] = (v + x * v.abs().max(1.0)) as f32;
    }
    let mut data = Vec::with_capacity(table.len() * 12);
    for entry in &table {
        for v in entry {
            data.extend_from_slice(&v.to_le_bytes());
        }
    }
    std::fs::write(out, data).unwrap_or_else(|e| fail(&format!("cannot write {out}: {e}")));
    println!("ok size={size}");
}
