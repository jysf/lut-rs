//! A small, pure-Rust library for `.cube` colour lookup tables.
//!
//! Status: the validated table types ([`Domain`], [`Lut1d`], [`Lut3d`]) and their
//! construction errors exist, and so does the `.cube` reader: [`parse`] turns the bytes of an
//! Adobe or a Resolve file (a 1D table, a 3D table, or a 1D shaper followed by a 3D table) into a
//! [`Cube`] (a title, header comments, unknown keywords, a [`Body`], the [`Dialect`] and the
//! [`VideoRange`] flags) with the warnings it tolerated ([`Parsed`], [`ParseOptions`],
//! [`ParseError`], [`Warning`]), in a lenient or a strict mode. [`write`] turns a [`Cube`] back
//! into the text of one dialect ([`WriteOptions`], [`Precision`], [`WriteError`]): LF line
//! endings, the same bytes on every platform, and a cube the reader reads back bit for bit.
//! A cube also records the colour encoding it expects and produces ([`Encoding`], [`Space`]) in
//! one versioned header comment, `# lut-rs v1: input=<space> output=<space>`; the crate never
//! converts between encodings.
//! A 1D table evaluates ([`Lut1d::eval`]), a 3D table evaluates trilinearly or tetrahedrally
//! ([`Lut3d::eval`] with [`Interp::Trilinear`] or [`Interp::Tetrahedral`]), and a whole [`Cube`]
//! evaluates its shaper and then its 3D table ([`Cube::eval`]), all under the numeric contract
//! (DEC-006). [`Cube::apply_f32`] applies a cube to an interleaved `f32` buffer in place (RGB,
//! RGBA or BGRA, alpha untouched, a uniform or per-pixel [`Strength`]). [`Cube::apply_u16`] and
//! [`Cube::apply_u8`] do the same on integer buffers: bit for bit `apply_f32` on `v / max`, then
//! rounding half up and saturating.
//! A 3D table exports for the GPU as RGBA `f32` or binary16 bits ([`Lut3d::to_rgba_f32`],
//! [`Lut3d::to_rgba_f16_bits`] with its [`F16Overflow`] error, [`Lut3d::to_rgba_f16_bits_saturating`]),
//! with the addressing and the parity tolerance documented (DEC-008).
//!
//! Design constraints that already hold:
//!
//! - **Zero dependencies.** `[dependencies]` is empty and stays that way.
//! - **`no_std + alloc`.** The crate uses `core` and `alloc`; the optional `std`
//!   feature only adds `extern crate std` for I/O helpers.
//! - **No `unsafe`, no panics.** `unsafe` is forbidden crate-wide and the panicking
//!   constructs (`unwrap`, `expect`, indexing, `panic!`, unchecked arithmetic) are
//!   denied by lint in library code.
//! - **Numeric contract pending.** The exact numeric behaviour (bit-identical results
//!   across platforms) is documented and tested as the evaluation code lands.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

#[cfg(test)]
#[macro_use]
mod doc_kinds;
mod apply;
mod encoding;
mod error;
mod eval;
mod gpu;
mod model;
mod parse;
mod write;

pub use apply::{Apply, Layout, Strength};
pub use encoding::{Encoding, LogCurve, Primaries, Space, Transfer};
pub use error::{ApplyError, DomainError, F16Overflow, SizeError, TableError};
pub use eval::Interp;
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
