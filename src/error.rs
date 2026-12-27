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

/// A pixel buffer or a per-pixel strength slice was rejected by an `apply_*` method.
///
/// The contiguous forms (`Cube::apply_f32`, `apply_u16`, `apply_u8`) check in this order: the
/// buffer length (`Length`), then the per-pixel slice length (`StrengthLength`). The strided forms
/// (`Cube::apply_f32_strided`, `apply_u16_strided`, `apply_u8_strided`) check the stride
/// (`Stride`), then the buffer length (`RowsLength`), then the per-pixel slice length
/// (`StrengthLength`). All run before any sample is written, so the buffer is unchanged on every
/// error.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApplyError {
    /// The buffer length is not a multiple of the layout's channel count. Never returned by the
    /// strided forms.
    Length {
        /// The buffer length, in samples.
        len: usize,
        /// The layout's samples per pixel: 3 or 4.
        channels: u8,
    },
    /// A per-pixel strength slice does not hold one value per pixel.
    StrengthLength {
        /// The number of pixels in the buffer (`width * height` for a strided call).
        pixels: usize,
        /// The number of strength values supplied.
        found: usize,
    },
    /// A strided call's stride is shorter than a row.
    Stride {
        /// The stride, in samples.
        stride: usize,
        /// The samples in a row (`width * channels`), or `usize::MAX` if that overflows.
        row: usize,
    },
    /// A strided call's buffer is shorter than its rows need.
    RowsLength {
        /// The buffer length, in samples.
        len: usize,
        /// The samples the rows need: `(height - 1) * stride + row`, or 0 for no rows; saturated
        /// at `usize::MAX`.
        needed: usize,
    },
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { len, channels } => write!(
                f,
                "pixel buffer length {len} is not a multiple of {channels} channels"
            ),
            Self::StrengthLength { pixels, found } => {
                write!(
                    f,
                    "per-pixel strength has {found} values for {pixels} pixels"
                )
            }
            Self::Stride { stride, row } => {
                write!(
                    f,
                    "row stride {stride} is shorter than a row of {row} samples"
                )
            }
            Self::RowsLength { len, needed } => write!(
                f,
                "pixel buffer length {len} is shorter than the {needed} samples its rows need"
            ),
        }
    }
}

impl core::error::Error for ApplyError {}

/// A table entry is outside the binary16 range, so `Lut3d::to_rgba_f16_bits` refused it
/// (DEC-008).
///
/// An entry is outside the range when its magnitude is 65520 or more: exactly the values the
/// IEEE 754 conversion would turn into infinity. Values in (65504, 65520) round to 65504 and
/// are not an error. Where several entries overflow, this one is the first in table order
/// (lowest index, then lowest channel).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct F16Overflow {
    /// Index of the entry (an entry is one `[f32; 3]`, not one float), as in
    /// [`TableError::NonFinite`].
    pub index: usize,
    /// The offending channel: 0, 1 or 2.
    pub channel: u8,
    /// The entry's value, as stored in the table (not rounded).
    pub value: f32,
}

impl fmt::Display for F16Overflow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "table entry {} has value {} in channel {}, outside the binary16 range",
            self.index, self.value, self.channel
        )
    }
}

impl core::error::Error for F16Overflow {}

/// A Hald image's pixels were rejected by [`lut_from_hald`](crate::lut_from_hald).
///
/// Checks run in this order: the level, then the pixel count (both before anything is
/// allocated), then the first non-finite value in pixel order, then channel order.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HaldError {
    /// The level is below `min` or above `max` (both inclusive limits).
    Level {
        /// The requested level.
        level: u16,
        /// The smallest accepted level.
        min: u16,
        /// The largest accepted level.
        max: u16,
    },
    /// The image does not hold `level^6` pixels.
    Length {
        /// The number of pixels the level implies.
        expected: usize,
        /// The number of pixels supplied.
        found: usize,
    },
    /// A pixel holds NaN or infinity.
    NonFinite {
        /// Index of the pixel (a pixel is one `[f32; 3]`, not one float).
        index: usize,
        /// The offending channel: 0, 1 or 2.
        channel: u8,
    },
}

impl fmt::Display for HaldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Level { level, min, max } => write!(
                f,
                "Hald level {level} is outside the supported range {min} to {max}"
            ),
            Self::Length { expected, found } => {
                write!(
                    f,
                    "Hald image has {found} pixels but {expected} are required"
                )
            }
            Self::NonFinite { index, channel } => write!(
                f,
                "Hald pixel {index} has a non-finite value in channel {channel}"
            ),
        }
    }
}

impl core::error::Error for HaldError {}
