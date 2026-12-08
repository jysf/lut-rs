//! 1D evaluation (SPEC-015): `Lut1d::eval` under DEC-006.
//!
//! Every comparison is on bits (`to_bits()`), so `-0.0` against `0.0` and two NaNs cannot
//! hide. The reference below is written from DEC-006's text, not copied from `src/`; the
//! digest test runs unchanged on x86_64, aarch64 and wasm32 (CI) and holds one literal.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    clippy::needless_range_loop,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code over small, fixed-size inputs"
)]

use core::hint::black_box;
use lut_rs::{__test_support as support, Domain, Lut1d};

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

    /// A float from 32 random bits: any pattern, so NaNs, infinities and subnormals appear.
    fn any_bits(&mut self) -> f32 {
        f32::from_bits((self.next_u64() >> 32) as u32)
    }
}

fn domain(lo: [f32; 3], hi: [f32; 3]) -> Domain {
    Domain::new(lo, hi).expect("test domain is valid")
}

fn bits(v: [f32; 3]) -> [u32; 3] {
    [v[0].to_bits(), v[1].to_bits(), v[2].to_bits()]
}

fn lut(domain: Domain, table: Vec<[f32; 3]>) -> Lut1d {
    let size = table.len() as u32;
    Lut1d::from_table(size, domain, table.into_boxed_slice()).expect("test table is valid")
}

/// The coordinate `bake` feeds node `k` of `n` (DEC-006): the first and last nodes are
/// exactly `lo` and `hi`; the others are `lo + (hi - lo) * (k / (n - 1))`.
fn node_coord(lo: f32, hi: f32, k: u32, n: u32) -> f32 {
    if k == 0 {
        lo
    } else if k == n - 1 {
        hi
    } else {
        lo + (hi - lo) * (k as f32 / (n - 1) as f32)
    }
}

/// `table[k] = identity` over `Domain::UNIT`.
fn identity_table(n: u32) -> Vec<[f32; 3]> {
    (0..n)
        .map(|k| {
            let c = node_coord(0.0, 1.0, k, n);
            [c, c, c]
        })
        .collect()
}

/// A table that is not monotone, with large and non-dyadic entries, all finite and non-zero.
fn non_monotone_table(n: u32) -> Vec<[f32; 3]> {
    (0..n)
        .map(|k| {
            [
                ((k * 37) % n) as f32 + 0.5,
                -(k as f32) - 1.0,
                1e30 * ((k % 7) as f32 + 1.0),
            ]
        })
        .collect()
}

/// A table of random non-dyadic values in [-3, 3).
fn random_table(n: u32, rng: &mut XorShift) -> Vec<[f32; 3]> {
    (0..n)
        .map(|_| {
            [
                rng.unit() * 6.0 - 3.0,
                rng.unit() * 6.0 - 3.0,
                rng.unit() * 6.0 - 3.0,
            ]
        })
        .collect()
}

const SIZES: [u32; 10] = [2, 3, 5, 9, 17, 33, 65, 257, 4097, 65536];

// ---- the reference, from DEC-006's text -----------------------------------------------

/// DEC-006, in its own words: `t = (x - lo) / (hi - lo)` clamped to [0, 1] with NaN to 0;
/// `s = t * (N - 1)`; `i = min(s as u32, N - 2)`; `f = s - i`; each linear step is
/// `(a * (1 - f)) + (b * f)`.
fn reference(table: &[[f32; 3]], dom: &Domain, rgb: [f32; 3]) -> [f32; 3] {
    let n = table.len();
    let mut out = [0.0f32; 3];
    for c in 0..3 {
        let raw = (rgb[c] - dom.lo()[c]) / (dom.hi()[c] - dom.lo()[c]);
        let t = if raw.is_nan() || raw < 0.0 {
            0.0
        } else if raw > 1.0 {
            1.0
        } else {
            raw
        };
        let s = t * ((n - 1) as f32);
        let i = core::cmp::min(s as usize, n - 2);
        let f = s - (i as f32);
        let a = table[i][c];
        let b = table[i + 1][c];
        let left = a * (1.0 - f);
        let right = b * f;
        out[c] = left + right;
    }
    out
}

// ---- exact cases ----------------------------------------------------------------------

#[test]
fn exact_nodes() {
    for n in SIZES {
        let pow2 = (n - 1).is_power_of_two();
        for table in [identity_table(n), non_monotone_table(n)] {
            let l = lut(Domain::UNIT, table.clone());
            let mut exact = 0u32;
            for k in 0..n {
                let x = node_coord(0.0, 1.0, k, n);
                // The same two steps the contract writes, to find the nodes whose `s`
                // computes to an integer (the only ones DEC-006 promises exactly).
                let s = x * ((n - 1) as f32);
                if s != (s as u32) as f32 {
                    continue;
                }
                exact += 1;
                let got = l.eval([x, x, x]);
                assert_eq!(
                    bits(got),
                    bits(table[k as usize]),
                    "n={n} k={k} x={x:e} must return its node bit for bit"
                );
            }
            if pow2 {
                assert_eq!(
                    exact, n,
                    "n={n}: every node of a power-of-two grid is exact"
                );
            } else {
                assert!(exact >= 2, "n={n}: at least the end nodes are exact");
            }
        }
    }
}

#[test]
fn top_of_domain() {
    // Non-dyadic steps, so the other lerp form (`a + f * (b - a)`) cannot return `b`.
    let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
    let doms = [
        Domain::UNIT,
        domain([-0.125; 3], [1.25; 3]),
        domain([0.0; 3], [1000.0; 3]),
        domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]),
    ];
    for dom in doms {
        for n in SIZES {
            let table = random_table(n, &mut rng);
            let last = table[(n - 1) as usize];
            let first = table[0];
            let l = lut(dom, table);
            assert_eq!(bits(l.eval(dom.hi())), bits(last), "n={n} dom={dom:?}: top");
            assert_eq!(
                bits(l.eval(dom.lo())),
                bits(first),
                "n={n} dom={dom:?}: bottom"
            );
        }
    }
}

#[test]
fn midpoints() {
    let l = lut(Domain::UNIT, vec![[0.0, 2.0, -4.0], [1.0, 6.0, 4.0]]);
    // Channel 2 is -2 + 2: positive zero.
    assert_eq!(
        bits(l.eval([0.5, 0.5, 0.5])),
        [0.5f32.to_bits(), 4.0f32.to_bits(), 0.0f32.to_bits()]
    );
    // A quarter: (0, 2, -4) * 0.75 + (1, 6, 4) * 0.25.
    assert_eq!(
        bits(l.eval([0.25, 0.25, 0.25])),
        [0.25f32.to_bits(), 3.0f32.to_bits(), (-2.0f32).to_bits()]
    );
}

#[test]
fn out_of_domain_and_specials() {
    let mut rng = XorShift(0xD1B5_4A32_D192_ED03);
    let cases = [
        (Domain::UNIT, 17u32),
        (domain([-0.125; 3], [1.25; 3]), 5),
        (domain([0.0; 3], [1000.0; 3]), 33),
        // A span near the f32 limit: `x - lo` overflows to infinity for the top inputs.
        (domain([-1e38; 3], [1e38; 3]), 9),
    ];
    for (dom, n) in cases {
        let table = random_table(n, &mut rng);
        let first = bits(table[0]);
        let last = bits(table[(n - 1) as usize]);
        let l = lut(dom, table);
        let lo = dom.lo()[0];
        let hi = dom.hi()[0];
        let below = [
            f32::NAN,
            -f32::NAN,
            f32::NEG_INFINITY,
            lo - 1.0,
            f32::MIN,
            lo.next_down(),
        ];
        let above = [f32::INFINITY, hi + 1.0, f32::MAX, hi.next_up(), hi * 2.0];
        for x in below {
            assert_eq!(bits(l.eval([x, x, x])), first, "dom={dom:?} x={x:e}");
        }
        for x in above {
            assert_eq!(bits(l.eval([x, x, x])), last, "dom={dom:?} x={x:e}");
        }
    }
    // `-0.0` with `lo = 0` is inside the domain, at the bottom node.
    let table = non_monotone_table(9);
    let first = bits(table[0]);
    let l = lut(Domain::UNIT, table);
    assert_eq!(bits(l.eval([-0.0, -0.0, -0.0])), first);
    assert_eq!(bits(l.eval([0.0, 0.0, 0.0])), first);
}

#[test]
fn signed_zero_exception() {
    // At f = 0 the second term is `b * 0`; `-0.0 + +0.0` is `+0.0`, so a `-0.0` node
    // comes back as `+0.0` when the next node is positive, and stays `-0.0` otherwise.
    let pos = 0.0f32.to_bits();
    let neg = (-0.0f32).to_bits();
    let cases: [(f32, f32, u32); 5] = [
        (-0.0, 1.0, pos),
        (-0.0, 0.0, pos),
        (-0.0, -0.0, neg),
        (-0.0, -1.0, neg),
        (0.0, -1.0, pos),
    ];
    for (a, b, want) in cases {
        let l = lut(Domain::UNIT, vec![[a; 3], [b; 3]]);
        assert_eq!(bits(l.eval([0.0; 3])), [want; 3], "a={a:?} b={b:?} at x=lo");
    }
    // At the top the roles swap: `a * 0 + b * 1` is `b` unless `b` is a zero.
    let l = lut(Domain::UNIT, vec![[-1.0; 3], [-0.0; 3]]);
    assert_eq!(bits(l.eval([1.0; 3])), [neg; 3]);
    let l = lut(Domain::UNIT, vec![[-1.0; 3], [0.0; 3]]);
    assert_eq!(bits(l.eval([1.0; 3])), [pos; 3]);
}

#[test]
fn values_are_never_clamped() {
    // Table entries below 0 and above 1, and the lerp between them, come through.
    let l = lut(Domain::UNIT, vec![[-2.0, 5.0, 100.0], [4.0, -7.0, 300.0]]);
    assert_eq!(
        bits(l.eval([0.5; 3])),
        [1.0f32.to_bits(), (-1.0f32).to_bits(), 200.0f32.to_bits()]
    );
    assert_eq!(bits(l.eval([1.0; 3])), bits([4.0, -7.0, 300.0]));
    assert_eq!(bits(l.eval([0.0; 3])), bits([-2.0, 5.0, 100.0]));
}

#[test]
fn per_channel_domains() {
    // table[k] = [4k, 2k^2, 100 - 8k] for k in 0..5.
    let table: Vec<[f32; 3]> = (0..5)
        .map(|k| [4.0 * k as f32, 2.0 * (k * k) as f32, 100.0 - 8.0 * k as f32])
        .collect();
    let dom = domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]);
    let l = lut(dom, table);
    // Each channel lands in a different cell: nodes 1, 2 and 1; then three half-way points.
    let cases: [([f32; 3], [f32; 3]); 4] = [
        ([0.25, 0.0, 12.5], [4.0, 8.0, 92.0]),
        ([0.125, 0.0, 12.5], [2.0, 8.0, 92.0]),
        ([0.9375, -0.75, 18.75], [15.0, 1.0, 72.0]),
        // Out of domain per channel: top, bottom, bottom node.
        ([2.0, -5.0, 10.0], [16.0, 0.0, 100.0]),
    ];
    for (input, want) in cases {
        assert_eq!(bits(l.eval(input)), bits(want), "input {input:?}");
    }
    // The same input means a different cell in each channel.
    let got = l.eval([0.5, 0.5, 0.5]);
    assert_eq!(bits(got), bits([8.0, 18.0, 100.0]));
}

// ---- agreement with the reference ------------------------------------------------------

#[test]
fn matches_reference() {
    let mut rng = XorShift(0x2545_F491_4F6C_DD1D);
    let doms = [
        Domain::UNIT,
        domain([-0.125; 3], [1.25; 3]),
        domain([0.0; 3], [1000.0; 3]),
        domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]),
        domain([-1e38; 3], [1e38; 3]),
        domain([1e-30; 3], [2e-30; 3]),
    ];
    let sizes = [2u32, 3, 4, 5, 7, 14, 17, 33, 100, 257, 4097];
    let mut compared = 0u64;
    for dom in doms {
        for n in sizes {
            let mut table = random_table(n, &mut rng);
            // Seed signed zeros and a subnormal so they are in play.
            table[0][0] = -0.0;
            table[(n - 1) as usize][1] = -0.0;
            table[1][2] = f32::from_bits(1);
            let l = lut(dom, table.clone());
            for j in 0..1600u32 {
                let mut x = [0.0f32; 3];
                for c in 0..3 {
                    let lo = dom.lo()[c];
                    let hi = dom.hi()[c];
                    let span = hi - lo;
                    x[c] = match (j + c as u32) % 8 {
                        0 => rng.any_bits(),
                        1 => lo + (rng.unit() * 1.5 - 0.25) * span,
                        2 => lo + rng.unit() * span,
                        3 => lo.next_down(),
                        4 => hi.next_up(),
                        5 => -0.0,
                        6 => {
                            // A node or a value a hair either side of one.
                            let k = (rng.next_u64() % u64::from(n)) as u32;
                            let node = node_coord(lo, hi, k, n);
                            match rng.next_u64() % 3 {
                                0 => node,
                                1 => node.next_up(),
                                _ => node.next_down(),
                            }
                        }
                        _ => f32::from_bits((rng.next_u64() >> 41) as u32), // subnormals and tiny
                    };
                }
                let got = l.eval(black_box(x));
                let want = reference(&table, &dom, x);
                assert_eq!(bits(got), bits(want), "n={n} dom={dom:?} x={x:?}");
                compared += 1;
            }
        }
    }
    assert!(compared >= 100_000, "only {compared} inputs compared");
}

// ---- the node-exactness bound ----------------------------------------------------------

/// The node-exactness measurement for one domain: `(max_d_bits, non_integer_pairs, worst)`.
///
/// For each node `k` of each size, the node coordinate `bake` would feed goes through the
/// shared `map` and `cell` steps. `d` is how far the cell position landed from the node:
/// `f` if the cell is `k`, `1 - f` if it is `k - 1`. Any other cell fails the test.
fn measure(lo: f32, hi: f32, sizes: impl Iterator<Item = u32>) -> (u32, u64, (u32, u32)) {
    let mut max_d = 0.0f32;
    let mut non_integer = 0u64;
    let mut worst = (0u32, 0u32);
    for n in sizes {
        for k in 0..n {
            let x = node_coord(lo, hi, k, n);
            let t = support::map(x, lo, hi);
            let (i, f) = support::cell(t, n);
            let d = if i == k {
                f
            } else if i + 1 == k {
                1.0 - f
            } else {
                panic!(
                    "n={n} k={k}: the node landed in cell {i}, not {} or {}",
                    k,
                    k - 1
                );
            };
            assert!(d >= 0.0, "n={n} k={k}: negative distance {d}");
            if d != 0.0 {
                non_integer += 1;
            }
            if d > max_d {
                max_d = d;
                worst = (n, k);
            }
        }
    }
    (max_d.to_bits(), non_integer, worst)
}

/// The largest distance, as f32 bits, between a node coordinate's cell position and the
/// node, over every N from 2 to 4,097 and for N = 65,536, on the three measured domains
/// (docs/api-contract.md, Evaluation). Equality, not `<=`: a change in either direction is
/// a contract change to look at.
const NODE_BOUND_BITS: u32 = 0x3B80_0000;

/// The measured domains, with the maximum `d` bits over N in 2..=4097 and for N = 65,536.
const NODE_BOUND_BY_DOMAIN: [((f32, f32), u32, u32); 3] = [
    ((0.0, 1.0), 0x3900_0000, 0),
    ((-0.125, 1.25), 0x3980_0000, 0x3B80_0000),
    ((0.0, 1000.0), 0x39C0_0000, 0x3B80_0000),
];

#[test]
fn node_bound_holds() {
    let mut overall = 0.0f32;
    for ((lo, hi), want_small, want_large) in NODE_BOUND_BY_DOMAIN {
        let (small, small_count, small_worst) = measure(lo, hi, 2..=4097u32);
        let (large, large_count, large_worst) = measure(lo, hi, [65_536u32].into_iter());
        eprintln!(
            "domain [{lo}, {hi}]: N <= 4097: max d {:e} (bits {small:#010x}), {small_count} non-integer pairs, worst {small_worst:?}; N = 65536: max d {:e} (bits {large:#010x}), {large_count} non-integer pairs, worst {large_worst:?}",
            f32::from_bits(small),
            f32::from_bits(large)
        );
        assert_eq!(small, want_small, "domain [{lo}, {hi}], N <= 4097");
        assert_eq!(large, want_large, "domain [{lo}, {hi}], N = 65536");
        overall = overall
            .max(f32::from_bits(small))
            .max(f32::from_bits(large));
    }
    assert_eq!(
        overall.to_bits(),
        NODE_BOUND_BITS,
        "the stated node bound changed"
    );
}

// ---- the cross-platform digest ---------------------------------------------------------

/// FNV-1a over the little-endian bytes of each output's bits.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xCBF2_9CE4_8422_2325)
    }

    fn push(&mut self, v: [f32; 3]) {
        for c in v {
            for byte in c.to_bits().to_le_bytes() {
                self.0 ^= u64::from(byte);
                self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
            }
        }
    }
}

/// Every node coordinate, every cell midpoint, the specials and random inputs for one table.
fn digest_inputs(dom: &Domain, n: u32, rng: &mut XorShift) -> Vec<[f32; 3]> {
    let mut per_channel: Vec<[f32; 3]> = Vec::new();
    for k in 0..n {
        per_channel.push([0, 1, 2].map(|c| node_coord(dom.lo()[c], dom.hi()[c], k, n)));
        if k + 1 < n {
            per_channel.push([0, 1, 2].map(|c| {
                let lo = dom.lo()[c];
                let hi = dom.hi()[c];
                lo + (hi - lo) * ((k as f32 + 0.5) / (n - 1) as f32)
            }));
        }
    }
    let specials = |c: usize| {
        let lo = dom.lo()[c];
        let hi = dom.hi()[c];
        [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            0.0,
            -0.0,
            f32::MIN_POSITIVE,
            f32::from_bits(1),
            f32::MAX,
            lo,
            hi,
            hi.next_up(),
            lo.next_down(),
        ]
    };
    for j in 0..12 {
        per_channel.push([
            specials(0)[j],
            specials(1)[(j + 5) % 12],
            specials(2)[(j + 7) % 12],
        ]);
        per_channel.push([specials(0)[j]; 3]);
    }
    for _ in 0..10_000 {
        per_channel.push([0, 1, 2].map(|c| {
            let lo = dom.lo()[c];
            let span = dom.hi()[c] - lo;
            lo + (rng.unit() * 1.5 - 0.25) * span
        }));
    }
    per_channel
}

/// The pinned hash of every output bit pattern. One literal for every platform: a mismatch
/// anywhere is a contract failure, never a reason to pin a per-platform value.
const EVAL_DIGEST: u64 = 0x6B50_9395_6B5F_A3DD;

#[test]
fn eval_digest_is_pinned() {
    let mut rng = XorShift(0x6A09_E667_F3BC_C908);
    let mut tables: Vec<Lut1d> = Vec::new();
    for n in [2u32, 17, 4097] {
        tables.push(lut(Domain::UNIT, identity_table(n)));
    }
    for n in [14u32, 65] {
        tables.push(lut(Domain::UNIT, non_monotone_table(n)));
    }
    // Negative, above-1, subnormal and negative-zero entries.
    tables.push(lut(
        domain([-0.125; 3], [1.25; 3]),
        vec![
            [-0.5, 1.5, -0.0],
            [-0.0, f32::from_bits(1), 3.0],
            [2.5, -2.0, f32::MIN_POSITIVE],
            [f32::from_bits(0x007F_FFFF), -0.0, -1e-30],
            [-0.0, -0.0, -0.0],
            [7.0, -9.0, 1e20],
            [-1e20, 0.33333334, -0.0],
            [1.0, 0.1, -0.5],
        ],
    ));
    // One per-channel domain.
    let per_channel: Vec<[f32; 3]> = (0..5)
        .map(|k| [4.0 * k as f32, 2.0 * (k * k) as f32, 100.0 - 8.0 * k as f32])
        .collect();
    tables.push(lut(
        domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]),
        per_channel,
    ));

    // A `lo = 0` table with `table[0] = -0.0` and `table[1] > 0` (SPEC-016): at `x = -0.0`
    // the cell fraction is `-0.0` and the result is `-0.0`, where `x = +0.0` gives `+0.0`.
    tables.push(lut(
        Domain::UNIT,
        vec![[-0.0, -0.0, -0.0], [0.5, 1.0, 0.25], [2.0, -0.0, 4.0]],
    ));

    let mut hash = Fnv::new();
    let mut count = 0usize;
    for l in &tables {
        for x in digest_inputs(&l.domain(), l.size(), &mut rng) {
            hash.push(l.eval(black_box(x)));
            count += 1;
        }
    }
    assert!(count > 30_000, "only {count} inputs");
    assert_eq!(hash.0, EVAL_DIGEST, "evaluation output bits changed");
}
