//! The file-level parser: keywords, values, the domain, the row count and the table.
//!
//! The parser walks the input once through [`LineScanner`], one line at a time, and never
//! holds the lines. For each line the scanner's rules run first, then the rules here, left
//! to right along the line. The first error ends the parse, with two exceptions that can
//! only be decided later: the domain (checked when the header ends) and the row count
//! (checked at the end of input). Every lenient-versus-strict decision is a [`Rule`] passed
//! through [`decide`]; nothing here looks at the mode.

use super::diag::{NumberError, ParseError, ParseErrorKind, Rule, Sink, Warning, advance, decide};
use super::keyword::{Keyword, check_keyword};
use super::limits::{declared_1d_rows, declared_3d_rows};
use super::lines::{Line, LineClass, LineScanner, Token, is_padding, tokens};
use super::number::parse_number;
use super::options::ParseOptions;
use crate::error::{DomainError, SizeError, TableError};
use crate::model::{Body, Cube, Domain, Lut1d, Lut3d};
use alloc::{string::String, vec::Vec};

/// The result of a successful [`parse`]: the cube and the conditions that were tolerated.
///
/// Warnings are in the order they were first seen, one per kind.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Parsed {
    /// The table and the text around it.
    pub cube: Cube,
    /// What lenient mode tolerated, with positions.
    pub warnings: Vec<Warning>,
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Parsed>();
};

/// Reads the bytes of an Adobe `.cube` file.
///
/// Returns the table and the text around it, or the first error in file order with its line
/// and column (the domain and the row count are checked when the header and the input end).
/// Lenient mode (the default) tolerates what the rule table in `diag.rs` tolerates and
/// reports it in [`Parsed::warnings`]; strict mode turns those conditions into errors. The
/// Resolve keywords are refused with [`ParseErrorKind::Unsupported`].
///
/// # Errors
///
/// A [`ParseError`] for the first line that breaks a rule, or for a table whose domain or
/// row count is wrong. No input panics.
pub fn parse(src: &[u8], opts: &ParseOptions) -> Result<Parsed, ParseError> {
    let mut sink = Sink::new();
    let mut scanner = LineScanner::new(src, opts.strict);
    let mut reader = Reader::new(src.len(), opts);
    while let Some(line) = scanner.next_line(&mut sink) {
        reader.line(&line?, &mut sink)?;
    }
    let cube = reader.finish(scanner.end(), &mut sink)?;
    Ok(Parsed {
        cube,
        warnings: sink.into_warnings(),
    })
}

/// Which keywords the header has seen. A second one, in any case, is a repeat.
#[derive(Debug, Default)]
struct Seen {
    title: bool,
    domain_min: bool,
    domain_max: bool,
    size_1d: bool,
    size_3d: bool,
}

#[derive(Debug, Clone, Copy)]
enum Dim {
    One,
    Three,
}

/// The size keyword's value, with the position the row-count error points at.
#[derive(Debug, Clone, Copy)]
struct Size {
    dim: Dim,
    size: u32,
    rows: usize,
    line: u32,
    column: u32,
}

/// One `DOMAIN_MIN` or `DOMAIN_MAX` line: its values and the column of each.
#[derive(Debug, Clone, Copy)]
struct DomainLine {
    values: [f32; 3],
    line: u32,
    columns: [u32; 3],
}

#[derive(Debug)]
struct Reader<'o> {
    opts: &'o ParseOptions,
    src_len: usize,
    title: Option<String>,
    comments: Vec<String>,
    extra: Vec<(String, String)>,
    seen: Seen,
    size: Option<Size>,
    domain_min: Option<DomainLine>,
    domain_max: Option<DomainLine>,
    domain: Domain,
    header_ended: bool,
    rows: Vec<[f32; 3]>,
    /// Every data row in the file, stored or not.
    found: usize,
    /// Line and column of the first row past the declared count.
    first_extra: Option<(u32, u32)>,
}

impl<'o> Reader<'o> {
    fn new(src_len: usize, opts: &'o ParseOptions) -> Self {
        Self {
            opts,
            src_len,
            title: None,
            comments: Vec::new(),
            extra: Vec::new(),
            seen: Seen::default(),
            size: None,
            domain_min: None,
            domain_max: None,
            domain: Domain::UNIT,
            header_ended: false,
            rows: Vec::new(),
            found: 0,
            first_extra: None,
        }
    }

    /// The line dispatch: comments, words read as numbers, keyword lines (in the header or
    /// after the data) and data rows.
    fn line(&mut self, line: &Line<'_>, sink: &mut Sink) -> Result<(), ParseError> {
        match line.class {
            LineClass::Blank => Ok(()),
            LineClass::Comment => self.comment(line),
            LineClass::Data => self.data_row(line, sink),
            LineClass::Keyword => {
                let Some(key) = tokens(line).next() else {
                    return Ok(());
                };
                if is_number_word(key.text) {
                    self.data_row(line, sink)
                } else if self.header_ended {
                    decide(
                        Rule::KeywordAfterData,
                        self.opts.strict,
                        line.number,
                        key.column,
                        sink,
                    )
                } else {
                    self.header_keyword(line, &key, sink)
                }
            }
        }
    }

    /// A comment line: kept before the first data row, dropped after it.
    fn comment(&mut self, line: &Line<'_>) -> Result<(), ParseError> {
        if self.header_ended {
            return Ok(());
        }
        let text = line.content.get(1..).unwrap_or_default();
        let text = utf8(text, line.number, advance(line.column, 1))?;
        self.comments.push(text);
        Ok(())
    }

    /// A keyword line in the header, in this order: the case rule, unknown keywords, the
    /// Resolve keywords, repeats, a second size keyword, then the values.
    fn header_keyword(
        &mut self,
        line: &Line<'_>,
        key: &Token<'_>,
        sink: &mut Sink,
    ) -> Result<(), ParseError> {
        let strict = self.opts.strict;
        let at = |kind| ParseError {
            line: line.number,
            column: key.column,
            kind,
        };
        let Some(keyword) = check_keyword(key.text, strict, line.number, key.column, sink)? else {
            return self.unknown_keyword(line, key, sink);
        };
        if matches!(
            keyword,
            Keyword::Lut1dInputRange
                | Keyword::Lut3dInputRange
                | Keyword::LutInVideoRange
                | Keyword::LutOutVideoRange
        ) {
            return Err(at(ParseErrorKind::Unsupported));
        }
        if self.mark_seen(keyword) {
            decide(Rule::RepeatedKeyword, strict, line.number, key.column, sink)?;
        }
        match keyword {
            Keyword::Lut1dSize if self.seen.size_3d => Err(at(ParseErrorKind::Unsupported)),
            Keyword::Lut3dSize if self.seen.size_1d => Err(at(ParseErrorKind::Unsupported)),
            Keyword::Title => self.title(line, key, sink),
            Keyword::Lut1dSize => self.size_value(line, Dim::One),
            Keyword::Lut3dSize => self.size_value(line, Dim::Three),
            Keyword::DomainMin => {
                self.domain_min = Some(self.domain_line(line, sink)?);
                Ok(())
            }
            Keyword::DomainMax => {
                self.domain_max = Some(self.domain_line(line, sink)?);
                Ok(())
            }
            // Handled above; the arm keeps the match total without a panic path.
            Keyword::Lut1dInputRange
            | Keyword::Lut3dInputRange
            | Keyword::LutInVideoRange
            | Keyword::LutOutVideoRange => Err(at(ParseErrorKind::Unsupported)),
        }
    }

    /// Records that `keyword` was seen and says whether it had been seen before.
    fn mark_seen(&mut self, keyword: Keyword) -> bool {
        let flag = match keyword {
            Keyword::Title => &mut self.seen.title,
            Keyword::DomainMin => &mut self.seen.domain_min,
            Keyword::DomainMax => &mut self.seen.domain_max,
            Keyword::Lut1dSize => &mut self.seen.size_1d,
            Keyword::Lut3dSize => &mut self.seen.size_3d,
            _ => return false,
        };
        let before = *flag;
        *flag = true;
        before
    }

    /// An unknown keyword: warned (strict: refused) and kept with the rest of its line.
    fn unknown_keyword(
        &mut self,
        line: &Line<'_>,
        key: &Token<'_>,
        sink: &mut Sink,
    ) -> Result<(), ParseError> {
        decide(
            Rule::UnknownKeyword,
            self.opts.strict,
            line.number,
            key.column,
            sink,
        )?;
        let name = utf8_ascii(key.text, line.number, key.column)?;
        let (rest, _) = rest_after(line, key);
        let rest = utf8_ascii(rest, line.number, key.column)?;
        self.extra.push((name, rest));
        Ok(())
    }

    /// `TITLE`: a quoted string, or text that the lenient reader keeps with a warning.
    fn title(
        &mut self,
        line: &Line<'_>,
        key: &Token<'_>,
        sink: &mut Sink,
    ) -> Result<(), ParseError> {
        let strict = self.opts.strict;
        let (rest, rest_column) = rest_after(line, key);
        let text = match rest.first() {
            None => {
                let past_end = advance(line.column, line.content.len());
                decide(Rule::UnquotedTitle, strict, line.number, past_end, sink)?;
                &[][..]
            }
            Some(b'"') => {
                let inner = rest.get(1..).unwrap_or_default();
                if let Some(close) = inner.iter().position(|b| *b == b'"') {
                    let after = inner.get(close.saturating_add(1)..).unwrap_or_default();
                    let padding = after.iter().take_while(|b| is_padding(**b)).count();
                    if padding < after.len() {
                        // Opening quote, the text, the closing quote, then the padding.
                        let offset = close.saturating_add(2).saturating_add(padding);
                        let column = advance(rest_column, offset);
                        decide(Rule::TitleTrailingText, strict, line.number, column, sink)?;
                    }
                    inner.get(..close).unwrap_or_default()
                } else {
                    decide(Rule::UnquotedTitle, strict, line.number, rest_column, sink)?;
                    inner
                }
            }
            Some(_) => {
                decide(Rule::UnquotedTitle, strict, line.number, rest_column, sink)?;
                rest
            }
        };
        self.title = Some(utf8(text, line.number, rest_column)?);
        Ok(())
    }

    /// The value of `LUT_1D_SIZE` or `LUT_3D_SIZE`.
    fn size_value(&mut self, line: &Line<'_>, dim: Dim) -> Result<(), ParseError> {
        let opts = self.opts;
        let [((size, rows), column)] =
            read_values::<(u32, usize), 1>(line, 1, |token| match dim {
                Dim::One => declared_1d_rows(token.text, opts, line.number, token.column),
                Dim::Three => declared_3d_rows(token.text, opts, line.number, token.column),
            })?;
        self.size = Some(Size {
            dim,
            size,
            rows,
            line: line.number,
            column,
        });
        Ok(())
    }

    /// The three values of `DOMAIN_MIN` or `DOMAIN_MAX`. The domain is not checked here: the
    /// pair is only valid together.
    fn domain_line(&self, line: &Line<'_>, sink: &mut Sink) -> Result<DomainLine, ParseError> {
        let strict = self.opts.strict;
        let values = read_values::<f32, 3>(line, 1, |token| {
            parse_number(token.text, strict, line.number, token.column, sink)
        })?;
        Ok(DomainLine {
            values: values.map(|(value, _)| value),
            line: line.number,
            columns: values.map(|(_, column)| column),
        })
    }

    /// A data row. The first one ends the header.
    fn data_row(&mut self, line: &Line<'_>, sink: &mut Sink) -> Result<(), ParseError> {
        let strict = self.opts.strict;
        let first = !self.header_ended;
        self.end_header((line.number, line.column), sink)?;
        let declared = self.size.map_or(0, |size| size.rows);
        if first {
            // A row takes at least 6 bytes with its terminator, so the rest of the input
            // bounds the rows that can follow: a short file that declares a large table must
            // not make the parser allocate for the declared count.
            let remaining = self.src_len.saturating_sub(line.offset);
            let room = remaining.saturating_div(6).saturating_add(1);
            self.rows = Vec::with_capacity(declared.min(room));
        }
        let values = read_values::<f32, 3>(line, 0, |token| {
            parse_number(token.text, strict, line.number, token.column, sink)
        })?;
        let row = values.map(|(value, _)| value);
        match self.found.cmp(&declared) {
            core::cmp::Ordering::Less => self.rows.push(row),
            core::cmp::Ordering::Equal => self.first_extra = Some((line.number, line.column)),
            core::cmp::Ordering::Greater => {}
        }
        self.found = self.found.saturating_add(1);
        Ok(())
    }

    /// The header-end checks, run once: a size keyword was seen, then the domain. `at` is where
    /// a missing size is reported (the first data row, or the end of the input).
    fn end_header(&mut self, at: (u32, u32), sink: &mut Sink) -> Result<(), ParseError> {
        if self.header_ended {
            return Ok(());
        }
        self.header_ended = true;
        if self.size.is_none() {
            return Err(ParseError {
                line: at.0,
                column: at.1,
                kind: ParseErrorKind::MissingSize,
            });
        }
        let lo = self.domain_min.map_or([0.0; 3], |d| d.values);
        let hi = self.domain_max.map_or([1.0; 3], |d| d.values);
        match Domain::new(lo, hi) {
            Ok(domain) => self.domain = domain,
            Err(error) => {
                let (DomainError::Inverted { channel }
                | DomainError::NonFinite { channel }
                | DomainError::SpanNotFinite { channel }) = error;
                // The line that came later holds the offending value; with only one of the
                // two given, that one.
                let later = match (self.domain_min, self.domain_max) {
                    (Some(min), Some(max)) => Some(if max.line >= min.line { max } else { min }),
                    (min, max) => min.or(max),
                };
                let (line, column) = later.map_or(at, |d| {
                    let column = d.columns.get(usize::from(channel)).copied();
                    (d.line, column.unwrap_or(at.1))
                });
                if let DomainError::Inverted { channel } = error {
                    decide(
                        Rule::DomainInverted { channel },
                        self.opts.strict,
                        line,
                        column,
                        sink,
                    )?;
                } else {
                    return Err(ParseError {
                        line,
                        column,
                        kind: ParseErrorKind::BadDomain { reason: error },
                    });
                }
            }
        }
        Ok(())
    }

    /// The end of the input: the header-end checks if the header never ended, the row count,
    /// then the table.
    fn finish(mut self, end: (u32, u32), sink: &mut Sink) -> Result<Cube, ParseError> {
        self.end_header(end, sink)?;
        let Some(size) = self.size else {
            return Err(ParseError {
                line: end.0,
                column: end.1,
                kind: ParseErrorKind::MissingSize,
            });
        };
        if self.found != size.rows {
            // Too many rows: the first extra row. Too few, none included: the size's value.
            let (line, column) = match self.first_extra {
                Some(at) if self.found > size.rows => at,
                _ => (size.line, size.column),
            };
            let rule = Rule::RowCount {
                expected: size.rows,
                found: self.found,
            };
            decide(rule, self.opts.strict, line, column, sink)?;
        }
        let at_size = |kind| ParseError {
            line: size.line,
            column: size.column,
            kind,
        };
        let table = self.rows.into_boxed_slice();
        // The constructors repeat checks that have already passed, so their errors cannot
        // happen for input that got here; they are mapped, not trusted.
        let body = match size.dim {
            Dim::One => Lut1d::from_table(size.size, self.domain, table).map(Body::D1),
            Dim::Three => match u16::try_from(size.size) {
                Ok(size_3d) => Lut3d::from_table(size_3d, self.domain, table).map(Body::D3),
                Err(_) => Err(TableError::Size(SizeError::OutOfRange {
                    size: size.size,
                    min: u32::from(Lut3d::MIN_SIZE),
                    max: u32::from(Lut3d::MAX_SIZE),
                })),
            },
        }
        .map_err(|error| at_size(table_error(&error)))?;
        let mut cube = Cube::new(body);
        cube.title = self.title;
        cube.comments = self.comments;
        cube.extra = self.extra;
        Ok(cube)
    }
}

/// The error kind for a table constructor's refusal.
fn table_error(error: &TableError) -> ParseErrorKind {
    match error {
        TableError::Size(SizeError::OutOfRange { size, min, max }) => {
            ParseErrorKind::SizeOutOfRange {
                size: u64::from(*size),
                min: *min,
                max: *max,
            }
        }
        TableError::Length { expected, found } => ParseErrorKind::RowCount {
            expected: *expected,
            found: *found,
        },
        TableError::NonFinite { .. } => ParseErrorKind::BadNumber {
            reason: NumberError::TooLarge,
        },
    }
}

/// `nan`, `inf` and `infinity` in any ASCII case, as a whole token. `str::parse::<f32>`
/// accepts them, so a file that holds one has a broken row, not a keyword.
fn is_number_word(token: &[u8]) -> bool {
    [&b"nan"[..], b"inf", b"infinity"]
        .iter()
        .any(|word| word.eq_ignore_ascii_case(token))
}

/// The content after the key token with the spaces and tabs removed, and the column of its
/// first byte.
fn rest_after<'a>(line: &Line<'a>, key: &Token<'_>) -> (&'a [u8], u32) {
    let after = line.content.get(key.text.len()..).unwrap_or_default();
    let padding = after.iter().take_while(|b| is_padding(**b)).count();
    (
        after.get(padding..).unwrap_or_default(),
        advance(key.column, key.text.len().saturating_add(padding)),
    )
}

/// Converts the value tokens of a line, left to right, after skipping `skip` tokens (the
/// keyword). The first `N` tokens are converted and the first bad one is the error; then a
/// line with more tokens is `ValueCount` at the first extra token, and a line with fewer is
/// `ValueCount` just past the end of the content. Each value comes with its column.
fn read_values<T: Copy + Default, const N: usize>(
    line: &Line<'_>,
    skip: usize,
    mut convert: impl FnMut(Token<'_>) -> Result<T, ParseError>,
) -> Result<[(T, u32); N], ParseError> {
    let mut out = [(T::default(), 0_u32); N];
    let mut found = 0_usize;
    let mut extra_column = None;
    for token in tokens(line).skip(skip) {
        if let Some(slot) = out.get_mut(found) {
            *slot = (convert(token)?, token.column);
        } else if extra_column.is_none() {
            extra_column = Some(token.column);
        }
        found = found.saturating_add(1);
    }
    if found == N {
        return Ok(out);
    }
    Err(ParseError {
        line: line.number,
        column: extra_column.unwrap_or_else(|| advance(line.column, line.content.len())),
        kind: ParseErrorKind::ValueCount { expected: N, found },
    })
}

/// Bytes the scanner has already checked as UTF-8; the error is the impossible case.
fn utf8(bytes: &[u8], line: u32, column: u32) -> Result<String, ParseError> {
    core::str::from_utf8(bytes)
        .map(String::from)
        .map_err(|_| ParseError {
            line,
            column,
            kind: ParseErrorKind::InvalidUtf8,
        })
}

/// Bytes the scanner has already checked as ASCII; the error is the impossible case.
fn utf8_ascii(bytes: &[u8], line: u32, column: u32) -> Result<String, ParseError> {
    core::str::from_utf8(bytes)
        .map(String::from)
        .map_err(|_| ParseError {
            line,
            column,
            kind: ParseErrorKind::NonAscii,
        })
}
