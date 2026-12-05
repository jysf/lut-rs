//! The reader: lines, tokens, numbers and size limits, with one rule table, and the
//! file-level parser on top of them (`reader`).
//!
//! Every lenient-versus-strict decision is made by [`diag::outcome`].

pub(crate) mod diag;
pub(crate) mod keyword;
pub(crate) mod limits;
pub(crate) mod lines;
pub(crate) mod number;
pub(crate) mod options;
pub(crate) mod reader;

pub use diag::{NumberError, ParseError, ParseErrorKind, Warning, WarningKind};
pub use options::ParseOptions;
pub use reader::{Parsed, parse};
