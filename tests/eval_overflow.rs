//! The finiteness limit of evaluation (PATCH-004, `docs/api-contract.md` "Evaluation"). A table
//! whose entries are all at most `1e37` in magnitude, the reader's limit, evaluates to a finite
//! output for every input and both interpolations. A built table with larger entries can overflow
//! under tetrahedral interpolation: the first test is a regression guard for the bound, the
//! second pins the limit so that removing the overflow must update the contract.
//!
//! Neither test reads a file, so both run under wasm32 too.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code over small, fixed-size inputs"
)]

use lut_rs::{Body, Cube, Domain, Interp, Lut1d, Lut3d};

const INTERPS: [Interp; 2] = [Interp::Trilinear, Interp::Tetrahedral];

/// The reader's magnitude limit (`docs/api-contract.md`: `1e37` itself is accepted).
const LIMIT: f32 = 1e37;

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

    /// A float in [-0.25, 1.25): the unit range and a margin outside it.
    fn near_unit(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32 / 16_777_216.0) * 1.5 - 0.25
    }

    /// Any bit pattern, NaN and infinities included.
    fn any_bits(&mut self) -> f32 {
        f32::from_bits((self.next_u64() >> 32) as u32)
    }
}

/// The eval fuzz target's specials: NaN, both infinities, both zeros, the smallest normal, the
/// largest finite value, 1 and -1, crossed per channel.
fn specials() -> Vec<[f32; 3]> {
    let s = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        f32::MIN_POSITIVE,
        f32::MAX,
        1.0,
        -1.0,
    ];
    let mut v = Vec::new();
    for r in s {
        for g in s {
            for b in s {
                v.push([r, g, b]);
            }
        }
    }
    v
}

/// The inputs: the specials, the nodes of an 11-point grid (where the overflow below is found),
/// and 1,000 seeded random ones, half near the unit range and half any bit pattern.
fn inputs() -> Vec<[f32; 3]> {
    let mut v = specials();
    for r in 0..11 {
        for g in 0..11 {
            for b in 0..11 {
                v.push([r, g, b].map(|k| k as f32 / 10.0));
            }
        }
    }
    let mut rng = XorShift(0x0E0F_1A71);
    for _ in 0..500 {
        v.push([rng.near_unit(), rng.near_unit(), rng.near_unit()]);
    }
    for _ in 0..500 {
        v.push([rng.any_bits(), rng.any_bits(), rng.any_bits()]);
    }
    v
}

/// `count` entries, each channel `+LIMIT` or `-LIMIT` by `pattern`: 0 all positive, 1 all negative,
/// 2 alternating by entry, 3 alternating by channel and entry, 4 seeded random signs.
fn entries(pattern: u8, count: usize, rng: &mut XorShift) -> Box<[[f32; 3]]> {
    (0..count)
        .map(|i| {
            [0_usize, 1, 2].map(|c| {
                let negative = match pattern {
                    0 => false,
                    1 => true,
                    2 => i % 2 == 1,
                    3 => (i + c) % 2 == 1,
                    _ => rng.next_u64() & 1 == 1,
                };
                if negative { -LIMIT } else { LIMIT }
            })
        })
        .collect()
}

fn domains() -> [Domain; 2] {
    [
        Domain::UNIT,
        Domain::new([-1.0, -0.5, 0.0], [2.0, 1.5, 4.0]).unwrap(),
    ]
}

#[test]
fn eval_finite_at_reader_limit() {
    let mut rng = XorShift(0x7E57_0037);
    let inputs = inputs();
    let mut cubes: Vec<(String, Cube)> = Vec::new();
    for dom in domains() {
        for size in 2_u16..=5 {
            let n = usize::from(size);
            for pattern in 0..5 {
                let lut =
                    Lut3d::from_table(size, dom, entries(pattern, n * n * n, &mut rng)).unwrap();
                cubes.push((
                    format!("D3 size {size} pattern {pattern}"),
                    Cube::new(Body::D3(lut)),
                ));
            }
        }
        for size in 2_u32..=5 {
            for pattern in 0..5 {
                let lut = Lut1d::from_table(size, dom, entries(pattern, size as usize, &mut rng))
                    .unwrap();
                cubes.push((
                    format!("D1 size {size} pattern {pattern}"),
                    Cube::new(Body::D1(lut)),
                ));
            }
        }
    }
    // A shaped cube: a bounded shaper in front of a bounded table.
    for pattern in 0..5 {
        let shaper = Lut1d::from_table(4, Domain::UNIT, entries(pattern, 4, &mut rng)).unwrap();
        let lut = Lut3d::from_table(3, Domain::UNIT, entries(pattern, 27, &mut rng)).unwrap();
        cubes.push((
            format!("Shaped pattern {pattern}"),
            Cube::new(Body::Shaped { shaper, lut }),
        ));
    }
    assert_eq!(cubes.len(), 2 * (4 * 5 + 4 * 5) + 5);

    for (name, cube) in &cubes {
        for interp in INTERPS {
            for x in &inputs {
                let y = cube.eval(*x, interp);
                assert!(
                    y.iter().all(|v| v.is_finite()),
                    "{name} {interp:?}: {x:?} -> {y:?}"
                );
            }
        }
    }
}

/// The input of the probe (PATCH-004): `(0.2, 0.1, 0.0)` as `f32`, a bake node of an 11-point
/// grid. Under tetrahedral interpolation the size-2 table of `f32::MAX` gives infinity there in
/// every channel; trilinear gives none anywhere on that grid.
const OVERFLOW_AT: [u32; 3] = [0x3E4C_CCCD, 0x3DCC_CCCD, 0x0000_0000];

#[test]
fn eval_tetrahedral_overflow_documented() {
    let lut =
        Lut3d::from_table(2, Domain::UNIT, vec![[f32::MAX; 3]; 8].into_boxed_slice()).unwrap();
    let x = OVERFLOW_AT.map(f32::from_bits);
    // The pinned point overflows under tetrahedral interpolation, in every channel.
    let tet = lut.eval(x, Interp::Tetrahedral);
    assert!(
        tet.iter().all(|v| *v == f32::INFINITY),
        "tetrahedral at {x:?} gave {tet:?}"
    );
    // The same point is finite under trilinear, so the limit is the tetrahedral sum's.
    let tri = lut.eval(x, Interp::Trilinear);
    assert!(tri.iter().all(|v| v.is_finite()), "trilinear gave {tri:?}");
    // The documented limit, not an accident of the corner: a table at half the magnitude is finite.
    let half = Lut3d::from_table(
        2,
        Domain::UNIT,
        vec![[f32::MAX / 2.0; 3]; 8].into_boxed_slice(),
    )
    .unwrap();
    for interp in INTERPS {
        assert!(half.eval(x, interp).iter().all(|v| v.is_finite()));
    }
}
