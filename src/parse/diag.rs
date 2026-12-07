//! Errors, warnings and the rule table.
//!
//! [`outcome`] is the only place in the reader that knows lenient from strict. Every
//! other file names a [`Rule`] and passes the result through [`decide`]. "Strict turns
//! warnings into errors" is not universally true (a blank line warns in strict mode and
//! is silent in lenient mode; `+5` is silent in lenient mode and an error in strict
//! mode), which is why the table is per rule and not a global switch.

use crate::error::DomainError;
use alloc::vec::Vec;
use core::fmt;

/// Why a number token was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberError {
    /// The token is empty.
    Empty,
    /// A character the grammar does not allow, at the reported column.
    BadCharacter,
    /// A sign or dot with no digit.
    NoDigits,
    /// An `e` or `E` with no digits after it (and its optional sign).
    BadExponent,
    /// The magnitude is above 1e37 or overflows `f32`.
    TooLarge,
}

impl fmt::Display for NumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "empty token",
            Self::BadCharacter => "unexpected character",
            Self::NoDigits => "no digits",
            Self::BadExponent => "exponent has no digits",
            Self::TooLarge => "magnitude above 1e37",
        })
    }
}

/// A condition the reader tolerates in lenient mode (a warning) and, for most kinds,
/// refuses in strict mode (see [`ParseErrorKind::Strict`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// A leading UTF-8 byte order mark.
    Bom,
    /// A CRLF line terminator.
    Crlf,
    /// A lone CR line terminator.
    LoneCr,
    /// A line longer than 250 bytes (terminator not counted).
    LineTooLong,
    /// A comment line with leading spaces or tabs.
    IndentedComment,
    /// A comment after data on the same line.
    TrailingComment,
    /// A blank line.
    BlankLine,
    /// A keyword that is not in upper case.
    KeywordCase,
    /// A number with a trailing dot, such as `5.`.
    NumberTrailingDot,
    /// Valid non-ASCII text in a comment or `TITLE` text.
    NonAsciiText,
    /// A keyword the reader does not know; kept in `Cube::extra`.
    UnknownKeyword,
    /// A `TITLE` value that is not a complete quoted string.
    UnquotedTitle,
    /// Text after the closing quote of a `TITLE` value; dropped.
    TitleTrailingText,
    /// A keyword line after the first data row; ignored.
    KeywordAfterData,
    /// `DOMAIN_*` and a Resolve keyword in one header; the Resolve keywords win.
    DialectMix,
    /// An input range for a table the file does not have; ignored.
    UnusedRange,
    /// A comment that starts like the `lut-rs` encoding comment but is not it, or a second one.
    EncodingComment,
}

impl fmt::Display for WarningKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Bom => "byte order mark at the start of the file",
            Self::Crlf => "CRLF line terminator",
            Self::LoneCr => "lone CR line terminator",
            Self::LineTooLong => "line is longer than 250 bytes",
            Self::IndentedComment => "comment line is indented",
            Self::TrailingComment => "comment after data",
            Self::BlankLine => "blank line",
            Self::KeywordCase => "keyword is not in upper case",
            Self::NumberTrailingDot => "number has a trailing dot",
            Self::NonAsciiText => "non-ASCII text in a comment or title",
            Self::UnknownKeyword => "unknown keyword",
            Self::UnquotedTitle => "title is not a quoted string",
            Self::TitleTrailingText => "text after the closing quote of the title",
            Self::KeywordAfterData => "keyword after the first data row",
            Self::DialectMix => "DOMAIN_* mixed with Resolve keywords or a shaper",
            Self::UnusedRange => "input range for a table the file does not have",
            Self::EncodingComment => "malformed lut-rs encoding comment (encoding left unknown)",
        })
    }
}

/// What went wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// A number token was rejected.
    BadNumber {
        /// The grammar rule that failed.
        reason: NumberError,
    },
    /// A declared size is outside the range the specification allows.
    SizeOutOfRange {
        /// The declared size, saturated at `u64::MAX`.
        size: u64,
        /// The smallest accepted size.
        min: u32,
        /// The largest accepted size.
        max: u32,
    },
    /// A declared size is in range but above the caller's limit, or its row count
    /// does not fit.
    TooLarge {
        /// The declared size.
        size: u32,
        /// The limit from [`ParseOptions`](crate::ParseOptions).
        limit: u32,
    },
    /// A byte of 0x80 or above outside a comment or `TITLE` value.
    NonAscii,
    /// Ill-formed UTF-8 in a comment or `TITLE` value.
    InvalidUtf8,
    /// A line longer than 250 bytes in strict mode.
    LineTooLong {
        /// The length of the line, terminator not counted.
        len: usize,
    },
    /// Strict mode refuses a condition that lenient mode reports as this warning.
    Strict(WarningKind),
    /// A known keyword appears twice in the header, in any case.
    RepeatedKeyword,
    /// The number of data rows differs from the declared count.
    RowCount {
        /// The rows the size keyword declares.
        expected: usize,
        /// The data rows in the file.
        found: usize,
    },
    /// The domain is not valid.
    BadDomain {
        /// Why the domain was refused.
        reason: DomainError,
    },
    /// A data row before any `LUT_1D_SIZE` or `LUT_3D_SIZE`, or no size keyword at all.
    MissingSize,
    /// A keyword line or data row holds the wrong number of values.
    ValueCount {
        /// The values the line needs.
        expected: usize,
        /// The value tokens on the line.
        found: usize,
    },
}

impl fmt::Display for ParseErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadNumber { reason } => write!(f, "invalid number: {reason}"),
            Self::SizeOutOfRange { size, min, max } => {
                write!(
                    f,
                    "size {size} is outside the supported range {min} to {max}"
                )
            }
            Self::TooLarge { size, limit } => {
                write!(f, "size {size} is above the configured limit {limit}")
            }
            Self::NonAscii => f.write_str("non-ASCII byte outside a comment or title"),
            Self::InvalidUtf8 => f.write_str("invalid UTF-8 in text"),
            Self::LineTooLong { len } => {
                write!(f, "line is {len} bytes, above the 250-byte limit")
            }
            Self::Strict(kind) => write!(f, "{kind} (not allowed in strict mode)"),
            Self::RepeatedKeyword => f.write_str("keyword repeated"),
            Self::RowCount { expected, found } => {
                write!(f, "expected {expected} data rows but found {found}")
            }
            Self::BadDomain { reason } => write!(f, "invalid domain: {reason}"),
            Self::MissingSize => f.write_str("no table size before the data"),
            Self::ValueCount { expected, found } => {
                write!(f, "expected {expected} values but found {found}")
            }
        }
    }
}

/// A reader error with its position. `line` and `column` are 1-based; `column` is a
/// byte offset into the line (counted after any byte order mark).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// The 1-based line number.
    pub line: u32,
    /// The 1-based byte column.
    pub column: u32,
    /// What went wrong.
    pub kind: ParseErrorKind,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, column {}: {}",
            self.line, self.column, self.kind
        )
    }
}

impl core::error::Error for ParseError {}

/// A condition the reader tolerated, with its position (same convention as
/// [`ParseError`]). Each kind is reported once per input, at its first occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// The 1-based line number.
    pub line: u32,
    /// The 1-based byte column.
    pub column: u32,
    /// What was tolerated.
    pub kind: WarningKind,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, column {}: warning: {}",
            self.line, self.column, self.kind
        )
    }
}

/// Collects warnings, keeping only the first of each kind so a hostile file cannot
/// produce one warning per line.
#[derive(Debug, Default)]
pub struct Sink {
    warnings: Vec<Warning>,
}

impl Sink {
    /// An empty sink.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a warning unless one of the same kind is already held.
    pub fn warn(&mut self, line: u32, column: u32, kind: WarningKind) {
        if !self.warnings.iter().any(|held| held.kind == kind) {
            self.warnings.push(Warning { line, column, kind });
        }
    }

    /// The warnings recorded so far, in the order first seen.
    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
    }

    /// Consumes the sink and returns its warnings.
    pub fn into_warnings(self) -> Vec<Warning> {
        self.warnings
    }
}

/// One decision the reader makes by looking at one line or one token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// A leading UTF-8 byte order mark.
    Bom,
    /// A CRLF terminator.
    Crlf,
    /// A lone CR terminator.
    LoneCr,
    /// A line over 250 bytes; `len` excludes the terminator.
    LineTooLong {
        /// The length of the line, terminator not counted.
        len: usize,
    },
    /// A byte of 0x80 or above outside a comment or `TITLE` value.
    NonAscii,
    /// A comment line with leading space or tab.
    IndentedComment,
    /// A comment after data.
    TrailingComment,
    /// A blank line.
    BlankLine,
    /// Leading or trailing spaces or tabs.
    Padding,
    /// A keyword that is not in upper case.
    KeywordCase,
    /// A number with a leading `+`.
    NumberPlus,
    /// A number with a trailing dot.
    NumberTrailingDot,
    /// Valid non-ASCII text in a comment.
    CommentNonAscii,
    /// Ill-formed UTF-8 in a comment.
    CommentInvalidUtf8,
    /// A keyword the reader does not know.
    UnknownKeyword,
    /// A `TITLE` value that is not a complete quoted string.
    UnquotedTitle,
    /// Text after the closing quote of a `TITLE` value.
    TitleTrailingText,
    /// A keyword line after the first data row.
    KeywordAfterData,
    /// A known keyword seen twice in the header.
    RepeatedKeyword,
    /// `DOMAIN_*` and a Resolve keyword (or both size keywords) in one header.
    DialectMix,
    /// An input range for a table the body does not have.
    UnusedRange,
    /// A comment that starts like the encoding comment but is not the v1 form, or a second
    /// well-formed one.
    EncodingComment,
    /// The data row count differs from the declared count.
    RowCount {
        /// The rows the size keyword declares.
        expected: usize,
        /// The data rows in the file.
        found: usize,
    },
    /// A domain whose lower bound is not below its upper bound in `channel`.
    DomainInverted {
        /// The offending channel: 0, 1 or 2.
        channel: u8,
    },
}

/// The decision for one [`Rule`] in one mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Carry on silently.
    Accept,
    /// Carry on and report this warning.
    Warn(WarningKind),
    /// Stop with this error.
    Error(ParseErrorKind),
}

/// Lenient outcome in lenient mode, strict outcome in strict mode. Defined here and
/// used only by [`outcome`], so no other file branches on the mode.
fn pick(strict: bool, lenient: Outcome, strict_outcome: Outcome) -> Outcome {
    if strict { strict_outcome } else { lenient }
}

fn strict_error(kind: WarningKind) -> Outcome {
    Outcome::Error(ParseErrorKind::Strict(kind))
}

/// The rule table. One row per rule; read it against the manifest's lenient and
/// strict columns (`tests/corpus/tier1/MANIFEST.tsv`).
pub fn outcome(rule: Rule, strict: bool) -> Outcome {
    use Outcome::{Accept, Error, Warn};
    use WarningKind as W;
    match rule {
        Rule::Bom => pick(strict, Warn(W::Bom), strict_error(W::Bom)),
        Rule::Crlf => pick(strict, Warn(W::Crlf), strict_error(W::Crlf)),
        Rule::LoneCr => pick(strict, Warn(W::LoneCr), strict_error(W::LoneCr)),
        Rule::LineTooLong { len } => pick(
            strict,
            Warn(W::LineTooLong),
            Error(ParseErrorKind::LineTooLong { len }),
        ),
        Rule::NonAscii => pick(
            strict,
            Error(ParseErrorKind::NonAscii),
            Error(ParseErrorKind::NonAscii),
        ),
        Rule::IndentedComment => pick(
            strict,
            Warn(W::IndentedComment),
            strict_error(W::IndentedComment),
        ),
        Rule::TrailingComment => pick(
            strict,
            Warn(W::TrailingComment),
            strict_error(W::TrailingComment),
        ),
        Rule::BlankLine => pick(strict, Accept, Warn(W::BlankLine)),
        Rule::Padding => pick(strict, Accept, Accept),
        Rule::KeywordCase => pick(strict, Warn(W::KeywordCase), strict_error(W::KeywordCase)),
        Rule::NumberPlus => pick(
            strict,
            Accept,
            Error(ParseErrorKind::BadNumber {
                reason: NumberError::BadCharacter,
            }),
        ),
        Rule::NumberTrailingDot => pick(
            strict,
            Warn(W::NumberTrailingDot),
            strict_error(W::NumberTrailingDot),
        ),
        Rule::CommentNonAscii => pick(strict, Warn(W::NonAsciiText), strict_error(W::NonAsciiText)),
        Rule::CommentInvalidUtf8 => pick(
            strict,
            Error(ParseErrorKind::InvalidUtf8),
            Error(ParseErrorKind::InvalidUtf8),
        ),
        Rule::UnknownKeyword => pick(
            strict,
            Warn(W::UnknownKeyword),
            strict_error(W::UnknownKeyword),
        ),
        Rule::UnquotedTitle => pick(
            strict,
            Warn(W::UnquotedTitle),
            strict_error(W::UnquotedTitle),
        ),
        Rule::TitleTrailingText => pick(
            strict,
            Warn(W::TitleTrailingText),
            strict_error(W::TitleTrailingText),
        ),
        Rule::KeywordAfterData => pick(
            strict,
            Warn(W::KeywordAfterData),
            strict_error(W::KeywordAfterData),
        ),
        Rule::RepeatedKeyword => pick(
            strict,
            Error(ParseErrorKind::RepeatedKeyword),
            Error(ParseErrorKind::RepeatedKeyword),
        ),
        Rule::DialectMix => pick(strict, Warn(W::DialectMix), strict_error(W::DialectMix)),
        Rule::UnusedRange => pick(strict, Warn(W::UnusedRange), strict_error(W::UnusedRange)),
        // The one rule that warns in both modes and never turns into `Strict(_)` (DEC-015).
        Rule::EncodingComment => pick(strict, Warn(W::EncodingComment), Warn(W::EncodingComment)),
        Rule::RowCount { expected, found } => pick(
            strict,
            Error(ParseErrorKind::RowCount { expected, found }),
            Error(ParseErrorKind::RowCount { expected, found }),
        ),
        Rule::DomainInverted { channel } => pick(
            strict,
            Error(ParseErrorKind::BadDomain {
                reason: DomainError::Inverted { channel },
            }),
            Error(ParseErrorKind::BadDomain {
                reason: DomainError::Inverted { channel },
            }),
        ),
    }
}

/// Applies [`outcome`] at a position: nothing for `Accept`, a recorded warning for
/// `Warn`, an error for `Error`.
pub fn decide(
    rule: Rule,
    strict: bool,
    line: u32,
    column: u32,
    sink: &mut Sink,
) -> Result<(), ParseError> {
    match outcome(rule, strict) {
        Outcome::Accept => Ok(()),
        Outcome::Warn(kind) => {
            sink.warn(line, column, kind);
            Ok(())
        }
        Outcome::Error(kind) => Err(ParseError { line, column, kind }),
    }
}

/// The 1-based column for a 0-based byte offset, saturating.
pub fn column_at(offset: usize) -> u32 {
    u32::try_from(offset.saturating_add(1)).unwrap_or(u32::MAX)
}

/// A 1-based column moved right by `by` bytes, saturating.
pub fn advance(column: u32, by: usize) -> u32 {
    column.saturating_add(u32::try_from(by).unwrap_or(u32::MAX))
}

#[cfg(test)]
#[allow(
    clippy::arithmetic_side_effects,
    reason = "test code; overflow cannot occur on these literals"
)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    const ALL_WARNINGS: [WarningKind; 17] = [
        WarningKind::Bom,
        WarningKind::Crlf,
        WarningKind::LoneCr,
        WarningKind::LineTooLong,
        WarningKind::IndentedComment,
        WarningKind::TrailingComment,
        WarningKind::BlankLine,
        WarningKind::KeywordCase,
        WarningKind::NumberTrailingDot,
        WarningKind::NonAsciiText,
        WarningKind::UnknownKeyword,
        WarningKind::UnquotedTitle,
        WarningKind::TitleTrailingText,
        WarningKind::KeywordAfterData,
        WarningKind::DialectMix,
        WarningKind::UnusedRange,
        WarningKind::EncodingComment,
    ];

    #[test]
    fn rule_table_rows() {
        use Outcome::{Accept, Error, Warn};
        let strict = |w| Error(ParseErrorKind::Strict(w));
        let rows: [(Rule, Outcome, Outcome); 16] = [
            (Rule::Bom, Warn(WarningKind::Bom), strict(WarningKind::Bom)),
            (
                Rule::Crlf,
                Warn(WarningKind::Crlf),
                strict(WarningKind::Crlf),
            ),
            (
                Rule::LoneCr,
                Warn(WarningKind::LoneCr),
                strict(WarningKind::LoneCr),
            ),
            (
                Rule::LineTooLong { len: 251 },
                Warn(WarningKind::LineTooLong),
                Error(ParseErrorKind::LineTooLong { len: 251 }),
            ),
            (
                Rule::NonAscii,
                Error(ParseErrorKind::NonAscii),
                Error(ParseErrorKind::NonAscii),
            ),
            (
                Rule::IndentedComment,
                Warn(WarningKind::IndentedComment),
                strict(WarningKind::IndentedComment),
            ),
            (
                Rule::TrailingComment,
                Warn(WarningKind::TrailingComment),
                strict(WarningKind::TrailingComment),
            ),
            (Rule::BlankLine, Accept, Warn(WarningKind::BlankLine)),
            (Rule::Padding, Accept, Accept),
            (
                Rule::KeywordCase,
                Warn(WarningKind::KeywordCase),
                strict(WarningKind::KeywordCase),
            ),
            (
                Rule::NumberPlus,
                Accept,
                Error(ParseErrorKind::BadNumber {
                    reason: NumberError::BadCharacter,
                }),
            ),
            (
                Rule::NumberTrailingDot,
                Warn(WarningKind::NumberTrailingDot),
                strict(WarningKind::NumberTrailingDot),
            ),
            (
                Rule::CommentNonAscii,
                Warn(WarningKind::NonAsciiText),
                strict(WarningKind::NonAsciiText),
            ),
            (
                Rule::CommentInvalidUtf8,
                Error(ParseErrorKind::InvalidUtf8),
                Error(ParseErrorKind::InvalidUtf8),
            ),
            (
                Rule::DialectMix,
                Warn(WarningKind::DialectMix),
                strict(WarningKind::DialectMix),
            ),
            (
                Rule::UnusedRange,
                Warn(WarningKind::UnusedRange),
                strict(WarningKind::UnusedRange),
            ),
        ];
        for (rule, lenient, strict_outcome) in rows {
            assert_eq!(outcome(rule, false), lenient, "lenient {rule:?}");
            assert_eq!(outcome(rule, true), strict_outcome, "strict {rule:?}");
        }
    }

    #[test]
    fn rule_table_new_rows() {
        use Outcome::{Error, Warn};
        let strict = |w| Error(ParseErrorKind::Strict(w));
        let rows: [(Rule, Outcome, Outcome); 8] = [
            (
                Rule::UnknownKeyword,
                Warn(WarningKind::UnknownKeyword),
                strict(WarningKind::UnknownKeyword),
            ),
            (
                Rule::UnquotedTitle,
                Warn(WarningKind::UnquotedTitle),
                strict(WarningKind::UnquotedTitle),
            ),
            (
                Rule::TitleTrailingText,
                Warn(WarningKind::TitleTrailingText),
                strict(WarningKind::TitleTrailingText),
            ),
            (
                Rule::KeywordAfterData,
                Warn(WarningKind::KeywordAfterData),
                strict(WarningKind::KeywordAfterData),
            ),
            (
                Rule::RepeatedKeyword,
                Error(ParseErrorKind::RepeatedKeyword),
                Error(ParseErrorKind::RepeatedKeyword),
            ),
            (
                Rule::RowCount {
                    expected: 8,
                    found: 7,
                },
                Error(ParseErrorKind::RowCount {
                    expected: 8,
                    found: 7,
                }),
                Error(ParseErrorKind::RowCount {
                    expected: 8,
                    found: 7,
                }),
            ),
            (
                Rule::EncodingComment,
                Warn(WarningKind::EncodingComment),
                Warn(WarningKind::EncodingComment),
            ),
            (
                Rule::DomainInverted { channel: 2 },
                Error(ParseErrorKind::BadDomain {
                    reason: DomainError::Inverted { channel: 2 },
                }),
                Error(ParseErrorKind::BadDomain {
                    reason: DomainError::Inverted { channel: 2 },
                }),
            ),
        ];
        for (rule, lenient, strict_outcome) in rows {
            assert_eq!(outcome(rule, false), lenient, "lenient {rule:?}");
            assert_eq!(outcome(rule, true), strict_outcome, "strict {rule:?}");
        }
    }

    #[test]
    fn sink_keeps_the_first_of_each_kind() {
        let mut sink = Sink::new();
        sink.warn(3, 1, WarningKind::BlankLine);
        sink.warn(9, 2, WarningKind::BlankLine);
        sink.warn(4, 5, WarningKind::Crlf);
        assert_eq!(
            sink.warnings(),
            [
                Warning {
                    line: 3,
                    column: 1,
                    kind: WarningKind::BlankLine
                },
                Warning {
                    line: 4,
                    column: 5,
                    kind: WarningKind::Crlf
                },
            ]
        );
    }

    #[test]
    fn display_names_line_and_column_on_one_line() {
        for kind in ALL_WARNINGS {
            let text = Warning {
                line: 12,
                column: 7,
                kind,
            }
            .to_string();
            assert!(!text.contains('\n'), "{text}");
            assert!(text.contains("line 12, column 7"), "{text}");
            let text = ParseError {
                line: 12,
                column: 7,
                kind: ParseErrorKind::Strict(kind),
            }
            .to_string();
            assert!(!text.contains('\n'), "{text}");
            assert!(text.contains("line 12, column 7"), "{text}");
        }
    }

    #[test]
    fn column_at_is_one_based_and_saturates() {
        assert_eq!(column_at(0), 1);
        assert_eq!(column_at(249), 250);
        assert_eq!(column_at(usize::MAX), u32::MAX);
    }

    /// The tables in `docs/api-contract.md` have one row per kind and no row for a kind that
    /// does not exist (SPEC-010, SPEC-013). The lists come from `variant_names!`, whose `match`
    /// has no wildcard, so a new variant does not compile until it is listed here, and then
    /// the doc must have its row.
    #[test]
    fn api_contract_lists_every_kind() {
        use crate::doc_kinds::check_table;
        let errors = variant_names!(
            ParseErrorKind;
            BadNumber,
            SizeOutOfRange,
            TooLarge,
            NonAscii,
            InvalidUtf8,
            LineTooLong,
            Strict,
            RepeatedKeyword,
            RowCount,
            BadDomain,
            MissingSize,
            ValueCount
        );
        let warnings = variant_names!(
            WarningKind;
            Bom,
            Crlf,
            LoneCr,
            LineTooLong,
            IndentedComment,
            TrailingComment,
            BlankLine,
            KeywordCase,
            NumberTrailingDot,
            NonAsciiText,
            UnknownKeyword,
            UnquotedTitle,
            TitleTrailingText,
            KeywordAfterData,
            DialectMix,
            UnusedRange,
            EncodingComment
        );
        let reasons = variant_names!(
            NumberError;
            Empty,
            BadCharacter,
            NoDigits,
            BadExponent,
            TooLarge
        );
        check_table("Error kinds", &errors);
        check_table("Warning kinds", &warnings);
        check_table("Number error reasons", &reasons);
    }
}
