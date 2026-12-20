//! `Lut3d::resample` (SPEC-031): the copy at the table's own size, the entries as `eval` at the
//! bake nodes, the refinement bound, the size errors, the first non-finite entry, and one
//! cross-platform digest.
//!
//! Every comparison of table entries is on bits (`to_bits()`), so `-0.0` against `0.0` cannot
//! hide. T1, T2 and T4 to T6 read no file, so they run under wasm32 too; T3 reads the corpus and
//! is skipped there, as the other corpus tests are.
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
    clippy::print_stdout,
    reason = "test code over small, fixed-size inputs"
)]

use lut_rs::{Domain, Interp, Lut3d, SizeError, TableError};

#[path = "support/golden.rs"]
mod golden;

const TRI: Interp = Interp::Trilinear;
const TET: Interp = Interp::Tetrahedral;
const INTERPS: [Interp; 2] = [TRI, TET];

// ---- helpers ---------------------------------------------------------------------------

/// The test's own pseudo-random generator: xorshift64, seeded with a literal.
struct XorShift(u64);

impl XorShift {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// A float in [0, 1) with 24 random bits (exact in f32).
    fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }
}

/// The three domains of the spec: the unit domain, a mixed one, and `[0, 100]`.
fn domains() -> [Domain; 3] {
    [
        Domain::UNIT,
        Domain::new([-0.5, -0.25, 0.0], [1.5, 2.0, 1.0]).unwrap(),
        Domain::new([0.0; 3], [100.0; 3]).unwrap(),
    ]
}

/// A table of random entries in [-0.5, 1.5], with a `-0.0` at every 97th channel.
fn random_table(size: u16, dom: Domain, seed: u64) -> Lut3d {
    let mut rng = XorShift(seed);
    let n = usize::from(size);
    let mut table = Vec::with_capacity(n * n * n);
    let mut count = 0_usize;
    for _ in 0..n * n * n {
        let mut e = [0.0_f32; 3];
        for v in &mut e {
            *v = if count % 97 == 96 {
                -0.0
            } else {
                rng.unit() * 2.0 - 0.5
            };
            count += 1;
        }
        table.push(e);
    }
    Lut3d::from_table(size, dom, table.into_boxed_slice()).unwrap()
}

fn bits(v: [f32; 3]) -> [u32; 3] {
    v.map(f32::to_bits)
}

/// Node `k` of `m` per DEC-006, written out here and not taken from the library.
fn node(lo: f32, hi: f32, k: usize, m: usize) -> f32 {
    if k == 0 {
        lo
    } else if k == m - 1 {
        hi
    } else {
        lo + (hi - lo) * (k as f32 / (m - 1) as f32)
    }
}

/// The node of table index `i` in a table of size `m` over `dom`: red fastest.
fn node_of_index(dom: &Domain, m: usize, i: usize) -> [f32; 3] {
    let (r, g, b) = (i % m, (i / m) % m, i / (m * m));
    let (lo, hi) = (dom.lo(), dom.hi());
    [
        node(lo[0], hi[0], r, m),
        node(lo[1], hi[1], g, m),
        node(lo[2], hi[2], b, m),
    ]
}

// ---- T1: the table's own size is a copy -------------------------------------------------------

#[test]
fn resample_own_size_is_a_copy() {
    for size in [2_u16, 3, 10, 14, 17, 44] {
        for (d, dom) in domains().into_iter().enumerate() {
            let source = random_table(size, dom, 0x1234_5678_9ABC_DEF1 ^ u64::from(size));
            for interp in INTERPS {
                let copy = source.resample(size, interp).unwrap();
                assert_eq!(copy.size(), size, "size {size} domain {d} {interp:?}");
                assert_eq!(copy.domain(), source.domain());
                assert_eq!(copy.table().len(), source.table().len());
                for (i, (a, b)) in copy.table().iter().zip(source.table()).enumerate() {
                    assert_eq!(
                        bits(*a),
                        bits(*b),
                        "size {size} domain {d} {interp:?} entry {i}"
                    );
                }
            }
        }
    }
}

// ---- T2: every entry is `eval` at its bake node ----------------------------------------------

#[test]
fn resample_entries_are_eval_at_bake_nodes() {
    let pairs: [(u16, u16); 8] = [
        (2, 3),
        (2, 65),
        (5, 7),
        (9, 2),
        (14, 65),
        (17, 9),
        (17, 33),
        (33, 18),
    ];
    for (n, m) in pairs {
        for (d, dom) in domains().into_iter().enumerate() {
            let source = random_table(n, dom, 0x0F0F_1234_5678_9ABC ^ u64::from(n));
            for interp in INTERPS {
                let out = source.resample(m, interp).unwrap();
                assert_eq!(out.size(), m, "({n}, {m}) domain {d} {interp:?}");
                assert_eq!(out.domain(), source.domain(), "({n}, {m}) domain {d}");
                assert_eq!(out.table().len(), usize::from(m).pow(3));
                for (i, entry) in out.table().iter().enumerate() {
                    let at = node_of_index(&source.domain(), usize::from(m), i);
                    let want = source.eval(at, interp);
                    assert_eq!(
                        bits(*entry),
                        bits(want),
                        "({n}, {m}) domain {d} {interp:?} entry {i} at {at:?}"
                    );
                }
            }
        }
    }
}

// ---- T3: the refinement bound ----------------------------------------------------------------

/// The 3D tables of one corpus directory that the lenient reader accepts: a `D3` body, and the
/// main table of a `Shaped` body. Sorted by name, so the printed list is stable.
#[cfg(not(target_arch = "wasm32"))]
fn corpus_tables(tier: &str) -> Vec<(String, Lut3d)> {
    use lut_rs::{Body, ParseOptions, parse};
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("corpus")
        .join(tier);
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".cube"))
        .collect();
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let bytes = std::fs::read(dir.join(&name)).unwrap();
        let Ok(parsed) = parse(&bytes, &ParseOptions::default()) else {
            continue;
        };
        match parsed.cube.body {
            Body::D3(lut) | Body::Shaped { lut, .. } => out.push((format!("{tier}/{name}"), lut)),
            Body::D1(_) => {}
            _ => {}
        }
    }
    out
}

/// `C` for `source` resampled to `m`: the largest `|resampled.eval(x) - source.eval(x)|` over a
/// 37^3 grid of the source's domain, in units of `f32::EPSILON * max|entry|`.
#[cfg(not(target_arch = "wasm32"))]
fn refinement_c(source: &Lut3d, m: u16, interp: Interp) -> f64 {
    let out = source.resample(m, interp).unwrap();
    let max_entry = source
        .table()
        .iter()
        .flatten()
        .fold(0.0_f64, |acc, v| acc.max(f64::from(v.abs())));
    let (lo, hi) = (source.domain().lo(), source.domain().hi());
    let mut worst = 0.0_f64;
    for kb in 0..37 {
        for kg in 0..37 {
            for kr in 0..37 {
                let x = [
                    node(lo[0], hi[0], kr, 37),
                    node(lo[1], hi[1], kg, 37),
                    node(lo[2], hi[2], kb, 37),
                ];
                let a = out.eval(x, interp);
                let b = source.eval(x, interp);
                for c in 0..3 {
                    worst = worst.max((f64::from(a[c]) - f64::from(b[c])).abs());
                }
            }
        }
    }
    if max_entry == 0.0 {
        // An all-zero table: the difference must be exactly zero.
        return if worst == 0.0 { 0.0 } else { f64::INFINITY };
    }
    worst / (f64::from(f32::EPSILON) * max_entry)
}

/// The largest `C` over `k` in 2 to 4 with `M = k * (N - 1) + 1 <= 129`, for each interpolation.
#[cfg(not(target_arch = "wasm32"))]
fn worst_c(name: &str, source: &Lut3d) -> f64 {
    let n = usize::from(source.size());
    let mut worst = 0.0_f64;
    for k in 2..=4_usize {
        let m = k * (n - 1) + 1;
        if m > 129 {
            continue;
        }
        for interp in INTERPS {
            let c = refinement_c(source, m as u16, interp);
            assert!(
                c <= 128.0,
                "{name}: size {n} to {m} {interp:?}: C = {c} exceeds 128"
            );
            worst = worst.max(c);
        }
    }
    println!("T3 {name}: size {n} worst C = {worst:.2}");
    worst
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn resample_refinement_bound() {
    let mut corpus_worst = 0.0_f64;
    let mut tables = 0_usize;
    for tier in ["tier1", "tier2"] {
        for (name, lut) in corpus_tables(tier) {
            corpus_worst = corpus_worst.max(worst_c(&name, &lut));
            tables += 1;
        }
    }
    assert!(tables > 0, "no corpus tables were read");
    let mut random_worst = 0.0_f64;
    for size in [2_u16, 3, 5, 9, 17, 33] {
        for (d, dom) in domains().into_iter().enumerate() {
            let source = random_table(size, dom, 0xABCD_EF01_2345_6789 ^ u64::from(size));
            random_worst = random_worst.max(worst_c(&format!("random {size} domain {d}"), &source));
        }
    }
    println!("T3 corpus tables {tables}: worst C = {corpus_worst:.2}");
    println!("T3 random tables: worst C = {random_worst:.2}");
}

// ---- T4: size errors -------------------------------------------------------------------------

#[test]
fn resample_size_out_of_range() {
    let tables = [
        Lut3d::identity(2).unwrap(),
        random_table(5, Domain::UNIT, 77),
    ];
    for source in &tables {
        for size in [0_u16, 1, 257, 65_535] {
            for interp in INTERPS {
                assert_eq!(
                    source.resample(size, interp),
                    Err(TableError::Size(SizeError::OutOfRange {
                        size: u32::from(size),
                        min: 2,
                        max: 256,
                    })),
                    "source size {} to {size} {interp:?}",
                    source.size()
                );
            }
        }
    }
}

// ---- T5: the first non-finite entry ----------------------------------------------------------

#[test]
fn resample_non_finite_reports_first_entry() {
    let entries = vec![[f32::MAX; 3]; 8];
    let source = Lut3d::from_table(2, Domain::UNIT, entries.into_boxed_slice()).unwrap();

    // The first node, in table order, whose tetrahedral `eval` is non-finite: the pin below
    // cannot go stale without this scan showing it.
    let first = (0..11_usize.pow(3)).find_map(|i| {
        let at = node_of_index(&source.domain(), 11, i);
        let v = source.eval(at, TET);
        v.iter().position(|c| !c.is_finite()).map(|c| (i, c as u8))
    });
    assert_eq!(first, Some((13, 0)));

    assert_eq!(
        source.resample(11, TET),
        Err(TableError::NonFinite {
            index: 13,
            channel: 0
        })
    );
    let ok = source.resample(11, TRI).unwrap();
    assert_eq!(ok.size(), 11);
    assert!(ok.table().iter().flatten().all(|v| v.is_finite()));
}

// ---- T6: the cross-platform digest -----------------------------------------------------------

/// FNV-1a 64 over the little-endian bytes of each entry's bits.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xCBF2_9CE4_8422_2325)
    }

    fn push(&mut self, lut: &Lut3d) {
        for entry in lut.table() {
            for v in entry {
                for byte in v.to_bits().to_le_bytes() {
                    self.0 ^= u64::from(byte);
                    self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
                }
            }
        }
    }
}

/// The pinned hash of every resampled entry below. One literal for every platform: a mismatch
/// anywhere is a contract failure, never a reason to pin a per-platform value.
const RESAMPLE_DIGEST: u64 = 0;

#[test]
fn resample_digest() {
    let mut hash = Fnv::new();
    let golden = match golden::golden_cube().body {
        lut_rs::Body::D3(lut) => lut,
        _ => panic!("the golden cube is a 3D table"),
    };
    for size in [2_u16, 5, 9, 17] {
        for interp in INTERPS {
            hash.push(&golden.resample(size, interp).unwrap());
        }
    }
    let random = random_table(14, Domain::new([0.0; 3], [100.0; 3]).unwrap(), 0x5EED_0031);
    for interp in INTERPS {
        hash.push(&random.resample(33, interp).unwrap());
    }
    println!("T6 digest = {:#018X}", hash.0);
    assert_eq!(hash.0, RESAMPLE_DIGEST);
}
