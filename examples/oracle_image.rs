//! The lut-rs side of the whole-image ffmpeg check (SPEC-020).
//!
//!     cargo run --release --example oracle_image -- <cube> <in.rgb48le> <out.u16> <out.f32> <trilinear|tetrahedral>
//!
//! Reads the `.cube` file (lenient mode) and a raw `rgb48le` image (little-endian `u16` R, G, B
//! triples), applies the cube at strength 1 with the given interpolation, and writes two files:
//!
//! - `<out.u16>`: `Cube::apply_u16`'s output, as `rgb48le`;
//! - `<out.f32>`: `Cube::apply_f32`'s output on `v / 65535.0`, as little-endian `f32`.
//!
//! It prints `body=d1`, `body=d3` or `body=shaped` on stdout, so the driver can pick ffmpeg's
//! filter (`lut1d` for a 1D table, `lut3d` otherwise).
//!
//! The environment variable `LUT_RS_ORACLE_FAULT` selects a fault for the comparison's self-test
//! (`oracle/per_image.sh --selftest`) and nothing else; unset or empty means none:
//!
//! - `floor_up`: every `f32` output has 0.1 code (`0.1 / 65535`) added;
//! - `floor_up:<codes>`: every `f32` output has `<codes> / 65535` added, `<codes>` an `f32` that may be
//!   negative (SPEC-021: it places `x - b` just inside or outside the floor bound);
//! - `floor_out:<n>`: the first `n` `f32` output samples, in buffer order (`n` a `u32`), have 2 codes
//!   (`2 / 65535`) added and the rest are left alone, so exactly `n` samples leave the floor bound
//!   (SPEC-021: it pins `DIFFERS_MIN_OUTSIDE`);
//! - `floor_down`: every `f32` output has 0.1 code subtracted;
//! - `codes_up`: every `u16` output sample has 2 codes added, saturating (`codes_up:<n>` adds `n`).
//!
//! Exit codes: 0 done, 2 a usage, input or fault error (message on stderr), the same code
//! `examples/oracle_samples.rs` uses, which no real run of the comparison produces.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::arithmetic_side_effects,
    reason = "example code over a flat image buffer, as in oracle_samples.rs"
)]

use lut_rs::{Apply, Body, Cube, Interp, Layout, ParseOptions, Strength, parse};
use std::process::exit;

/// The fault selected by `LUT_RS_ORACLE_FAULT`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fault {
    None,
    /// Adds this many codes (0.1 for the bare `floor_up`), possibly negative.
    FloorUp(f32),
    FloorDown,
    /// Adds 2 codes to the first `n` samples.
    FloorOut(u32),
    /// Adds this many codes (2 for the bare `codes_up`).
    CodesUp(u16),
}

fn fail(message: &str) -> ! {
    eprintln!("oracle_image: {message}");
    exit(2)
}

fn parse_fault() -> Fault {
    let raw = std::env::var("LUT_RS_ORACLE_FAULT").unwrap_or_default();
    match raw.as_str() {
        "" => Fault::None,
        "floor_up" => Fault::FloorUp(0.1),
        "floor_down" => Fault::FloorDown,
        "codes_up" => Fault::CodesUp(2),
        _ if raw.starts_with("floor_up:") => match raw["floor_up:".len()..].parse::<f32>() {
            Ok(d) if d.is_finite() => Fault::FloorUp(d),
            Ok(_) => fail(&format!(
                "code amount is not finite in LUT_RS_ORACLE_FAULT={raw}"
            )),
            Err(_) => fail(&format!("bad code amount in LUT_RS_ORACLE_FAULT={raw}")),
        },
        _ if raw.starts_with("floor_out:") => match raw["floor_out:".len()..].parse::<u32>() {
            Ok(n) => Fault::FloorOut(n),
            Err(_) => fail(&format!("bad sample count in LUT_RS_ORACLE_FAULT={raw}")),
        },
        _ if raw.starts_with("codes_up:") => match raw["codes_up:".len()..].parse::<u16>() {
            Ok(n) => Fault::CodesUp(n),
            Err(_) => fail(&format!("bad code count in LUT_RS_ORACLE_FAULT={raw}")),
        },
        _ => fail(&format!("unknown LUT_RS_ORACLE_FAULT={raw}")),
    }
}

fn read_cube(path: &str) -> Cube {
    let bytes = std::fs::read(path).unwrap_or_else(|e| fail(&format!("cannot read {path}: {e}")));
    match parse(&bytes, &ParseOptions::default()) {
        Ok(parsed) => parsed.cube,
        Err(e) => fail(&format!("{path} does not parse: {e}")),
    }
}

fn write_file(path: &str, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap_or_else(|e| fail(&format!("cannot write {path}: {e}")));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [cube_path, in_path, out_u16, out_f32, interp_name] = args.as_slice() else {
        fail("usage: oracle_image <cube> <in.rgb48le> <out.u16> <out.f32> <trilinear|tetrahedral>");
    };
    let interp = match interp_name.as_str() {
        "trilinear" => Interp::Trilinear,
        "tetrahedral" => Interp::Tetrahedral,
        other => fail(&format!("unknown interpolation {other}")),
    };
    let fault = parse_fault();
    let cube = read_cube(cube_path);

    let raw =
        std::fs::read(in_path).unwrap_or_else(|e| fail(&format!("cannot read {in_path}: {e}")));
    if raw.is_empty() || !raw.len().is_multiple_of(6) {
        fail(&format!(
            "{in_path} is not a whole number of rgb48le pixels"
        ));
    }
    let image: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();

    let opts = Apply {
        interp,
        strength: Strength::Uniform(1.0),
    };

    let mut ints = image.clone();
    if let Err(e) = cube.apply_u16(&mut ints, Layout::Rgb, &opts) {
        fail(&format!("apply_u16 failed: {e}"));
    }
    if let Fault::CodesUp(n) = fault {
        for v in &mut ints {
            *v = v.saturating_add(n);
        }
    }
    write_file(
        out_u16,
        &ints
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<u8>>(),
    );

    let mut floats: Vec<f32> = image.iter().map(|&v| f32::from(v) / 65535.0).collect();
    if let Err(e) = cube.apply_f32(&mut floats, Layout::Rgb, &opts) {
        fail(&format!("apply_f32 failed: {e}"));
    }
    let tenth_of_a_code = 0.1_f32 / 65535.0;
    match fault {
        Fault::FloorUp(codes) => {
            let delta = codes / 65535.0;
            floats.iter_mut().for_each(|y| *y += delta);
        }
        Fault::FloorDown => floats.iter_mut().for_each(|y| *y -= tenth_of_a_code),
        Fault::FloorOut(n) => {
            let two_codes = 2.0_f32 / 65535.0;
            // `n` past the end of the buffer moves every sample.
            floats
                .iter_mut()
                .take(n as usize)
                .for_each(|y| *y += two_codes);
        }
        Fault::None | Fault::CodesUp(_) => {}
    }
    write_file(
        out_f32,
        &floats
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<u8>>(),
    );

    let body = match cube.body {
        Body::D1(_) => "d1",
        Body::D3(_) => "d3",
        Body::Shaped { .. } => "shaped",
    };
    println!("body={body}");
}
