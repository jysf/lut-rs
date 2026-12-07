//! The file-level parser: keywords, values, the domain, the row count and the table.
//!
//! The parser walks the input once through [`LineScanner`], one line at a time, and never
//! holds the lines. For each line the scanner's rules run first, then the rules here, left
//! to right along the line. The first error ends the parse, with these exceptions that can
//! only be decided later: the `DOMAIN_*` pair and the unused input ranges (both checked when
//! the header ends) and the row count (checked at the end of input). Every
//! lenient-versus-strict decision is a [`Rule`] passed through [`decide`]; nothing here looks
//! at the mode.
//!
//! The dialect is a fact about the header, kept in [`Seen`] as the header is read: any
//! Resolve keyword, or both size keywords, makes the file Resolve (DEC-005).

use super::diag::{NumberError, ParseError, ParseErrorKind, Rule, Sink, Warning, advance, decide};
use super::keyword::{Keyword, check_keyword};
use super::limits::{declared_1d_rows, declared_3d_rows};
use super::lines::{Line, LineClass, LineScanner, Token, is_padding, tokens};
use super::number::parse_number;
use super::options::ParseOptions;
use crate::encoding::{Candidate, Encoding, padding_len, read_comment};
use crate::error::{DomainError, SizeError, TableError};
use crate::model::{Body, Cube, Dialect, Domain, Lut1d, Lut3d, VideoRange};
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

/// Reads the bytes of a `.cube` file, in the Adobe or the Resolve dialect.
///
/// Returns the table and the text around it, or the first error in file order with its line
/// and column (the `DOMAIN_*` pair, the unused input ranges and the row count are checked when
/// the header and the input end). Lenient mode (the default) tolerates what the rule table in
/// `diag.rs` tolerates and reports it in [`Parsed::warnings`]; strict mode turns those
/// conditions into errors. The dialect is recorded in [`Cube::dialect`].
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
    range_1d: bool,
    range_3d: bool,
    video_in: bool,
    video_out: bool,
}

impl Seen {
    /// A `DOMAIN_*` keyword: the Adobe side of the mix.
    fn domain(&self) -> bool {
        self.domain_min || self.domain_max
    }

    /// Both size keywords: a shaper and a 3D table.
    fn both_sizes(&self) -> bool {
        self.size_1d && self.size_3d
    }

    /// The Resolve side of the mix: one of the four Resolve keywords, or both sizes.
    fn resolve(&self) -> bool {
        self.range_1d || self.range_3d || self.video_in || self.video_out || self.both_sizes()
    }
}

#[derive(Debug, Clone, Copy)]
enum Dim {
    One,
    Three,
}

/// The size keyword's value, with the position the row-count error points at.
#[derive(Debug, Clone, Copy)]
struct Size {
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

/// One `LUT_1D_INPUT_RANGE` or `LUT_3D_INPUT_RANGE` line: the domain it gives, and where its
/// keyword is (an unused range is reported there).
#[derive(Debug, Clone, Copy)]
struct RangeLine {
    domain: Domain,
    line: u32,
    column: u32,
}

#[derive(Debug)]
struct Reader<'o> {
    opts: &'o ParseOptions,
    src_len: usize,
    title: Option<String>,
    comments: Vec<String>,
    /// The encoding from the first well-formed `lut-rs` comment, and whether one was read.
    encoding: Encoding,
    encoding_read: bool,
    extra: Vec<(String, String)>,
    seen: Seen,
    size_1d: Option<Size>,
    size_3d: Option<Size>,
    domain_min: Option<DomainLine>,
    domain_max: Option<DomainLine>,
    range_1d: Option<RangeLine>,
    range_3d: Option<RangeLine>,
    /// The domain of the 1D table (the `D1` body or the shaper), set when the header ends.
    domain_1d: Domain,
    /// The domain of the 3D table (the `D3` body or the lut), set when the header ends.
    domain_3d: Domain,
    header_ended: bool,
    /// The rows the size keywords declare in all, set when the header ends.
    declared: usize,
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
            encoding: Encoding::UNKNOWN,
            encoding_read: false,
            extra: Vec::new(),
            seen: Seen::default(),
            size_1d: None,
            size_3d: None,
            domain_min: None,
            domain_max: None,
            range_1d: None,
            range_3d: None,
            domain_1d: Domain::UNIT,
            domain_3d: Domain::UNIT,
            header_ended: false,
            declared: 0,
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
            LineClass::Comment => self.comment(line, sink),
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

    /// A comment line: kept before the first data row, dropped after it. The text checks have
    /// already run in the line scanner; the encoding comment is then told apart by
    /// `read_comment`, the one owner of its grammar (DEC-015).
    ///
    /// - An ordinary comment is appended to `comments`.
    /// - The first well-formed encoding comment sets `encoding` and is not appended.
    /// - A malformed one, and a well-formed one after the first, are appended and warn
    ///   `EncodingComment` (in both modes: it is never an error).
    fn comment(&mut self, line: &Line<'_>, sink: &mut Sink) -> Result<(), ParseError> {
        if self.header_ended {
            return Ok(());
        }
        let bytes = line.content.get(1..).unwrap_or_default();
        // The column of the first byte after the `#`.
        let text_column = advance(line.column, 1);
        let text = utf8(bytes, line.number, text_column)?;
        let strict = self.opts.strict;
        match read_comment(bytes) {
            Candidate::NotOurs => self.comments.push(text),
            Candidate::WellFormed(encoding) if !self.encoding_read => {
                self.encoding = encoding;
                self.encoding_read = true;
            }
            Candidate::WellFormed(_) => {
                // A later one is reported at the `l` of `lut-rs`.
                let column = advance(text_column, padding_len(bytes));
                decide(Rule::EncodingComment, strict, line.number, column, sink)?;
                self.comments.push(text);
            }
            Candidate::Malformed { offset } => {
                let column = advance(text_column, offset);
                decide(Rule::EncodingComment, strict, line.number, column, sink)?;
                self.comments.push(text);
            }
        }
        Ok(())
    }

    /// A keyword line in the header, in this order: the case rule, unknown keywords, repeats,
    /// the dialect mix, then the values.
    fn header_keyword(
        &mut self,
        line: &Line<'_>,
        key: &Token<'_>,
        sink: &mut Sink,
    ) -> Result<(), ParseError> {
        let strict = self.opts.strict;
        let Some(keyword) = check_keyword(key.text, strict, line.number, key.column, sink)? else {
            return self.unknown_keyword(line, key, sink);
        };
        if self.mark_seen(keyword) {
            decide(Rule::RepeatedKeyword, strict, line.number, key.column, sink)?;
        }
        if self.completes_mix(keyword) {
            decide(Rule::DialectMix, strict, line.number, key.column, sink)?;
        }
        match keyword {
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
            Keyword::Lut1dInputRange => {
                self.range_1d = Some(self.range_line(line, key, sink)?);
                Ok(())
            }
            Keyword::Lut3dInputRange => {
                self.range_3d = Some(self.range_line(line, key, sink)?);
                Ok(())
            }
            // The flags take no value; whether they were seen is in `Seen`.
            Keyword::LutInVideoRange | Keyword::LutOutVideoRange => {
                read_values::<(), 0>(line, 1, |_| Ok(()))?;
                Ok(())
            }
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
            Keyword::Lut1dInputRange => &mut self.seen.range_1d,
            Keyword::Lut3dInputRange => &mut self.seen.range_3d,
            Keyword::LutInVideoRange => &mut self.seen.video_in,
            Keyword::LutOutVideoRange => &mut self.seen.video_out,
        };
        let before = *flag;
        *flag = true;
        before
    }

    /// Whether this keyword line (already marked as seen) completes a mix of the two key
    /// sets: a `DOMAIN_*` line when the Resolve side is there, or a Resolve keyword, or the
    /// second size keyword, when a `DOMAIN_*` line is.
    fn completes_mix(&self, keyword: Keyword) -> bool {
        match keyword {
            Keyword::DomainMin | Keyword::DomainMax => self.seen.resolve(),
            Keyword::Lut1dInputRange
            | Keyword::Lut3dInputRange
            | Keyword::LutInVideoRange
            | Keyword::LutOutVideoRange => self.seen.domain(),
            // The first size keyword is not a mix; the one that makes the pair is.
            Keyword::Lut1dSize | Keyword::Lut3dSize => self.seen.both_sizes() && self.seen.domain(),
            Keyword::Title => false,
        }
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
        let size = Some(Size {
            size,
            rows,
            line: line.number,
            column,
        });
        match dim {
            Dim::One => self.size_1d = size,
            Dim::Three => self.size_3d = size,
        }
        Ok(())
    }

    /// The three values of `DOMAIN_MIN` or `DOMAIN_MAX`. The domain is not checked here: the
    /// pair is only valid together, and a Resolve file ignores it.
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

    /// The two values of `LUT_1D_INPUT_RANGE` or `LUT_3D_INPUT_RANGE`, checked on their own
    /// line: nothing later can fix an inverted range, whether or not the file uses it. One
    /// pair applies to all three channels.
    fn range_line(
        &self,
        line: &Line<'_>,
        key: &Token<'_>,
        sink: &mut Sink,
    ) -> Result<RangeLine, ParseError> {
        let strict = self.opts.strict;
        let [(lo, _), (hi, hi_column)] = read_values::<f32, 2>(line, 1, |token| {
            parse_number(token.text, strict, line.number, token.column, sink)
        })?;
        let domain = match Domain::new([lo; 3], [hi; 3]) {
            Ok(domain) => domain,
            Err(error) => {
                domain_failure(error, line.number, hi_column, strict, sink)?;
                Domain::UNIT
            }
        };
        Ok(RangeLine {
            domain,
            line: line.number,
            column: key.column,
        })
    }

    /// A data row. The first one ends the header.
    fn data_row(&mut self, line: &Line<'_>, sink: &mut Sink) -> Result<(), ParseError> {
        let strict = self.opts.strict;
        let first = !self.header_ended;
        self.end_header((line.number, line.column), sink)?;
        let declared = self.declared;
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

    /// Whether the header made this a Resolve file.
    fn is_resolve(&self) -> bool {
        self.seen.resolve()
    }

    /// The header-end checks, run once, in this order: a size keyword was seen, the rows the
    /// body declares, the domains, the input ranges the body does not use. `at` is where a
    /// missing size is reported (the first data row, or the end of the input).
    fn end_header(&mut self, at: (u32, u32), sink: &mut Sink) -> Result<(), ParseError> {
        if self.header_ended {
            return Ok(());
        }
        self.header_ended = true;
        let strict = self.opts.strict;
        if self.size_1d.is_none() && self.size_3d.is_none() {
            return Err(ParseError {
                line: at.0,
                column: at.1,
                kind: ParseErrorKind::MissingSize,
            });
        }
        // The shaper's rows come first, then the lut's: the declared count is both.
        self.declared = match (self.size_1d, self.size_3d) {
            (Some(one), Some(three)) => one.rows.checked_add(three.rows).ok_or(ParseError {
                line: three.line,
                column: three.column,
                kind: ParseErrorKind::TooLarge {
                    size: three.size,
                    limit: u32::from(self.opts.max_3d_size),
                },
            })?,
            (Some(only), None) | (None, Some(only)) => only.rows,
            (None, None) => 0,
        };
        if self.is_resolve() {
            // `DOMAIN_*` values are ignored; each table takes its own range, or the unit
            // domain.
            self.domain_1d = self.range_1d.map_or(Domain::UNIT, |r| r.domain);
            self.domain_3d = self.range_3d.map_or(Domain::UNIT, |r| r.domain);
        } else {
            let domain = self.adobe_domain(at, sink)?;
            self.domain_1d = domain;
            self.domain_3d = domain;
        }
        // A range for a table the body does not have is ignored with a warning.
        if self.size_1d.is_none()
            && let Some(range) = self.range_1d
        {
            decide(Rule::UnusedRange, strict, range.line, range.column, sink)?;
        }
        if self.size_3d.is_none()
            && let Some(range) = self.range_3d
        {
            decide(Rule::UnusedRange, strict, range.line, range.column, sink)?;
        }
        Ok(())
    }

    /// The `DOMAIN_MIN` and `DOMAIN_MAX` pair of an Adobe file, checked when the header ends.
    fn adobe_domain(&self, at: (u32, u32), sink: &mut Sink) -> Result<Domain, ParseError> {
        let lo = self.domain_min.map_or([0.0; 3], |d| d.values);
        let hi = self.domain_max.map_or([1.0; 3], |d| d.values);
        match Domain::new(lo, hi) {
            Ok(domain) => Ok(domain),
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
                domain_failure(error, line, column, self.opts.strict, sink)?;
                Ok(Domain::UNIT)
            }
        }
    }

    /// The end of the input: the header-end checks if the header never ended, the row count,
    /// then the table.
    fn finish(mut self, end: (u32, u32), sink: &mut Sink) -> Result<Cube, ParseError> {
        self.end_header(end, sink)?;
        let missing_size = || ParseError {
            line: end.0,
            column: end.1,
            kind: ParseErrorKind::MissingSize,
        };
        if self.found != self.declared {
            // Too many rows: the first extra row. Too few, none included: the value of the
            // size keyword whose table is incomplete, the shaper's if it is short and the
            // 3D table's otherwise.
            let short_size = match (self.size_1d, self.size_3d) {
                (Some(one), Some(_)) if self.found < one.rows => one,
                (_, Some(three)) => three,
                (Some(one), None) => one,
                (None, None) => return Err(missing_size()),
            };
            let (line, column) = match self.first_extra {
                Some(at) if self.found > self.declared => at,
                _ => (short_size.line, short_size.column),
            };
            let rule = Rule::RowCount {
                expected: self.declared,
                found: self.found,
            };
            decide(rule, self.opts.strict, line, column, sink)?;
        }
        let resolve = self.is_resolve();
        let video_range = VideoRange {
            input: self.seen.video_in,
            output: self.seen.video_out,
        };
        let body = self.body()?;
        let mut cube = Cube::new(body);
        cube.title = self.title;
        cube.comments = self.comments;
        cube.encoding = self.encoding;
        cube.extra = self.extra;
        cube.dialect = if resolve {
            Dialect::Resolve
        } else {
            Dialect::Adobe
        };
        cube.video_range = video_range;
        Ok(cube)
    }

    /// The body, from the size keywords: the first rows are the shaper's, the rest the 3D
    /// table's. The constructors repeat checks that have already passed, so their errors
    /// cannot happen for input that got here; they are mapped, not trusted.
    fn body(&mut self) -> Result<Body, ParseError> {
        let mut shaper_rows = core::mem::take(&mut self.rows);
        let lut_rows = match self.size_1d {
            Some(one) if self.size_3d.is_some() => {
                shaper_rows.split_off(one.rows.min(shaper_rows.len()))
            }
            _ => Vec::new(),
        };
        match (self.size_1d, self.size_3d) {
            (Some(one), Some(three)) => {
                let shaper =
                    Lut1d::from_table(one.size, self.domain_1d, shaper_rows.into_boxed_slice())
                        .map_err(|error| at_size(&one, &error))?;
                let lut = lut_3d(&three, self.domain_3d, lut_rows)?;
                Ok(Body::Shaped { shaper, lut })
            }
            (Some(one), None) => {
                Lut1d::from_table(one.size, self.domain_1d, shaper_rows.into_boxed_slice())
                    .map(Body::D1)
                    .map_err(|error| at_size(&one, &error))
            }
            (None, Some(three)) => lut_3d(&three, self.domain_3d, shaper_rows).map(Body::D3),
            // `end_header` refused a file with no size keyword.
            (None, None) => Err(ParseError {
                line: 1,
                column: 1,
                kind: ParseErrorKind::MissingSize,
            }),
        }
    }
}

/// A `LUT_3D_SIZE` table from its rows, with a refusal reported at the size's value.
fn lut_3d(size: &Size, domain: Domain, rows: Vec<[f32; 3]>) -> Result<Lut3d, ParseError> {
    match u16::try_from(size.size) {
        Ok(size_3d) => Lut3d::from_table(size_3d, domain, rows.into_boxed_slice()),
        Err(_) => Err(TableError::Size(SizeError::OutOfRange {
            size: size.size,
            min: u32::from(Lut3d::MIN_SIZE),
            max: u32::from(Lut3d::MAX_SIZE),
        })),
    }
    .map_err(|error| at_size(size, &error))
}

/// A table constructor's refusal, positioned at the value of the size keyword.
fn at_size(size: &Size, error: &TableError) -> ParseError {
    ParseError {
        line: size.line,
        column: size.column,
        kind: table_error(error),
    }
}

/// Reports a domain that `Domain::new` refused. An inverted or equal range goes through the
/// rule table; a non-finite bound or span is an error in both modes.
fn domain_failure(
    error: DomainError,
    line: u32,
    column: u32,
    strict: bool,
    sink: &mut Sink,
) -> Result<(), ParseError> {
    if let DomainError::Inverted { channel } = error {
        decide(Rule::DomainInverted { channel }, strict, line, column, sink)
    } else {
        Err(ParseError {
            line,
            column,
            kind: ParseErrorKind::BadDomain { reason: error },
        })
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
pub(crate) fn is_number_word(token: &[u8]) -> bool {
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
