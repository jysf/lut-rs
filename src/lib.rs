//! A small, pure-Rust library for `.cube` colour lookup tables: read, write, build, evaluate and
//! apply 1D and 3D LUTs, with numerics that give the same bits on every supported platform.
//!
//! # Numeric contract
//!
//! The rules below are the whole promise; the crate does not claim more. The decision record is
//! [DEC-006](https://github.com/jysf/lut-rs/blob/main/decisions/DEC-006-numeric-contract-and-determinism.md).
//!
//! - **Same bits everywhere.** Evaluation, applying, writing, the derived tables, [`compare()`]
//!   and [`Cube::canonical_bytes`] use only IEEE-754 basic operations (`+ - * /`), comparisons
//!   and conversions. Output is bit-identical on x86_64, aarch64 and wasm32, except the bits of
//!   a NaN result, which arises only from non-finite input.
//! - **Domain mapping.** An input is mapped to the table's domain and clamped to \[0, 1\]; a NaN
//!   input reads as the domain minimum.
//! - **Grid nodes.** The result at a grid node is exact only where the scaled coordinate
//!   `s = t * (N - 1)` computes to an integer; otherwise it is within a bound that the crate's
//!   tests measure.
//! - **Integer paths.** [`Cube::apply_u16`] and [`Cube::apply_u8`] equal [`Cube::apply_f32`] on
//!   `v / max`, then rounding half up and saturating, bit for bit.
//! - **Strength.** A [`Strength`] of 0 leaves the pixel untouched, and a strength of 1 writes
//!   the LUT's output as it is, bit for bit. Strength is clamped to \[0, 1\], and NaN counts as 0.
//! - **Derived tables.** [`Lut3d::resample`] to another size and [`compose()`] are a bake of
//!   evaluation at the new nodes: each entry equals evaluation at its node, bit for bit (for
//!   `compose`, of the two cubes in turn). At the table's own size `resample` returns a copy.
//!   [`lut_from_hald`] keeps every pixel's bits.
//!
//! # Encoding note
//!
//! A `.cube` file has no field for the colour encoding of the data it expects. The crate records
//! one, in a versioned header comment (`# lut-rs v1: input=<space> output=<space>`, see
//! [`Encoding`] and [`Space`]), and never converts between encodings. It is metadata only.
//!
//! A table applied to data in another encoding gives wrong colours, even when every number is
//! right: a look made for display-encoded sRGB or Rec.709 input is not a look for scene-linear
//! or camera-log data. The input domain and the encoding are different things. The domain says
//! which numeric range the table covers ([`Domain`]), and the encoding says what those numbers
//! mean.
//!
//! # What the crate does
//!
//! - **Read** the bytes of an Adobe/IRIDAS or a DaVinci Resolve file with [`parse`] (a 1D table,
//!   a 3D table, or a 1D shaper followed by a 3D table), in a lenient or a strict mode, into a
//!   [`Cube`] and the warnings it tolerated ([`Parsed`], [`ParseOptions`], [`ParseError`],
//!   [`Warning`]). Table sizes are checked against limits before anything is allocated.
//! - **Write** a cube back with [`write()`] ([`WriteOptions`], [`Precision`], [`WriteError`]):
//!   LF line endings, the same bytes on every platform, and a cube the reader reads back bit
//!   for bit with [`Precision::RoundTrip`].
//! - **Build** tables with [`Lut1d::identity`], [`Lut1d::bake`], [`Lut1d::from_table`] and the
//!   [`Lut3d`] equivalents ([`Lut3d::identity`], [`Lut3d::bake`], [`Lut3d::from_table`]), which
//!   validate the size, the length and finiteness ([`TableError`], [`SizeError`]).
//! - **Evaluate** a 1D table ([`Lut1d::eval`]), a 3D table trilinearly or tetrahedrally
//!   ([`Lut3d::eval`] with [`Interp::Trilinear`] or [`Interp::Tetrahedral`]), or a whole [`Cube`],
//!   its shaper and then its 3D table ([`Cube::eval`]).
//! - **Derive** a 3D table: the same look at a new size ([`Lut3d::resample`]), two cubes in
//!   sequence as one table ([`compose()`]), or a table from a decoded Hald CLUT image
//!   ([`lut_from_hald`], [`HaldError`]).
//! - **Apply** a cube to an interleaved buffer in place, with RGB, RGBA or BGRA layouts, alpha
//!   untouched, and a uniform or per-pixel [`Strength`]: [`Cube::apply_f32`], [`Cube::apply_u16`]
//!   and [`Cube::apply_u8`]. A buffer with padded rows takes the strided forms
//!   ([`Cube::apply_f32_strided`], [`Cube::apply_u16_strided`], [`Cube::apply_u8_strided`], with
//!   [`Rows`]). `apply_u8` reads tables built once per call, and `apply_u16` does the same for
//!   some tables on large buffers, with the same output bits.
//! - **Compare** two cubes with [`compare()`] ([`CompareOptions`], [`Comparison`],
//!   [`CompareError`]): the p99 difference over a grid of sample points, and the maximum over
//!   that grid and the nodes of each cube's first table.
//! - **Hash a look** with [`Cube::canonical_bytes`]: one byte string per look, versioned by
//!   [`Cube::CANONICAL_VERSION`], in the format fixed by
//!   [DEC-016](https://github.com/jysf/lut-rs/blob/main/decisions/DEC-016-canonical-bytes-format-v1.md).
//! - **Export for the GPU.** A 3D table exports as RGBA `f32` or binary16 bits
//!   ([`Lut3d::to_rgba_f32`], [`Lut3d::to_rgba_f16_bits`] with its [`F16Overflow`] error, and
//!   [`Lut3d::to_rgba_f16_bits_saturating`]), with the addressing and the parity tolerance
//!   documented.
//!
//! # Design constraints
//!
//! - **Zero dependencies.** `[dependencies]` is empty and stays that way.
//! - **`no_std + alloc`.** The crate uses `core` and `alloc`; the optional `std` feature only
//!   adds `extern crate std`.
//! - **No `unsafe`, no panics.** `unsafe` is forbidden crate-wide, and the panicking constructs
//!   (`unwrap`, `expect`, indexing, `panic!`, unchecked arithmetic) are denied by lint in library
//!   code.
//! - **MSRV 1.90** (Rust edition 2024).
//!
//! # Example
//!
//! Bake a table that inverts each channel, wrap it in a [`Cube`], write it, read it back and
//! evaluate one colour:
//!
//! ```
//! use lut_rs::{
//!     Body, Cube, Dialect, Domain, Interp, Lut3d, ParseOptions, Precision, WriteOptions, parse,
//!     write,
//! };
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let lut = Lut3d::bake(17, Domain::UNIT, |[r, g, b]| [1.0 - r, 1.0 - g, 1.0 - b])?;
//! let cube = Cube::new(Body::D3(lut));
//!
//! let options = WriteOptions { dialect: Dialect::Resolve, precision: Precision::RoundTrip };
//! let text = write(&cube, &options)?;
//! let parsed = parse(text.as_bytes(), &ParseOptions::default())?;
//!
//! let out = parsed.cube.eval([0.25, 0.5, 0.75], Interp::Tetrahedral);
//! assert_eq!(out, [0.75, 0.5, 0.25]);
//! # Ok(())
//! # }
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

#[cfg(test)]
#[macro_use]
mod doc_kinds;
mod apply;
mod canonical;
mod compare;
mod compose;
mod encoding;
mod error;
mod eval;
mod fast_u16;
mod fast_u8;
mod gpu;
mod hald;
mod model;
mod parse;
mod write;

pub use apply::{Apply, Layout, Rows, Strength};
pub use compare::{CompareError, CompareOptions, Comparison, compare};
pub use compose::compose;
pub use encoding::{Encoding, LogCurve, Primaries, Space, Transfer};
pub use error::{ApplyError, DomainError, F16Overflow, HaldError, SizeError, TableError};
pub use eval::Interp;
pub use hald::lut_from_hald;
pub use model::{Body, Cube, Dialect, Domain, Lut1d, Lut3d, VideoRange};
pub use parse::{
    NumberError, ParseError, ParseErrorKind, ParseOptions, Parsed, Warning, WarningKind, parse,
};
pub use write::{Precision, TextError, TextField, WriteError, WriteOptions, WriteTable, write};

/// Compiles and runs the README's Rust example as a doctest (`cargo test`), so the front page a
/// user reads on crates.io cannot drift from the API.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// Crate-internal reader items re-exported so integration tests can reach them. Not part
/// of the documented surface and not stable: it changes or disappears without notice.
#[doc(hidden)]
pub mod __test_support {
    pub use crate::encoding::{Candidate, padding_len, read_comment};
    pub use crate::parse::diag::Sink;
    pub use crate::parse::keyword::{Case, Keyword, check_keyword, classify_keyword};
    pub use crate::parse::limits::{declared_1d_rows, declared_3d_rows};
    pub use crate::parse::lines::{Line, LineClass, Token, check_text, scan_lines, tokens};
    pub use crate::parse::number::{MAX_MAGNITUDE, parse_number};

    /// The shared domain-mapping step (DEC-006), for the node-bound measurement in
    /// `tests/eval_1d.rs`.
    pub fn map(x: f32, lo: f32, hi: f32) -> f32 {
        crate::eval::map(x, lo, hi)
    }

    /// The shared cell-selection step (DEC-006): the cell index and the fraction inside it.
    pub fn cell(t: f32, n: u32) -> (u32, f32) {
        crate::eval::cell(t, n)
    }
}
