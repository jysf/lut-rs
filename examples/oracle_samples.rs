//! The sample set and the lut-rs side of the per-sample OpenColorIO check (SPEC-017).
//!
//!     cargo run --release --example oracle_samples -- points <cube> <out.f32> <classes.txt>
//!     cargo run --release --example oracle_samples -- run <cube> <points.f32> <out.f32> <slack.f32> <trilinear|tetrahedral>
//!
//! `points` reads the `.cube` file (lenient mode) and writes 512 points as little-endian `f32` RGB
//! triples, plus one `<class> <count>` line per class. The points are fixed per file name: the
//! seed is the FNV-1a hash of the base name, so the set does not depend on the path.
//!
//! `run` evaluates the file with `Cube::eval` (with the interpolation given as its last argument) at each point and writes the outputs, and
//! one slack per output component. The slack is nonzero only for a shaped file: it is how far the
//! output of the 3D table, with the same interpolation, moves when its input (the shaper's output)
//! moves by up to 2 ULP on any axis. `run` checks that the shaper-then-table composition it uses for the slack is bit for bit
//! what `Cube::eval` gives, and exits 2 if not.
//!
//! The environment variable `LUT_RS_ORACLE_FAULT` selects a fault for the comparison's self-test
//! (`oracle/per_sample.sh --selftest`) and nothing else; unset or empty means none:
//!
//! - `bump:<x>`: the first finite output component `v` of each point becomes `v + x * max(1, |v|)`;
//! - `shaper-ulp:<k>`: on a shaped file, the shaper's red output moves by `k` ULP before the 3D
//!   table, and the slack is not changed;
//! - `drop-class:<name>`: `points` writes no point of that class and lists its count as 0;
//! - `nan-out`: the first output component of point 0 becomes NaN;
//! - `slack-trilinear`: the slack of a shaped file is worked out with trilinear whatever the run's
//!   interpolation (the output is not changed).
//!
//! Exit codes: 0 done, 2 a usage, input or fault error (message on stderr).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::arithmetic_side_effects,
    reason = "example code over fixed sample classes, as in write_samples.rs"
)]

use lut_rs::{Body, Cube, Domain, Interp, Lut1d, ParseOptions, parse};
use std::path::Path;
use std::process::exit;

/// The classes in file order, with their sizes. `oracle/per_sample.sh` holds the same table and
/// checks `classes.txt` against it, so a class that goes missing is seen.
const CLASSES: [(&str, usize); 7] = [
    ("corner", 8),
    ("node", 96),
    ("centre", 96),
    ("edge", 96),
    ("ood", 24),
    ("special", 8),
    ("random", 184),
];

const SEED_XOR: u64 = 0x5EED_0017_0CE0_0017;

/// The fault selected by `LUT_RS_ORACLE_FAULT`.
#[derive(Debug, Clone, PartialEq)]
enum Fault {
    None,
    Bump(f64),
    ShaperUlp(i64),
    DropClass(String),
    NanOut,
    SlackTrilinear,
}

fn fail(message: &str) -> ! {
    eprintln!("oracle_samples: {message}");
    exit(2)
}

fn parse_fault() -> Fault {
    let raw = std::env::var("LUT_RS_ORACLE_FAULT").unwrap_or_default();
    if raw.is_empty() {
        return Fault::None;
    }
    if raw == "nan-out" {
        return Fault::NanOut;
    }
    if raw == "slack-trilinear" {
        return Fault::SlackTrilinear;
    }
    if let Some(x) = raw.strip_prefix("bump:") {
        return Fault::Bump(
            x.parse::<f64>()
                .unwrap_or_else(|_| fail(&format!("bad bump amount in LUT_RS_ORACLE_FAULT={raw}"))),
        );
    }
    if let Some(k) = raw.strip_prefix("shaper-ulp:") {
        return Fault::ShaperUlp(
            k.parse::<i64>()
                .unwrap_or_else(|_| fail(&format!("bad ULP count in LUT_RS_ORACLE_FAULT={raw}"))),
        );
    }
    if let Some(name) = raw.strip_prefix("drop-class:") {
        if CLASSES.iter().any(|(class, _)| *class == name) {
            return Fault::DropClass(name.to_string());
        }
        fail(&format!("unknown class in LUT_RS_ORACLE_FAULT={raw}"));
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

/// xorshift64 (13, 7, 17).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Uniform in [0, 1) with 53 random bits.
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / 9_007_199_254_740_992.0
    }

    /// Uniform in 0..n.
    fn index(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// FNV-1a, 64 bits.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The domain and size the sample set is built over: the table's, or the shaper's for a shaped
/// file (the shaper is applied to the input).
fn sampled(cube: &Cube) -> (Domain, usize) {
    match &cube.body {
        Body::D1(lut) | Body::Shaped { shaper: lut, .. } => (lut.domain(), lut.size() as usize),
        Body::D3(lut) => (lut.domain(), usize::from(lut.size())),
    }
}

/// `lo + t * (hi - lo)` in `f64`, rounded once to `f32`.
fn coord(lo: f32, hi: f32, t: f64) -> f32 {
    (f64::from(lo) + t * (f64::from(hi) - f64::from(lo))) as f32
}

fn at(domain: &Domain, t: [f64; 3]) -> [f32; 3] {
    let (lo, hi) = (domain.lo(), domain.hi());
    [
        coord(lo[0], hi[0], t[0]),
        coord(lo[1], hi[1], t[1]),
        coord(lo[2], hi[2], t[2]),
    ]
}

fn random_t(rng: &mut Rng) -> [f64; 3] {
    [rng.unit(), rng.unit(), rng.unit()]
}

/// All 512 points, each tagged with its class index.
fn sample_set(domain: &Domain, size: usize, seed: u64) -> Vec<(usize, [f32; 3])> {
    let mut rng = Rng(if seed == 0 { SEED_XOR } else { seed });
    let cells = (size - 1) as f64;
    let mut out: Vec<(usize, [f32; 3])> = Vec::with_capacity(512);
    let lo = domain.lo();

    // corner
    for i in 0..CLASSES[0].1 {
        let t = [(i & 1) as f64, ((i >> 1) & 1) as f64, ((i >> 2) & 1) as f64];
        out.push((0, at(domain, t)));
    }
    // node
    for _ in 0..CLASSES[1].1 {
        let t = [0; 3].map(|_| rng.index(size) as f64 / cells);
        out.push((1, at(domain, t)));
    }
    // centre
    for _ in 0..CLASSES[2].1 {
        let t = [0; 3].map(|_| (rng.index(size - 1) as f64 + 0.5) / cells);
        out.push((2, at(domain, t)));
    }
    // edge: one axis at exactly 0 or 1
    for _ in 0..CLASSES[3].1 {
        let mut t = random_t(&mut rng);
        let axis = rng.index(3);
        t[axis] = if rng.index(2) == 0 { 0.0 } else { 1.0 };
        out.push((3, at(domain, t)));
    }
    // ood: one axis outside the domain by d in [1e-3, 0.5]
    for _ in 0..CLASSES[4].1 {
        let mut t = random_t(&mut rng);
        let axis = rng.index(3);
        let d = 1e-3 + rng.unit() * (0.5 - 1e-3);
        t[axis] = if rng.index(2) == 0 { -d } else { 1.0 + d };
        out.push((4, at(domain, t)));
    }
    // special: each value on red with the other axes at the middle of the domain
    let mid = at(domain, [0.5; 3]);
    let on_red = |v: f32| [v, mid[1], mid[2]];
    out.push((5, [f32::NAN, mid[1], mid[2]]));
    out.push((5, [mid[0], f32::NAN, mid[2]]));
    out.push((5, on_red(f32::INFINITY)));
    out.push((5, on_red(f32::NEG_INFINITY)));
    out.push((5, on_red(-0.0)));
    out.push((5, on_red(1e30)));
    out.push((5, on_red(-1e30)));
    // The domain minimum on every axis, as -0.0 where the minimum is 0.
    out.push((5, lo.map(|v| if v == 0.0 { -0.0 } else { v })));
    // random
    for _ in 0..CLASSES[6].1 {
        out.push((6, at(domain, random_t(&mut rng))));
    }
    // The table above is the one the driver checks `classes.txt` against; keep them tied.
    for (i, (name, count)) in CLASSES.iter().enumerate() {
        let made = out.iter().filter(|(class, _)| *class == i).count();
        assert_eq!(
            made, *count,
            "class {name} has {made} points, the table says {count}"
        );
    }
    out
}

fn f32s_to_bytes(values: impl Iterator<Item = f32>) -> Vec<u8> {
    values.flat_map(f32::to_le_bytes).collect()
}

fn read_points(path: &str) -> Vec<[f32; 3]> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| fail(&format!("cannot read {path}: {e}")));
    if bytes.is_empty() || !bytes.len().is_multiple_of(12) {
        fail(&format!("{path} is not a whole number of f32 RGB triples"));
    }
    bytes
        .as_chunks::<12>()
        .0
        .iter()
        .map(|c| {
            let v = |i: usize| f32::from_le_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]);
            [v(0), v(4), v(8)]
        })
        .collect()
}

fn write_file(path: &str, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap_or_else(|e| fail(&format!("cannot write {path}: {e}")));
}

fn points_mode(args: &[String]) {
    let [cube_path, out_path, classes_path] = args else {
        fail("usage: points <cube> <out.f32> <classes.txt>");
    };
    let fault = parse_fault();
    let cube = read_cube(cube_path);
    let name = Path::new(cube_path)
        .file_name()
        .map_or_else(Vec::new, |n| n.as_encoded_bytes().to_vec());
    let seed = fnv1a(&name) ^ SEED_XOR;
    let (domain, size) = sampled(&cube);
    let all = sample_set(&domain, size, seed);
    let dropped = match &fault {
        Fault::DropClass(name) => CLASSES.iter().position(|(class, _)| class == name),
        _ => None,
    };
    let kept: Vec<&(usize, [f32; 3])> = all.iter().filter(|(c, _)| Some(*c) != dropped).collect();
    write_file(out_path, &f32s_to_bytes(kept.iter().flat_map(|(_, p)| *p)));
    let mut classes = String::new();
    for (i, (class, _)) in CLASSES.iter().enumerate() {
        let count = kept.iter().filter(|(c, _)| *c == i).count();
        classes.push_str(&format!("{class} {count}\n"));
    }
    write_file(classes_path, classes.as_bytes());
}

/// The order-preserving integer for an `f32` (sign and magnitude, so +0 and -0 are both 0 and a
/// step of one is one ULP on either side of zero).
fn ordered(x: f32) -> i64 {
    let bits = x.to_bits();
    let magnitude = i64::from(bits & 0x7FFF_FFFF);
    if bits >> 31 == 1 {
        -magnitude
    } else {
        magnitude
    }
}

/// `x` moved by `k` ULP in the numeric direction (negative `k` is down), staying finite.
fn step_ulp(x: f32, k: i64) -> f32 {
    const MAX: i64 = 0x7F7F_FFFF;
    let v = (ordered(x) + k).clamp(-MAX, MAX);
    if v < 0 {
        f32::from_bits((-v) as u32 | 0x8000_0000)
    } else {
        f32::from_bits(v as u32)
    }
}

fn first_finite(out: &mut [f32; 3]) -> Option<&mut f32> {
    out.iter_mut().find(|v| v.is_finite())
}

/// The output of the 3D table after the shaper, the slack, and the unfaulted shaper output.
fn shaped_eval(
    shaper: &Lut1d,
    lut: &lut_rs::Lut3d,
    p: [f32; 3],
    fault: &Fault,
    interp: Interp,
) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let m = shaper.eval(p);
    let base = lut.eval(m, interp);
    // The slack is worked out with the run's interpolation; the fault uses the wrong one.
    let slack_interp = if *fault == Fault::SlackTrilinear {
        Interp::Trilinear
    } else {
        interp
    };
    let slack_base = lut.eval(m, slack_interp);
    // How far the table's output moves for up to 2 ULP of change in the value it is handed.
    let mut slack = [0.0f32; 3];
    for axis in 0..3 {
        for k in [-2i64, -1, 1, 2] {
            let mut moved = m;
            moved[axis] = step_ulp(m[axis], k);
            let o = lut.eval(moved, slack_interp);
            for c in 0..3 {
                slack[c] = slack[c].max((o[c] - slack_base[c]).abs());
            }
        }
    }
    let used = match fault {
        Fault::ShaperUlp(k) => {
            let mut moved = m;
            moved[0] = step_ulp(m[0], *k);
            lut.eval(moved, interp)
        }
        _ => base,
    };
    (used, slack, base)
}

fn run_mode(args: &[String]) {
    let [cube_path, points_path, out_path, slack_path, interp_name] = args else {
        fail("usage: run <cube> <points.f32> <out.f32> <slack.f32> <trilinear|tetrahedral>");
    };
    let interp = match interp_name.as_str() {
        "trilinear" => Interp::Trilinear,
        "tetrahedral" => Interp::Tetrahedral,
        other => fail(&format!(
            "unknown interpolation {other}: use trilinear or tetrahedral"
        )),
    };
    let fault = parse_fault();
    let cube = read_cube(cube_path);
    let points = read_points(points_path);
    let mut outputs: Vec<[f32; 3]> = Vec::with_capacity(points.len());
    let mut slacks: Vec<[f32; 3]> = Vec::with_capacity(points.len());
    for (i, p) in points.iter().enumerate() {
        let expected = cube.eval(*p, interp);
        let (mut out, slack) = match &cube.body {
            Body::Shaped { shaper, lut } => {
                let (used, slack, base) = shaped_eval(shaper, lut, *p, &fault, interp);
                // The slack belongs to the path that was compared.
                let same = base
                    .iter()
                    .zip(expected.iter())
                    .all(|(a, b)| a.to_bits() == b.to_bits());
                if !same {
                    fail(&format!(
                        "point {i}: shaper then table differs from Cube::eval"
                    ));
                }
                (used, slack)
            }
            Body::D1(_) | Body::D3(_) => (expected, [0.0; 3]),
        };
        if let Fault::Bump(x) = fault
            && let Some(v) = first_finite(&mut out)
        {
            let old = f64::from(*v);
            *v = (old + x * old.abs().max(1.0)) as f32;
        }
        if fault == Fault::NanOut && i == 0 {
            out[0] = f32::NAN;
        }
        outputs.push(out);
        slacks.push(slack);
    }
    write_file(out_path, &f32s_to_bytes(outputs.iter().flatten().copied()));
    write_file(slack_path, &f32s_to_bytes(slacks.iter().flatten().copied()));
    let body = match cube.body {
        Body::D1(_) => "d1",
        Body::D3(_) => "d3",
        Body::Shaped { .. } => "shaped",
    };
    println!("body={body} points={}", points.len());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((mode, rest)) if mode == "points" => points_mode(rest),
        Some((mode, rest)) if mode == "run" => run_mode(rest),
        _ => fail(
            "usage: oracle_samples points <cube> <out.f32> <classes.txt> | run <cube> <points.f32> <out.f32> <slack.f32> <trilinear|tetrahedral>",
        ),
    }
}
