//! The fast `u8` path of `Cube::apply_u8` (SPEC-034).
//!
//! Every step before the interpolation reads one channel, and a `u8` channel has 256 values, so
//! those steps are computed once per call into tables on the stack (about 7 KiB, no allocation)
//! and looked up per pixel. The tables call the same functions the general path does
//! (`Sample::load`, `Lut1d::eval_channel`, `Lut3d::locate_channel`, `Lut3d::interpolate`, the
//! blend and the quantiser), in the same order, so the result is the general path's bit for bit
//! (DEC-006); `tests/apply_u8_exhaustive.rs` checks it on all 2^24 RGB inputs for every accepted
//! corpus table.
#![allow(dead_code, reason = "stub until the fast loop lands")]

use crate::apply::{Apply, Layout, Sample};
use crate::error::ApplyError;
use crate::model::{Cube, Lut1d, Lut3d};

/// The 3D steps' tables: for each channel and each sample value, the cell's low index and the
/// fraction inside it.
struct Cells {
    at: [[u32; 256]; 3],
    f: [[f32; 256]; 3],
}

/// The sample values as the `f32` the cube is evaluated on, `v / 255.0`: the general path's own
/// conversion, not a copy of it.
fn levels() -> [f32; 256] {
    let mut x = [0.0_f32; 256];
    for (v, slot) in (0..=u8::MAX).zip(x.iter_mut()) {
        *slot = <u8 as Sample>::load(v);
    }
    x
}

impl Cells {
    /// The cell tables of `lut`; with a `shaper`, of its output (the shaper runs first).
    fn build(lut: &Lut3d, shaper: Option<&Lut1d>, x: &[f32; 256]) -> Cells {
        let mut cells = Cells {
            at: [[0; 256]; 3],
            f: [[0.0; 256]; 3],
        };
        let channels = cells.at.iter_mut().zip(cells.f.iter_mut()).enumerate();
        for (c, (at, f)) in channels {
            for ((&x, at), f) in x.iter().zip(at.iter_mut()).zip(f.iter_mut()) {
                let level = match shaper {
                    Some(shaper) => shaper.eval_channel(c, x),
                    None => x,
                };
                (*at, *f) = lut.locate_channel(c, level);
            }
        }
        cells
    }
}

/// A `D1` body's tables: `y`, each channel's output for each sample value, and `out`, the
/// quantised blend of `y` into the input at one strength.
struct Curves {
    y: [[f32; 256]; 3],
    out: [[u8; 256]; 3],
}

impl Curves {
    /// The tables of `lut` with the clamped strength `s` for `out`.
    fn build(lut: &Lut1d, x: &[f32; 256], s: f32) -> Curves {
        let mut curves = Curves {
            y: [[0.0; 256]; 3],
            out: [[0; 256]; 3],
        };
        let channels = curves.y.iter_mut().zip(curves.out.iter_mut()).enumerate();
        for (c, (y, out)) in channels {
            for ((&x, y), out) in x.iter().zip(y.iter_mut()).zip(out.iter_mut()) {
                *y = lut.eval_channel(c, x);
                *out = <u8 as Sample>::store(crate::apply::blend(x, *y, s));
            }
        }
        curves
    }
}

/// `Cube::apply_u8`.
pub(crate) fn apply(
    cube: &Cube,
    px: &mut [u8],
    layout: Layout,
    opts: &Apply<'_>,
) -> Result<(), ApplyError> {
    cube.apply_samples(px, layout, opts)
}

#[cfg(test)]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    reason = "test code over small, fixed-size inputs"
)]
mod tests {
    use super::*;
    use crate::apply::Strength;
    use crate::eval::Interp;
    use crate::model::{Body, Domain};
    use alloc::vec::Vec;

    /// The test's own generator: xorshift64 from a literal seed.
    struct XorShift(u64);

    impl XorShift {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }

        /// A value in [-0.75, 1.75): entries and strengths outside [0, 1] included.
        fn entry(&mut self) -> f32 {
            (self.next() >> 40) as f32 / 16_777_216.0 * 2.5 - 0.75
        }
    }

    /// A domain with different bounds on each channel.
    fn domain() -> Domain {
        Domain::new([-0.25, 0.125, 0.0], [1.25, 0.875, 2.0]).unwrap()
    }

    fn lut3d(size: u16, rng: &mut XorShift, fill: Option<f32>) -> Lut3d {
        let len = usize::from(size).pow(3);
        let table: Vec<[f32; 3]> = (0..len)
            .map(|_| match fill {
                Some(v) => [v; 3],
                None => [rng.entry(), rng.entry(), rng.entry()],
            })
            .collect();
        Lut3d::from_table(size, domain(), table.into_boxed_slice()).unwrap()
    }

    fn lut1d(size: u32, rng: &mut XorShift) -> Lut1d {
        let table: Vec<[f32; 3]> = (0..size)
            .map(|_| [rng.entry(), rng.entry(), rng.entry()])
            .collect();
        Lut1d::from_table(size, domain(), table.into_boxed_slice()).unwrap()
    }

    /// `D3` and `Shaped` cubes at sizes 2, 17 and 33, a `D1` cube, and (last) a 3D table whose
    /// entries are all `f32::MAX`, whose tetrahedral output overflows to `inf` (PATCH-004).
    fn cubes() -> Vec<Cube> {
        let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
        let mut cubes = Vec::new();
        for size in [2_u16, 17, 33] {
            cubes.push(Cube::new(Body::D3(lut3d(size, &mut rng, None))));
            cubes.push(Cube::new(Body::Shaped {
                shaper: lut1d(5, &mut rng),
                lut: lut3d(size, &mut rng, None),
            }));
        }
        cubes.push(Cube::new(Body::D1(lut1d(9, &mut rng))));
        cubes.push(Cube::new(Body::D3(lut3d(3, &mut rng, Some(f32::MAX)))));
        cubes
    }

    /// T3a: each table entry is the general step for that value.
    #[test]
    fn tables_equal_the_general_steps() {
        let x = levels();
        for (v, &x) in (0..=u8::MAX).zip(x.iter()) {
            assert_eq!(x.to_bits(), <u8 as Sample>::load(v).to_bits(), "x[{v}]");
        }
        let mut checked = 0;
        for cube in cubes() {
            match &cube.body {
                Body::D3(lut) | Body::Shaped { lut, .. } => {
                    let shaper = match &cube.body {
                        Body::Shaped { shaper, .. } => Some(shaper),
                        _ => None,
                    };
                    let cells = Cells::build(lut, shaper, &x);
                    for (v, &x) in (0..=u8::MAX).zip(x.iter()) {
                        let input = shaper.map_or([x; 3], |s| s.eval([x; 3]));
                        let (at, f) = lut.locate(input);
                        for c in 0..3 {
                            let i = usize::from(v);
                            assert_eq!(cells.at[c][i], at[c], "at[{c}][{v}]");
                            assert_eq!(cells.f[c][i].to_bits(), f[c].to_bits(), "f[{c}][{v}]");
                            checked += 1;
                        }
                    }
                }
                Body::D1(lut) => {
                    let s = 0.37_f32;
                    let curves = Curves::build(lut, &x, s);
                    for (v, &x) in (0..=u8::MAX).zip(x.iter()) {
                        let y = lut.eval([x; 3]);
                        let mut one = [v; 3];
                        let opts = Apply {
                            interp: Interp::Trilinear,
                            strength: Strength::Uniform(s),
                        };
                        cube.apply_samples(&mut one, Layout::Rgb, &opts).unwrap();
                        for c in 0..3 {
                            let i = usize::from(v);
                            assert_eq!(curves.y[c][i].to_bits(), y[c].to_bits(), "y[{c}][{v}]");
                            assert_eq!(curves.out[c][i], one[c], "out[{c}][{v}]");
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(checked > 5_000, "only {checked}");
    }

    /// T3b: the fast path's bytes equal `apply_samples::<u8>`'s, seeded random pixels per layout.
    #[test]
    fn fast_equals_apply_samples() {
        let mut rng = XorShift(0x0123_4567_89AB_CDEF);
        let mut compared = 0;
        for cube in cubes() {
            for layout in [Layout::Rgb, Layout::Rgba, Layout::Bgra] {
                let step = usize::from(layout.channels());
                let pixels = 4_096;
                let input: Vec<u8> = (0..pixels * step).map(|_| rng.next() as u8).collect();
                let cycle = [f32::NAN, -1.0, 0.0, 0.25, 0.5, 1.0, 2.0, 0.9];
                let per_pixel: Vec<f32> = (0..pixels).map(|i| cycle[i % cycle.len()]).collect();
                let strengths = [
                    Strength::Uniform(0.0),
                    Strength::Uniform(1.0),
                    Strength::Uniform(0.37),
                    Strength::PerPixel(&per_pixel),
                ];
                for interp in [Interp::Trilinear, Interp::Tetrahedral] {
                    for strength in strengths {
                        let opts = Apply { interp, strength };
                        let mut want = input.clone();
                        cube.apply_samples(&mut want, layout, &opts).unwrap();
                        let mut got = input.clone();
                        apply(&cube, &mut got, layout, &opts).unwrap();
                        assert_eq!(got, want, "{layout:?} {interp:?} {strength:?}");
                        compared += pixels;
                    }
                }
            }
        }
        assert!(compared > 100_000, "only {compared}");
    }
}
