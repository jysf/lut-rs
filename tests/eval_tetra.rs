//! Tetrahedral evaluation (SPEC-018): `Lut3d::eval` and `Cube::eval` with
//! `Interp::Tetrahedral` under DEC-006 as amended on 2026-12-08.
//!
//! Every comparison is on bits (`to_bits()`), so `-0.0` against `0.0` cannot hide. The
//! reference below is written from the spec's formula and case table, not copied from `src/`
//! and not calling the library's steps. The digest test runs unchanged on x86_64, aarch64
//! and wasm32 (CI) and holds one literal.
//!
//! The formula: with `a >= b >= c` the three cell fractions in the chosen order, and
//! `c000`, `c1`, `c2`, `c111` the corners along that path, each channel is
//! `(((1 - a) * c000) + ((a - b) * c1)) + ((b - c) * c2)) + (c * c111)`, the four weights
//! formed first and the products summed left to right.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::cast_lossless,
    clippy::indexing_slicing,
    clippy::needless_range_loop,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::type_complexity,
    reason = "test code over small, fixed-size inputs"
)]

use core::hint::black_box;
use lut_rs::{Body, Cube, Domain, Interp, Lut1d, Lut3d};

const TRI: Interp = Interp::Trilinear;
const TET: Interp = Interp::Tetrahedral;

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

/// The bits with `-0.0` taken as `+0.0`: tie and neutral-axis exactness holds up to the sign
/// of a zero result (DEC-006, SPEC-018 "User decisions" item 3). Any other bit still counts.
fn nbits(v: [f32; 3]) -> [u32; 3] {
    v.map(|x| if x == 0.0 { 0 } else { x.to_bits() })
}

/// The three domains the reference comparison and the digest use.
fn domains() -> [Domain; 3] {
    [
        Domain::UNIT,
        domain([-0.125; 3], [1.25; 3]),
        domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]),
    ]
}

/// A table from a function of the node indices `(r, g, b)`, red fastest.
fn lut3(n: u32, dom: Domain, mut f: impl FnMut(u32, u32, u32) -> [f32; 3]) -> Lut3d {
    let mut table = Vec::new();
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                table.push(f(r, g, b));
            }
        }
    }
    Lut3d::from_table(n as u16, dom, table.into_boxed_slice()).expect("test table is valid")
}

fn lut1(dom: Domain, table: Vec<[f32; 3]>) -> Lut1d {
    let size = table.len() as u32;
    Lut1d::from_table(size, dom, table.into_boxed_slice()).expect("test table is valid")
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

/// A table whose entries depend on all three indices, are not monotone, and have one
/// negative channel. No entry is a negative zero.
fn nonsep(n: u32, r: u32, g: u32, b: u32) -> [f32; 3] {
    let d = (n - 1) as f32;
    [
        ((r * 7 + g * 3 + b) % n) as f32 / d,
        0.5 - ((b * 5 + r) % n) as f32 / d,
        ((g * 11 + b * 2) % n) as f32 / d,
    ]
}

fn nonsep_lut(n: u32, dom: Domain) -> Lut3d {
    lut3(n, dom, |r, g, b| nonsep(n, r, g, b))
}

/// The second table kind: non-separable, with negative entries and `-0.0` entries (about a
/// fifth of the entries of each channel are a negative zero, another fifth a positive one).
fn signed_lut(n: u32, dom: Domain) -> Lut3d {
    lut3(n, dom, |r, g, b| {
        let pick = |code: u32, v: f32| match code % 5 {
            0 => -0.0,
            1 => 0.0,
            2 => -v,
            _ => v,
        };
        let [x, y, z] = nonsep(n, r, g, b);
        [
            pick(r * 3 + g + 2 * b, x + 0.0625),
            pick(r + 5 * g + b, y + 0.0625),
            pick(2 * r + g * 7 + 3 * b, z + 0.0625),
        ]
    })
}

/// A table of random non-dyadic values in [-3, 3).
fn random_lut(n: u32, dom: Domain, rng: &mut XorShift) -> Lut3d {
    lut3(n, dom, |_, _, _| {
        [
            rng.unit() * 6.0 - 3.0,
            rng.unit() * 6.0 - 3.0,
            rng.unit() * 6.0 - 3.0,
        ]
    })
}

// ---- the reference, from the spec's formula and case table -----------------------------

/// The cell and fractions, from DEC-006's text: `t = (x - lo) / (hi - lo)` clamped to
/// [0, 1] with NaN to 0; `s = t * (N - 1)`; `i = min(s as u32, N - 2)`; `f = s - i`.
fn ref_cell(n: usize, dom: &Domain, rgb: [f32; 3]) -> ([usize; 3], [f32; 3]) {
    let mut idx = [0usize; 3];
    let mut frac = [0.0f32; 3];
    for a in 0..3 {
        let raw = (rgb[a] - dom.lo()[a]) / (dom.hi()[a] - dom.lo()[a]);
        let t = if raw.is_nan() || raw < 0.0 {
            0.0
        } else if raw > 1.0 {
            1.0
        } else {
            raw
        };
        let s = t * ((n - 1) as f32);
        let i = core::cmp::min(s as usize, n - 2);
        idx[a] = i;
        frac[a] = s - (i as f32);
    }
    (idx, frac)
}

/// The eight corners of the cell, `[dr + 2*dg + 4*db]`.
fn ref_corners(table: &[[f32; 3]], n: usize, idx: [usize; 3]) -> [[f32; 3]; 8] {
    let mut out = [[0.0f32; 3]; 8];
    for k in 0..8 {
        let (dr, dg, db) = (k & 1, (k >> 1) & 1, (k >> 2) & 1);
        out[k] = table[(idx[0] + dr) + n * (idx[1] + dg) + n * n * (idx[2] + db)];
    }
    out
}

/// The spec's case table: the axis order `(first, second, third)` (0 red, 1 green, 2 blue),
/// non-strict comparisons, red before green before blue at a tie.
fn case_order(f: [f32; 3]) -> [usize; 3] {
    let [fr, fg, fb] = f;
    if fr >= fg {
        if fg >= fb {
            [0, 1, 2]
        } else if fr >= fb {
            [0, 2, 1]
        } else {
            [2, 0, 1]
        }
    } else if fr >= fb {
        [1, 0, 2]
    } else if fg >= fb {
        [1, 2, 0]
    } else {
        [2, 1, 0]
    }
}

/// CLF Appendix A taken literally: every test strict, anything else the last case (green,
/// red, blue).
fn clf_literal_order(f: [f32; 3]) -> [usize; 3] {
    let [fr, fg, fb] = f;
    if fr > fg && fg > fb {
        [0, 1, 2]
    } else if fr > fb && fb > fg {
        [0, 2, 1]
    } else if fb > fr && fr > fg {
        [2, 0, 1]
    } else if fg > fb && fb > fr {
        [1, 2, 0]
    } else if fb > fg && fg > fr {
        [2, 1, 0]
    } else {
        [1, 0, 2]
    }
}

/// The path corners for an order: `c000`, then the first axis' bit, then the first two
/// axes' bits, then all three.
fn path(order: [usize; 3]) -> [usize; 4] {
    let [x, y, _] = order;
    [0, 1 << x, (1 << x) | (1 << y), 7]
}

/// The four weights for an order, formed before any product: `1 - a`, `a - b`, `b - c`, `c`.
fn weights(f: [f32; 3], order: [usize; 3]) -> [f32; 4] {
    let (a, b, c) = (f[order[0]], f[order[1]], f[order[2]]);
    [1.0 - a, a - b, b - c, c]
}

/// One channel along `order`, the products summed left to right, never fused.
fn reduce_channel(v: [f32; 8], f: [f32; 3], order: [usize; 3]) -> f32 {
    let w = weights(f, order);
    let p = path(order);
    let t0 = w[0] * v[p[0]];
    let t1 = w[1] * v[p[1]];
    let t2 = w[2] * v[p[2]];
    let t3 = w[3] * v[p[3]];
    ((t0 + t1) + t2) + t3
}

fn reduce(corners: &[[f32; 3]; 8], f: [f32; 3], order: [usize; 3]) -> [f32; 3] {
    [0, 1, 2].map(|ch| reduce_channel(corners.map(|c| c[ch]), f, order))
}

/// The difference expansion the spec rejects: `c000 + a (c1 - c000) + b (c2 - c1) + ...`.
fn reduce_difference(corners: &[[f32; 3]; 8], f: [f32; 3], order: [usize; 3]) -> [f32; 3] {
    let (a, b, c) = (f[order[0]], f[order[1]], f[order[2]]);
    let p = path(order);
    [0, 1, 2].map(|ch| {
        let v = corners.map(|k| k[ch]);
        ((v[p[0]] + (a * (v[p[1]] - v[p[0]]))) + (b * (v[p[2]] - v[p[1]])))
            + (c * (v[p[3]] - v[p[2]]))
    })
}

fn reference(table: &[[f32; 3]], n: usize, dom: &Domain, rgb: [f32; 3]) -> [f32; 3] {
    let (idx, frac) = ref_cell(n, dom, rgb);
    reduce(&ref_corners(table, n, idx), frac, case_order(frac))
}

fn reference_lut(l: &Lut3d, rgb: [f32; 3]) -> [f32; 3] {
    reference(l.table(), usize::from(l.size()), &l.domain(), rgb)
}

/// Every order whose fractions are non-increasing: the admissible tetrahedra of `f`.
fn admissible(f: [f32; 3]) -> Vec<[usize; 3]> {
    let all = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    all.into_iter()
        .filter(|o| f[o[0]] >= f[o[1]] && f[o[1]] >= f[o[2]])
        .collect()
}

/// The specials for one channel of a domain: 12 values, the same set in every test.
fn specials(dom: &Domain, c: usize) -> [f32; 12] {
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
}

/// The reference input set: specials crossed per channel, then random and any-bits triples.
fn input_set(dom: &Domain, rng: &mut XorShift, random: usize, any: usize) -> Vec<[f32; 3]> {
    let mut v = Vec::new();
    let (s0, s1, s2) = (specials(dom, 0), specials(dom, 1), specials(dom, 2));
    for &r in &s0 {
        for &g in &s1 {
            for &b in &s2 {
                v.push([r, g, b]);
            }
        }
    }
    for _ in 0..random {
        v.push([0, 1, 2].map(|c| {
            let lo = dom.lo()[c];
            let span = dom.hi()[c] - lo;
            lo + (rng.unit() * 1.5 - 0.25) * span
        }));
    }
    for _ in 0..any {
        v.push([rng.any_bits(), rng.any_bits(), rng.any_bits()]);
    }
    v
}

// ---- the case table --------------------------------------------------------------------

/// A 2-node table whose corner `k = dr + 2*dg + 4*db` holds `2^k` in every channel.
fn powers() -> Lut3d {
    lut3(2, Domain::UNIT, |r, g, b| {
        let v = (1u32 << (r + 2 * g + 4 * b)) as f32;
        [v, v, v]
    })
}

#[test]
fn tetra_case_table() {
    // At N = 2 the fraction is the input. The fractions in the chosen order are
    // (0.875, 0.625, 0.25), so the weights are 0.125, 0.25, 0.375, 0.25 and every product
    // and sum is exact; the output is `0.125 * 1 + 0.25 * 2^p1 + 0.375 * 2^p2 + 0.25 * 128`.
    // Each row: the input, the order (CLF's tetrahedron in the comment) and the value worked
    // out by hand.
    let l = powers();
    let cases: [([f32; 3], [usize; 3], f32); 6] = [
        // t5: red > green > blue; path corners 0, 1, 3, 7.
        ([0.875, 0.625, 0.25], [0, 1, 2], 35.625),
        // t4: red > blue > green; path 0, 1, 5, 7.
        ([0.875, 0.25, 0.625], [0, 2, 1], 44.625),
        // t1: blue > red > green; path 0, 4, 5, 7.
        ([0.625, 0.25, 0.875], [2, 0, 1], 48.125),
        // t6: green > red > blue; path 0, 2, 3, 7.
        ([0.625, 0.875, 0.25], [1, 0, 2], 36.125),
        // t3: green > blue > red; path 0, 2, 6, 7.
        ([0.25, 0.875, 0.625], [1, 2, 0], 57.125),
        // t2: blue > green > red; path 0, 4, 6, 7.
        ([0.25, 0.625, 0.875], [2, 1, 0], 60.125),
    ];
    for (x, order, want) in cases {
        assert_eq!(
            case_order(x),
            order,
            "the reference's own selection, x = {x:?}"
        );
        assert_eq!(
            bits(l.eval(black_box(x), TET)),
            [want.to_bits(); 3],
            "x = {x:?} order {order:?}"
        );
        assert_eq!(
            bits(reference_lut(&l, x)),
            [want.to_bits(); 3],
            "reference {x:?}"
        );
        // Trilinear gives another value on every case: the test would otherwise be vacuous.
        assert_ne!(bits(l.eval(x, TRI)), [want.to_bits(); 3], "x = {x:?}");
    }
    // A non-dyadic table through the six cases: the library against the reference, and the
    // channels independent of each other.
    let mut rng = XorShift(0x0123_4567_89AB_CDEF);
    let r = random_lut(2, Domain::UNIT, &mut rng);
    for (x, _, _) in cases {
        assert_eq!(
            bits(r.eval(x, TET)),
            bits(reference_lut(&r, x)),
            "x = {x:?}"
        );
    }
}

#[test]
fn tetra_clf_literal_tie_is_outside() {
    // fr = fb > fg: the point lies on the face between two tetrahedra, red > blue > green
    // and blue > red > green. CLF's strict tests send it to the last case (green, red,
    // blue), whose second weight `fg - fr` is negative: outside.
    let x = [0.5f32, 0.25, 0.5];
    assert_eq!(clf_literal_order(x), [1, 0, 2]);
    let outside = weights(x, clf_literal_order(x));
    assert!(outside.iter().any(|w| *w < 0.0), "weights {outside:?}");
    let inside = weights(x, case_order(x));
    assert!(inside.iter().all(|w| *w >= 0.0), "weights {inside:?}");
    // On the powers table: inside gives 0.5 + 0 + 0.25 * 32 + 0.25 * 128 = 40.5; the
    // literal case gives 0.75 - 1 + 0 + 64 = 63.75.
    let l = powers();
    let got = l.eval(x, TET);
    assert_eq!(bits(got), [40.5f32.to_bits(); 3]);
    let literal = reduce(&ref_corners(l.table(), 2, [0; 3]), x, clf_literal_order(x));
    assert_eq!(bits(literal), [63.75f32.to_bits(); 3]);
    assert_ne!(bits(got), bits(literal));
    // The same on a non-dyadic table, over a spread of such points: the library gives the
    // in-tetrahedron result, and the literal rule's result differs almost always.
    let mut rng = XorShift(0xFEED_FACE_0BAD_F00D);
    let t = random_lut(2, Domain::UNIT, &mut rng);
    let mut differs = 0;
    for _ in 0..2_000 {
        let hi = 0.5 + rng.unit() * 0.5;
        let lo = rng.unit() * 0.5;
        let p = [hi, lo, hi];
        let corners = ref_corners(t.table(), 2, [0; 3]);
        let want = reduce(&corners, p, case_order(p));
        assert_eq!(bits(t.eval(p, TET)), bits(want), "p = {p:?}");
        let lit = reduce(&corners, p, clf_literal_order(p));
        if bits(lit) != bits(want) {
            differs += 1;
        }
    }
    assert!(differs > 1_900, "the literal rule differed on {differs}");
}

// ---- ties and the neutral axis -------------------------------------------------------------

/// Inputs whose mapped fractions tie exactly: two channels (or three) share one value, so
/// they map to the same cell and fraction; the third is independent. Returns the kind too.
fn tie_inputs(rng: &mut XorShift, count: usize) -> Vec<([f32; 3], &'static str)> {
    let mut v = Vec::new();
    for k in 0..count {
        let t = match k % 8 {
            0 => 0.0,
            1 => 1.0,
            2 => 0.5,
            _ => rng.unit(),
        };
        let u = rng.unit();
        v.push(([t, t, u], "red = green"));
        v.push(([u, t, t], "green = blue"));
        v.push(([t, u, t], "red = blue"));
        v.push(([t, t, t], "all three"));
    }
    v
}

#[test]
fn tetra_ties_same_bits() {
    let mut rng = XorShift(0x7A5C_0FFE_E15A_11CE);
    let mut ties = 0usize;
    let mut sides = [0usize; 2];
    let mut multi = 0usize;
    for n in [2u32, 3, 5, 17, 33] {
        let tables = [
            ("nonsep", nonsep_lut(n, Domain::UNIT)),
            ("signed", signed_lut(n, Domain::UNIT)),
        ];
        for (name, l) in &tables {
            let size = usize::from(l.size());
            for (x, kind) in tie_inputs(&mut rng, 3_000) {
                let (idx, f) = ref_cell(size, &Domain::UNIT, x);
                let corners = ref_corners(l.table(), size, idx);
                let orders = admissible(f);
                assert!(!orders.is_empty());
                let got = nbits(l.eval(black_box(x), TET));
                for order in &orders {
                    assert_eq!(
                        got,
                        nbits(reduce(&corners, f, *order)),
                        "{name} n={n} {kind} x = {x:?} f = {f:?} order {order:?}"
                    );
                }
                if orders.len() > 1 {
                    multi += 1;
                }
                // The third fraction above and below the tied pair, both exercised.
                if kind != "all three" {
                    let (tied, other) = match kind {
                        "red = green" => (f[0], f[2]),
                        "green = blue" => (f[1], f[0]),
                        _ => (f[0], f[1]),
                    };
                    if other > tied {
                        sides[0] += 1;
                    } else if other < tied {
                        sides[1] += 1;
                    }
                }
                ties += 1;
            }
        }
    }
    assert!(ties >= 100_000, "only {ties} ties");
    assert!(
        multi >= 100_000,
        "only {multi} with two admissible tetrahedra"
    );
    assert!(sides[0] > 10_000 && sides[1] > 10_000, "sides {sides:?}");
}

#[test]
fn tetra_ties_discriminate() {
    // The tie test has teeth: on the same inputs the difference expansion gives other bits
    // between the two admissible tetrahedra, and CLF's literal case gives other bits than
    // the library. Without both the test could pass for any form.
    let mut rng = XorShift(0x7A5C_0FFE_E15A_11CE);
    let l = random_lut(5, Domain::UNIT, &mut rng);
    let mut diff_pairs = 0usize;
    let mut literal_differs = 0usize;
    for (x, _) in tie_inputs(&mut rng, 2_000) {
        let (idx, f) = ref_cell(5, &Domain::UNIT, x);
        let corners = ref_corners(l.table(), 5, idx);
        let orders = admissible(f);
        if orders.len() > 1 {
            let a = reduce_difference(&corners, f, orders[0]);
            let b = reduce_difference(&corners, f, orders[1]);
            if bits(a) != bits(b) {
                diff_pairs += 1;
            }
        }
        if bits(reduce(&corners, f, clf_literal_order(f))) != bits(l.eval(x, TET)) {
            literal_differs += 1;
        }
    }
    assert!(diff_pairs > 500, "difference form differs on {diff_pairs}");
    assert!(
        literal_differs > 500,
        "literal ties differ on {literal_differs}"
    );
}

#[test]
fn tetra_ties_zero_signs_exhaustive() {
    // Every combination of the four corners a tie touches, each from {-0.0, +0.0, -1, +1}:
    // both admissible tetrahedra give the same bits with zeros normalised (`nbits`: `-0.0` as
    // `+0.0`); the sign each gives is pinned in `tetra_zero_sign_pinned`.
    let vals = [-0.0f32, 0.0, -1.0, 1.0];
    let mut checked = 0usize;
    let fractions = [
        [0.5f32, 0.5, 0.25],
        [0.5, 0.5, 0.0],
        [1.0, 1.0, 0.0],
        [0.5, 0.5, 0.75],
        [0.25, 0.5, 0.5],
        [0.0, 0.5, 0.5],
        [0.5, 0.25, 0.5],
        [0.5, 0.0, 0.5],
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 1.0],
        [0.5, 0.5, 0.5],
        [1.0, 0.5, 1.0],
    ];
    for f in fractions {
        for code in 0..(4u32.pow(4)) {
            // Corners 0, 1, 2, 3 vary (and the rest repeat them or are +1).
            let pick = |k: u32| vals[((code >> (2 * k)) & 3) as usize];
            let mut c = [[1.0f32; 3]; 8];
            c[0] = [pick(0); 3];
            c[1] = [pick(1); 3];
            c[2] = [pick(2); 3];
            c[3] = [pick(3); 3];
            c[4] = [pick(2); 3];
            c[5] = [pick(1); 3];
            c[6] = [pick(3); 3];
            c[7] = [pick(0); 3];
            let orders = admissible(f);
            let first = nbits(reduce(&c, f, orders[0]));
            for order in &orders {
                assert_eq!(nbits(reduce(&c, f, *order)), first, "f = {f:?} code {code}");
            }
            // And the library, through an N = 2 table holding those corners.
            let l = lut3(2, Domain::UNIT, |r, g, b| c[(r + 2 * g + 4 * b) as usize]);
            assert_eq!(
                nbits(l.eval(f, TET)),
                first,
                "library, f = {f:?} code {code}"
            );
            checked += 1;
        }
    }
    assert!(checked > 3_000);
}

#[test]
fn tetra_zero_sign_pinned() {
    // The sign of a zero result is not part of the tie and neutral-axis claims, but the rule
    // gives one sign, pinned here on two examples so a change of form is seen.
    // (1) The neutral axis at the origin of the N = 2 signed table: tetrahedral gives `+0.0`
    // in every channel where `lerp` gives `-0.0` in green and blue.
    let l = signed_lut(2, Domain::UNIT);
    let c = ref_corners(l.table(), 2, [0; 3]);
    assert_eq!(bits(l.eval([0.0; 3], TET)), [0, 0, 0]);
    let lerp0 = [0, 1, 2].map(|ch| (c[0][ch] * (1.0 - 0.0)) + (c[7][ch] * 0.0));
    assert_eq!(bits(lerp0), [0, 0x8000_0000, 0x8000_0000]);
    // (2) A tie, f = (0.5, 0.5, 0.25), corners from {-0, +0}: red before green at a tie picks
    // the red-first tetrahedron, which gives `+0.0`; the green-first one gives `-0.0`.
    let vals = [-0.0f32, 0.0, -0.0, -0.0];
    let mut c = [[1.0f32; 3]; 8];
    for (k, v) in [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (4, 2),
        (5, 1),
        (6, 3),
        (7, 0),
    ] {
        c[k] = [vals[v]; 3];
    }
    let t = lut3(2, Domain::UNIT, |r, g, b| c[(r + 2 * g + 4 * b) as usize]);
    let f = [0.5f32, 0.5, 0.25];
    assert_eq!(bits(t.eval(f, TET)), [0, 0, 0]);
    assert_eq!(bits(reduce(&c, f, [0, 1, 2])), [0, 0, 0]);
    assert_eq!(bits(reduce(&c, f, [1, 0, 2])), [0x8000_0000; 3]);
}

#[test]
fn tetra_neutral_axis_is_lerp() {
    // For r = g = b the fractions are equal, the path runs corner 000 to corner 111, and the
    // result is DEC-006's linear step between them, bit for bit with zeros normalised (`nbits`:
    // `-0.0` as `+0.0`); the sign of a zero result is pinned in `tetra_zero_sign_pinned`.
    let lerp = |a: f32, b: f32, f: f32| (a * (1.0 - f)) + (b * f);
    let mut rng = XorShift(0x005E_ED0F_ACE5);
    let mut checked = 0usize;
    for n in [2u32, 3, 5, 17, 33, 65] {
        let tables = [
            nonsep_lut(n, Domain::UNIT),
            signed_lut(n, Domain::UNIT),
            random_lut(n, Domain::UNIT, &mut rng),
        ];
        for l in &tables {
            let size = usize::from(l.size());
            for k in 0..10_000 {
                let t = match k % 16 {
                    0 => 0.0,
                    1 => 1.0,
                    2 => -0.0,
                    _ => rng.unit(),
                };
                let x = [t, t, t];
                let (idx, f) = ref_cell(size, &Domain::UNIT, x);
                let c = ref_corners(l.table(), size, idx);
                let want = [0, 1, 2].map(|ch| lerp(c[0][ch], c[7][ch], f[0]));
                assert_eq!(
                    nbits(l.eval(black_box(x), TET)),
                    nbits(want),
                    "n={n} x = {x:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 100_000);
}

#[test]
fn tetra_neutral_channels_equal() {
    // A neutral-preserving table (every entry has equal channels) gives equal channels on
    // the neutral axis, and on every input (the weights do not depend on the channel).
    let mut rng = XorShift(0xAB5E_17A1_0000_0001);
    for n in [2u32, 5, 17] {
        let l = lut3(n, Domain::UNIT, |r, g, b| {
            let v = nonsep(n, r, g, b)[0] + (r as f32) * 0.01;
            [v, v, v]
        });
        for _ in 0..5_000 {
            let t = rng.unit();
            let out = l.eval([t, t, t], TET);
            assert_eq!(out[0].to_bits(), out[1].to_bits(), "n={n} t={t}");
            assert_eq!(out[1].to_bits(), out[2].to_bits(), "n={n} t={t}");
            let x = [rng.unit(), rng.unit(), rng.unit()];
            let out = l.eval(x, TET);
            assert_eq!(out[0].to_bits(), out[1].to_bits(), "n={n} x={x:?}");
            assert_eq!(out[1].to_bits(), out[2].to_bits(), "n={n} x={x:?}");
        }
    }
}

// ---- the reference over many inputs ----------------------------------------------------------

#[test]
fn tetra_matches_independent_reference() {
    let mut rng = XorShift(0xDEAD_BEEF_CAFE_F00D);
    let mut count = 0usize;
    let mut differs_from_tri = 0usize;
    for n in [2u32, 3, 4, 17, 33] {
        for dom in domains() {
            let tables = [random_lut(n, dom, &mut rng), signed_lut(n, dom)];
            for l in &tables {
                for x in input_set(&dom, &mut rng, 4_000, 1_000) {
                    let got = l.eval(black_box(x), TET);
                    assert_eq!(
                        bits(got),
                        bits(reference_lut(l, x)),
                        "n={n} domain {:?} x = {x:?}",
                        (dom.lo(), dom.hi())
                    );
                    if bits(got) != bits(l.eval(x, TRI)) {
                        differs_from_tri += 1;
                    }
                    count += 1;
                }
                for c in 0..3 {
                    for x in [
                        dom.lo()[c],
                        dom.lo()[c].next_up(),
                        dom.lo()[c].next_down(),
                        dom.hi()[c],
                        dom.hi()[c].next_up(),
                        dom.hi()[c].next_down(),
                    ] {
                        let mut v = [0.5f32 * (dom.lo()[0] + dom.hi()[0]); 3];
                        v[c] = x;
                        assert_eq!(bits(l.eval(v, TET)), bits(reference_lut(l, v)));
                        count += 1;
                    }
                }
            }
        }
    }
    assert!(count >= 100_000, "only {count} inputs");
    // Tetrahedral is not trilinear: the two differ on a good share of this set.
    assert!(differs_from_tri > 20_000, "differs on {differs_from_tri}");
}

// ---- cubes --------------------------------------------------------------------------------

/// A shaper whose outputs leave [0, 1], so the 3D table's own clamp is exercised.
fn leaving_shaper() -> Lut1d {
    lut1(
        Domain::UNIT,
        vec![
            [-0.5, 1.5, 0.25],
            [0.25, 0.75, -0.25],
            [0.5, -0.5, 1.75],
            [1.25, 0.125, 0.5],
            [1.5, 0.625, -1.0],
        ],
    )
}

#[test]
fn cube_eval_shaped_passes_interp() {
    let shaper = leaving_shaper();
    let main = nonsep_lut(5, Domain::UNIT);
    let cube = Cube::new(Body::Shaped {
        shaper: shaper.clone(),
        lut: main.clone(),
    });
    let mut rng = XorShift(0x243F_6A88_85A3_08D3);
    let mut differs = 0;
    for x in input_set(&Domain::UNIT, &mut rng, 3_000, 1_000) {
        let want = main.eval(shaper.eval(x), TET);
        assert_eq!(bits(cube.eval(x, TET)), bits(want), "x = {x:?}");
        // The shaper is applied before the table, and trilinear is a different function.
        assert_eq!(
            bits(cube.eval(x, TRI)),
            bits(main.eval(shaper.eval(x), TRI))
        );
        if bits(cube.eval(x, TET)) != bits(cube.eval(x, TRI)) {
            differs += 1;
        }
    }
    assert!(
        differs > 500,
        "tetrahedral differs from trilinear on {differs}"
    );
    // And against the independent reference: the shaper's output is the table's input.
    for x in [[0.3f32, 0.6, 0.1], [0.9, 0.2, 0.55], [1.0, 1.0, 1.0]] {
        let y = shaper.eval(x);
        assert_eq!(bits(cube.eval(x, TET)), bits(reference_lut(&main, y)));
    }
}

#[test]
fn cube_d1_ignores_interp() {
    let l = leaving_shaper();
    let cube = Cube::new(Body::D1(l.clone()));
    let mut rng = XorShift(0xA409_3822_299F_31D0);
    for x in input_set(&Domain::UNIT, &mut rng, 1_000, 500) {
        assert_eq!(bits(cube.eval(x, TET)), bits(l.eval(x)), "x = {x:?}");
        assert_eq!(bits(cube.eval(x, TET)), bits(cube.eval(x, TRI)));
    }
    let main = nonsep_lut(4, Domain::UNIT);
    let cube3 = Cube::new(Body::D3(main.clone()));
    for x in [[0.1f32, 0.7, 0.4], [f32::NAN, 2.0, -0.0], [1.0; 3]] {
        assert_eq!(bits(cube3.eval(x, TET)), bits(main.eval(x, TET)));
    }
}

#[test]
fn tetra_out_of_domain_and_specials() {
    // The same clamp and NaN rules as trilinear: the mapping is shared.
    let dom = domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]);
    let l = nonsep_lut(5, dom);
    let lo = dom.lo();
    let hi = dom.hi();
    let base = [0, 1, 2].map(|c| lo[c] + (hi[c] - lo[c]) * [0.3f32, 0.55, 0.8][c]);
    for c in 0..3 {
        let at = |x: f32| {
            let mut v = base;
            v[c] = x;
            v
        };
        let at_lo = bits(l.eval(at(lo[c]), TET));
        let at_hi = bits(l.eval(at(hi[c]), TET));
        assert_ne!(at_lo, at_hi, "channel {c}: the test would be vacuous");
        for x in [
            f32::NAN,
            -f32::NAN,
            f32::NEG_INFINITY,
            lo[c] - 1.0,
            f32::MIN,
        ] {
            assert_eq!(bits(l.eval(at(x), TET)), at_lo, "channel {c} x = {x:e}");
        }
        for x in [f32::INFINITY, hi[c] + 1.0, f32::MAX] {
            assert_eq!(bits(l.eval(at(x), TET)), at_hi, "channel {c} x = {x:e}");
        }
    }
    // Nodes are exact: at a node the weights are 1 and three zeros.
    let l = nonsep_lut(5, Domain::UNIT);
    for k in 0..5u32 {
        let x = node_coord(0.0, 1.0, k, 5);
        let want = l.table()[(k + 5 * k + 25 * k) as usize];
        assert_eq!(bits(l.eval([x; 3], TET)), bits(want), "node {k}");
    }
}

// ---- the identity bound ------------------------------------------------------------------

/// The two maxima for one size class: the largest `|out - in|` as f32 bits, and the
/// largest difference in ULPs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Worst {
    abs_bits: u32,
    ulps: u32,
}

/// The identity table at `n` over `Domain::UNIT`, on the fixed input set: every node
/// coordinate on each axis, every cell midpoint on each axis (the other channels from the
/// generator), and 20,000 generator triples. The set is SPEC-016's.
fn identity_worst(n: u32) -> (Worst, [f32; 3]) {
    let l = Lut3d::identity(n as u16).unwrap();
    let mut rng = XorShift(0x5851_F42D_4C95_7F2D ^ u64::from(n));
    let mut inputs: Vec<[f32; 3]> = Vec::new();
    for a in 0..3 {
        for k in 0..n {
            let mut x = [rng.unit(), rng.unit(), rng.unit()];
            x[a] = node_coord(0.0, 1.0, k, n);
            inputs.push(x);
        }
        for k in 0..n - 1 {
            let mut x = [rng.unit(), rng.unit(), rng.unit()];
            x[a] = (k as f32 + 0.5) / (n - 1) as f32;
            inputs.push(x);
        }
    }
    for _ in 0..20_000 {
        inputs.push([rng.unit(), rng.unit(), rng.unit()]);
    }
    let mut worst = Worst {
        abs_bits: 0,
        ulps: 0,
    };
    let mut at = [0.0f32; 3];
    for x in inputs {
        let out = l.eval(black_box(x), TET);
        for c in 0..3 {
            let d = ((f64::from(out[c]) - f64::from(x[c])).abs() as f32).to_bits();
            let ulps = out[c].abs().to_bits().abs_diff(x[c].abs().to_bits());
            if d > worst.abs_bits {
                worst.abs_bits = d;
            }
            if ulps > worst.ulps {
                worst.ulps = ulps;
                at = x;
            }
        }
    }
    (worst, at)
}

/// N - 1 a power of two: 2, 3, 5, 9, 17, 33, 65, 129 (and 257, not measured).
fn is_pow2_class(n: u32) -> bool {
    (n - 1).is_power_of_two()
}

/// The measured identity bound over `Domain::UNIT`, on the input set of `identity_worst`,
/// for N from 2 to 65 and for 129 and 256, in the two size classes. Equality, not `<=`:
/// a change in either direction is a contract change to look at. No proof covers inputs
/// outside the set.
const IDENTITY_POW2: Worst = Worst {
    abs_bits: 0,
    ulps: 0,
};
const IDENTITY_OTHER: Worst = Worst {
    abs_bits: 0x3400_0000,
    ulps: 3,
};

#[test]
fn tetra_identity_bound_holds() {
    let mut sizes: Vec<u32> = (2..=65).collect();
    sizes.push(129);
    // The 256-point table is 200 MB: it is measured natively only.
    #[cfg(not(target_arch = "wasm32"))]
    sizes.push(256);
    let mut pow2 = Worst {
        abs_bits: 0,
        ulps: 0,
    };
    let mut other = pow2;
    for n in sizes {
        let (w, at) = identity_worst(n);
        eprintln!(
            "identity n={n}: max |out-in| {:e} (bits {:#010x}), {} ULP at {at:?}",
            f32::from_bits(w.abs_bits),
            w.abs_bits,
            w.ulps
        );
        let class = if is_pow2_class(n) {
            &mut pow2
        } else {
            &mut other
        };
        class.abs_bits = class.abs_bits.max(w.abs_bits);
        class.ulps = class.ulps.max(w.ulps);
    }
    assert_eq!(pow2, IDENTITY_POW2, "N - 1 a power of two");
    assert_eq!(other, IDENTITY_OTHER, "other sizes");
}

// ---- affine tables -------------------------------------------------------------------------

/// Dyadic coefficients, every row summing to at most 1, offset 0.
const DYADIC: [[f32; 3]; 3] = [[0.5, 0.25, 0.125], [0.125, 0.875, 0.0], [0.25, 0.0, 0.75]];

fn dyadic_affine(m: &[[f32; 3]; 3], x: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|r| m[r][0] * x[0] + m[r][1] * x[1] + m[r][2] * x[2])
}

#[test]
fn tetra_affine_dyadic_exact() {
    let mut rng = XorShift(0x2545_F491_4F6C_DD1D);
    let mut checked = 0usize;
    for n in [2u32, 3, 5, 17, 33, 65] {
        let l = Lut3d::bake(n as u16, Domain::UNIT, |x| dyadic_affine(&DYADIC, x)).unwrap();
        let mut inputs: Vec<[f32; 3]> = vec![[0.0; 3], [1.0; 3], [1.0, 0.0, 1.0]];
        for _ in 0..4_000 {
            // Multiples of 2^-10 in [0, 1].
            inputs.push([0, 1, 2].map(|_| (rng.next_u64() % 1025) as f32 / 1024.0));
        }
        for x in inputs {
            assert_eq!(
                bits(l.eval(black_box(x), TET)),
                bits(dyadic_affine(&DYADIC, x)),
                "n={n} x = {x:?}"
            );
            checked += 1;
        }
    }
    assert!(checked >= 20_000, "only {checked}");
}

/// The probe's matrix and offset (SPEC-016's).
const GENERAL: [[f64; 3]; 3] = [[0.7, 0.2, 0.1], [-0.15, 1.1, 0.05], [0.3, -0.4, 1.25]];
const OFFSET: [f64; 3] = [0.05, -0.1, 0.2];

fn general_affine(x: [f64; 3]) -> [f64; 3] {
    [0, 1, 2]
        .map(|r| GENERAL[r][0] * x[0] + GENERAL[r][1] * x[1] + GENERAL[r][2] * x[2] + OFFSET[r])
}

/// The largest `|eval - affine_f64|` over the fixed random set, as f32 bits, at N = 2, 17,
/// 33 and 65 (the table entries are the f64 affine of each node, rounded once to f32).
const AFFINE_BOUND_BITS: [u32; 4] = [0x3450_0000, 0x3473_3333, 0x3470_0000, 0x3469_999a];

#[test]
fn tetra_affine_bound_holds() {
    let mut got = [0u32; 4];
    for (slot, n) in got.iter_mut().zip([2u32, 17, 33, 65]) {
        let l = Lut3d::bake(n as u16, Domain::UNIT, |x| {
            general_affine(x.map(f64::from)).map(|v| v as f32)
        })
        .unwrap();
        let mut rng = XorShift(0x1B87_3593_CC9E_2D51);
        let mut worst = 0.0f64;
        for _ in 0..50_000 {
            let x = [rng.unit(), rng.unit(), rng.unit()];
            let out = l.eval(black_box(x), TET);
            let want = general_affine(x.map(f64::from));
            for c in 0..3 {
                let d = (f64::from(out[c]) - want[c]).abs();
                if d > worst {
                    worst = d;
                }
            }
        }
        eprintln!("affine n={n}: max error {worst:e}");
        *slot = (worst as f32).to_bits();
    }
    assert_eq!(got, AFFINE_BOUND_BITS);
}

// ---- the cross-platform digest -----------------------------------------------------------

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

/// The specials of each channel (crossed), then 10,000 random triples; with `grid`, also
/// every node triple and every cell-centre triple of the table. SPEC-016's set.
fn digest_inputs(dom: &Domain, n: u32, grid: bool, rng: &mut XorShift) -> Vec<[f32; 3]> {
    let mut v: Vec<[f32; 3]> = Vec::new();
    if grid {
        let node = |c: usize, k: u32| node_coord(dom.lo()[c], dom.hi()[c], k, n);
        let centre = |c: usize, k: u32| {
            let lo = dom.lo()[c];
            let hi = dom.hi()[c];
            lo + (hi - lo) * ((k as f32 + 0.5) / (n - 1) as f32)
        };
        for b in 0..n {
            for g in 0..n {
                for r in 0..n {
                    v.push([node(0, r), node(1, g), node(2, b)]);
                    if r + 1 < n && g + 1 < n && b + 1 < n {
                        v.push([centre(0, r), centre(1, g), centre(2, b)]);
                    }
                }
            }
        }
    }
    let (s0, s1, s2) = (specials(dom, 0), specials(dom, 1), specials(dom, 2));
    for j in 0..12 {
        v.push([s0[j], s1[(j + 5) % 12], s2[(j + 7) % 12]]);
        v.push([s0[j]; 3]);
    }
    for &r in &s0 {
        for &g in &s1 {
            for &b in &s2 {
                v.push([r, g, b]);
            }
        }
    }
    for _ in 0..10_000 {
        v.push([0, 1, 2].map(|c| {
            let lo = dom.lo()[c];
            let span = dom.hi()[c] - lo;
            lo + (rng.unit() * 1.5 - 0.25) * span
        }));
    }
    v
}

/// Tie and neutral inputs for a table whose three channels share one domain: two or three
/// equal channels, some at the ends of the domain, in the domain's own units.
fn tie_digest_inputs(dom: &Domain, rng: &mut XorShift) -> Vec<[f32; 3]> {
    let lo = dom.lo()[0];
    let span = dom.hi()[0] - lo;
    let mut v = Vec::new();
    for k in 0..300 {
        let t = match k % 6 {
            0 => lo,
            1 => dom.hi()[0],
            _ => lo + rng.unit() * span,
        };
        let u = lo + rng.unit() * span;
        v.push([t, t, t]);
        v.push([t, t, u]);
        v.push([u, t, t]);
        v.push([t, u, t]);
    }
    v.push([-0.0, -0.0, -0.0]);
    v.push([-0.0, 0.0, -0.0]);
    v
}

/// The pinned hash of every output bit pattern. One literal for every platform: a mismatch
/// anywhere is a contract failure, never a reason to pin a per-platform value.
const EVAL_TETRA_DIGEST: u64 = 0x8062_2DE1_C8E1_2D0A;

#[test]
fn eval_tetra_digest_is_pinned() {
    let mut rng = XorShift(0x6A09_E667_F3BC_C908);
    let mut hash = Fnv::new();
    let mut count = 0usize;

    let mut tables: Vec<(Lut3d, bool)> = Vec::new();
    for n in [2u32, 17, 33] {
        tables.push((Lut3d::identity(n as u16).unwrap(), n == 2));
    }
    for n in [5u32, 14] {
        tables.push((nonsep_lut(n, Domain::UNIT), true));
    }
    // Negative, above-1, subnormal and adjacent negative-zero entries.
    tables.push((
        Lut3d::from_table(
            2,
            domain([-0.125; 3], [1.25; 3]),
            vec![
                [-0.5, 1.5, -0.0],
                [-0.0, f32::from_bits(1), 3.0],
                [2.5, -2.0, f32::MIN_POSITIVE],
                [f32::from_bits(0x007F_FFFF), -0.0, -1e-30],
                [-0.0, -0.0, -0.0],
                [7.0, -9.0, 1e20],
                [-1e20, 0.333_333_34, -0.0],
                [1.0, 0.1, -0.5],
            ]
            .into_boxed_slice(),
        )
        .unwrap(),
        false,
    ));
    // Zeros of both signs in whole channels, so output zeros of both signs occur.
    tables.push((
        lut3(3, Domain::UNIT, |r, g, b| {
            [-0.0, 0.0, if (r + g + b) % 2 == 0 { -0.0 } else { 0.5 }]
        }),
        false,
    ));
    // One per-channel domain.
    tables.push((
        nonsep_lut(4, domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0])),
        false,
    ));
    // The signed table, with negative and `-0.0` entries.
    tables.push((signed_lut(5, Domain::UNIT), false));
    for (l, grid) in &tables {
        let n = u32::from(l.size());
        for x in digest_inputs(&l.domain(), n, *grid, &mut rng) {
            hash.push(l.eval(black_box(x), TET));
            count += 1;
        }
    }
    // Ties and the neutral axis, on the tables whose channels share a domain.
    for (l, _) in &tables {
        let d = l.domain();
        let shared = d.lo()[0] == d.lo()[1]
            && d.lo()[1] == d.lo()[2]
            && d.hi()[0] == d.hi()[1]
            && d.hi()[1] == d.hi()[2];
        if !shared {
            continue;
        }
        for x in tie_digest_inputs(&d, &mut rng) {
            hash.push(l.eval(black_box(x), TET));
            count += 1;
        }
    }
    // One shaped cube through `Cube::eval`.
    let main = nonsep_lut(5, Domain::UNIT);
    let cube = Cube::new(Body::Shaped {
        shaper: leaving_shaper(),
        lut: main.clone(),
    });
    for x in digest_inputs(&Domain::UNIT, 5, false, &mut rng) {
        hash.push(cube.eval(black_box(x), TET));
        count += 1;
    }
    assert!(count > 60_000, "only {count} inputs");
    assert_eq!(hash.0, EVAL_TETRA_DIGEST, "evaluation output bits changed");
}
