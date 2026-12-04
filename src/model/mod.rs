//! The validated table types and the helpers they share.

mod cube;
mod domain;
mod lut1d;
mod lut3d;

pub use cube::{Body, Cube, Dialect, VideoRange};
pub use domain::Domain;
pub use lut1d::Lut1d;
pub use lut3d::Lut3d;

use crate::error::SizeError;
use alloc::vec::Vec;

/// Rejects a size outside `[min, max]` before anything is allocated.
pub(crate) fn check_size(size: u32, min: u32, max: u32) -> Result<(), SizeError> {
    if size < min || size > max {
        Err(SizeError::OutOfRange { size, min, max })
    } else {
        Ok(())
    }
}

/// The coordinates of every node along one axis: one entry per node, holding that
/// node's coordinate in each channel.
///
/// Node `k` of `n` is `lo + (hi - lo) * (k / (n - 1))` per channel (DEC-006), with the
/// first and last nodes set exactly to `lo` and `hi`: the formula's last node can miss
/// `hi` by one unit in the last place. Only `+ - * /` and conversions are used, and the
/// operation order is part of the contract.
pub(crate) fn axis(domain: &Domain, n: u32) -> Vec<[f32; 3]> {
    let [lo_r, lo_g, lo_b] = domain.lo();
    let [hi_r, hi_g, hi_b] = domain.hi();
    let last = n.saturating_sub(1);
    let denominator = last as f32;
    let mut nodes = Vec::with_capacity(usize::try_from(n).unwrap_or(0));
    for k in 0..n {
        let node = if k == 0 {
            [lo_r, lo_g, lo_b]
        } else if k == last {
            [hi_r, hi_g, hi_b]
        } else {
            let t = k as f32 / denominator;
            [
                lo_r + (hi_r - lo_r) * t,
                lo_g + (hi_g - lo_g) * t,
                lo_b + (hi_b - lo_b) * t,
            ]
        };
        nodes.push(node);
    }
    nodes
}

/// The channel of the first non-finite value in one entry, lowest channel first.
pub(crate) fn non_finite_channel(entry: [f32; 3]) -> Option<u8> {
    let [r, g, b] = entry;
    if !r.is_finite() {
        Some(0)
    } else if !g.is_finite() {
        Some(1)
    } else if !b.is_finite() {
        Some(2)
    } else {
        None
    }
}

/// The position of the first non-finite value: lowest entry, then lowest channel.
pub(crate) fn first_non_finite(table: &[[f32; 3]]) -> Option<(usize, u8)> {
    table
        .iter()
        .enumerate()
        .find_map(|(index, entry)| non_finite_channel(*entry).map(|channel| (index, channel)))
}
