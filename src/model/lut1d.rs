//! The one-dimensional lookup table (per-channel curves).

use super::{Domain, axis, check_size, first_non_finite, non_finite_channel};
use crate::error::{SizeError, TableError};
use crate::eval;
use alloc::{boxed::Box, vec::Vec};

/// `size` nodes over a [`Domain`]; each entry holds the three channel values of one node.
///
/// Node `k` is table index `k`. Every entry is finite; entries are never clamped, so
/// values below 0 or above 1, negative zero and subnormals are stored as given.
#[derive(Debug, Clone, PartialEq)]
pub struct Lut1d {
    size: u32,
    domain: Domain,
    table: Box<[[f32; 3]]>,
}

impl Lut1d {
    /// The smallest accepted size.
    pub const MIN_SIZE: u32 = 2;
    /// The largest accepted size.
    pub const MAX_SIZE: u32 = 65_536;

    /// The identity table over [`Domain::UNIT`]: each entry equals its node coordinate.
    ///
    /// Equal to `Lut1d::bake(size, Domain::UNIT, |c| c)`.
    pub fn identity(size: u32) -> Result<Lut1d, SizeError> {
        check_size(size, Self::MIN_SIZE, Self::MAX_SIZE)?;
        Ok(Lut1d {
            size,
            domain: Domain::UNIT,
            table: axis(&Domain::UNIT, size).into_boxed_slice(),
        })
    }

    /// Samples `f` at every node and stores the results.
    ///
    /// `f` receives the node coordinate of channel `c` in component `c` (DEC-006:
    /// `lo + (hi - lo) * (k / (N - 1))`, with the first and last nodes exactly `lo` and
    /// `hi`) and is called once per node in order, never after an error. The size is
    /// checked before anything is allocated; the first non-finite result stops the bake
    /// with [`TableError::NonFinite`].
    pub fn bake(
        size: u32,
        domain: Domain,
        mut f: impl FnMut([f32; 3]) -> [f32; 3],
    ) -> Result<Lut1d, TableError> {
        check_size(size, Self::MIN_SIZE, Self::MAX_SIZE)?;
        let nodes = axis(&domain, size);
        let mut table: Vec<[f32; 3]> = Vec::with_capacity(nodes.len());
        for node in nodes {
            let value = f(node);
            if let Some(channel) = non_finite_channel(value) {
                return Err(TableError::NonFinite {
                    index: table.len(),
                    channel,
                });
            }
            table.push(value);
        }
        Ok(Lut1d {
            size,
            domain,
            table: table.into_boxed_slice(),
        })
    }

    /// Takes ownership of an already-built table.
    ///
    /// Checks, in order: the size, then the length (`size` entries), then the first
    /// non-finite entry in table order.
    pub fn from_table(
        size: u32,
        domain: Domain,
        rgb: Box<[[f32; 3]]>,
    ) -> Result<Lut1d, TableError> {
        check_size(size, Self::MIN_SIZE, Self::MAX_SIZE)?;
        // The size cap keeps this inside every supported `usize`; the fallback only
        // keeps the conversion total.
        let expected = usize::try_from(size).map_err(|_| SizeError::OutOfRange {
            size,
            min: Self::MIN_SIZE,
            max: Self::MAX_SIZE,
        })?;
        if rgb.len() != expected {
            return Err(TableError::Length {
                expected,
                found: rgb.len(),
            });
        }
        if let Some((index, channel)) = first_non_finite(&rgb) {
            return Err(TableError::NonFinite { index, channel });
        }
        Ok(Lut1d {
            size,
            domain,
            table: rgb,
        })
    }

    /// Number of nodes.
    pub fn size(&self) -> u32 {
        self.size
    }

    /// The input range the table covers.
    pub fn domain(&self) -> Domain {
        self.domain
    }

    /// The entries; entry `k` holds the three channel values at node `k`.
    pub fn table(&self) -> &[[f32; 3]] {
        &self.table
    }

    /// Evaluates the table at `rgb`: linear interpolation per channel (DEC-006).
    ///
    /// Each channel is mapped through its own domain bounds and clamped to them (NaN goes to
    /// the domain minimum, infinities to the nearer bound), placed in a cell, and
    /// interpolated as `(a * (1 - f)) + (b * f)`. The result is never clamped, so table
    /// entries below 0 or above 1 come through. Input at the top of the domain lands in the
    /// last cell with `f = 1` and returns the last node. The same input gives the same bits
    /// on every platform.
    ///
    /// The output is finite for every input when every entry is at most `1e37` in magnitude,
    /// which holds for every parsed table: a channel is one linear step, at most twice its larger
    /// input. No bound is claimed for larger entries.
    pub fn eval(&self, rgb: [f32; 3]) -> [f32; 3] {
        let [r, g, b] = rgb;
        [
            self.eval_channel(0, r),
            self.eval_channel(1, g),
            self.eval_channel(2, b),
        ]
    }

    /// One channel of [`Lut1d::eval`]: `x` mapped through channel `channel`'s domain bounds,
    /// placed in a cell and interpolated between that channel's two entries. Per channel, so a
    /// table of 8-bit inputs can be built from it (SPEC-034).
    ///
    /// If an entry were missing (`i <= size - 2`, so none is) or `channel` were not 0, 1 or 2,
    /// `x` comes back unchanged instead of a panic.
    #[inline]
    pub(crate) fn eval_channel(&self, channel: usize, x: f32) -> f32 {
        let lo = self.domain.lo().get(channel).copied().unwrap_or(0.0);
        let hi = self.domain.hi().get(channel).copied().unwrap_or(1.0);
        let t = eval::map(x, lo, hi);
        let (i, f) = eval::cell(t, self.size);
        let next = i.saturating_add(1);
        // `i <= size - 2`, so both rows exist and the conversions cannot fail; if that
        // were ever not so, the channel comes back unchanged instead of panicking.
        let ends = usize::try_from(i)
            .ok()
            .zip(usize::try_from(next).ok())
            .and_then(|(i, next)| {
                let a = self.table.get(i)?.get(channel)?;
                let b = self.table.get(next)?.get(channel)?;
                Some((*a, *b))
            });
        match ends {
            Some((a, b)) => eval::lerp(a, b, f),
            None => x,
        }
    }

    /// Gives the table back without copying.
    pub fn into_table(self) -> Box<[[f32; 3]]> {
        self.table
    }
}
