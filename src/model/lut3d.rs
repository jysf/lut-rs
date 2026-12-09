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
    pub fn eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3] {
        // No wildcard arm: a new variant must be handled here before the crate builds.
        match interp {
            Interp::Trilinear => self.eval_with(rgb, eval::trilinear),
            Interp::Tetrahedral => self.eval_with(rgb, eval::tetrahedral),
        }
    }

    /// Maps, places in a cell and fetches the corners (the steps both interpolations share),
    /// then reduces them with `reduce`.
    fn eval_with(
        &self,
        rgb: [f32; 3],
        reduce: fn(&[[f32; 3]; 8], [f32; 3]) -> [f32; 3],
    ) -> [f32; 3] {
        let n = u32::from(self.size);
        let [lo_r, lo_g, lo_b] = self.domain.lo();
        let [hi_r, hi_g, hi_b] = self.domain.hi();
        let [r, g, b] = rgb;
        let (ir, fr) = eval::cell(eval::map(r, lo_r, hi_r), n);
        let (ig, fg) = eval::cell(eval::map(g, lo_g, hi_g), n);
        let (ib, fb) = eval::cell(eval::map(b, lo_b, hi_b), n);
        match self.corners([ir, ig, ib]) {
            Some(corners) => reduce(&corners, [fr, fg, fb]),
            // `i <= size - 2` on every axis, so all eight corners exist and this arm cannot
            // be reached; if it ever were, the input comes back instead of a panic.
            None => rgb,
        }
    }

    /// The eight corner entries of the cell whose low corner is `at`, in the order
    /// `corners[dr + 2*dg + 4*db]`; `None` if an index does not exist.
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
