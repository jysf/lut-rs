//! The three-dimensional lookup table.

use super::{Domain, axis, check_size, first_non_finite, non_finite_channel};
use crate::error::{SizeError, TableError};
use crate::eval::{self, Interp};
use alloc::{boxed::Box, vec::Vec};
use core::convert::Infallible;

/// A cubic lattice of `size * size * size` RGB values over a [`Domain`].
///
/// Red varies fastest: `index = r + N*g + N*N*b`. Every entry is finite; entries are never
/// clamped, so values below 0 or above 1, negative zero and subnormals are stored as given.
#[derive(Debug, Clone, PartialEq)]
pub struct Lut3d {
    size: u16,
    domain: Domain,
    table: Box<[[f32; 3]]>,
}

/// One row of the tetrahedral case table: the axes (0 red, 1 green, 2 blue) of the fractions
/// in descending order, `a >= b >= c`. The path's two middle corners follow: one step along the
/// first axis, then one along the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TetraCase {
    axes: [u8; 3],
}

/// The tetrahedron for each outcome of the three comparisons, indexed by
/// `k = (fr >= fg) | ((fg >= fb) << 1) | ((fr >= fb) << 2)`.
///
/// Each row is what the nested branches of `eval::tetrahedral` pick for the same three
/// comparison results, `k = 3` and `k = 4` included: no fractions give those two (`fr >= fg`
/// and `fg >= fb` with `fr < fb`, or the reverse), and the branches answer them from the first
/// comparison that decides. The test `tetra_case_table_matches_branches` checks every row.
const TETRA_CASES: [TetraCase; 8] = [
    TetraCase { axes: [2, 1, 0] }, // k = 0: fr < fg, fg < fb, fr < fb
    TetraCase { axes: [2, 0, 1] }, // k = 1: fr >= fg, fg < fb, fr < fb
    TetraCase { axes: [1, 2, 0] }, // k = 2: fr < fg, fg >= fb, fr < fb
    TetraCase { axes: [0, 1, 2] }, // k = 3: fr >= fg, fg >= fb, fr < fb (no fractions)
    TetraCase { axes: [1, 0, 2] }, // k = 4: fr < fg, fg < fb, fr >= fb (no fractions)
    TetraCase { axes: [0, 2, 1] }, // k = 5: fr >= fg, fg < fb, fr >= fb
    TetraCase { axes: [1, 0, 2] }, // k = 6: fr < fg, fg >= fb, fr >= fb
    TetraCase { axes: [0, 1, 2] }, // k = 7: fr >= fg, fg >= fb, fr >= fb
];

impl Lut3d {
    /// The smallest accepted size.
    pub const MIN_SIZE: u16 = 2;
    /// The largest accepted size (a table of 16,777,216 entries).
    pub const MAX_SIZE: u16 = 256;

    /// The identity table over [`Domain::UNIT`]: each entry equals its node coordinate.
    ///
    /// Equal to `Lut3d::bake(size, Domain::UNIT, |c| c)`.
    pub fn identity(size: u16) -> Result<Lut3d, SizeError> {
        Self::check(size)?;
        let len = Self::len_for(size)?;
        match Self::fill(size, len, Domain::UNIT, |_, c| Ok::<_, Infallible>(c)) {
            Ok(lut) => Ok(lut),
            Err(never) => match never {},
        }
    }

    /// Samples `f` at every node, red fastest, and stores the results.
    ///
    /// `f` receives the node coordinate (DEC-006: `lo + (hi - lo) * (k / (N - 1))`, with
    /// the first and last nodes exactly `lo` and `hi`) and is called once per node in
    /// table order, never after an error. The size is checked before anything is
    /// allocated; the first non-finite result stops the bake with
    /// [`TableError::NonFinite`].
    pub fn bake(
        size: u16,
        domain: Domain,
        mut f: impl FnMut([f32; 3]) -> [f32; 3],
    ) -> Result<Lut3d, TableError> {
        Self::check(size)?;
        let len = Self::len_for(size)?;
        Self::fill(size, len, domain, |index, input| {
            let value = f(input);
            match non_finite_channel(value) {
                Some(channel) => Err(TableError::NonFinite { index, channel }),
                None => Ok(value),
            }
        })
    }

    /// The same look at another size.
    ///
    /// The rule (DEC-006, SPEC-031):
    /// 1. A `size` outside 2 to 256 returns [`TableError::Size`] before anything is allocated
    ///    or evaluated.
    /// 2. `size == self.size()` returns a copy, equal bit for bit (the sign of zero included);
    ///    `interp` is not used. Baking `eval` at the table's own size would not be a copy: `s = t *
    ///    (N - 1)` is not always an integer at a node, so many sizes change entries.
    /// 3. Otherwise the result is `Lut3d::bake(size, self.domain(), |c| self.eval(c, interp))`:
    ///    the domain is kept, and each entry is `eval` at its bake node. The first non-finite
    ///    result in table order returns [`TableError::NonFinite`], which only entries near
    ///    `f32::MAX` can reach (tetrahedral evaluation can overflow there).
    ///
    /// When `size = k (N - 1) + 1` with `k` from 2 to 4 and `size <= 129` (each old node is a
    /// new node), the result evaluates to the source's value within
    /// `128 * f32::EPSILON * max|entry|`. Refinements to larger sizes were measured above the
    /// bound (C up to about 180 at size 256) and are not bounded. At other sizes the difference depends on
    /// the look and is not bounded.
    ///
    /// ```
    /// use lut_rs::{Interp, Lut3d};
    ///
    /// let small = Lut3d::identity(17)?;
    /// let big = small.resample(33, Interp::Tetrahedral)?;
    /// assert_eq!(big.size(), 33);
    /// assert_eq!(big.domain(), small.domain());
    /// # Ok::<(), lut_rs::TableError>(())
    /// ```
    pub fn resample(&self, size: u16, interp: Interp) -> Result<Lut3d, TableError> {
        Self::check(size)?;
        if size == self.size {
            return Ok(self.clone());
        }
        Self::bake(size, self.domain, |c| self.eval(c, interp))
    }

    /// Takes ownership of an already-built table.
    ///
    /// Checks, in order: the size, then the length (`size^3` entries), then the first
    /// non-finite entry in table order.
    pub fn from_table(
        size: u16,
        domain: Domain,
        rgb: Box<[[f32; 3]]>,
    ) -> Result<Lut3d, TableError> {
        Self::check(size)?;
        let expected = Self::len_for(size)?;
        if rgb.len() != expected {
            return Err(TableError::Length {
                expected,
                found: rgb.len(),
            });
        }
        if let Some((index, channel)) = first_non_finite(&rgb) {
            return Err(TableError::NonFinite { index, channel });
        }
        Ok(Lut3d {
            size,
            domain,
            table: rgb,
        })
    }

    /// Points per side.
    pub fn size(&self) -> u16 {
        self.size
    }

    /// The input range the table covers.
    pub fn domain(&self) -> Domain {
        self.domain
    }

    /// The entries, red fastest: `index = r + N*g + N*N*b`.
    pub fn table(&self) -> &[[f32; 3]] {
        &self.table
    }

    /// Evaluates the table at `rgb` (DEC-006); neither fails nor panics.
    ///
    /// With [`Interp::Trilinear`], each channel is mapped through its own domain bounds and
    /// clamped to them (NaN goes to the domain minimum, infinities to the nearer bound),
    /// placed in a cell, and the eight corners are interpolated with linear steps
    /// `(a * (1 - f)) + (b * f)`: red first, then green, then blue. The result is never
    /// clamped, so table entries below 0 or above 1 come through. Input at the top of the
    /// domain lands in the last cell with `f = 1`. The same input gives the same bits on
    /// every platform.
    ///
    /// With [`Interp::Tetrahedral`], the mapping, the cell and the corners are the same, and the
    /// fractions pick one of the six tetrahedra of ACES CLF Appendix A (largest fraction first,
    /// red before green before blue at a tie). Each channel is the weighted sum
    /// `(((1 - a) * c000) + ((a - b) * c1)) + ((b - c) * c2)) + (c * c111)`, with `a >= b >= c`
    /// the fractions in that order and `c000`, `c1`, `c2`, `c111` the corners along the path,
    /// summed left to right and never fused. A point on the face between two tetrahedra gives
    /// the same bits whichever is taken, and on the neutral axis (`r = g = b`) the result is the
    /// linear step between the two diagonal corners; both hold bit for bit except the sign of a
    /// zero result (DEC-006).
    ///
    /// The output is finite for every input when every entry is at most `1e37` in magnitude,
    /// which holds for every parsed table: a channel is a sum of at most four terms (tetrahedral) or
    /// three levels of linear steps (trilinear), at most `8e37` in all, far under `f32::MAX`. A
    /// built table with larger entries can give `inf` under tetrahedral interpolation (found with
    /// every entry `f32::MAX`), and no bound is claimed there.
    #[inline]
    pub fn eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3] {
        // One arm per interpolation, each with its own constant, so the whole path is specialised
        // for it when `eval` is inlined into a loop (a single shared path ran the loops of
        // `apply_*` slower). No wildcard arm: a new variant must be handled here before the crate
        // builds. `interpolate` cannot give `None` (see there); the input would come back if it did.
        match interp {
            Interp::Trilinear => {
                let (at, f) = self.locate(rgb);
                self.interpolate(at, f, Interp::Trilinear).unwrap_or(rgb)
            }
            Interp::Tetrahedral => {
                let (at, f) = self.locate(rgb);
                self.interpolate(at, f, Interp::Tetrahedral).unwrap_or(rgb)
            }
        }
    }

    /// Maps one channel through its own domain bounds and places it in a cell: the cell's low
    /// index and the fraction inside it (the step both interpolations share, and the one a
    /// per-channel table of 8-bit inputs is built from, SPEC-034). `channel` is 0, 1 or 2; any
    /// other value uses the unit bounds, which no caller reaches.
    #[inline]
    pub(crate) fn locate_channel(&self, channel: usize, x: f32) -> (u32, f32) {
        let lo = self.domain.lo().get(channel).copied().unwrap_or(0.0);
        let hi = self.domain.hi().get(channel).copied().unwrap_or(1.0);
        Self::place(x, lo, hi, u32::from(self.size))
    }

    /// The one definition of the step: map `x` through the bounds `lo` and `hi`, then place it in
    /// a cell of an axis of `n` nodes.
    //
    // Inlining (SPEC-034): `place`, `locate`, `interpolate` and `tetrahedral_at` are
    // `#[inline(always)]`, and `eval`, `locate_channel`, `corners` and `Lut1d::eval_channel` are
    // `#[inline]`, because giving the general and `u8` paths one definition of each step otherwise
    // left them out of the `apply_*` loops: `tetrahedral_u16_rgb` and `tetrahedral_f32_rgb` fell
    // about 25% on the host. `eval::trilinear` stays unhinted: hinting it brought the loss back.
    // The bench gate is what checks this; see docs/benchmarks.md "After SPEC-034" before changing
    // any of these hints.
    #[inline(always)]
    fn place(x: f32, lo: f32, hi: f32, n: u32) -> (u32, f32) {
        eval::cell(eval::map(x, lo, hi), n)
    }

    /// Maps each channel through its own domain bounds and places it in a cell: the cell's low
    /// corner and the fractions inside it (the steps both interpolations share), each as
    /// `locate_channel` does it. The bounds are read once, not per channel.
    #[inline(always)]
    pub(crate) fn locate(&self, rgb: [f32; 3]) -> ([u32; 3], [f32; 3]) {
        let n = u32::from(self.size);
        let [lo_r, lo_g, lo_b] = self.domain.lo();
        let [hi_r, hi_g, hi_b] = self.domain.hi();
        let [r, g, b] = rgb;
        let (ir, fr) = Self::place(r, lo_r, hi_r, n);
        let (ig, fg) = Self::place(g, lo_g, hi_g, n);
        let (ib, fb) = Self::place(b, lo_b, hi_b, n);
        ([ir, ig, ib], [fr, fg, fb])
    }

    /// The interpolation of a located point: with [`Interp::Trilinear`] the eight corners of
    /// the cell reduced by `eval::trilinear`, with [`Interp::Tetrahedral`] `tetrahedral_at`.
    ///
    /// `None` if a corner does not exist, which cannot happen for the output of `locate`
    /// (`i <= size - 2` on every axis). No wildcard arm: a new variant must be handled here
    /// before the crate builds.
    #[inline(always)]
    pub(crate) fn interpolate(
        &self,
        at: [u32; 3],
        f: [f32; 3],
        interp: Interp,
    ) -> Option<[f32; 3]> {
        match interp {
            Interp::Trilinear => self.corners(at).map(|corners| eval::trilinear(&corners, f)),
            Interp::Tetrahedral => self.tetrahedral_at(at, f),
        }
    }

    /// The tetrahedral step (DEC-006) from the four corners it uses: `c000`, the two middle
    /// corners of the path and `c111`, found from one base index and the strides 1, `N` and
    /// `N * N`. The tetrahedron comes from [`TETRA_CASES`] by the three comparisons, with no
    /// branch on them. Weights and sum are those of `eval::tetrahedral`, in the same order.
    /// `None` if an index does not exist.
    #[inline(always)]
    fn tetrahedral_at(&self, at: [u32; 3], f: [f32; 3]) -> Option<[f32; 3]> {
        let [fr, fg, fb] = f;
        let k = usize::from(fr >= fg) | (usize::from(fg >= fb) << 1) | (usize::from(fr >= fb) << 2);
        let case = TETRA_CASES.get(k)?;
        let n = usize::from(self.size);
        let n2 = n.checked_mul(n)?;
        let [ir, ig, ib] = at;
        let base = usize::try_from(ir)
            .ok()?
            .checked_add(n.checked_mul(usize::try_from(ig).ok()?)?)?
            .checked_add(n2.checked_mul(usize::try_from(ib).ok()?)?)?;
        // The fourth entries are never chosen; they make `& 3` a proof of range.
        let strides = [1, n, n2, 0];
        let fractions = [fr, fg, fb, 0.0];
        let [axis_a, axis_b, axis_c] = case.axes;
        let stride_a = *strides.get(usize::from(axis_a & 3))?;
        let stride_b = *strides.get(usize::from(axis_b & 3))?;
        let a = *fractions.get(usize::from(axis_a & 3))?;
        let b = *fractions.get(usize::from(axis_b & 3))?;
        let c = *fractions.get(usize::from(axis_c & 3))?;
        let i1 = base.checked_add(stride_a)?;
        let i2 = i1.checked_add(stride_b)?;
        let i3 = base.checked_add(1)?.checked_add(n)?.checked_add(n2)?;
        let [r000, g000, b000] = *self.table.get(base)?;
        let [r1, g1, b1] = *self.table.get(i1)?;
        let [r2, g2, b2] = *self.table.get(i2)?;
        let [r111, g111, b111] = *self.table.get(i3)?;
        // The weights are formed before any product.
        let w0 = 1.0 - a;
        let w1 = a - b;
        let w2 = b - c;
        let w3 = c;
        let channel =
            |p0: f32, p1: f32, p2: f32, p3: f32| (((w0 * p0) + (w1 * p1)) + (w2 * p2)) + (w3 * p3);
        Some([
            channel(r000, r1, r2, r111),
            channel(g000, g1, g2, g111),
            channel(b000, b1, b2, b111),
        ])
    }

    /// The eight corner entries of the cell whose low corner is `at`, in the order
    /// `corners[dr + 2*dg + 4*db]`; `None` if an index does not exist.
    #[inline]
    fn corners(&self, at: [u32; 3]) -> Option<[[f32; 3]; 8]> {
        let n = usize::from(self.size);
        let n2 = n.checked_mul(n)?;
        let [ir, ig, ib] = at;
        let fetch = |dr: u32, dg: u32, db: u32| -> Option<[f32; 3]> {
            let r = usize::try_from(ir.saturating_add(dr)).ok()?;
            let g = usize::try_from(ig.saturating_add(dg)).ok()?;
            let b = usize::try_from(ib.saturating_add(db)).ok()?;
            let index = r
                .checked_add(n.checked_mul(g)?)?
                .checked_add(n2.checked_mul(b)?)?;
            self.table.get(index).copied()
        };
        Some([
            fetch(0, 0, 0)?,
            fetch(1, 0, 0)?,
            fetch(0, 1, 0)?,
            fetch(1, 1, 0)?,
            fetch(0, 0, 1)?,
            fetch(1, 0, 1)?,
            fetch(0, 1, 1)?,
            fetch(1, 1, 1)?,
        ])
    }

    /// Gives the table back without copying.
    pub fn into_table(self) -> Box<[[f32; 3]]> {
        self.table
    }

    fn check(size: u16) -> Result<(), SizeError> {
        check_size(
            u32::from(size),
            u32::from(Self::MIN_SIZE),
            u32::from(Self::MAX_SIZE),
        )
    }

    /// `size^3`, with the arithmetic checked even though the size cap makes overflow
    /// impossible on targets with a 32-bit or wider `usize`.
    fn len_for(size: u16) -> Result<usize, SizeError> {
        let n = usize::from(size);
        n.checked_mul(n)
            .and_then(|square| square.checked_mul(n))
            .ok_or(SizeError::OutOfRange {
                size: u32::from(size),
                min: u32::from(Self::MIN_SIZE),
                max: u32::from(Self::MAX_SIZE),
            })
    }

    /// Visits every node in table order (red fastest) with its index and coordinate,
    /// storing what `visit` returns. The size must already be checked and `len` is `size^3`.
    fn fill<E>(
        size: u16,
        len: usize,
        domain: Domain,
        mut visit: impl FnMut(usize, [f32; 3]) -> Result<[f32; 3], E>,
    ) -> Result<Lut3d, E> {
        let nodes = axis(&domain, u32::from(size));
        let mut table: Vec<[f32; 3]> = Vec::with_capacity(len);
        for blue in &nodes {
            for green in &nodes {
                for red in &nodes {
                    let [r, _, _] = *red;
                    let [_, g, _] = *green;
                    let [_, _, b] = *blue;
                    let value = visit(table.len(), [r, g, b])?;
                    table.push(value);
                }
            }
        }
        Ok(Lut3d {
            size,
            domain,
            table: table.into_boxed_slice(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Domain, Interp, Lut3d, TETRA_CASES, eval};
    use alloc::vec::Vec;

    fn step(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    /// A uniform value in [0, 1) with 24 random bits.
    fn unit(state: &mut u64) -> f32 {
        let bits = u16::try_from(step(state) >> 48).unwrap();
        let low = u16::try_from((step(state) >> 48) & 0xFF).unwrap();
        // 16 + 8 = 24 bits, exact in an f32.
        (f32::from(bits) * 256.0 + f32::from(low)) / 16_777_216.0
    }

    /// A table of random entries in [-1, 1.5), so negative entries occur.
    fn table(size: u16, domain: Domain, seed: u64) -> Lut3d {
        let mut state = seed;
        Lut3d::bake(size, domain, |_| {
            [
                unit(&mut state) * 2.5 - 1.0,
                unit(&mut state) * 2.5 - 1.0,
                unit(&mut state) * 2.5 - 1.0,
            ]
        })
        .unwrap()
    }

    fn odd_domain() -> Domain {
        Domain::new([-0.25, 0.5, -2.0], [1.5, 3.0, 0.75]).unwrap()
    }

    fn bits(v: [f32; 3]) -> [u32; 3] {
        v.map(f32::to_bits)
    }

    /// The 8-corner reference: `eval::tetrahedral` on `corners` (NaN triple if none).
    fn reference_at(lut: &Lut3d, at: [u32; 3], f: [f32; 3]) -> [f32; 3] {
        match lut.corners(at) {
            Some(c) => eval::tetrahedral(&c, f),
            None => [f32::NAN; 3],
        }
    }

    /// The whole reference path: locate, then the 8-corner reduction.
    fn reference(lut: &Lut3d, rgb: [f32; 3]) -> [f32; 3] {
        let (at, f) = lut.locate(rgb);
        match lut.corners(at) {
            Some(corners) => eval::tetrahedral(&corners, f),
            None => rgb,
        }
    }

    /// Checks the fast step and `eval` against the reference at `rgb`.
    fn check_rgb(lut: &Lut3d, rgb: [f32; 3]) {
        let want = reference(lut, rgb);
        let (at, f) = lut.locate(rgb);
        let fast = lut.tetrahedral_at(at, f).unwrap();
        assert_eq!(
            bits(fast),
            bits(want),
            "step: rgb {rgb:?} at {at:?} f {f:?}"
        );
        let got = lut.eval(rgb, Interp::Tetrahedral);
        assert_eq!(bits(got), bits(want), "eval: rgb {rgb:?}");
    }

    /// The nested-branch rule of `eval::tetrahedral`, restated: given the three comparison
    /// results (`fr >= fg`, `fg >= fb`, `fr >= fb`), the axes of `a, b, c` and the corner
    /// indices (`dr + 2*dg + 4*db`) of `c1` and `c2`.
    fn branch_rule(rg: bool, gb: bool, rb: bool) -> ([u8; 3], usize, usize) {
        if rg {
            if gb {
                ([0, 1, 2], 1, 3)
            } else if rb {
                ([0, 2, 1], 1, 5)
            } else {
                ([2, 0, 1], 4, 5)
            }
        } else if rb {
            ([1, 0, 2], 2, 3)
        } else if gb {
            ([1, 2, 0], 2, 6)
        } else {
            ([2, 1, 0], 4, 6)
        }
    }

    #[test]
    fn tetra_case_table_matches_branches() {
        for k in 0..8_usize {
            let (rg, gb, rb) = (k & 1 != 0, k & 2 != 0, k & 4 != 0);
            let (axes, c1, c2) = branch_rule(rg, gb, rb);
            let case = TETRA_CASES.get(k).unwrap();
            assert_eq!(case.axes, axes, "k = {k}: fraction order");
            // The middle corners follow from the order: one step along `a`, then along `b`.
            let [a, b, _] = case.axes;
            assert_eq!(1_usize << a, c1, "k = {k}: first middle corner");
            assert_eq!((1_usize << a) | (1_usize << b), c2, "k = {k}: second");
        }
    }

    /// For the six reachable patterns the branch rule is also what `eval::tetrahedral`
    /// does: a unit entry on one corner shows up in the result only if that corner is on
    /// the path.
    #[test]
    fn tetra_case_table_matches_reference_paths() {
        let orders: [[f32; 3]; 6] = [
            [0.75, 0.5, 0.25],
            [0.75, 0.25, 0.5],
            [0.5, 0.75, 0.25],
            [0.25, 0.75, 0.5],
            [0.5, 0.25, 0.75],
            [0.25, 0.5, 0.75],
        ];
        for f in orders {
            let [fr, fg, fb] = f;
            let k =
                usize::from(fr >= fg) | (usize::from(fg >= fb) << 1) | (usize::from(fr >= fb) << 2);
            let case = TETRA_CASES.get(k).unwrap();
            let [a, b, _] = case.axes;
            let on_path = [0, 1_usize << a, (1_usize << a) | (1_usize << b), 7];
            for j in 0..8_usize {
                let mut corners = [[0.0_f32; 3]; 8];
                corners.get_mut(j).unwrap()[0] = 1.0;
                let weight = eval::tetrahedral(&corners, f)[0];
                assert_eq!(weight != 0.0, on_path.contains(&j), "f {f:?}, corner {j}");
            }
        }
    }

    /// Lattice points and cell-edge midpoints on every axis of each table.
    #[test]
    fn tetra_fast_matches_reference_on_grid() {
        for size in [2_u16, 3, 17, 33] {
            let lut = table(size, odd_domain(), 0x9E37_79B9_7F4A_7C15 ^ u64::from(size));
            let halves = 2 * u32::from(size - 1);
            let [lo_r, lo_g, lo_b] = lut.domain().lo();
            let [hi_r, hi_g, hi_b] = lut.domain().hi();
            // Position j of `halves` equal parts of the span: a node when j is even, a cell
            // edge's midpoint when odd.
            let pos = |lo: f32, hi: f32, j: u32| {
                let t = f32::from(u16::try_from(j).unwrap())
                    / f32::from(u16::try_from(halves).unwrap());
                lo + (hi - lo) * t
            };
            for jb in 0..=halves {
                for jg in 0..=halves {
                    for jr in 0..=halves {
                        let rgb = [
                            pos(lo_r, hi_r, jr),
                            pos(lo_g, hi_g, jg),
                            pos(lo_b, hi_b, jb),
                        ];
                        check_rgb(&lut, rgb);
                    }
                }
            }
        }
    }

    /// Every tie pattern, exactly, in several cells: fractions from a small set so that every
    /// equality among the three occurs, at the cell level (no domain mapping involved).
    #[test]
    fn tetra_fast_matches_reference_on_ties() {
        let fractions = [0.0_f32, 0.25, 0.5, 0.75, 1.0, -0.0];
        for size in [2_u16, 3, 17] {
            let lut = table(size, Domain::UNIT, 7 + u64::from(size));
            let top = u32::from(size - 2);
            let cells = [0, top / 2, top];
            for ib in cells {
                for ig in cells {
                    for ir in cells {
                        for fr in fractions {
                            for fg in fractions {
                                for fb in fractions {
                                    let (at, f) = ([ir, ig, ib], [fr, fg, fb]);
                                    let want = reference_at(&lut, at, f);
                                    let got = lut.tetrahedral_at(at, f).unwrap();
                                    assert_eq!(bits(got), bits(want), "at {at:?} f {f:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Special inputs on every axis, in every combination.
    #[test]
    fn tetra_fast_matches_reference_on_special_inputs() {
        let lut = table(17, odd_domain(), 99);
        let lo = lut.domain().lo();
        let hi = lut.domain().hi();
        let axis_values = |ch: usize| -> Vec<f32> {
            let (l, h) = (lo.get(ch).copied().unwrap(), hi.get(ch).copied().unwrap());
            Vec::from([
                0.0,
                1.0,
                -0.0,
                f32::NAN,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::MIN_POSITIVE.next_down(),
                f32::MAX,
                f32::MIN,
                l,
                h,
                l.next_down(),
                h.next_up(),
                l.next_up(),
                h.next_down(),
            ])
        };
        let (rs, gs, bs) = (axis_values(0), axis_values(1), axis_values(2));
        for &r in &rs {
            for &g in &gs {
                for &b in &bs {
                    check_rgb(&lut, [r, g, b]);
                }
            }
        }
    }

    fn random_check(size: u16, seed: u64) {
        let lut = table(size, odd_domain(), seed);
        let lo = lut.domain().lo();
        let hi = lut.domain().hi();
        let mut state = 0x0123_4567_89AB_CDEF ^ seed;
        for _ in 0..1_000_000 {
            let mut rgb = [0.0_f32; 3];
            for (v, (l, h)) in rgb.iter_mut().zip(lo.into_iter().zip(hi)) {
                // The domain widened by 10% of its span on each side, so clamping runs.
                let span = h - l;
                *v = (l - 0.1 * span) + (1.2 * span) * unit(&mut state);
            }
            check_rgb(&lut, rgb);
        }
    }

    #[test]
    fn tetra_fast_matches_reference_random() {
        random_check(33, 1);
        random_check(65, 2);
    }

    /// Entries chosen from a few values, zeros of both signs among them, so channels sum to
    /// zero at ties and the sign of that zero is exercised.
    #[test]
    fn tetra_fast_matches_reference_on_zero_sums() {
        let values = [-1.0_f32, -0.5, -0.0, 0.0, 0.5, 1.0];
        let fractions = [0.0_f32, 0.25, 0.5, 0.75, 1.0];
        let mut state = 0xDEAD_BEEF_u64;
        for _ in 0..400 {
            let mut entries: Vec<[f32; 3]> = Vec::new();
            for _ in 0..8 {
                let mut e = [0.0_f32; 3];
                for v in &mut e {
                    let pick = usize::try_from(step(&mut state) % 6).unwrap();
                    *v = values.get(pick).copied().unwrap();
                }
                entries.push(e);
            }
            let lut = Lut3d::from_table(2, Domain::UNIT, entries.into_boxed_slice()).unwrap();
            for fr in fractions {
                for fg in fractions {
                    for fb in fractions {
                        let f = [fr, fg, fb];
                        let want = reference_at(&lut, [0, 0, 0], f);
                        let got = lut.tetrahedral_at([0, 0, 0], f).unwrap();
                        assert_eq!(bits(got), bits(want), "f {f:?}");
                    }
                }
            }
        }
    }
}
