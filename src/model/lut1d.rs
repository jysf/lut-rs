//! The one-dimensional lookup table (per-channel curves).

use super::{Domain, axis, check_size, first_non_finite, non_finite_channel};
use crate::error::{SizeError, TableError};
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

    /// Evaluates the table at `rgb` (stub).
    pub fn eval(&self, rgb: [f32; 3]) -> [f32; 3] {
        rgb
    }

    /// Gives the table back without copying.
    pub fn into_table(self) -> Box<[[f32; 3]]> {
        self.table
    }
}
