//! `compose` (SPEC-032): every entry is sequential evaluation at its node, the size errors, the
//! first non-finite entry, the measured difference from sequential application on the corpus
//! pairs (pinned for a stated sample), and one cross-platform digest.
//!
//! Every comparison of table entries is on bits (`to_bits()`), so `-0.0` against `0.0` cannot
//! hide. T1, T2, T3 and T5 read no file, so they run under wasm32 too; T4 reads the corpus and is
//! skipped there.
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

use lut_rs::{Body, Cube, Domain, Interp, Lut1d, Lut3d, SizeError, TableError, compose};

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

    /// A float in [-0.25, 1.25).
    fn wide(&mut self) -> f32 {
        self.unit() * 1.5 - 0.25
    }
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

fn random_entries(rng: &mut XorShift, count: usize) -> Box<[[f32; 3]]> {
    (0..count)
        .map(|_| [rng.wide(), rng.wide(), rng.wide()])
        .collect()
}

fn lut3d(rng: &mut XorShift, size: u16, dom: Domain) -> Lut3d {
    let n = usize::from(size);
    Lut3d::from_table(size, dom, random_entries(rng, n * n * n)).unwrap()
}

/// The four built cubes of the spec, drawn from one generator in the order A, B, C, S (shaper,
/// then table). Each is `(name, cube, expected input domain)`; the expected domain is written
/// here per body, not read back from the cube.
fn built() -> Vec<(&'static str, Cube, Domain)> {
    let mut rng = XorShift(0x5EED_C032);
    let dom_a = Domain::new([-0.5, -0.25, 0.0], [1.5, 2.0, 1.0]).unwrap();
    let a = Cube::new(Body::D3(lut3d(&mut rng, 5, dom_a)));
    // 14 is the size where bake-of-eval moves entries (SPEC-031 probe 1).
    let b = Cube::new(Body::D3(lut3d(&mut rng, 14, Domain::UNIT)));
    let dom_c = Domain::new([-0.25; 3], [1.25; 3]).unwrap();
    let c = Cube::new(Body::D1(
        Lut1d::from_table(9, dom_c, random_entries(&mut rng, 9)).unwrap(),
    ));
    let dom_shaper = Domain::new([0.0; 3], [4.0; 3]).unwrap();
    let shaper_values: Box<[[f32; 3]]> = (0..7)
        .map(|_| [rng.unit(), rng.unit(), rng.unit()])
        .collect();
    let shaper = Lut1d::from_table(7, dom_shaper, shaper_values).unwrap();
    let lut = lut3d(&mut rng, 5, Domain::UNIT);
    let s = Cube::new(Body::Shaped { shaper, lut });
    vec![
        ("A", a, dom_a),
        ("B", b, Domain::UNIT),
        ("C", c, dom_c),
        // The shaper's domain, not the 3D table's.
        ("S", s, dom_shaper),
    ]
}

// ---- T1: every entry is sequential evaluation at its node ------------------------------------

#[test]
fn compose_entries_are_sequential_eval_at_nodes() {
    let cubes = built();
    let mut pairs = 0_usize;
    for (name_x, x, dom_x) in &cubes {
        for (name_y, y, _) in &cubes {
            pairs += 1;
            for m in [2_u16, 9, 14, 17] {
                for interp in INTERPS {
                    let out = compose(x, y, m, interp).unwrap();
                    let label = format!("({name_x}, {name_y}) size {m} {interp:?}");
                    assert_eq!(out.size(), m, "{label}");
                    assert_eq!(out.domain(), *dom_x, "{label}: domain");
                    assert_eq!(out.table().len(), usize::from(m).pow(3), "{label}");
                    for (i, entry) in out.table().iter().enumerate() {
                        let at = node_of_index(dom_x, usize::from(m), i);
                        let want = y.eval(x.eval(at, interp), interp);
                        assert_eq!(bits(*entry), bits(want), "{label}: entry {i} at {at:?}");
                    }
                }
            }
        }
    }
    assert_eq!(pairs, 16);
}

// ---- T2: size errors -------------------------------------------------------------------------

/// The pair of probe 6: the identity `Lut1d` of size 2, then a size-2 3D table of `f32::MAX`.
fn max_pair() -> (Cube, Cube) {
    let first = Cube::new(Body::D1(Lut1d::identity(2).unwrap()));
    let entries = vec![[f32::MAX; 3]; 8];
    let lut = Lut3d::from_table(2, Domain::UNIT, entries.into_boxed_slice()).unwrap();
    (first, Cube::new(Body::D3(lut)))
}

#[test]
fn compose_size_out_of_range() {
    let cubes = built();
    let get = |name: &str| cubes.iter().find(|c| c.0 == name).unwrap().1.clone();
    let (t3_first, t3_then) = max_pair();
    let pairs = [
        (get("A"), get("B")),
        (get("C"), get("S")),
        (get("S"), get("A")),
        (t3_first, t3_then),
    ];
    for (x, y) in &pairs {
        for size in [0_u16, 1, 257, 65_535] {
            for interp in INTERPS {
                assert_eq!(
                    compose(x, y, size, interp),
                    Err(TableError::Size(SizeError::OutOfRange {
                        size: u32::from(size),
                        min: 2,
                        max: 256,
                    })),
                    "size {size} {interp:?}"
                );
            }
        }
    }
}

/// The largest accepted size, 256 (16,777,216 entries), is composed, not only refused above it:
/// the identity `Lut1d` of size 2, then the identity 3D table of size 2, the cheapest pair. Only
/// tetrahedral is run: in a debug build both interpolations took about 29 s together and
/// tetrahedral alone about 9 s, and the size check does not depend on the interpolation.
#[test]
fn compose_size_256_is_accepted() {
    let first = Cube::new(Body::D1(Lut1d::identity(2).unwrap()));
    let then = Cube::new(Body::D3(Lut3d::identity(2).unwrap()));
    let out = compose(&first, &then, 256, TET).unwrap();
    assert_eq!(out.size(), 256);
    assert_eq!(out.domain(), Domain::UNIT);
    assert_eq!(out.table().len(), 256 * 256 * 256);
    assert!(out.table().iter().flatten().all(|v| v.is_finite()));
}

// ---- T3: the first non-finite entry ----------------------------------------------------------

#[test]
fn compose_non_finite_reports_first_entry() {
    let (first, then) = max_pair();

    // The first node, in table order, whose sequential tetrahedral value is non-finite: the pin
    // below cannot go stale without this scan showing it.
    let found = (0..11_usize.pow(3)).find_map(|i| {
        let at = node_of_index(&Domain::UNIT, 11, i);
        let v = then.eval(first.eval(at, TET), TET);
        v.iter().position(|c| !c.is_finite()).map(|c| (i, c as u8))
    });
    assert_eq!(found, Some((13, 0)));

    assert_eq!(
        compose(&first, &then, 11, TET),
        Err(TableError::NonFinite {
            index: 13,
            channel: 0
        })
    );
    let ok = compose(&first, &then, 11, TRI).unwrap();
    assert_eq!(ok.size(), 11);
    assert!(ok.table().iter().flatten().all(|v| v.is_finite()));
}

// ---- T4: the measured difference -------------------------------------------------------------

/// One pinned case: the two corpus files, whether the box's top is cut to `[1, 1, 1]`, and the
/// `f32` bits of `e_max` per size (17, 33, 65), each as (trilinear, tetrahedral).
#[cfg(not(target_arch = "wasm32"))]
struct Case {
    first: &'static str,
    then: &'static str,
    top_is_one: bool,
    pins: [(u32, u32); 3],
}

#[cfg(not(target_arch = "wasm32"))]
const CASES: [Case; 6] = [
    Case {
        first: "tier2/iridas_acescg_to_srgb_17",
        then: "tier2/iridas_srgb_to_g22_17",
        top_is_one: false,
        pins: [
            (0x3e40_19d1, 0x3e3a_1b27),
            (0x3e0c_1332, 0x3e0a_d416),
            (0x3da2_ca0e, 0x3d91_de52),
        ],
    },
    Case {
        first: "tier2/resolve_1d_srgb_to_g22_17",
        then: "tier1/gamma2_17",
        top_is_one: false,
        pins: [
            (0x3b21_2ddc, 0x3b21_2dd9),
            (0x3aae_0974, 0x3aae_0972),
            (0x3a0f_7ad8, 0x3a0f_7adc),
        ],
    },
    Case {
        first: "tier1/gamma2_17",
        then: "tier2/resolve_1d_srgb_to_g22_17",
        top_is_one: false,
        pins: [
            (0x3993_8400, 0x3993_8400),
            (0x38fc_e800, 0x38fc_e800),
            (0x389d_f800, 0x389d_f800),
        ],
    },
    Case {
        first: "tier3/gyroflow_legal_to_full",
        then: "tier2/resolve_3d_acescg_to_srgb_17",
        top_is_one: false,
        pins: [
            (0x3ea4_5d27, 0x3e85_2bca),
            (0x3e20_1bba, 0x3dff_6087),
            (0x3d8c_b9d5, 0x3d76_de3c),
        ],
    },
    Case {
        first: "tier2/resolve_shaper_3d_17",
        then: "tier1/identity_2",
        top_is_one: false,
        pins: [
            (0x3f5d_96b9, 0x3f6a_3888),
            (0x3f77_5d80, 0x3f61_f0d0),
            (0x3f6e_bb00, 0x3f5f_37f8),
        ],
    },
    Case {
        first: "tier2/resolve_shaper_3d_17",
        then: "tier1/identity_2",
        top_is_one: true,
        pins: [
            (0x3f75_1121, 0x3f75_1121),
            (0x3f6a_2242, 0x3f6a_2242),
            (0x3f54_4485, 0x3f54_4485),
        ],
    },
];

#[cfg(not(target_arch = "wasm32"))]
fn read_corpus(name: &str) -> Cube {
    use lut_rs::{ParseOptions, parse};
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("corpus")
        .join(format!("{name}.cube"));
    let bytes = std::fs::read(&path).unwrap();
    parse(&bytes, &ParseOptions::default()).unwrap().cube
}

/// The domain a cube's input is read over: the shaper's for a shaped body.
#[cfg(not(target_arch = "wasm32"))]
fn input_domain(cube: &Cube) -> Domain {
    match &cube.body {
        Body::D1(lut) => lut.domain(),
        Body::D3(lut) => lut.domain(),
        Body::Shaped { shaper, .. } => shaper.domain(),
    }
}

/// The sample of the box `[lo, hi]`: a grid of 41 points per axis (red fastest), then 20,000
/// points from `XorShift(0x5EED_0032)`, three `unit()` calls each in r, g, b order.
#[cfg(not(target_arch = "wasm32"))]
fn sample(lo: [f32; 3], hi: [f32; 3]) -> Vec<[f32; 3]> {
    let at = |u: [f32; 3]| {
        [
            lo[0] + (hi[0] - lo[0]) * u[0],
            lo[1] + (hi[1] - lo[1]) * u[1],
            lo[2] + (hi[2] - lo[2]) * u[2],
        ]
    };
    let mut points = Vec::with_capacity(41 * 41 * 41 + 20_000);
    for kb in 0..41 {
        for kg in 0..41 {
            for kr in 0..41 {
                let u = |k: usize| k as f32 / 40.0;
                points.push(at([u(kr), u(kg), u(kb)]));
            }
        }
    }
    let mut rng = XorShift(0x5EED_0032);
    for _ in 0..20_000 {
        let (r, g, b) = (rng.unit(), rng.unit(), rng.unit());
        points.push(at([r, g, b]));
    }
    points
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn compose_measured_difference() {
    for case in &CASES {
        let first = read_corpus(case.first);
        let then = read_corpus(case.then);
        let dom = input_domain(&first);
        let hi = if case.top_is_one { [1.0; 3] } else { dom.hi() };
        let points = sample(dom.lo(), hi);
        for (size, pins) in [17_u16, 33, 65].into_iter().zip(case.pins) {
            for (interp, pin) in INTERPS.into_iter().zip([pins.0, pins.1]) {
                let table = compose(&first, &then, size, interp).unwrap();
                let mut e_max = 0.0_f32;
                for p in &points {
                    let a = table.eval(*p, interp);
                    let s = then.eval(first.eval(*p, interp), interp);
                    for c in 0..3 {
                        e_max = e_max.max((a[c] - s[c]).abs() / s[c].abs().max(1.0));
                    }
                }
                println!(
                    "T4 {} then {}{} size {size} {interp:?}: e_max = {e_max:e} ({:#010x})",
                    case.first,
                    case.then,
                    if case.top_is_one { " [lo, 1]" } else { "" },
                    e_max.to_bits()
                );
                assert_eq!(
                    e_max.to_bits(),
                    pin,
                    "{} then {} size {size} {interp:?}",
                    case.first,
                    case.then
                );
            }
        }
    }
}

// ---- T5: the cross-platform digest -----------------------------------------------------------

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

/// The pinned hash of every composed entry below. One literal for every platform: a mismatch
/// anywhere is a contract failure, never a reason to pin a per-platform value.
const COMPOSE_DIGEST: u64 = 0xBCAD_AA9B_36E2_F420;

#[test]
fn compose_digest() {
    let cubes = built();
    let get = |name: &str| &cubes.iter().find(|c| c.0 == name).unwrap().1;
    let mut hash = Fnv::new();
    for (x, y) in [("A", "B"), ("B", "C"), ("C", "S"), ("S", "A")] {
        for m in [2_u16, 9, 17] {
            for interp in INTERPS {
                hash.push(&compose(get(x), get(y), m, interp).unwrap());
            }
        }
    }
    println!("T5 digest = {:#018X}", hash.0);
    assert_eq!(hash.0, COMPOSE_DIGEST);
}
