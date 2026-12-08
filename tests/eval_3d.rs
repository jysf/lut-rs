//! 3D evaluation (SPEC-016): `Lut3d::eval` and `Cube::eval` with `Interp::Trilinear`
//! under DEC-006.
//!
//! Every comparison is on bits (`to_bits()`), so `-0.0` against `0.0` and two NaNs cannot
//! hide. The reference below is written from DEC-006's text and the spec, not copied from
//! `src/` and not calling the library's steps. The digest test runs unchanged on x86_64,
//! aarch64 and wasm32 (CI) and holds one literal.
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
    reason = "test code over small, fixed-size inputs"
)]

use core::hint::black_box;
use lut_rs::{Body, Cube, Domain, Interp, Lut1d, Lut3d};

const TRI: Interp = Interp::Trilinear;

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

// ---- the reference, from DEC-006's text ---------------------------------------------

/// DEC-006, in its own words, for each axis: `t = (x - lo) / (hi - lo)` clamped to [0, 1]
/// with NaN to 0; `s = t * (N - 1)`; `i = min(s as u32, N - 2)`; `f = s - i`. Then each
/// linear step is `(a * (1 - f)) + (b * f)`: red first (four steps), then green (two), then
/// blue (one), the low corner first.
fn reference(table: &[[f32; 3]], n: usize, dom: &Domain, rgb: [f32; 3]) -> [f32; 3] {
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
    let step = |a: f32, b: f32, f: f32| {
        let left = a * (1.0 - f);
        let right = b * f;
        left + right
    };
    let v = |dr: usize, dg: usize, db: usize, c: usize| {
        table[(idx[0] + dr) + n * (idx[1] + dg) + n * n * (idx[2] + db)][c]
    };
    let mut out = [0.0f32; 3];
    for c in 0..3 {
        let c00 = step(v(0, 0, 0, c), v(1, 0, 0, c), frac[0]);
        let c10 = step(v(0, 1, 0, c), v(1, 1, 0, c), frac[0]);
        let c01 = step(v(0, 0, 1, c), v(1, 0, 1, c), frac[0]);
        let c11 = step(v(0, 1, 1, c), v(1, 1, 1, c), frac[0]);
        let c0 = step(c00, c10, frac[1]);
        let c1 = step(c01, c11, frac[1]);
        out[c] = step(c0, c1, frac[2]);
    }
    out
}

fn reference_lut(l: &Lut3d, rgb: [f32; 3]) -> [f32; 3] {
    reference(l.table(), usize::from(l.size()), &l.domain(), rgb)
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

// ---- exact cases ----------------------------------------------------------------------

/// Index of the node a mapped coordinate is exactly on, through the contract's own steps,
/// or `None` when `s` is not an integer.
fn node_index(x: f32, lo: f32, hi: f32, n: u32) -> Option<usize> {
    let t = (x - lo) / (hi - lo);
    let s = t * ((n - 1) as f32);
    let k = s as u32;
    (k as f32 == s).then_some(k as usize)
}

#[test]
fn exact_nodes() {
    for n in [2u32, 3, 5, 17, 33, 65] {
        let tables = [
            ("identity", Lut3d::identity(n as u16).unwrap()),
            ("non-separable", nonsep_lut(n, Domain::UNIT)),
        ];
        let nodes: Vec<f32> = (0..n).map(|k| node_coord(0.0, 1.0, k, n)).collect();
        for (name, l) in &tables {
            let mut compared = 0u64;
            for kb in 0..n as usize {
                for kg in 0..n as usize {
                    for kr in 0..n as usize {
                        let x = [nodes[kr], nodes[kg], nodes[kb]];
                        let at = [
                            node_index(x[0], 0.0, 1.0, n),
                            node_index(x[1], 0.0, 1.0, n),
                            node_index(x[2], 0.0, 1.0, n),
                        ];
                        let (Some(r), Some(g), Some(b)) = (at[0], at[1], at[2]) else {
                            continue;
                        };
                        let want = l.table()[r + n as usize * g + (n * n) as usize * b];
                        assert_eq!(
                            bits(l.eval(black_box(x), TRI)),
                            bits(want),
                            "{name} n={n} node ({kr}, {kg}, {kb})"
                        );
                        compared += 1;
                    }
                }
            }
            // Every size listed has N - 1 a power of two, so every node triple is exact.
            assert_eq!(compared, u64::from(n).pow(3), "{name} n={n}");
        }
    }
}

#[test]
fn top_of_domain() {
    let tables = [
        Lut3d::identity(5).unwrap(),
        nonsep_lut(5, Domain::UNIT),
        nonsep_lut(5, domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0])),
    ];
    for l in &tables {
        let n = usize::from(l.size());
        let hi = l.domain().hi();
        let lo = l.domain().lo();
        // `rgb = hi` is the last entry.
        assert_eq!(bits(l.eval(hi, TRI)), bits(l.table()[n * n * n - 1]));
        // `rgb = lo` is the first.
        assert_eq!(bits(l.eval(lo, TRI)), bits(l.table()[0]));
        // One channel at `hi`, the others on interior nodes: the last cell with that
        // channel's f = 1, so the entry with that index at its top.
        for c in 0..3 {
            let mut x = [0.0f32; 3];
            let mut at = [0usize; 3];
            for a in 0..3 {
                at[a] = 1 + a; // interior nodes 1, 2, 3 (every table here has n >= 4)
                x[a] = node_coord(lo[a], hi[a], at[a] as u32, n as u32);
            }
            x[c] = hi[c];
            at[c] = n - 1;
            let want = l.table()[at[0] + n * at[1] + n * n * at[2]];
            assert_eq!(bits(l.eval(x, TRI)), bits(want), "n={n} channel {c} at hi");
        }
    }
    // A non-node input with one channel at `hi`: the last cell, f = 1 on that axis,
    // agreeing with the reference.
    let l = nonsep_lut(5, Domain::UNIT);
    for c in 0..3 {
        let mut x = [0.3f32, 0.55, 0.8];
        x[c] = 1.0;
        assert_eq!(
            bits(l.eval(x, TRI)),
            bits(reference_lut(&l, x)),
            "channel {c}"
        );
    }
}

/// One cell of an N = 2 unit table: the corner values `c[dr + 2*dg + 4*db]`, the same in
/// all three channels, and the input equal to the fractions (at N = 2 the fraction is the
/// input). The expected bits are the contract's order (red, green, blue). Each of the other
/// five axis orders gives different bits on every case: found by search, and checked here
/// so a case that stops discriminating is noticed.
const ORDER_CASES: [([u32; 8], [u32; 3], u32); 3] = [
    (
        [
            0x3f1e_5d2c,
            0x3f65_afe0,
            0x3deb_dea8,
            0x3f6e_6b6a,
            0x3e8f_cfce,
            0x3f52_edb8,
            0x3eb9_1cea,
            0x3d67_7290,
        ],
        [0x3f03_ed43, 0x3e08_6a30, 0x3f26_08d3],
        0x3f17_1383,
    ),
    (
        [
            0x3eed_41e8,
            0x3ec0_8f7a,
            0x3eaf_36cc,
            0x3f20_0966,
            0x3f2d_cc99,
            0x3f67_b378,
            0x3d00_16b0,
            0x3f0e_f10a,
        ],
        [0x3ea4_a512, 0x3f30_b492, 0x3e35_eca4],
        0x3ed8_73ce,
    ),
    (
        [
            0x3f14_09f7,
            0x3eea_f856,
            0x3f5a_3683,
            0x3f27_d168,
            0x3f35_96a1,
            0x3f36_6df9,
            0x3e9d_f2e2,
            0x3f39_4afd,
        ],
        [0x3e23_2cc4, 0x3d3d_8210, 0x3f73_4ff4],
        0x3f30_3135,
    ),
];

/// The same seven linear steps reduced along `order` (a permutation of the axes 0, 1, 2),
/// always with the low corner first. `order = [0, 1, 2]` is the contract.
fn reduce(c: [f32; 8], f: [f32; 3], order: [usize; 3]) -> f32 {
    let step = |a: f32, b: f32, f: f32| (a * (1.0 - f)) + (b * f);
    let mut cur: Vec<f32> = c.to_vec();
    let mut axes = vec![0usize, 1, 2];
    for a in order {
        let pos = axes.iter().position(|&x| x == a).unwrap();
        let mut next = Vec::new();
        for i in 0..cur.len() {
            if i & (1 << pos) == 0 {
                next.push(step(cur[i], cur[i | (1 << pos)], f[a]));
            }
        }
        cur = next;
        axes.remove(pos);
    }
    cur[0]
}

#[test]
fn order_and_pairing() {
    let others = [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    for (case, (corners, frac, want)) in ORDER_CASES.iter().enumerate() {
        let c = corners.map(f32::from_bits);
        let f = frac.map(f32::from_bits);
        // The case discriminates: the contract's order gives `want`, every other order
        // (green or blue first, or green and blue swapped after red) gives other bits.
        assert_eq!(reduce(c, f, [0, 1, 2]).to_bits(), *want, "case {case}");
        for order in others {
            assert_ne!(
                reduce(c, f, order).to_bits(),
                *want,
                "case {case}: order {order:?} no longer discriminates"
            );
        }
        // The library gives `want` in every output channel.
        let l = lut3(2, Domain::UNIT, |r, g, b| {
            let v = c[(r + 2 * g + 4 * b) as usize];
            [v, v, v]
        });
        assert_eq!(bits(l.eval(f, TRI)), [*want; 3], "case {case}");
    }
}

#[test]
fn corner_index() {
    // N = 5: s = (1.5, 2.5, 3.5) is the centre of cell (1, 2, 3) and every operation is
    // exact. Each entry encodes its own indices.
    let n = 5u32;
    let x = [0.375f32, 0.625, 0.875];
    // Three channels, one per axis index: the average of the eight corners is the cell
    // centre in index space.
    let by_axis = lut3(n, Domain::UNIT, |r, g, b| [r as f32, g as f32, b as f32]);
    assert_eq!(bits(by_axis.eval(x, TRI)), bits([1.5, 2.5, 3.5]));
    // One distinct code per entry: r + 5g + 25b. The exact average of the eight corners
    // (1.5 + 5 * 2.5 + 25 * 3.5 = 101.5) fails if any stride or any `+ 1` is wrong.
    let coded = lut3(n, Domain::UNIT, |r, g, b| {
        let code = (r + 5 * g + 25 * b) as f32;
        [code, code, code]
    });
    assert_eq!(bits(coded.eval(x, TRI)), [101.5f32.to_bits(); 3]);
    // And at other cells, with f = 0.5 on every axis.
    for (cr, cg, cb) in [(0u32, 0, 0), (3, 0, 1), (0, 3, 2), (2, 1, 3), (3, 3, 3)] {
        let at = |k: u32| (k as f32 + 0.5) / 4.0;
        let want = (cr as f32 + 0.5) + 5.0 * (cg as f32 + 0.5) + 25.0 * (cb as f32 + 0.5);
        assert_eq!(
            bits(coded.eval([at(cr), at(cg), at(cb)], TRI)),
            [want.to_bits(); 3],
            "cell ({cr}, {cg}, {cb})"
        );
    }
    // The weights are not symmetric: a distinct f per axis, again exact and hand-computed
    // as a sum of 2^k times the product of the axis weights.
    // fr = 0.5, fg = 0.25, fb = 0.75, corner k = dr + 2 dg + 4 db holds 2^k.
    let powers = lut3(2, Domain::UNIT, |r, g, b| {
        let v = (1u32 << (r + 2 * g + 4 * b)) as f32;
        [v, v, v]
    });
    assert_eq!(
        bits(powers.eval([0.5, 0.25, 0.75], TRI)),
        [32.156_25f32.to_bits(); 3]
    );
}

#[test]
fn out_of_domain_and_specials() {
    let doms = [Domain::UNIT, domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0])];
    for dom in doms {
        let l = nonsep_lut(5, dom);
        let lo = dom.lo();
        let hi = dom.hi();
        // An interior input that is on no node.
        let base = [0, 1, 2].map(|c| lo[c] + (hi[c] - lo[c]) * [0.3f32, 0.55, 0.8][c]);
        for c in 0..3 {
            let low_side = [
                f32::NAN,
                -f32::NAN,
                f32::NEG_INFINITY,
                lo[c] - 1.0,
                f32::MIN,
            ];
            let high_side = [f32::INFINITY, hi[c] + 1.0, f32::MAX];
            let at = |x: f32| {
                let mut v = base;
                v[c] = x;
                v
            };
            let at_lo = bits(l.eval(at(lo[c]), TRI));
            let at_hi = bits(l.eval(at(hi[c]), TRI));
            assert_ne!(at_lo, at_hi, "channel {c}: the test would be vacuous");
            for x in low_side {
                assert_eq!(bits(l.eval(at(x), TRI)), at_lo, "channel {c} x = {x:e}");
            }
            for x in high_side {
                assert_eq!(bits(l.eval(at(x), TRI)), at_hi, "channel {c} x = {x:e}");
            }
            // Several channels at once.
            let all_bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
            let want = l.eval([lo[0], hi[1], lo[2]], TRI);
            assert_eq!(bits(l.eval(all_bad, TRI)), bits(want));
        }
    }
}

#[test]
fn per_channel_domains() {
    // lo = [0, -1, 10], hi = [1, 1, 20], N = 5: each axis has its own cell. The inputs are
    // the cell centres of cell (1, 2, 3), so the result is the same exact average as in
    // `corner_index`.
    let dom = domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]);
    let coded = lut3(5, dom, |r, g, b| {
        let code = (r + 5 * g + 25 * b) as f32;
        [code, code, code]
    });
    let x = [0.375f32, 0.25, 18.75];
    assert_eq!(bits(coded.eval(x, TRI)), [101.5f32.to_bits(); 3]);
    // Each axis alone: moving one channel to another cell moves only that axis.
    assert_eq!(
        bits(coded.eval([0.875, 0.25, 18.75], TRI)),
        [(3.5f32 + 12.5 + 87.5).to_bits(); 3]
    );
    assert_eq!(
        bits(coded.eval([0.375, 0.75, 18.75], TRI)),
        [(1.5f32 + 5.0 * 3.5 + 87.5).to_bits(); 3]
    );
    assert_eq!(
        bits(coded.eval([0.375, 0.25, 13.75], TRI)),
        [(1.5f32 + 12.5 + 25.0 * 1.5).to_bits(); 3]
    );
    // The same, with a table that is not dyadic, against the reference.
    let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
    let l = random_lut(5, dom, &mut rng);
    for _ in 0..2_000 {
        let x = [
            rng.unit() * 1.5 - 0.25,
            rng.unit() * 3.0 - 1.5,
            rng.unit() * 15.0 + 5.0,
        ];
        assert_eq!(bits(l.eval(x, TRI)), bits(reference_lut(&l, x)));
    }
}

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

#[test]
fn shaper_then_main() {
    let shaper = leaving_shaper();
    let main = nonsep_lut(5, Domain::UNIT);
    let cube = Cube::new(Body::Shaped {
        shaper: shaper.clone(),
        lut: main.clone(),
    });
    let mut rng = XorShift(0x243F_6A88_85A3_08D3);
    let inputs = input_set(&Domain::UNIT, &mut rng, 3_000, 1_000);
    let mut differs_swapped = 0;
    let mut differs_skipped = 0;
    let mut differs_unit_clamp = 0;
    for x in inputs {
        let want = main.eval(shaper.eval(x), TRI);
        assert_eq!(bits(cube.eval(x, TRI)), bits(want), "x = {x:?}");
        // The nearest wrong behaviours give other bits somewhere on this set.
        if bits(shaper.eval(main.eval(x, TRI))) != bits(want) {
            differs_swapped += 1;
        }
        if bits(main.eval(x, TRI)) != bits(want) {
            differs_skipped += 1;
        }
        let clamped = shaper.eval(x).map(|v| v.clamp(0.0, 1.0));
        if bits(main.eval(clamped, TRI)) != bits(want) {
            differs_unit_clamp += 1;
        }
    }
    assert!(differs_swapped > 1_000, "swapped order: {differs_swapped}");
    assert!(differs_skipped > 1_000, "skipped shaper: {differs_skipped}");
    // Clamping the shaper's output to [0, 1] is the same as the 3D clamp on a unit domain
    // (a difference only in the sign of a zero); the shaper's output domain matters on a
    // 3D table with another domain, below.
    assert_eq!(differs_unit_clamp, 0);

    // Hand case: the shaper's outputs for node 4 are (1.5, 0.625, -1.0) and for node 0
    // are (-0.5, 1.5, 0.25); the 3D table sees (hi, 0.625, lo) and (lo, hi, 0.25).
    let at4 = cube.eval([1.0, 1.0, 1.0], TRI);
    assert_eq!(bits(at4), bits(main.eval([1.0, 0.625, 0.0], TRI)));
    let at0 = cube.eval([0.0, 0.0, 0.0], TRI);
    assert_eq!(bits(at0), bits(main.eval([0.0, 1.0, 0.25], TRI)));

    // A 3D domain other than [0, 1]: the shaper's output is clamped to the 3D domain.
    let wide = nonsep_lut(5, domain([-0.125; 3], [1.25; 3]));
    let wide_cube = Cube::new(Body::Shaped {
        shaper: shaper.clone(),
        lut: wide.clone(),
    });
    let mut unit_clamp_differs = 0;
    let mut rng = XorShift(0x1319_8A2E_0370_7344);
    for x in input_set(&Domain::UNIT, &mut rng, 3_000, 0) {
        let want = wide.eval(shaper.eval(x), TRI);
        assert_eq!(bits(wide_cube.eval(x, TRI)), bits(want));
        let clamped = shaper.eval(x).map(|v| v.clamp(0.0, 1.0));
        if bits(wide.eval(clamped, TRI)) != bits(want) {
            unit_clamp_differs += 1;
        }
    }
    assert!(unit_clamp_differs > 100, "{unit_clamp_differs}");
}

#[test]
fn cube_d1_is_lut1d() {
    let l = leaving_shaper();
    let cube = Cube::new(Body::D1(l.clone()));
    let mut rng = XorShift(0xA409_3822_299F_31D0);
    let mut inputs = input_set(&Domain::UNIT, &mut rng, 3_000, 1_000);
    inputs.push([0.5, 0.5, 0.5]);
    for x in inputs {
        assert_eq!(bits(cube.eval(x, TRI)), bits(l.eval(x)), "x = {x:?}");
    }
    // A pinned value, so an ignored body is not a pass by accident: node 1 of the table.
    assert_eq!(bits(cube.eval([0.25; 3], TRI)), bits([0.25, 0.75, -0.25]));
    // The plain 3D body is the same function as the table.
    let main = nonsep_lut(4, Domain::UNIT);
    let cube3 = Cube::new(Body::D3(main.clone()));
    for x in [[0.1f32, 0.7, 0.4], [f32::NAN, 2.0, -0.0], [1.0; 3]] {
        assert_eq!(bits(cube3.eval(x, TRI)), bits(main.eval(x, TRI)));
    }
}

#[test]
fn negative_zero_tables() {
    // A table whose every entry is `-0.0` in a channel evaluates to `-0.0` there (two
    // negative zero products sum to a negative zero); a `+0.0` table gives `+0.0`. The
    // sign of a zero is part of the contract.
    let l = lut3(2, Domain::UNIT, |r, g, b| {
        [-0.0, 0.0, if (r + g + b) % 2 == 0 { -0.0 } else { 0.5 }]
    });
    for x in [
        [0.0f32; 3],
        [1.0; 3],
        [0.5; 3],
        [0.25, 0.5, 0.75],
        [f32::NAN; 3],
    ] {
        let out = l.eval(x, TRI);
        assert_eq!(out[0].to_bits(), 0x8000_0000, "x = {x:?}");
        assert_eq!(out[1].to_bits(), 0, "x = {x:?}");
        assert_eq!(bits(out), bits(reference_lut(&l, x)), "x = {x:?}");
    }
    // At a node of the mixed channel whose entry is `-0.0` and whose neighbours are not,
    // the zero products are positive: `-0.0 + +0.0` is `+0.0`.
    assert_eq!(l.eval([0.0; 3], TRI)[2].to_bits(), 0);
}

#[test]
fn matches_reference() {
    let mut rng = XorShift(0xDEAD_BEEF_CAFE_F00D);
    let mut count = 0usize;
    for n in [2u32, 3, 4, 17, 33] {
        for dom in domains() {
            let l = random_lut(n, dom, &mut rng);
            for x in input_set(&dom, &mut rng, 5_000, 1_000) {
                assert_eq!(
                    bits(l.eval(black_box(x), TRI)),
                    bits(reference_lut(&l, x)),
                    "n={n} domain {:?} x = {x:?}",
                    (dom.lo(), dom.hi())
                );
                count += 1;
            }
            // Values just inside and just outside each bound, per channel.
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
                    assert_eq!(bits(l.eval(v, TRI)), bits(reference_lut(&l, v)));
                    count += 1;
                }
            }
        }
    }
    assert!(count >= 100_000, "only {count} inputs");
}

// ---- the identity bound ------------------------------------------------------------------

/// The two maxima for one size class: the largest `|out - in|` as f32 bits, and the
/// largest difference in ULPs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Worst {
    abs_bits: u32,
    ulps: u32,
}

/// The identity table at `n` over `Domain::UNIT`, on the fixed input set of the spec:
/// every node coordinate on each axis, every cell midpoint on each axis (the other
/// channels from the generator), and 20,000 generator triples.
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
        let out = l.eval(black_box(x), TRI);
        for c in 0..3 {
            // The difference of two nearby f32 values is exact in f64, and exact again
            // in f32 here (Sterbenz), so the bits are the measurement.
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
/// for N from 2 to 65 and for 129 and 256: the largest `|out - in|` (f32 bits) and the
/// largest ULP difference, for the sizes where N - 1 is a power of two and for the others.
/// Equality, not `<=`: a change in either direction is a contract change to look at. No
/// proof covers inputs outside the set.
const IDENTITY_POW2: Worst = Worst {
    abs_bits: 0x3380_0000,
    ulps: 1,
};
const IDENTITY_OTHER: Worst = Worst {
    abs_bits: 0x3440_0000,
    ulps: 4,
};

#[test]
fn identity_bound_holds() {
    let mut sizes: Vec<u32> = (2..=65).collect();
    sizes.push(129);
    // The 256-point table is 200 MB: it is measured natively only. It sets neither
    // maximum, which the native run proves by equality with the constants.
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
fn affine_dyadic_exact() {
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
                bits(l.eval(black_box(x), TRI)),
                bits(dyadic_affine(&DYADIC, x)),
                "n={n} x = {x:?}"
            );
            checked += 1;
        }
    }
    assert!(checked >= 20_000, "only {checked}");
}

/// The probe's matrix and offset.
const GENERAL: [[f64; 3]; 3] = [[0.7, 0.2, 0.1], [-0.15, 1.1, 0.05], [0.3, -0.4, 1.25]];
const OFFSET: [f64; 3] = [0.05, -0.1, 0.2];

fn general_affine(x: [f64; 3]) -> [f64; 3] {
    [0, 1, 2]
        .map(|r| GENERAL[r][0] * x[0] + GENERAL[r][1] * x[1] + GENERAL[r][2] * x[2] + OFFSET[r])
}

/// The largest `|eval - affine_f64|` over the fixed random set, as f32 bits, at N = 2, 17,
/// 33 and 65 (the table entries are the f64 affine of each node, rounded once to f32). The
/// bound for non-dyadic affine tables; the exact subset is `affine_dyadic_exact`.
const AFFINE_BOUND_BITS: [u32; 4] = [0x348e_6666, 0x3498_0000, 0x3486_6666, 0x3496_6666];

#[test]
fn affine_bound_holds() {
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
            let out = l.eval(black_box(x), TRI);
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
/// every node triple and every cell-centre triple of the table.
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

/// The pinned hash of every output bit pattern. One literal for every platform: a mismatch
/// anywhere is a contract failure, never a reason to pin a per-platform value.
const EVAL_3D_DIGEST: u64 = 0x27BB_2836_2328_0340;

#[test]
fn eval_3d_digest_is_pinned() {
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
    for (l, grid) in &tables {
        let n = u32::from(l.size());
        for x in digest_inputs(&l.domain(), n, *grid, &mut rng) {
            hash.push(l.eval(black_box(x), TRI));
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
        hash.push(cube.eval(black_box(x), TRI));
        count += 1;
    }
    assert!(count > 60_000, "only {count} inputs");
    assert_eq!(hash.0, EVAL_3D_DIGEST, "evaluation output bits changed");
}
