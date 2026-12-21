//! The lut-rs side of the resample check against `ociobakelut --cubesize` (SPEC-031).
//!
//!     cargo run --release --example oracle_resample -- <cube> <size> <out.f32>
//!
//! Reads the `.cube` file (lenient mode). If its body is not a plain 3D table (`D3`), or its
//! domain is not `Domain::UNIT`, it prints `skip <why>` and writes nothing: `ociobakelut` ignores
//! a source domain and writes over [0, 1], so such a file does not compare. Otherwise it writes
//! lut-rs's tetrahedral `resample` to `<size>` as little-endian `f32`, red fastest, and prints
//! `ok size=<size>`. `ociobakelut` has no interpolation option and resamples tetrahedrally, so
//! tetrahedral is the only interpolation checked.
//!
//! The environment variable `LUT_RS_ORACLE_FAULT` selects a fault for the comparison's self-test
//! (`oracle/resample.sh --selftest`) and nothing else; unset or empty means none:
//!
//! - `resample-trilinear`: the table is resampled with trilinear interpolation;
//! - `resample-bump=<x>`: entry `(M/2, M/2, M/2)`, channel 0, becomes `v + x * max(1, |v|)`.
//!
//! Exit codes: 0 done or skipped, 2 a usage, input or fault error (message on stderr).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::arithmetic_side_effects,
    reason = "example code, as in oracle_samples.rs"
)]

use lut_rs::{Body, Domain, Interp, ParseOptions, parse};
use std::process::exit;

/// The fault selected by `LUT_RS_ORACLE_FAULT`.
#[derive(Debug, Clone, PartialEq)]
enum Fault {
    None,
    Trilinear,
    Bump(f64),
}

fn fail(message: &str) -> ! {
    eprintln!("oracle_resample: {message}");
    exit(2)
}

fn parse_fault() -> Fault {
    let raw = std::env::var("LUT_RS_ORACLE_FAULT").unwrap_or_default();
    if raw.is_empty() {
        return Fault::None;
    }
    if raw == "resample-trilinear" {
        return Fault::Trilinear;
    }
    if let Some(x) = raw.strip_prefix("resample-bump=") {
        return Fault::Bump(
            x.parse::<f64>()
                .unwrap_or_else(|_| fail(&format!("bad bump amount in LUT_RS_ORACLE_FAULT={raw}"))),
        );
    }
    fail(&format!("unknown LUT_RS_ORACLE_FAULT={raw}"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, size, out] = args.as_slice() else {
        fail("usage: oracle_resample <cube> <size> <out.f32>");
    };
    let size: u16 = size
        .parse()
        .unwrap_or_else(|_| fail(&format!("bad size {size}")));
    let fault = parse_fault();

    let bytes = std::fs::read(path).unwrap_or_else(|e| fail(&format!("cannot read {path}: {e}")));
    let cube = match parse(&bytes, &ParseOptions::default()) {
        Ok(parsed) => parsed.cube,
        Err(e) => fail(&format!("{path} does not parse: {e}")),
    };
    let lut = match cube.body {
        Body::D3(lut) => lut,
        Body::D1(_) => {
            println!("skip not a 3D table (1D)");
            return;
        }
        Body::Shaped { .. } => {
            println!("skip not a plain 3D table (shaped)");
            return;
        }
    };
    if lut.domain() != Domain::UNIT {
        println!("skip domain is not [0, 1]");
        return;
    }

    let interp = if fault == Fault::Trilinear {
        Interp::Trilinear
    } else {
        Interp::Tetrahedral
    };
    let resampled = lut
        .resample(size, interp)
        .unwrap_or_else(|e| fail(&format!("resample to {size} failed: {e}")));
    let mut table = resampled.table().to_vec();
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
