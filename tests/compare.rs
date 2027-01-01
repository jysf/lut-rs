//! `compare` (SPEC-038): the maximum and p99 difference of two cubes over a sample grid, against
//! an oracle written from the rule, the self and symmetry properties, doctored pairs that make
//! each figure red, the p99 rank, the options and errors, infinite evaluation, and a digest over
//! the corpus pairs pinned for every target.
//!
//! The corpus is embedded (`tests/support/corpus.rs`), so the same tests run under wasmtime.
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
    clippy::float_cmp,
    reason = "test code over fixed-size inputs"
)]

use lut_rs::{
    Body, CompareError, CompareOptions, Comparison, Cube, Domain, DomainError, Interp, Lut1d,
    Lut3d, compare,
};

#[path = "support/corpus.rs"]
mod corpus;

const INTERPS: [Interp; 2] = [Interp::Trilinear, Interp::Tetrahedral];

// ---- The cubes ------------------------------------------------------------------------------

fn look_fn([r, g, b]: [f32; 3]) -> [f32; 3] {
    [
        r * r * 0.8 + 0.2 * g * b,
        (g + r * b) * 0.5,
        b.sqrt() * 0.9 + 0.1 * r,
    ]
}

fn look(size: u16) -> Lut3d {
    Lut3d::bake(size, Domain::UNIT, look_fn).unwrap()
}

fn d3(lut: Lut3d) -> Cube {
    Cube::new(Body::D3(lut))
}

/// A copy of `lut` with `edit(index, entry)` applied to every entry.
fn edited(lut: &Lut3d, mut edit: impl FnMut(usize, [f32; 3]) -> [f32; 3]) -> Lut3d {
    let table: Vec<[f32; 3]> = lut
        .table()
        .iter()
        .enumerate()
        .map(|(i, &e)| edit(i, e))
        .collect();
    Lut3d::from_table(lut.size(), lut.domain(), table.into_boxed_slice()).unwrap()
}

fn wide_domain() -> Domain {
    Domain::new([-0.5, 0.0, 0.25], [1.5, 2.0, 1.0]).unwrap()
}

/// The seven built cubes, in this order (the spec's "Built").
fn built() -> Vec<(String, Cube)> {
    let look17 = look(17);
    let negative_zero = edited(&look17, |_, [r, g, b]| {
        [if r == 0.0 { -0.0 } else { r }, g, b]
    });
    let wide = Lut3d::bake(3, wide_domain(), |c| c).unwrap();
    let shaper_entries: Vec<[f32; 3]> = (0..5)
        .map(|k| {
            let x = k as f32 / 4.0;
            [x * x, x, x.sqrt()]
        })
        .collect();
    let shaper = Lut1d::from_table(
        5,
        Domain::new([-0.25; 3], [2.0; 3]).unwrap(),
        shaper_entries.into_boxed_slice(),
    )
    .unwrap();
    let shaped = Cube::new(Body::Shaped {
        shaper,
        lut: look(9),
    });
    let d1 = Lut1d::from_table(
        4,
        Domain::UNIT,
        Box::new([
            [0.0, 0.1, 0.0],
            [0.2, 0.5, 0.4],
            [0.7, 0.6, 0.6],
            [1.0, 0.9, 1.1],
        ]),
    )
    .unwrap();
    let alternating: Vec<[f32; 3]> = (0..8)
        .map(|i| {
            if i % 2 == 0 {
                [f32::MAX, -f32::MAX, f32::MAX]
            } else {
                [-f32::MAX, f32::MAX, -f32::MAX]
            }
        })
        .collect();
    let extreme = Lut3d::from_table(2, Domain::UNIT, alternating.into_boxed_slice()).unwrap();
    vec![
        ("look17".to_owned(), d3(look17)),
        ("look33".to_owned(), d3(look(33))),
        ("look17_negative_zero".to_owned(), d3(negative_zero)),
        ("identity3_wide".to_owned(), d3(wide)),
        ("shaped".to_owned(), shaped),
        ("d1_4".to_owned(), Cube::new(Body::D1(d1))),
        ("extreme2".to_owned(), d3(extreme)),
    ]
}

/// The 58 corpus tables, then the seven built ones: 65 cubes.
fn all() -> Vec<(String, Cube)> {
    let mut cubes = corpus::corpus();
    cubes.extend(built());
    assert_eq!(cubes.len(), 65);
    cubes
}

fn input_domain(cube: &Cube) -> Domain {
    match &cube.body {
        Body::D1(lut) => lut.domain(),
        Body::D3(lut) => lut.domain(),
        Body::Shaped { shaper, .. } => shaper.domain(),
    }
}

// ---- The oracle, written from the rule ------------------------------------------------------

/// Every field of a `Comparison` as bits: `max`, `p99`, `max_combined`, `p99_combined`, `worst`,
/// `samples`.
fn bits(c: &Comparison) -> Vec<u32> {
    let mut out = Vec::new();
    out.extend(c.max.iter().map(|v| v.to_bits()));
    out.extend(c.p99.iter().map(|v| v.to_bits()));
    out.push(c.max_combined.to_bits());
    out.push(c.p99_combined.to_bits());
    out.extend(c.worst.iter().map(|v| v.to_bits()));
    out.push(c.samples);
    out
}

/// The nodes of the table an input meets first, from DEC-006's node formula written out: a 1D
/// table (or a shaper) gives node `k` of all three channels at once, a 3D table every combination.
fn first_table_nodes(cube: &Cube) -> Vec<[f32; 3]> {
    let (size, one_d) = match &cube.body {
        Body::D1(lut) => (lut.size(), true),
        Body::Shaped { shaper, .. } => (shaper.size(), true),
        Body::D3(lut) => (u32::from(lut.size()), false),
    };
    let (lo, hi) = (input_domain(cube).lo(), input_domain(cube).hi());
    let at = |k: u32, c: usize| {
        if k == 0 {
            lo[c]
        } else if k == size - 1 {
            hi[c]
        } else {
            lo[c] + (hi[c] - lo[c]) * (k as f32 / (size - 1) as f32)
        }
    };
    let mut out = Vec::new();
    if one_d {
        for k in 0..size {
            out.push([at(k, 0), at(k, 1), at(k, 2)]);
        }
    } else {
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    out.push([at(r, 0), at(g, 1), at(b, 2)]);
                }
            }
        }
    }
    out
}

fn oracle(a: &Cube, b: &Cube, n: u16, interp: Interp, domain: Option<Domain>) -> Vec<u32> {
    // Rule 1: the explicit domain, or the union of the two input domains.
    let (lo, hi) = match domain {
        Some(d) => (d.lo(), d.hi()),
        None => {
            let (da, db) = (input_domain(a), input_domain(b));
            let mut lo = [0.0_f32; 3];
            let mut hi = [0.0_f32; 3];
            for c in 0..3 {
                // PATCH-005: `-0.0` is below `0.0`, so `total_cmp` and not `<` and `>`; those
                // call the two a tie and the union would take its zero from the argument order.
                lo[c] = if db.lo()[c].total_cmp(&da.lo()[c]).is_lt() {
                    db.lo()[c]
                } else {
                    da.lo()[c]
                };
                hi[c] = if db.hi()[c].total_cmp(&da.hi()[c]).is_gt() {
                    db.hi()[c]
                } else {
                    da.hi()[c]
                };
            }
            (lo, hi)
        }
    };
    // Rule 2: the axis, written out.
    let denominator = (n - 1) as f32;
    let axis: Vec<[f32; 3]> = (0..n)
        .map(|k| {
            let mut v = [0.0_f32; 3];
            for c in 0..3 {
                v[c] = if k == 0 {
                    lo[c]
                } else if k == n - 1 {
                    hi[c]
                } else {
                    lo[c] + (hi[c] - lo[c]) * (k as f32 / denominator)
                };
            }
            v
        })
        .collect();
    let mut diffs: [Vec<f32>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut combined: Vec<f32> = Vec::new();
    let mut points: Vec<[f32; 3]> = Vec::new();
    for bi in 0..n as usize {
        for gi in 0..n as usize {
            for ri in 0..n as usize {
                let p = [axis[ri][0], axis[gi][1], axis[bi][2]];
                let x = a.eval(p, interp);
                let y = b.eval(p, interp);
                let mut worst_channel = 0.0_f32;
                for c in 0..3 {
                    // Rule 3.
                    let d = if x[c].to_bits() == y[c].to_bits() {
                        0.0
                    } else {
                        let d = (x[c] - y[c]).abs();
                        if d.is_nan() { f32::INFINITY } else { d }
                    };
                    diffs[c].push(d);
                    // Rule 4.
                    if d > worst_channel {
                        worst_channel = d;
                    }
                }
                combined.push(worst_channel);
                points.push(p);
            }
        }
    }
    let total = combined.len();
    let rank = (99 * total).div_ceil(100);
    let p99 = |list: &Vec<f32>| {
        let mut sorted = list.clone();
        sorted.sort_by(f32::total_cmp);
        sorted[rank - 1]
    };
    let max = |list: &Vec<f32>| {
        list.iter()
            .copied()
            .fold(0.0_f32, |m, v| if v > m { v } else { m })
    };
    let p99s = [
        p99(&diffs[0]),
        p99(&diffs[1]),
        p99(&diffs[2]),
        p99(&combined),
    ];
    // Rule 7 (PATCH-006): the nodes of each cube's first table, both cubes' every time, clamped to
    // the box. They count for the maxima and `worst` only, so the p99s are taken above.
    for cube in [a, b] {
        for node in first_table_nodes(cube) {
            let mut p = node;
            for c in 0..3 {
                if p[c].total_cmp(&lo[c]).is_lt() {
                    p[c] = lo[c];
                } else if p[c].total_cmp(&hi[c]).is_gt() {
                    p[c] = hi[c];
                }
            }
            let (x, y) = (a.eval(p, interp), b.eval(p, interp));
            let mut worst_channel = 0.0_f32;
            for c in 0..3 {
                let d = if x[c].to_bits() == y[c].to_bits() {
                    0.0
                } else {
                    let d = (x[c] - y[c]).abs();
                    if d.is_nan() { f32::INFINITY } else { d }
                };
                diffs[c].push(d);
                if d > worst_channel {
                    worst_channel = d;
                }
            }
            combined.push(worst_channel);
            points.push(p);
        }
    }
    let max_combined = max(&combined);
    // Rule 5: the lowest point, by blue, then green, then red, at the largest combined difference;
    // the lower corner when every difference is 0.
    let worst = if max_combined == 0.0 {
        lo
    } else {
        let mut at: Vec<[f32; 3]> = points
            .iter()
            .zip(&combined)
            .filter(|(_, c)| c.to_bits() == max_combined.to_bits())
            .map(|(p, _)| *p)
            .collect();
        at.sort_by(|p, q| {
            p[2].total_cmp(&q[2])
                .then(p[1].total_cmp(&q[1]))
                .then(p[0].total_cmp(&q[0]))
        });
        at[0]
    };
    let mut out = Vec::new();
    out.extend(diffs.iter().map(|d| max(d).to_bits()));
    out.extend(p99s[..3].iter().map(|v| v.to_bits()));
    out.push(max_combined.to_bits());
    out.push(p99s[3].to_bits());
    out.extend(worst.iter().map(|v| v.to_bits()));
    out.push(total as u32);
    out
}

fn opts(samples: u16, interp: Interp) -> CompareOptions {
    CompareOptions {
        samples,
        interp,
        domain: None,
    }
}

// ---- T1 -------------------------------------------------------------------------------------

#[test]
fn compare_matches_oracle() {
    let cubes = all();
    let explicit = Domain::new([0.1, -0.2, 0.3], [0.9, 1.4, 0.7]).unwrap();
    let mut count = 0;
    for i in 0..cubes.len() - 1 {
        let (name_a, a) = &cubes[i];
        let (name_b, b) = &cubes[i + 1];
        for interp in INTERPS {
            let mut sizes = vec![2_u16, 9];
            if i % 8 == 0 {
                sizes.push(38);
            }
            for n in sizes {
                let got = compare(a, b, &opts(n, interp)).unwrap();
                assert_eq!(
                    bits(&got),
                    oracle(a, b, n, interp, None),
                    "{name_a} vs {name_b}, {n} samples, {interp:?}"
                );
                count += 1;
            }
            let given = CompareOptions {
                samples: 9,
                interp,
                domain: Some(explicit),
            };
            let got = compare(a, b, &given).unwrap();
            assert_eq!(
                bits(&got),
                oracle(a, b, 9, interp, Some(explicit)),
                "{name_a} vs {name_b}, explicit domain, {interp:?}"
            );
            count += 1;
        }
    }
    println!("COMPARE oracle={count}");
    assert_eq!(count, 400);
}

// ---- T2 -------------------------------------------------------------------------------------

#[test]
fn compare_self_and_symmetry() {
    let cubes = all();
    for (name, cube) in &cubes {
        for interp in INTERPS {
            let got = compare(cube, cube, &opts(9, interp)).unwrap();
            assert_eq!(got.max.map(f32::to_bits), [0; 3], "{name}");
            assert_eq!(got.p99.map(f32::to_bits), [0; 3], "{name}");
            assert_eq!(got.max_combined.to_bits(), 0, "{name}");
            assert_eq!(got.p99_combined.to_bits(), 0, "{name}");
            assert_eq!(got.worst, input_domain(cube).lo(), "{name}");
            assert_eq!(got.samples, 729);
        }
    }
    let mut count = 0;
    for i in 0..cubes.len() {
        for step in [1, 7, 29] {
            let j = i + step;
            if j >= cubes.len() {
                continue;
            }
            for interp in INTERPS {
                let forward = compare(&cubes[i].1, &cubes[j].1, &opts(9, interp)).unwrap();
                let backward = compare(&cubes[j].1, &cubes[i].1, &opts(9, interp)).unwrap();
                assert_eq!(
                    bits(&forward),
                    bits(&backward),
                    "{} vs {}, {interp:?}",
                    cubes[i].0,
                    cubes[j].0
                );
                count += 1;
            }
        }
    }
    println!("COMPARE symmetric={count}");
    assert_eq!(count, 316);
}

// ---- T3 -------------------------------------------------------------------------------------

#[test]
fn compare_red_pairs() {
    let a = d3(look(17));
    let defaults = CompareOptions::default();

    // One channel: green + 1/1024 everywhere.
    let green = d3(edited(&look(17), |_, [r, g, b]| [r, g + 1.0 / 1024.0, b]));
    let c = compare(&a, &green, &defaults).unwrap();
    assert_eq!(c.max[0], 0.0);
    assert_eq!(c.max[2], 0.0);
    assert_eq!(c.p99[0], 0.0);
    assert_eq!(c.p99[2], 0.0);
    assert!(c.max[1] > 0.0009, "green max {}", c.max[1]);
    assert!(c.p99[1] > 0.0009, "green p99 {}", c.p99[1]);
    assert_eq!(c.max_combined, c.max[1]);
    assert_eq!(c.p99_combined, c.p99[1]);

    // Between nodes only: the 17-point table against its own look baked at 33. A 17-sample grid
    // lands on the shared nodes, so the p99 is 0; the 33-point table's own nodes give the maximum
    // (rule 7, PATCH-006).
    let finer = d3(look(33));
    let on_nodes = compare(&a, &finer, &opts(17, Interp::Tetrahedral)).unwrap();
    assert_eq!(on_nodes.p99_combined, 0.0);
    assert!(on_nodes.max_combined > 0.04, "{}", on_nodes.max_combined);
    let between = compare(&a, &finer, &defaults).unwrap();
    assert!(
        between.max_combined > 1e-4,
        "between nodes {}",
        between.max_combined
    );
    assert!(between.p99_combined > 0.0);

    // Under 1% of samples: the centre node, red + 0.5. The maximum sees it, the p99 does not.
    let centre = 8 + 8 * 17 + 8 * 289;
    let spot = d3(edited(&look(17), |i, [r, g, b]| {
        [if i == centre { r + 0.5 } else { r }, g, b]
    }));
    let c = compare(&a, &spot, &defaults).unwrap();
    assert!(c.max[0] > 0.4, "spot max {}", c.max[0]);
    assert_eq!(c.p99.map(f32::to_bits), [0; 3]);
    assert_eq!(c.p99_combined, 0.0);

    // Over 1%: red + 0.5 where the red index is 15 or 16 (two of 17 columns).
    let slab = d3(edited(&look(17), |i, [r, g, b]| {
        [if i % 17 >= 15 { r + 0.5 } else { r }, g, b]
    }));
    let c = compare(&a, &slab, &defaults).unwrap();
    assert!(c.p99[0] > 0.1, "slab p99 {}", c.p99[0]);
    assert_eq!(c.p99_combined, c.p99[0]);
}

// ---- T4 -------------------------------------------------------------------------------------

#[test]
fn compare_rank() {
    let a = d3(Lut3d::identity(5).unwrap());
    let moved = edited(&Lut3d::identity(5).unwrap(), |i, [r, g, b]| {
        let up = match i {
            31 => 3.0,
            62 => 2.0,
            93 => 1.0,
            _ => 0.0,
        };
        [r + up, g, b]
    });
    let b = d3(moved);
    for interp in INTERPS {
        let c = compare(&a, &b, &opts(5, interp)).unwrap();
        assert_eq!(c.samples, 125, "{interp:?}");
        assert_eq!(c.max[0], 3.0, "{interp:?}");
        // Rank ceil(99 * 125 / 100) = 124 of 125: the second largest.
        assert_eq!(c.p99[0], 2.0, "{interp:?}");
        assert_eq!(c.p99_combined, 2.0, "{interp:?}");
        assert_eq!(c.worst, [0.25; 3], "{interp:?}");
    }
}

// ---- T5 -------------------------------------------------------------------------------------

fn identity_over(lo: [f32; 3], hi: [f32; 3]) -> Cube {
    d3(Lut3d::bake(2, Domain::new(lo, hi).unwrap(), |c| c).unwrap())
}

#[test]
fn compare_options_and_errors() {
    let a = d3(Lut3d::identity(2).unwrap());
    for samples in [0_u16, 1, 130, u16::MAX] {
        assert_eq!(
            compare(&a, &a, &opts(samples, Interp::Tetrahedral)),
            Err(CompareError::Samples {
                samples,
                min: 2,
                max: 129
            })
        );
    }
    assert_eq!(CompareOptions::MIN_SAMPLES, 2);
    assert_eq!(CompareOptions::MAX_SAMPLES, 129);
    assert_eq!(
        compare(&a, &a, &opts(2, Interp::Tetrahedral))
            .unwrap()
            .samples,
        8
    );
    assert_eq!(
        compare(&a, &a, &opts(129, Interp::Tetrahedral))
            .unwrap()
            .samples,
        2_146_689
    );

    let defaults = CompareOptions::default();
    assert_eq!(defaults.samples, 68);
    assert_eq!(defaults.interp, Interp::Tetrahedral);
    assert_eq!(defaults.domain, None);

    // The union of the two domains is sampled.
    let wide = d3(Lut3d::bake(2, wide_domain(), |c| c).unwrap());
    let c = compare(&d3(look(5)), &wide, &opts(3, Interp::Tetrahedral)).unwrap();
    assert_eq!(c.worst, [-0.5, 2.0, 0.0]);

    // A union too wide for a Domain, and the order of the checks.
    let low = identity_over([-3e38, 0.0, 0.0], [0.0, 1.0, 1.0]);
    let high = identity_over([0.0, 0.0, 0.0], [3e38, 1.0, 1.0]);
    let span = Err(CompareError::Domain(DomainError::SpanNotFinite {
        channel: 0,
    }));
    assert_eq!(compare(&low, &high, &opts(3, Interp::Tetrahedral)), span);
    assert_eq!(compare(&high, &low, &opts(3, Interp::Tetrahedral)), span);
    for (x, y) in [(&low, &high), (&high, &low)] {
        assert_eq!(
            compare(x, y, &opts(1, Interp::Tetrahedral)),
            Err(CompareError::Samples {
                samples: 1,
                min: 2,
                max: 129
            })
        );
    }
    let explicit = CompareOptions {
        samples: 3,
        interp: Interp::Tetrahedral,
        domain: Some(Domain::UNIT),
    };
    assert!(compare(&low, &high, &explicit).is_ok());
}

// ---- T6 -------------------------------------------------------------------------------------

#[test]
fn compare_non_finite() {
    let constant = |v: f32| {
        d3(Lut3d::from_table(2, Domain::UNIT, vec![[v; 3]; 8].into_boxed_slice()).unwrap())
    };
    let huge = constant(f32::MAX);
    let one = constant(1.0);
    let tetra = opts(11, Interp::Tetrahedral);
    let same = compare(&huge, &huge, &tetra).unwrap();
    assert_eq!(bits(&same)[..9], [0; 9]);
    assert_eq!(same.max_combined, 0.0);
    let c = compare(&huge, &one, &tetra).unwrap();
    assert_eq!(c.max, [f32::INFINITY; 3]);
    assert_eq!(c.worst, [0.2, 0.1, 0.0]);
    let c = compare(&huge, &one, &opts(11, Interp::Trilinear)).unwrap();
    assert!(c.max_combined.is_finite(), "{}", c.max_combined);
}

// ---- T7 -------------------------------------------------------------------------------------

/// The pinned FNV-1a 64 hash of every neighbouring corpus pair's comparison. One literal for
/// every platform: a mismatch anywhere is a contract failure.
const DIGEST: u64 = 0x28E6_E950_5218_C3CD;

#[test]
fn compare_digest() {
    let cubes = corpus::corpus();
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    let mut feed = |v: u32| {
        for byte in v.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
        }
    };
    let mut pairs = 0;
    for w in cubes.windows(2) {
        for interp in INTERPS {
            let c = compare(&w[0].1, &w[1].1, &opts(20, interp)).unwrap();
            for v in bits(&c) {
                feed(v);
            }
        }
        pairs += 1;
    }
    assert_eq!(pairs, 57);
    println!("COMPARE digest = {hash:#018X}");
    assert_eq!(hash, DIGEST);
}

// ---- T8 (PATCH-005) -------------------------------------------------------------------------

/// A cube whose lower bound on green is `-0.0` against one whose bound is `0.0`, and the same
/// for an upper bound. `-0.0 < 0.0` is false, so a union written with `<` and `>` keeps the
/// first cube's zero and the two orders disagree. Found by the 24-hour fuzz run of `compose`
/// (run 52396250210, chunk 1).
#[test]
fn compare_signed_zero_bounds() {
    let neg = -0.0_f32;
    // Lower bound: every difference is 0, so `worst` is the union's lower corner.
    let a = identity_over([0.0, neg, 0.0], [1.0; 3]);
    let b = identity_over([0.0; 3], [1.0; 3]);
    // Upper bound: the top corner differs, so `worst` is the union's upper corner.
    let lut = Lut3d::bake(2, Domain::new([-1.0; 3], [0.0, neg, 0.0]).unwrap(), |c| c).unwrap();
    let c = d3(lut);
    let top = Lut3d::bake(2, Domain::new([-1.0; 3], [0.0; 3]).unwrap(), |c| c).unwrap();
    let d = d3(edited(&top, |i, e| if i == 7 { [0.5; 3] } else { e }));
    // Two 1D tables that differ in green's last entry: the lowest point that shows it is off the
    // diagonal, so only the grid has it, and its green is the union's upper bound (PATCH-006).
    let line = |hi: f32, last: f32| {
        let domain = Domain::new([-1.0; 3], [0.0, hi, 0.0]).unwrap();
        let table = Box::new([[0.0; 3], [0.0, last, 0.0]]);
        Cube::new(Body::D1(Lut1d::from_table(2, domain, table).unwrap()))
    };
    let (e, f) = (line(neg, 1.0), line(0.0, 0.5));
    // A parsed table reaches it too: `-0` keeps its sign.
    let text = "LUT_3D_SIZE 2\nDOMAIN_MIN 0 -0 0\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    let parsed = lut_rs::parse(text.as_bytes(), &lut_rs::ParseOptions::default())
        .unwrap()
        .cube;
    assert_eq!(input_domain(&parsed).lo()[1].to_bits(), neg.to_bits());

    let mut cases = 0;
    for (x, y, want) in [
        (&a, &b, [0.0, neg, 0.0]),
        (&parsed, &b, [0.0, neg, 0.0]),
        // The `-0.0` cube's own corner node is the lowest of the tied points.
        (&c, &d, [0.0, neg, 0.0]),
        (&e, &f, [-1.0, 0.0, -1.0]),
    ] {
        for interp in INTERPS {
            for samples in [2_u16, 9] {
                let forward = compare(x, y, &opts(samples, interp)).unwrap();
                let backward = compare(y, x, &opts(samples, interp)).unwrap();
                assert_eq!(bits(&forward), bits(&backward), "{interp:?} {samples}");
                assert_eq!(
                    forward.worst.map(f32::to_bits),
                    want.map(f32::to_bits),
                    "{interp:?}"
                );
                assert_eq!(
                    bits(&forward),
                    oracle(x, y, samples, interp, None),
                    "{interp:?}"
                );
                cases += 1;
            }
        }
    }
    println!("COMPARE signed_zero={cases}");
    assert_eq!(cases, 16);
}

// ---- T9 (PATCH-006) -------------------------------------------------------------------------

fn ramp(size: u32, domain: Domain, edit: impl Fn(u32, [f32; 3]) -> [f32; 3]) -> Lut1d {
    let table: Vec<[f32; 3]> = (0..size)
        .map(|i| edit(i, [i as f32 / (size - 1) as f32; 3]))
        .collect();
    Lut1d::from_table(size, domain, table.into_boxed_slice()).unwrap()
}

fn d1(lut: Lut1d) -> Cube {
    Cube::new(Body::D1(lut))
}

/// One wrong entry in a table finer than the grid. In 0.2.0 each of these reported a maximum of 0
/// or a fraction of the real one, because no sample was near the entry.
#[test]
fn compare_sees_every_table_node() {
    let mut cases = 0;
    let mut check = |a: &Cube, b: &Cube, options: &CompareOptions, want: [f32; 3], what: &str| {
        let forward = compare(a, b, options).unwrap();
        let backward = compare(b, a, options).unwrap();
        assert_eq!(bits(&forward), bits(&backward), "{what}");
        for (got, want) in forward.max.iter().zip(want) {
            assert!((got - want).abs() < 1e-3, "{what}: {got} for {want}");
        }
        // The nodes count for the maxima and `worst` only.
        let n = u32::from(options.samples);
        assert_eq!(forward.samples, n * n * n, "{what}");
        assert!(forward.p99_combined < 1e-6, "{what}");
        // `worst` is a point that shows the maximum.
        let (x, y) = (
            a.eval(forward.worst, options.interp),
            b.eval(forward.worst, options.interp),
        );
        let there = (0..3).fold(0.0_f32, |m, c| m.max((x[c] - y[c]).abs()));
        assert_eq!(there, forward.max_combined, "{what}");
        cases += 1;
    };
    let default = CompareOptions::default();
    let finest = opts(129, Interp::Tetrahedral);

    // The reported case, then one entry in each channel at different places.
    let line = d1(ramp(65_536, Domain::UNIT, |_, e| e));
    let zeroed = d1(ramp(65_536, Domain::UNIT, |i, e| {
        if i == 30_001 { [0.0; 3] } else { e }
    }));
    for options in [&default, &finest] {
        check(&line, &zeroed, options, [0.457_78; 3], "1D 65536");
    }
    let spread = d1(ramp(65_536, Domain::UNIT, |i, [r, g, b]| match i {
        101 => [r + 0.25, g, b],
        40_001 => [r, g + 0.5, b],
        65_001 => [r, g, b + 0.125],
        _ => [r, g, b],
    }));
    check(&line, &spread, &default, [0.25, 0.5, 0.125], "1D channels");

    // Different sizes: the finer table's nodes find it, whichever argument it is.
    let coarse = d1(ramp(2, Domain::UNIT, |_, e| e));
    check(&coarse, &zeroed, &default, [0.457_78; 3], "1D sizes");

    // Same size, different domains: neither table's nodes stand in for the other's.
    let shifted = Domain::new([0.0; 3], [2.0; 3]).unwrap();
    let flat = d1(ramp(4_001, Domain::UNIT, |_, _| [0.0; 3]));
    let spike = d1(ramp(4_001, shifted, |i, _| {
        if i == 3_001 { [0.75; 3] } else { [0.0; 3] }
    }));
    check(
        &flat,
        &spike,
        &default,
        [0.75; 3],
        "1D domains, same lower bound",
    );
    let low = Domain::new([-9.0; 3], [1.0; 3]).unwrap();
    let flat = d1(ramp(1_024, low, |_, _| [0.0; 3]));
    let spike = d1(ramp(1_024, Domain::UNIT, |i, _| {
        if i == 701 { [0.75; 3] } else { [0.0; 3] }
    }));
    check(
        &flat,
        &spike,
        &default,
        [0.75; 3],
        "1D domains, same upper bound",
    );

    // A shaper entry.
    let shaped = |shaper: Lut1d| {
        Cube::new(Body::Shaped {
            shaper,
            lut: Lut3d::identity(5).unwrap(),
        })
    };
    let good = shaped(ramp(4_096, Domain::UNIT, |_, e| e));
    let bad = shaped(ramp(4_096, Domain::UNIT, |i, [r, g, b]| {
        [if i == 1_001 { r + 0.5 } else { r }, g, b]
    }));
    check(&good, &bad, &default, [0.5, 0.0, 0.0], "shaper");

    // A 3D entry off the diagonal, in both interpolations.
    let cube = Lut3d::identity(49).unwrap();
    let at = 11 + 29 * 49 + 37 * 49 * 49;
    let dent = d3(edited(&cube, |i, [r, g, b]| {
        [r, g, if i == at { b - 0.5 } else { b }]
    }));
    let cube = d3(cube);
    for interp in INTERPS {
        check(&cube, &dent, &opts(68, interp), [0.0, 0.0, 0.5], "3D 49");
    }
    // A table finer than the grid on every axis: the default grid reports 0 here.
    let fine = Lut3d::bake(129, Domain::UNIT, |_| [0.0; 3]).unwrap();
    let at = 51 + 101 * 129 + 77 * 129 * 129;
    let dent = d3(edited(&fine, |i, e| if i == at { [0.5; 3] } else { e }));
    check(&d3(fine), &dent, &default, [0.5; 3], "3D 129");

    // An explicit box: an entry inside it counts, one outside it does not.
    let boxed = |lo: f32, hi: f32| CompareOptions {
        domain: Some(Domain::new([lo; 3], [hi; 3]).unwrap()),
        ..default
    };
    check(&line, &zeroed, &boxed(0.4, 0.5), [0.457_78; 3], "box in");
    check(&line, &zeroed, &boxed(0.5, 0.6), [0.0; 3], "box out");

    println!("COMPARE nodes={cases}");
    assert_eq!(cases, 12);
}

// ---- T10 (PATCH-006) ------------------------------------------------------------------------

/// Rule 5 between table nodes: a tie goes to the lowest point, down to red and the sign of zero.
#[test]
fn compare_node_ties() {
    let neg = -0.0_f32;
    let zeros = |size: u16, domain: Domain| Lut3d::bake(size, domain, |_| [0.0; 3]).unwrap();
    let peak = |size: u16, at: usize| {
        d3(edited(&zeros(size, Domain::UNIT), |i, e| {
            if i == at { [0.5; 3] } else { e }
        }))
    };
    // Each table reaches 0.5 at one node of its own, at red 1 and at red 0.25, where the other
    // table is 0. Green and blue are equal, so red decides.
    let (coarse, fine) = (peak(3, 2), peak(5, 1));
    // Every difference is 0. The `-0.0` node is clamped to the box's `0.0`, so it is not below
    // the box's lower corner.
    let signed = d3(zeros(2, Domain::new([0.0, neg, 0.0], [1.0; 3]).unwrap()));
    let plain = d3(zeros(2, Domain::UNIT));

    let mut cases = 0;
    for (x, y, domain, want) in [
        (&coarse, &fine, None, [0.25, 0.0, 0.0]),
        (&signed, &plain, Some(Domain::UNIT), [0.0; 3]),
    ] {
        for interp in INTERPS {
            let options = CompareOptions {
                domain,
                ..opts(68, interp)
            };
            let forward = compare(x, y, &options).unwrap();
            let backward = compare(y, x, &options).unwrap();
            assert_eq!(bits(&forward), bits(&backward), "{interp:?}");
            assert_eq!(
                forward.worst.map(f32::to_bits),
                want.map(f32::to_bits),
                "{interp:?}"
            );
            cases += 1;
        }
    }
    println!("COMPARE ties={cases}");
    assert_eq!(cases, 4);
}
