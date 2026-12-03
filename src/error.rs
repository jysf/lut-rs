//! Typed errors returned by the table constructors.
//!
//! Every error is a plain value that names what was wrong and where, so callers can
//! report it without parsing text. The `Display` output is one line without a trailing
//! newline, suitable for a command-line tool.

use core::fmt;

/// A [`Domain`](crate::Domain) was rejected by [`Domain::new`](crate::Domain::new).
///
/// `channel` is 0, 1 or 2 for red, green or blue. Checks run channel by channel; within
/// a channel a non-finite bound is reported before an inverted pair, and that before a
/// non-finite span.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DomainError {
    /// A lower or upper bound is NaN or infinite.
    NonFinite {
        /// The offending channel.
        channel: u8,
    },
    /// The lower bound is not strictly below the upper bound (equal bounds are rejected).
    Inverted {
        /// The offending channel.
        channel: u8,
    },
    /// Both bounds are finite but `hi - lo` overflows, which would make the evaluation
    /// divisor infinite.
    SpanNotFinite {
        /// The offending channel.
        channel: u8,
    },
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite { channel } => {
                write!(f, "domain bound for channel {channel} is not finite")
            }
            Self::Inverted { channel } => write!(
                f,
                "domain for channel {channel} needs a lower bound below the upper bound"
            ),
            Self::SpanNotFinite { channel } => {
                write!(f, "domain span for channel {channel} is not finite")
            }
        }
    }
}

impl core::error::Error for DomainError {}

/// A table size is outside the range the type supports.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SizeError {
    /// `size` is below `min` or above `max` (both inclusive limits).
    OutOfRange {
        /// The requested size.
        size: u32,
        /// The smallest accepted size.
        min: u32,
        /// The largest accepted size.
        max: u32,
    },
}

impl fmt::Display for SizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange { size, min, max } => write!(
                f,
                "table size {size} is outside the supported range {min} to {max}"
            ),
        }
    }
}

impl core::error::Error for SizeError {}

/// A table was rejected by `bake` or `from_table`.
///
/// Checks run in this order: size, then length, then the first non-finite entry in
/// table order (lowest index, then lowest channel).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TableError {
    /// The size is out of range.
    Size(SizeError),
    /// The table does not hold the number of entries the size implies.
    Length {
        /// The number of entries the size implies.
        expected: usize,
        /// The number of entries supplied.
        found: usize,
    },
    /// An entry holds NaN or infinity.
    NonFinite {
        /// Index of the entry (an entry is one `[f32; 3]`, not one float).
        index: usize,
        /// The offending channel: 0, 1 or 2.
        channel: u8,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size(inner) => inner.fmt(f),
            Self::Length { expected, found } => {
                write!(f, "table has {found} entries but {expected} are required")
            }
            Self::NonFinite { index, channel } => write!(
                f,
                "table entry {index} has a non-finite value in channel {channel}"
            ),
        }
    }
}

impl core::error::Error for TableError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Size(inner) => Some(inner),
            _ => None,
        }
    }
}

impl From<SizeError> for TableError {
    fn from(value: SizeError) -> Self {
        Self::Size(value)
    }
}
