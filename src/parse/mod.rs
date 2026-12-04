//! The reader core: lines, tokens, numbers and size limits, with one rule table.
//!
//! Nothing here builds a table or a cube; the file-level parser sits on top of this layer.
//! Every lenient-versus-strict decision is made by [`diag::outcome`].

pub(crate) mod diag;
pub(crate) mod keyword;
pub(crate) mod limits;
pub(crate) mod lines;
pub(crate) mod number;
pub(crate) mod options;

pub use diag::{NumberError, ParseError, ParseErrorKind, Warning, WarningKind};
pub use options::ParseOptions;
