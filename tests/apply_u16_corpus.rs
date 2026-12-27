//! `Cube::apply_u16` on whole `u16` pixels for every accepted corpus table (SPEC-035).
//!
//! 2^48 inputs cannot be walked, so the argument is in two parts (`src/fast_u16.rs`, the
//! coverage argument of SPEC-035): every table entry the fast path reads is equal to the general
//! step on all 65,536 values of its channel (the unit test `corpus_tables_equal_the_general_steps`),
//! and the pixel loop and layouts are shared and checked here on whole pixels.
//!
//! For each of the 58 tables the lenient reader accepts under `tests/corpus/tier1` to `tier3`,
//! both interpolations and five strength cases, `apply_u16` on 1,114,112 pixels (65,536 on which
//! every channel takes every value, then 2^20 seeded random ones) equals `apply_f32` on
//! `v as f32 / 65535.0` followed by the quantiser written here from the spec (the definition,
//! not the library's code), sample for sample: 580 cases. The buffer is above the fast path's
//! threshold of 2^18 pixels. Release only: the debug build is far too slow, and
//! `ci/gates.sh test` runs it. `just u16-corpus` runs it alone.
#![cfg(not(target_arch = "wasm32"))]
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
    reason = "test code over fixed-size inputs"
)]

use lut_rs::{Apply, Body, Cube, Interp, Layout, ParseOptions, Strength, parse};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Pixels in the buffer: 65,536 plus 2^20, a whole number of per-pixel strength cycles (8).
const PIXELS: usize = 65_536 + (1 << 20);

/// The fast path's threshold, in pixels (`fast_u16::MIN_PIXELS`): the buffer must be above it.
const THRESHOLD: usize = 1 << 18;

/// The per-pixel strength cycle: pixel `p` takes entry `p mod 8` (0 and NaN skip the pixel,
/// -1.0 and 2.0 are clamped).
const CYCLE: [f32; 8] = [1.0, 0.0, 0.37, f32::NAN, 0.5, -1.0, 2.0, 0.999];

/// The reference quantiser, from the spec's text (copied from `tests/apply_int.rs`).
fn ref_quantise(y: f32, max: f32) -> u32 {
    let q = y * max;
    // NaN and everything not above 0 (`-0.0` and `-inf` too) give 0.
    if q.is_nan() || q <= 0.0 {
        0
    } else if q >= max {
        max as u32
    } else {
        (q + 0.5) as u32
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    D1,
    D3,
    Shaped,
}

struct Table {
    name: String,
    kind: Kind,
    cube: Cube,
}

#[derive(Clone, Copy, Debug)]
enum Case {
    Uniform(f32),
    PerPixel,
}

/// The pixels, `PIXELS` of them: for `v` in 0..65,536, `[v, v * 40,503, v * 30,011 + 17]` (each
/// modulo 65,536; both multipliers are odd, so each channel takes every value once), then 2^20
/// pixels from xorshift64, each the low three 16-bit fields of one draw.
fn pixels() -> Vec<u16> {
    let mut px = Vec::with_capacity(PIXELS * 3);
    for v in 0..65_536_u32 {
        px.push(v as u16);
        px.push(v.wrapping_mul(40_503) as u16);
        px.push(v.wrapping_mul(30_011).wrapping_add(17) as u16);
    }
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    for _ in 0..(1 << 20) {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        px.push(x as u16);
        px.push((x >> 16) as u16);
        px.push((x >> 32) as u16);
    }
    assert_eq!(px.len(), PIXELS * 3);
    const { assert!(PIXELS > THRESHOLD) };
    px
}

fn corpus_dir(tier: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("corpus")
        .join(tier)
}

fn cube_names(tier: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(corpus_dir(tier))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".cube"))
        .collect();
    names.sort();
    names
}

/// The `lenient` column of `tier1/MANIFEST.tsv` by file name; every row must name a file.
fn manifest_lenient() -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(corpus_dir("tier1").join("MANIFEST.tsv")).unwrap();
    let mut rows = BTreeMap::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols[0] == "file" {
            continue;
        }
        assert!(
            rows.insert(cols[0].to_owned(), cols[2].to_owned())
                .is_none(),
            "MANIFEST names {} twice",
            cols[0]
        );
    }
    rows
}

/// Every accepted table, sorted by tier then name, checked against independent sources before
/// anything runs: the tier-1 MANIFEST's `lenient` column, tier 2 and 3 accepted whole, and the
/// counts by body.
fn corpus() -> Vec<Table> {
    let manifest = manifest_lenient();
    let tier1 = cube_names("tier1");
    for row in manifest.keys() {
        assert!(tier1.contains(row), "MANIFEST row {row} names no file");
    }
    let mut tables = Vec::new();
    for tier in ["tier1", "tier2", "tier3"] {
        for name in cube_names(tier) {
            let bytes = std::fs::read(corpus_dir(tier).join(&name)).unwrap();
            let parsed = parse(&bytes, &ParseOptions::default());
            if tier == "tier1" {
                let lenient = manifest
                    .get(&name)
                    .unwrap_or_else(|| panic!("tier1/{name} has no MANIFEST row"));
                let accepted = matches!(lenient.as_str(), "accept" | "accept+warn");
                assert!(
                    matches!(lenient.as_str(), "accept" | "accept+warn" | "error"),
                    "tier1/{name}: unknown lenient value {lenient}"
                );
                assert_eq!(
                    parsed.is_ok(),
                    accepted,
                    "tier1/{name}: the reader and the MANIFEST ({lenient}) disagree"
                );
            } else {
                assert!(parsed.is_ok(), "{tier}/{name} must be accepted");
            }
            if let Ok(parsed) = parsed {
                let kind = match parsed.cube.body {
                    Body::D1(_) => Kind::D1,
                    Body::D3(_) => Kind::D3,
                    Body::Shaped { .. } => Kind::Shaped,
                };
                tables.push(Table {
                    name: format!("{tier}/{name}"),
                    kind,
                    cube: parsed.cube,
                });
            }
        }
    }
    let count = |k: Kind| tables.iter().filter(|t| t.kind == k).count();
    assert_eq!(
        (
            tables.len(),
            count(Kind::D1),
            count(Kind::D3),
            count(Kind::Shaped)
        ),
        (58, 5, 48, 5),
        "the corpus list is not 58 tables (D1 5, D3 48, Shaped 5)"
    );
    tables
}

/// One case over the whole buffer; returns the number of mismatching pixels and a description
/// of the first.
fn run_case(
    table: &Table,
    input: &[u16],
    floats: &[f32],
    interp: Interp,
    case: Case,
) -> (u64, Option<String>) {
    let cycle: Vec<f32> = (0..PIXELS).map(|p| CYCLE[p % CYCLE.len()]).collect();
    let strength = match case {
        Case::Uniform(s) => Strength::Uniform(s),
        Case::PerPixel => Strength::PerPixel(&cycle),
    };
    let opts = Apply { interp, strength };
    let mut want = floats.to_vec();
    table.cube.apply_f32(&mut want, Layout::Rgb, &opts).unwrap();
    let mut got = input.to_vec();
    table.cube.apply_u16(&mut got, Layout::Rgb, &opts).unwrap();
    let mut wrong = 0_u64;
    let mut first = None;
    for (p, (got, want)) in got
        .as_chunks::<3>()
        .0
        .iter()
        .zip(want.as_chunks::<3>().0)
        .enumerate()
    {
        let want = [0, 1, 2].map(|c| ref_quantise(want[c], 65535.0) as u16);
        if *got != want {
            wrong += 1;
            first.get_or_insert_with(|| {
                format!(
                    "{} {interp:?} {case:?}: first pixel {p} (input {:?}) gave {got:?}, wanted {want:?}",
                    table.name,
                    &input[p * 3..p * 3 + 3]
                )
            });
        }
    }
    (wrong, first)
}

/// Every corpus table, both interpolations and five strength cases, on 1,114,112 pixels.
#[test]
#[cfg_attr(debug_assertions, ignore = "release only: ci/gates.sh test runs it")]
fn u16_every_value_every_corpus_table() {
    let tables = corpus();
    let input = pixels();
    let floats: Vec<f32> = input.iter().map(|&v| f32::from(v) / 65535.0).collect();
    let mut tasks = Vec::new();
    for t in 0..tables.len() {
        for interp in [Interp::Trilinear, Interp::Tetrahedral] {
            for case in [
                Case::Uniform(1.0),
                Case::Uniform(0.37),
                Case::Uniform(2.0),
                Case::Uniform(-0.5),
                Case::PerPixel,
            ] {
                tasks.push((t, interp, case));
            }
        }
    }
    let next = AtomicUsize::new(0);
    let cases = AtomicU64::new(0);
    let mismatches = AtomicU64::new(0);
    let reports = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(t, interp, case)) = tasks.get(k) else {
                        return;
                    };
                    let (wrong, first) = run_case(&tables[t], &input, &floats, interp, case);
                    cases.fetch_add(1, Ordering::Relaxed);
                    mismatches.fetch_add(wrong, Ordering::Relaxed);
                    if let Some(message) = first {
                        reports.lock().unwrap().push(message);
                    }
                }
            });
        }
    });
    let cases = cases.load(Ordering::Relaxed);
    let mismatches = mismatches.load(Ordering::Relaxed);
    let line = format!(
        "U16_CORPUS tables={} cases={cases} pixels={} mismatches={mismatches}",
        tables.len(),
        cases * PIXELS as u64
    );
    for message in reports.lock().unwrap().iter() {
        println!("MISMATCH {message}");
    }
    println!("{line}");
    assert_eq!(mismatches, 0, "{line}");
    assert_eq!(
        line,
        "U16_CORPUS tables=58 cases=580 pixels=646184960 mismatches=0"
    );
}
