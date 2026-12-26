//! The evaluation steps every evaluator shares (DEC-006): domain mapping, cell selection and
//! the interpolation form. SPEC-015 holds them for the 1D table; the 3D evaluators reuse them.

/// How a 3D table is interpolated.
///
/// Trilinear and tetrahedral exist today. The enum is `#[non_exhaustive]`, so adding a variant
/// is not a breaking change, and it has no `Default`: callers choose. Outside the crate a
/// `match` needs a wildcard arm:
///
/// ```
/// use lut_rs::Interp;
///
/// fn name(interp: Interp) -> &'static str {
///     match interp {
///         Interp::Trilinear => "trilinear",
///         Interp::Tetrahedral => "tetrahedral",
///         _ => "another",
///     }
/// }
/// assert_eq!(name(Interp::Trilinear), "trilinear");
/// assert_eq!(name(Interp::Tetrahedral), "tetrahedral");
/// ```
///
/// Without one, it does not compile:
///
/// ```compile_fail,E0004
/// use lut_rs::Interp;
///
/// fn name(interp: Interp) -> &'static str {
///     match interp {
///         Interp::Trilinear => "trilinear",
///         Interp::Tetrahedral => "tetrahedral",
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Interp {
    /// Linear along red, then green, then blue (DEC-006).
    Trilinear,
    /// The six tetrahedra of ACES CLF Appendix A (DEC-006).
    Tetrahedral,
}

/// Maps one input channel into [0, 1] (DEC-006).
///
/// `t = (x - lo) / (hi - lo)`: one subtraction, one subtraction and one division, in that
/// order. No reciprocal and no scale are precomputed, because either changes the last bit.
/// NaN goes to 0 (the domain minimum), then below 0 to 0, then above 1 to 1. The comparisons
/// are written out because `f32::max`, `min` and `clamp` have their own NaN rules, and a NaN
/// checked after the clamp would pass through it. `-0.0` is not below 0 and stays `-0.0`.
///
/// `Domain` guarantees `hi - lo` is finite and positive, so the only NaN is a NaN `x`.
pub(crate) fn map(x: f32, lo: f32, hi: f32) -> f32 {
    let t = (x - lo) / (hi - lo);
    if t.is_nan() || t < 0.0 {
        0.0
    } else if t > 1.0 {
        1.0
    } else {
        t
    }
}

/// Selects the cell of a mapped position `t` in [0, 1] on an axis of `n` nodes (DEC-006):
/// `s = t * (n - 1)`, `i = min(s as u32, n - 2)`, `f = s - i`.
///
/// Because `0 <= s <= n - 1`, the cast is the floor. The cap puts `t = 1` in the last cell
/// (`i = n - 2`, `f = 1`) instead of past the table. The integer steps saturate, so a size
/// below 2 (which no table has) gives cell 0 rather than a panic.
pub(crate) fn cell(t: f32, n: u32) -> (u32, f32) {
    let s = t * (n.saturating_sub(1) as f32);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "t is in [0, 1], so s is in [0, n - 1], where the cast is the floor"
    )]
    let floor = s as u32;
    let i = floor.min(n.saturating_sub(2));
    let f = s - (i as f32);
    (i, f)
}

/// One linear step (DEC-006): `(a * (1 - f)) + (b * f)`.
///
/// One subtraction, two multiplications and one addition, in that order, never fused. At
/// `f = 0` the result is `a`, and at `f = 1` it is `b`, bit for bit, except that a zero
/// product has a sign: `-0.0 + +0.0` is `+0.0`. The result is never clamped.
pub(crate) fn lerp(a: f32, b: f32, f: f32) -> f32 {
    (a * (1.0 - f)) + (b * f)
}

/// The trilinear step (DEC-006): seven linear steps over the eight corners of a cell, red
/// first, then green, then blue.
///
/// `corners[dr + 2*dg + 4*db]` is the entry at offset `(dr, dg, db)` from the cell's low
/// corner, and `f` holds the cell fractions `[fr, fg, fb]`. Each output channel is reduced
/// on its own, in exactly this order, the low corner always `lerp`'s first argument:
///
/// - red, four steps with `fr`: pairs (000, 100), (010, 110), (001, 101), (011, 111);
/// - green, two steps with `fg`: the 00 pair with the 10 pair, then the 01 pair with the 11
///   pair;
/// - blue, one step with `fb`.
///
/// No step is reordered, merged or fused, and the result is never clamped.
// Deliberately no inline hint (SPEC-034): hinting it slowed the `apply_*` trilinear loops back
// down; see the inlining note on `Lut3d::place`.
pub(crate) fn trilinear(corners: &[[f32; 3]; 8], f: [f32; 3]) -> [f32; 3] {
    let [fr, fg, fb] = f;
    let channel = |v: [f32; 8]| {
        let [v000, v100, v010, v110, v001, v101, v011, v111] = v;
        let c00 = lerp(v000, v100, fr);
        let c10 = lerp(v010, v110, fr);
        let c01 = lerp(v001, v101, fr);
        let c11 = lerp(v011, v111, fr);
        let c0 = lerp(c00, c10, fg);
        let c1 = lerp(c01, c11, fg);
        lerp(c0, c1, fb)
    };
    [
        channel(corners.map(|[r, _, _]| r)),
        channel(corners.map(|[_, g, _]| g)),
        channel(corners.map(|[_, _, b]| b)),
    ]
}

/// The tetrahedral step (DEC-006): the six tetrahedra of ACES CLF Appendix A, in the weighted-sum
/// form.
///
/// `corners` and `f` are those of [`trilinear`]. The tetrahedron is picked by ordering the three
/// fractions, largest first, with non-strict comparisons and red before green before blue at a
/// tie. Write `a >= b >= c` for the fractions in that order and `c000`, `c1`, `c2`, `c111` for
/// the corners along the path (`c1` steps the first axis, `c2` the first two). Each output
/// channel is
///
/// `(((1 - a) * c000) + ((a - b) * c1)) + ((b - c) * c2)) + (c * c111)`
///
/// The four weights `1 - a`, `a - b`, `b - c` and `c` are formed first, and the products are
/// summed left to right, never fused and never reordered. The result is never clamped.
///
/// CLF writes its tests strictly, so that a tie falls to its last case, which for some ties
/// lies outside the point's tetrahedron; the comparisons here are non-strict. At a tie either
/// adjacent tetrahedron gives the same result, because the weight `a - b` (or `b - c`) is zero
/// and the extra corner's term is a zero. On the neutral axis (`fr = fg = fb`) the weights are
/// `1 - f`, 0, 0 and `f`, which is [`lerp`] between `c000` and `c111`. Both hold bit for bit
/// except the sign of a zero result: the zero term is `-0.0` when the corner is negative, and
/// `-0.0 + +0.0` is `+0.0`, so it can flip the sign of a sum that is zero (DEC-006; the sign
/// the rule gives is pinned by the test `tetra_zero_sign_pinned`).
///
/// Since SPEC-024 `Lut3d::eval` reads only the four corners of the path and takes the tetrahedron
/// from a case table; this function, which reads all eight and branches, is the reference the
/// equivalence tests compare that fast step with, bit for bit.
#[cfg(test)]
pub(crate) fn tetrahedral(corners: &[[f32; 3]; 8], f: [f32; 3]) -> [f32; 3] {
    let [fr, fg, fb] = f;
    let [v000, v100, v010, v110, v001, v101, v011, v111] = *corners;
    // The fractions in order, and the two middle corners of the path.
    let (a, b, c, c1, c2) = if fr >= fg {
        if fg >= fb {
            (fr, fg, fb, v100, v110)
        } else if fr >= fb {
            (fr, fb, fg, v100, v101)
        } else {
            (fb, fr, fg, v001, v101)
        }
    } else if fr >= fb {
        (fg, fr, fb, v010, v110)
    } else if fg >= fb {
        (fg, fb, fr, v010, v011)
    } else {
        (fb, fg, fr, v001, v011)
    };
    // The weights are formed before any product.
    let w0 = 1.0 - a;
    let w1 = a - b;
    let w2 = b - c;
    let w3 = c;
    let channel =
        |p0: f32, p1: f32, p2: f32, p3: f32| (((w0 * p0) + (w1 * p1)) + (w2 * p2)) + (w3 * p3);
    let [r000, g000, b000] = v000;
    let [r1, g1, b1] = c1;
    let [r2, g2, b2] = c2;
    let [r111, g111, b111] = v111;
    [
        channel(r000, r1, r2, r111),
        channel(g000, g1, g2, g111),
        channel(b000, b1, b2, b111),
    ]
}

#[cfg(test)]
mod tests {
    use super::{cell, lerp, map, tetrahedral, trilinear};

    #[test]
    fn map_in_range() {
        assert_eq!(map(0.5, 0.0, 1.0).to_bits(), 0x3F00_0000);
        assert_eq!(map(0.5, 0.0, 2.0).to_bits(), 0x3E80_0000);
        assert_eq!(map(15.0, 10.0, 20.0).to_bits(), 0x3F00_0000);
        // The bounds themselves are not changed by the clamp.
        assert_eq!(map(1.0, 0.0, 1.0).to_bits(), 0x3F80_0000);
        assert_eq!(map(1.25, -0.125, 1.25).to_bits(), 0x3F80_0000);
        assert_eq!(map(-0.125, -0.125, 1.25).to_bits(), 0);
        // A tiny positive `t` passes through.
        assert_eq!(
            map(f32::MIN_POSITIVE, 0.0, 1.0).to_bits(),
            f32::MIN_POSITIVE.to_bits()
        );
    }

    #[test]
    fn map_below_the_domain() {
        // Each lower-side case gives positive zero: the clamp replaces `t`.
        for x in [-0.25, -1.0, f32::MIN, f32::NEG_INFINITY, -f32::MIN_POSITIVE] {
            assert_eq!(map(x, 0.0, 1.0).to_bits(), 0, "x = {x:e}");
        }
        // `-0.0` is not below 0: `t` stays `-0.0` (the strict comparison).
        assert_eq!(map(-0.0, 0.0, 1.0).to_bits(), 0x8000_0000);
    }

    #[test]
    fn map_above_the_domain() {
        for x in [1.0f32.next_up(), 1.5, f32::MAX, f32::INFINITY] {
            assert_eq!(map(x, 0.0, 1.0).to_bits(), 0x3F80_0000, "x = {x:e}");
        }
        // The largest `t` below 1 is not rounded up.
        assert_eq!(
            map(1.0f32.next_down(), 0.0, 1.0).to_bits(),
            1.0f32.next_down().to_bits()
        );
    }

    #[test]
    fn map_nan_is_the_domain_minimum() {
        for x in [f32::NAN, -f32::NAN] {
            assert_eq!(map(x, 0.0, 1.0).to_bits(), 0);
            assert_eq!(map(x, -3.0, 5.0).to_bits(), 0);
        }
    }

    #[test]
    fn map_divides_by_the_span() {
        // `x * (1 / span)` gives ...56 and ...67 here; the contract's division gives ...55
        // and ...66.
        assert_eq!(map(1.25, 0.0, 3.0).to_bits(), 0x3ED5_5555);
        assert_eq!(map(2.25, 0.0, 5.0).to_bits(), 0x3EE6_6666);
        // The offset is subtracted from `x` first: (1.5 - 0.25) / (3.25 - 0.25).
        assert_eq!(map(1.5, 0.25, 3.25).to_bits(), (1.25f32 / 3.0).to_bits());
    }

    fn c(t: f32, n: u32) -> (u32, u32) {
        let (i, f) = cell(t, n);
        (i, f.to_bits())
    }

    #[test]
    fn cell_positions() {
        let one = 0x3F80_0000;
        assert_eq!(c(0.0, 5), (0, 0));
        assert_eq!(c(0.5, 5), (2, 0));
        assert_eq!(c(0.375, 5), (1, 0.5f32.to_bits()));
        assert_eq!(c(0.9375, 5), (3, 0.75f32.to_bits()));
        assert_eq!(c(0.5, 2), (0, 0.5f32.to_bits()));
        assert_eq!(c(0.0, 2), (0, 0));
        // `-0.0` stays negative: `s = -0.0`, `i = 0`, `f = -0.0 - 0.0`.
        assert_eq!(c(-0.0, 5), (0, 0x8000_0000));
        // The top is the last cell with `f = 1`, not cell `n - 1` with `f = 0`.
        assert_eq!(c(1.0, 5), (3, one));
        assert_eq!(c(1.0, 2), (0, one));
        assert_eq!(c(1.0, 65_536), (65_534, one));
        // The nodes below the top are `f = 0` in their own cell.
        assert_eq!(c(0.75, 5), (3, 0));
    }

    #[test]
    fn cell_with_a_degenerate_size_does_not_panic() {
        // Unreachable through `Lut1d` (sizes start at 2); the integer steps saturate.
        assert_eq!(c(0.5, 1), (0, 0));
        assert_eq!(c(0.5, 0), (0, 0));
    }

    #[test]
    fn lerp_bits() {
        let b = |v: f32| v.to_bits();
        assert_eq!(lerp(1.0, 3.0, 0.25).to_bits(), b(1.5));
        assert_eq!(lerp(-2.0, 6.0, 0.5).to_bits(), b(2.0));
        assert_eq!(lerp(2.0, 6.0, 0.0).to_bits(), b(2.0));
        assert_eq!(lerp(2.0, 6.0, 1.0).to_bits(), b(6.0));
        // The roles of `a` and `b` are not interchangeable.
        assert_eq!(lerp(0.0, 4.0, 0.25).to_bits(), b(1.0));
        // Not clamped.
        assert_eq!(lerp(-4.0, -8.0, 0.5).to_bits(), b(-6.0));
        assert_eq!(lerp(0.0, 8.0, 1.0).to_bits(), b(8.0));
        // Found by search: `a * (1 - f) + b * f` rounds to ...0E, while `a + f * (b - a)` and
        // the fused form `a.mul_add(1 - f, b * f)` both give ...0D.
        assert_eq!(
            lerp(0.5787141, 0.98262316, 0.34368134).to_bits(),
            0x3F37_B00E
        );
        assert_eq!(
            lerp(0.54416984, 0.49815238, 0.50585175).to_bits(),
            0x3F05_592A
        );
        // The zero product's sign: `-0.0 * 1 + b * 0`.
        assert_eq!(lerp(-0.0, 1.0, 0.0).to_bits(), 0);
        assert_eq!(lerp(-0.0, -1.0, 0.0).to_bits(), 0x8000_0000);
        assert_eq!(lerp(-0.0, -0.0, 0.0).to_bits(), 0x8000_0000);
    }

    /// Eight corners with the same value in every channel; `c[dr + 2*dg + 4*db]`.
    fn same(c: [f32; 8]) -> [[f32; 3]; 8] {
        c.map(|v| [v, v, v])
    }

    fn t(c: [f32; 8], f: [f32; 3]) -> [u32; 3] {
        trilinear(&same(c), f).map(f32::to_bits)
    }

    #[test]
    fn trilinear_hand_computed() {
        let b = |v: f32| v.to_bits();
        // Corner k holds 2^k; the weights are (0.5, 0.5) on red, (0.75, 0.25) on green and
        // (0.25, 0.75) on blue. The sum, term by term: 0.09375 + 0.1875 + 0.125 + 0.25 +
        // 4.5 + 9 + 6 + 12 = 32.15625, exact in f32.
        let powers = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0];
        assert_eq!(t(powers, [0.5, 0.25, 0.75]), [b(32.156_25); 3]);
        // A linear table `r + 2g + 4b` gives `fr + 2 fg + 4 fb`: 0.5 + 0.5 + 3.
        let linear = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        assert_eq!(t(linear, [0.5, 0.25, 0.75]), [b(4.0); 3]);
        // The corners at the ends of each fraction: f = 0 on every axis is corner 0; f = 1
        // on every axis is corner 7.
        assert_eq!(t(powers, [0.0; 3]), [b(1.0); 3]);
        assert_eq!(t(powers, [1.0; 3]), [b(128.0); 3]);
        // One axis at a time: red picks the pair (k, k + 1), green (k, k + 2), blue (k, k + 4).
        assert_eq!(t(powers, [1.0, 0.0, 0.0]), [b(2.0); 3]);
        assert_eq!(t(powers, [0.0, 1.0, 0.0]), [b(4.0); 3]);
        assert_eq!(t(powers, [0.0, 0.0, 1.0]), [b(16.0); 3]);
        // Not clamped.
        assert_eq!(t([-4.0; 8], [0.25; 3]), [b(-4.0); 3]);
        // The channels are independent.
        let mut mixed = same(powers);
        mixed[7] = [128.0, -128.0, 0.5];
        assert_eq!(
            trilinear(&mixed, [1.0; 3]).map(f32::to_bits),
            [b(128.0), b(-128.0), b(0.5)]
        );
    }

    fn tt(c: [f32; 8], f: [f32; 3]) -> [u32; 3] {
        tetrahedral(&same(c), f).map(f32::to_bits)
    }

    #[test]
    fn tetrahedral_six_cases_hand_computed() {
        // Corner k holds 2^k. The fractions in the chosen order are (0.875, 0.625, 0.25), so the
        // weights are 0.125, 0.25, 0.375 and 0.25, and each result is exact.
        let b = |v: f32| v.to_bits();
        let powers = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0];
        assert_eq!(tt(powers, [0.875, 0.625, 0.25]), [b(35.625); 3]); // red, green, blue
        assert_eq!(tt(powers, [0.875, 0.25, 0.625]), [b(44.625); 3]); // red, blue, green
        assert_eq!(tt(powers, [0.625, 0.25, 0.875]), [b(48.125); 3]); // blue, red, green
        assert_eq!(tt(powers, [0.625, 0.875, 0.25]), [b(36.125); 3]); // green, red, blue
        assert_eq!(tt(powers, [0.25, 0.875, 0.625]), [b(57.125); 3]); // green, blue, red
        assert_eq!(tt(powers, [0.25, 0.625, 0.875]), [b(60.125); 3]); // blue, green, red
    }

    #[test]
    fn tetrahedral_ties_and_ends() {
        let b = |v: f32| v.to_bits();
        let powers = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0];
        // fr = fb > fg lies on a face of the red, blue, green and blue, red, green tetrahedra:
        // the result is inside (weights 0.5, 0, 0.25, 0.25), not CLF's last case (63.75).
        assert_eq!(tt(powers, [0.5, 0.25, 0.5]), [b(40.5); 3]);
        // The ends: every fraction 0 is corner 0, every fraction 1 is corner 7.
        assert_eq!(tt(powers, [0.0; 3]), [b(1.0); 3]);
        assert_eq!(tt(powers, [1.0; 3]), [b(128.0); 3]);
        // Not clamped.
        assert_eq!(tt([-4.0; 8], [0.25; 3]), [b(-4.0); 3]);
    }

    #[test]
    fn trilinear_order_is_red_then_green_then_blue() {
        // Found by search: the other five orders in which the seven steps could run all give
        // other bits here (`0x3f171382` for most of them).
        let c = [
            0x3f1e_5d2c,
            0x3f65_afe0,
            0x3deb_dea8,
            0x3f6e_6b6a,
            0x3e8f_cfce,
            0x3f52_edb8,
            0x3eb9_1cea,
            0x3d67_7290,
        ]
        .map(f32::from_bits);
        let f = [0x3f03_ed43, 0x3e08_6a30, 0x3f26_08d3].map(f32::from_bits);
        assert_eq!(t(c, f), [0x3f17_1383; 3]);
    }
}
