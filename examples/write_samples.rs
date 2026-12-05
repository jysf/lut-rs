//! Writes the sample set of `tests/write_oracle.sh` into a directory (SPEC-011).
//!
//!     cargo run --example write_samples -- <dir>
//!
//! The file names, and how each one is written, come from `tests/write_oracle.tsv`; each name
//! has a fixed recipe below. The directory also gets `corners.f32` (the 8 corners of the unit
//! cube as little-endian `f32` RGB triples, for OpenColorIO) and `image.rgb48le` (a 2x2 image of
//! four of them as 16-bit codes, for ffmpeg), so the script needs nothing else.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::arithmetic_side_effects,
    reason = "example code over fixed recipes"
)]

#[path = "../tests/support/golden.rs"]
mod golden;

use lut_rs::{
    Body, Cube, Dialect, Domain, Lut1d, Lut3d, Precision, VideoRange, WriteOptions, write,
};
use std::path::Path;

const TSV: &str = include_str!("../tests/write_oracle.tsv");

fn d1(n: u32) -> Cube {
    Cube::new(Body::D1(Lut1d::identity(n).unwrap()))
}

fn d3(n: u16) -> Cube {
    Cube::new(Body::D3(Lut3d::identity(n).unwrap()))
}

/// An identity table over `domain`: the values are the unit identity, only the range changes.
fn d1_over(n: u32, domain: Domain) -> Cube {
    let table = Lut1d::identity(n).unwrap().table().to_vec();
    let lut = Lut1d::from_table(n, domain, table.into_boxed_slice()).unwrap();
    Cube::new(Body::D1(lut))
}

fn d3_over(n: u16, domain: Domain) -> Cube {
    let table = Lut3d::identity(n).unwrap().table().to_vec();
    let lut = Lut3d::from_table(n, domain, table.into_boxed_slice()).unwrap();
    Cube::new(Body::D3(lut))
}

fn domain(lo: [f32; 3], hi: [f32; 3]) -> Domain {
    Domain::new(lo, hi).unwrap()
}

/// The cube a file name stands for.
fn recipe(name: &str) -> Cube {
    match name {
        "adobe_3d_identity_fixed6.cube" => d3(17),
        "adobe_3d_random_roundtrip.cube" => golden::golden_cube(),
        "adobe_3d_domain_roundtrip.cube" => d3_over(5, domain([-0.0, -0.5, 0.0], [1.0, 2.0, 1e37])),
        "adobe_3d_title_comments.cube" => {
            let mut cube = d3(2);
            cube.title = Some("t # x".to_string());
            cube.comments = vec![" made by lut-rs".to_string(), String::new()];
            cube
        }
        "adobe_1d_identity_fixed6.cube" => d1(1024),
        "adobe_1d_domain_roundtrip.cube" => d1_over(4, domain([0.0; 3], [2.0; 3])),
        "adobe_3d_extra.cube" => {
            let mut cube = d3(2);
            cube.extra = vec![("FOO".to_string(), "a b".to_string())];
            cube
        }
        "resolve_1d_roundtrip.cube" => d1_over(16, domain([-0.5; 3], [2.0; 3])),
        "resolve_1d_title.cube" => {
            let mut cube = d1(4);
            cube.title = Some("t".to_string());
            cube
        }
        "resolve_3d_roundtrip.cube" => d3(5),
        "resolve_shaped_roundtrip.cube" => {
            let shaper = d1_over(16, domain([0.0; 3], [2.0; 3]));
            let Body::D1(shaper) = shaper.body else {
                panic!("a 1D recipe")
            };
            Cube::new(Body::Shaped {
                shaper,
                lut: Lut3d::identity(5).unwrap(),
            })
        }
        "resolve_3d_video_in.cube" => {
            let mut cube = d3(2);
            cube.video_range = VideoRange {
                input: true,
                output: false,
            };
            cube
        }
        "resolve_3d_video_out.cube" => {
            let mut cube = d3(2);
            cube.video_range = VideoRange {
                input: false,
                output: true,
            };
            cube
        }
        other => panic!("no recipe for {other}"),
    }
}

fn options(spec: &str) -> WriteOptions {
    let (dialect, precision) = match spec {
        "adobe/fixed6" => (Dialect::Adobe, Precision::Fixed(6)),
        "adobe/roundtrip" => (Dialect::Adobe, Precision::RoundTrip),
        "resolve/roundtrip" => (Dialect::Resolve, Precision::RoundTrip),
        other => panic!("unknown write spec {other}"),
    };
    WriteOptions { dialect, precision }
}

/// The 8 corners of the unit cube, red fastest.
fn corners() -> [[f32; 3]; 8] {
    let mut out = [[0.0; 3]; 8];
    for (i, corner) in out.iter_mut().enumerate() {
        *corner = [(i & 1) as f32, ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32];
    }
    out
}

fn main() {
    let dir = std::env::args().nth(1).expect("usage: write_samples <dir>");
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir).unwrap();
    let mut written = 0;
    for line in TSV.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let columns: Vec<&str> = line.split('\t').collect();
        let (name, how) = (columns[0], columns[1]);
        let cube = recipe(name);
        let mut cube = cube;
        if how.starts_with("resolve") {
            cube.dialect = Dialect::Resolve;
        }
        let text = write(&cube, &options(how)).unwrap_or_else(|e| panic!("{name}: {e}"));
        std::fs::write(dir.join(name), text).unwrap();
        written += 1;
    }
    let points: Vec<u8> = corners()
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    std::fs::write(dir.join("corners.f32"), points).unwrap();
    // Black, red, cyan and white.
    let all = corners();
    let image: Vec<u8> = [all[0], all[1], all[6], all[7]]
        .iter()
        .flatten()
        .flat_map(|v| ((*v * 65535.0) as u16).to_le_bytes())
        .collect();
    std::fs::write(dir.join("image.rgb48le"), image).unwrap();
    println!("wrote {written} files to {}", dir.display());
}
