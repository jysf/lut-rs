//! The evaluation steps every evaluator shares (DEC-006): domain mapping, cell selection and
//! the interpolation form. SPEC-015 holds them for the 1D table; the 3D evaluators reuse them.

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

#[cfg(test)]
mod tests {
    use super::{cell, lerp, map};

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
}
