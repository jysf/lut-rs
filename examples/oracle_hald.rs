//! The lut-rs side of the Hald check against ffmpeg's `haldclut` (SPEC-033).
//!
//!     cargo run --release --example oracle_hald -- apply <level> <hald.rgb48le> <in.rgb48le> <out.u16> <out.f32> <trilinear|tetrahedral>
//!     cargo run --release --example oracle_hald -- identity <level> <hald.rgb48le>
//!
//! `apply` decodes the Hald image (little-endian `u16` R, G, B triples) as `v / 65535`, calls
//! `lut_from_hald`, applies the table to the raw `rgb48le` image at strength 1 and writes two
//! files, as `oracle_image` does: `<out.u16>` is `Cube::apply_u16`'s output as `rgb48le`, and
//! `<out.f32>` is `Cube::apply_f32` on `v / 65535.0` as little-endian `f32`.
//!
//! `identity` decodes an identity Hald image (what `haldclutsrc` makes, in 16 bits), calls
//! `lut_from_hald` and checks every node: `|round(entry * 65535) - k * 65535 / (N - 1)|` is at
//! most one code per channel (in `f64`). It prints `IDENTITY level=<L> worst_codes=<x>` and exits 1
//! with `reason=identity` above one code. The tolerance has 1e-9 of slack for the `f64` rounding
//! of `k * 65535 / (N - 1)`.
//!
//! The environment variable `LUT_RS_ORACLE_FAULT` selects a fault for the comparison's self-test
//! (`oracle/hald.sh --selftest`) and nothing else; unset or empty means none:
//!
//! - `hald-swap` (apply): the pixels are re-ordered blue fastest before the call;
//! - `hald-transpose` (apply): the image is read transposed;
//! - `hald-scale` (apply): the pixels are decoded as `v / 65536`;
//! - `hald-trilinear` (apply): trilinear whatever is asked;
//! - `hald-codes-up` (apply): 2 codes are added to every `apply_u16` output sample, saturating
//!   (`apply_f32` is untouched, so only the code check sees it);
//! - `hald-bump=<codes>` (apply): `<codes> / 65535` is added to every `apply_f32` output;
//! - `identity-swap` (identity): the pixels are re-ordered blue fastest before the call.
//!
//! A fault that belongs to the other mode does nothing. Exit codes: 0 done, 1 an identity node
//! further than one code (`reason=identity`), 2 a usage, input, `HaldError` (`reason=hald`) or
//! fault error (`reason=harness`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::arithmetic_side_effects,
    reason = "example code over flat image buffers, as in oracle_image.rs"
)]

use lut_rs::{Apply, Body, Cube, Interp, Layout, Strength, lut_from_hald};
use std::process::exit;

/// The fault selected by `LUT_RS_ORACLE_FAULT`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fault {
    None,
    Swap,
    Transpose,
    Scale,
    Trilinear,
    /// Adds 2 codes to every `u16` output sample, saturating.
    CodesUp,
    /// Adds this many codes to every `f32` output, possibly negative.
    Bump(f32),
    IdentitySwap,
}

fn fail(reason: &str, message: &str) -> ! {
    eprintln!("oracle_hald: reason={reason} {message}");
    exit(2)
}

fn parse_fault() -> Fault {
    let raw = std::env::var("LUT_RS_ORACLE_FAULT").unwrap_or_default();
    match raw.as_str() {
        "" => Fault::None,
        "hald-swap" => Fault::Swap,
        "hald-transpose" => Fault::Transpose,
        "hald-scale" => Fault::Scale,
        "hald-trilinear" => Fault::Trilinear,
        "hald-codes-up" => Fault::CodesUp,
        "identity-swap" => Fault::IdentitySwap,
        _ if raw.starts_with("hald-bump=") => match raw["hald-bump=".len()..].parse::<f32>() {
            Ok(d) if d.is_finite() => Fault::Bump(d),
            _ => fail(
                "harness",
                &format!("bad code amount in LUT_RS_ORACLE_FAULT={raw}"),
            ),
        },
        _ => fail("harness", &format!("unknown LUT_RS_ORACLE_FAULT={raw}")),
    }
}

fn read_u16s(path: &str) -> Vec<u16> {
    let raw = std::fs::read(path)
        .unwrap_or_else(|e| fail("harness", &format!("cannot read {path}: {e}")));
    if raw.is_empty() || !raw.len().is_multiple_of(6) {
        fail(
            "harness",
            &format!("{path} is not a whole number of rgb48le pixels"),
        );
    }
    raw.as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect()
}

fn write_file(path: &str, bytes: &[u8]) {
    std::fs::write(path, bytes)
        .unwrap_or_else(|e| fail("harness", &format!("cannot write {path}: {e}")));
}

fn parse_level(text: &str) -> u16 {
    text.parse::<u16>()
        .unwrap_or_else(|_| fail("harness", &format!("bad level {text}")))
}

/// The Hald image's pixels, `v / divisor` per channel.
fn decode(words: &[u16], divisor: f32) -> Vec<[f32; 3]> {
    words
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| p.map(|v| f32::from(v) / divisor))
        .collect()
}

/// Pixel `r + N*g + N*N*b` taken from where a blue-fastest reader would look.
fn blue_fastest(level: usize, pixels: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let n = level * level;
    let mut out = pixels.to_vec();
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                out[r + n * g + n * n * b] = pixels[b + n * g + n * n * r];
            }
        }
    }
    out
}

/// The image read transposed: the pixel of node `(r, g, b)` is taken at column `y`, row `x`.
fn transposed(level: usize, pixels: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let n = level * level;
    let w = level * level * level;
    let mut out = pixels.to_vec();
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                let x = r + n * (g % level);
                let y = g / level + level * b;
                out[r + n * g + n * n * b] = pixels[x * w + y];
            }
        }
    }
    out
}

fn run_apply(args: &[String]) {
    let [
        level_text,
        hald_path,
        in_path,
        out_u16,
        out_f32,
        interp_name,
    ] = args
    else {
        fail(
            "harness",
            "usage: oracle_hald apply <level> <hald.rgb48le> <in.rgb48le> <out.u16> <out.f32> <trilinear|tetrahedral>",
        );
    };
    let level = parse_level(level_text);
    let mut interp = match interp_name.as_str() {
        "trilinear" => Interp::Trilinear,
        "tetrahedral" => Interp::Tetrahedral,
        other => fail("harness", &format!("unknown interpolation {other}")),
    };
    let fault = parse_fault();
    if fault == Fault::Trilinear {
        interp = Interp::Trilinear;
    }
    let divisor = if fault == Fault::Scale {
        65536.0
    } else {
        65535.0
    };
    let mut pixels = decode(&read_u16s(hald_path), divisor);
    match fault {
        Fault::Swap => pixels = blue_fastest(usize::from(level), &pixels),
        Fault::Transpose => pixels = transposed(usize::from(level), &pixels),
        _ => {}
    }
    let lut = lut_from_hald(level, &pixels)
        .unwrap_or_else(|e| fail("hald", &format!("lut_from_hald failed: {e}")));
    let cube = Cube::new(Body::D3(lut));

    let image = read_u16s(in_path);
    let opts = Apply {
        interp,
        strength: Strength::Uniform(1.0),
    };
    let mut ints = image.clone();
    if let Err(e) = cube.apply_u16(&mut ints, Layout::Rgb, &opts) {
        fail("harness", &format!("apply_u16 failed: {e}"));
    }
    if fault == Fault::CodesUp {
        ints.iter_mut().for_each(|v| *v = v.saturating_add(2));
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
        fail("harness", &format!("apply_f32 failed: {e}"));
    }
    if let Fault::Bump(codes) = fault {
        let delta = codes / 65535.0;
        floats.iter_mut().for_each(|y| *y += delta);
    }
    write_file(
        out_f32,
        &floats
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<u8>>(),
    );
}

fn run_identity(args: &[String]) {
    let [level_text, hald_path] = args else {
        fail(
            "harness",
            "usage: oracle_hald identity <level> <hald.rgb48le>",
        );
    };
    let level = parse_level(level_text);
    let fault = parse_fault();
    let mut pixels = decode(&read_u16s(hald_path), 65535.0);
    if fault == Fault::IdentitySwap {
        pixels = blue_fastest(usize::from(level), &pixels);
    }
    let lut = lut_from_hald(level, &pixels)
        .unwrap_or_else(|e| fail("hald", &format!("lut_from_hald failed: {e}")));
    let n = usize::from(lut.size());
    let mut worst = 0.0_f64;
    for (i, entry) in lut.table().iter().enumerate() {
        let node = [i % n, (i / n) % n, i / (n * n)];
        for c in 0..3 {
            let want = node[c] as f64 * 65535.0 / (n - 1) as f64;
            let got = (f64::from(entry[c]) * 65535.0).round();
            worst = worst.max((got - want).abs());
        }
    }
    println!("IDENTITY level={level} worst_codes={worst:.4}");
    if worst > 1.0 + 1e-9 {
        println!("reason=identity level {level} has a node {worst:.4} codes from the identity");
        exit(1);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((mode, rest)) if mode == "apply" => run_apply(rest),
        Some((mode, rest)) if mode == "identity" => run_identity(rest),
        _ => fail("harness", "usage: oracle_hald apply ... | identity ..."),
    }
}
