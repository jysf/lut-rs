//! The per-channel input range a table covers.

use crate::error::DomainError;

/// The input range a table covers, per channel (red, green, blue).
///
/// Input outside the range is clamped by evaluation. A `Domain` that exists is valid:
/// every bound is finite, `lo < hi` in each channel and `hi - lo` is finite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Domain {
    lo: [f32; 3],
    hi: [f32; 3],
}

impl Domain {
    /// The unit domain: lower bound `[0, 0, 0]`, upper bound `[1, 1, 1]`.
    pub const UNIT: Domain = Domain {
        lo: [0.0, 0.0, 0.0],
        hi: [1.0, 1.0, 1.0],
    };

    /// Builds a domain from per-channel lower and upper bounds.
    ///
    /// Channels are checked in order 0, 1, 2 and the first violation is returned. Within
    /// a channel a non-finite bound is reported first, then `lo >= hi`
    /// ([`DomainError::Inverted`], so equal bounds are rejected), then a span `hi - lo`
    /// that overflows ([`DomainError::SpanNotFinite`]).
    pub fn new(lo: [f32; 3], hi: [f32; 3]) -> Result<Domain, DomainError> {
        for (channel, (&l, &h)) in (0u8..).zip(lo.iter().zip(hi.iter())) {
            if !l.is_finite() || !h.is_finite() {
                return Err(DomainError::NonFinite { channel });
            }
            if l >= h {
                return Err(DomainError::Inverted { channel });
            }
            if !(h - l).is_finite() {
                return Err(DomainError::SpanNotFinite { channel });
            }
        }
        Ok(Domain { lo, hi })
    }

    /// The lower bound of each channel.
    pub fn lo(&self) -> [f32; 3] {
        self.lo
    }

    /// The upper bound of each channel.
    pub fn hi(&self) -> [f32; 3] {
        self.hi
    }
}

impl Default for Domain {
    /// The unit domain.
    fn default() -> Self {
        Domain::UNIT
    }
}
