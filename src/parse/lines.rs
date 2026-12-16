//! The line scanner: bytes in, classified lines out.

use super::diag::{
    NumberError, ParseError, ParseErrorKind, Rule, Sink, advance, column_at, decide,
};
use super::keyword::{Keyword, classify_keyword};
use super::options::ParseOptions;
use alloc::vec::Vec;

/// The longest line accepted without a warning, terminator not counted.
pub const MAX_LINE_BYTES: usize = 250;

/// What a line holds, decided by its first non-padding byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineClass {
    /// Nothing but spaces and tabs.
    Blank,
    /// The first non-padding byte is `#`.
    Comment,
    /// The first non-padding byte is an ASCII letter.
    Keyword,
    /// The first non-padding byte is a digit, `-`, `+` or `.`.
    Data,
}

/// One line of input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line<'a> {
    /// The 1-based line number.
    pub number: u32,
    /// Byte offset of the line start in the input (after a byte order mark on line 1).
    pub offset: usize,
    /// 1-based column of the first byte of `content`.
    pub column: u32,
    /// The line without its terminator. For `Keyword` and `Data` lines the padding and
    /// any trailing comment are removed; for `Comment` lines it runs from the `#`.
    pub content: &'a [u8],
    /// The class.
    pub class: LineClass,
}

/// One whitespace-separated token with its position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    /// The token bytes.
    pub text: &'a [u8],
    /// 1-based column of the first byte.
    pub column: u32,
}

/// Iterator over the tokens of a line's content.
#[derive(Debug, Clone)]
pub struct Tokens<'a> {
    rest: &'a [u8],
    column: u32,
}

/// Splits a line's content on spaces and tabs.
pub fn tokens<'a>(line: &Line<'a>) -> Tokens<'a> {
    Tokens {
        rest: line.content,
        column: line.column,
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let skipped = self.rest.iter().take_while(|b| is_padding(**b)).count();
        let after = self.rest.get(skipped..).unwrap_or_default();
        if after.is_empty() {
            self.rest = after;
            return None;
        }
        let len = after.iter().take_while(|b| !is_padding(**b)).count();
        let column = advance(self.column, skipped);
        self.rest = after.get(len..).unwrap_or_default();
        self.column = advance(column, len);
        Some(Token {
            text: after.get(..len).unwrap_or_default(),
            column,
        })
    }
}

/// Padding is spaces and tabs only.
pub fn is_padding(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

/// How a line ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Terminator {
    /// End of input.
    None,
    Lf,
    Crlf,
    LoneCr,
}

impl Terminator {
    fn len(self) -> usize {
        match self {
            Self::None => 0,
            Self::Lf | Self::LoneCr => 1,
            Self::Crlf => 2,
        }
    }
}

const BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// Yields the lines of `src` one at a time, applying the line-level rules of the rule table.
///
/// This is the scanner the file-level parser walks: it never holds more than one line, so the
/// memory it needs does not depend on the number of lines. [`scan_lines`] is a collector over
/// it. After an error it yields `None`.
#[derive(Debug, Clone)]
pub struct LineScanner<'a> {
    src: &'a [u8],
    strict: bool,
    /// Byte offset of the next line.
    pos: usize,
    /// Number of the next line.
    number: u32,
    /// Whether the first call has looked for a byte order mark.
    started: bool,
    /// Set by an error: nothing more is yielded.
    stopped: bool,
    /// Length and terminator of the last line yielded.
    last: Option<(usize, Terminator)>,
}

impl<'a> LineScanner<'a> {
    /// A scanner over `src`; `strict` selects the strict column of the rule table.
    pub fn new(src: &'a [u8], strict: bool) -> Self {
        Self {
            src,
            strict,
            pos: 0,
            number: 1,
            started: false,
            stopped: false,
            last: None,
        }
    }

    /// The next line, or `None` at the end of the input or after an error. The first call
    /// applies the byte order mark rule.
    pub fn next_line(&mut self, sink: &mut Sink) -> Option<Result<Line<'a>, ParseError>> {
        if self.stopped {
            return None;
        }
        if !self.started {
            self.started = true;
            if self.src.starts_with(&BOM) {
                if let Err(error) = decide(Rule::Bom, self.strict, 1, 1, sink) {
                    self.stopped = true;
                    return Some(Err(error));
                }
                self.pos = BOM.len();
            }
        }
        let rest = self.src.get(self.pos..).filter(|rest| !rest.is_empty())?;
        let end = rest
            .iter()
            .position(|b| *b == b'\n' || *b == b'\r')
            .unwrap_or(rest.len());
        let terminator = match rest.get(end) {
            Some(b'\n') => Terminator::Lf,
            Some(_) if rest.get(end.saturating_add(1)) == Some(&b'\n') => Terminator::Crlf,
            Some(_) => Terminator::LoneCr,
            None => Terminator::None,
        };
        let raw = rest.get(..end).unwrap_or_default();
        let line = match scan_line(raw, self.number, self.pos, terminator, self.strict, sink) {
            Ok(line) => line,
            Err(error) => {
                self.stopped = true;
                return Some(Err(error));
            }
        };
        self.last = Some((raw.len(), terminator));
        self.pos = self
            .pos
            .saturating_add(end)
            .saturating_add(terminator.len());
        self.number = self.number.saturating_add(1);
        Some(Ok(line))
    }

    /// The position just past the last byte of the input, once every line has been yielded.
    ///
    /// If the input is empty, is only a byte order mark, or ends with a terminator: the line
    /// after the last one, column 1. Otherwise: the last line, at its length (terminator
    /// excluded, counted after any byte order mark) plus one.
    pub fn end(&self) -> (u32, u32) {
        match self.last {
            Some((len, Terminator::None)) => (self.number.saturating_sub(1), column_at(len)),
            _ => (self.number, 1),
        }
    }
}

/// Splits `src` into classified lines, applying the line-level rules of the rule table.
///
/// A collector over the crate's incremental line scanner, kept for the reader-core tests; the
/// file-level parser walks the scanner itself and never holds the lines.
///
/// # Errors
///
/// Returns the first error: in strict mode the first strict condition, in either mode a
/// non-ASCII byte outside a comment, ill-formed UTF-8 in a comment, or a line that starts
/// with a byte that cannot start a keyword, a number or a comment.
pub fn scan_lines<'a>(
    src: &'a [u8],
    opts: &ParseOptions,
    sink: &mut Sink,
) -> Result<Vec<Line<'a>>, ParseError> {
    let mut scanner = LineScanner::new(src, opts.strict);
    let mut lines = Vec::new();
    while let Some(line) = scanner.next_line(sink) {
        lines.push(line?);
    }
    Ok(lines)
}

/// Classifies one line and applies its rules. Checks run in this order: classification
/// and the bytes of the content from left to right (in a comment line the text check comes
/// before the indentation rule), then the line length, then the terminator.
///
/// A line whose keyword is `TITLE` is text after the keyword: the rest of the line goes
/// through [`check_text`] and no `#` on it starts a comment. Quoting and anything after a
/// closing quote are the file-level parser's.
fn scan_line<'a>(
    raw: &'a [u8],
    number: u32,
    offset: usize,
    terminator: Terminator,
    strict: bool,
    sink: &mut Sink,
) -> Result<Line<'a>, ParseError> {
    let lead = raw.iter().take_while(|b| is_padding(**b)).count();
    let body = raw.get(lead..).unwrap_or_default();
    let first_token_len = body.iter().take_while(|b| !is_padding(**b)).count();
    let is_title = body
        .get(..first_token_len)
        .is_some_and(|token| classify_keyword(token).0 == Some(Keyword::Title));
    let hash = if is_title {
        None
    } else {
        body.iter().position(|b| *b == b'#')
    };
    // Everything before the first `#`: the part of the line that is not a comment.
    let code = hash.and_then(|h| body.get(..h)).unwrap_or(body);

    // The TITLE keyword token is ASCII; the rest of a TITLE line is text, checked below.
    let non_ascii = if is_title {
        None
    } else {
        code.iter().position(|b| !b.is_ascii())
    };
    if let Some(i) = non_ascii {
        decide(
            Rule::NonAscii,
            strict,
            number,
            column_at(lead.saturating_add(i)),
            sink,
        )?;
    }

    let (class, content) = if code.is_empty() {
        if hash.is_some() {
            check_text(body, number, column_at(lead), strict, sink)?;
            if lead > 0 {
                decide(Rule::IndentedComment, strict, number, 1, sink)?;
            }
            (LineClass::Comment, body)
        } else {
            if lead > 0 {
                decide(Rule::Padding, strict, number, 1, sink)?;
            }
            decide(Rule::BlankLine, strict, number, 1, sink)?;
            (LineClass::Blank, body)
        }
    } else {
        let class = match code.first() {
            Some(b) if b.is_ascii_alphabetic() => LineClass::Keyword,
            Some(b'0'..=b'9' | b'-' | b'+' | b'.') => LineClass::Data,
            _ => {
                return Err(ParseError {
                    line: number,
                    column: column_at(lead),
                    kind: ParseErrorKind::BadNumber {
                        reason: NumberError::BadCharacter,
                    },
                });
            }
        };
        let trailing = code.iter().rev().take_while(|b| is_padding(**b)).count();
        let trimmed = code
            .get(..code.len().saturating_sub(trailing))
            .unwrap_or_default();
        if lead > 0 {
            decide(Rule::Padding, strict, number, 1, sink)?;
        }
        if trailing > 0 {
            let column = column_at(lead.saturating_add(trimmed.len()));
            decide(Rule::Padding, strict, number, column, sink)?;
        }
        if is_title {
            let rest_at = lead.saturating_add(first_token_len);
            let rest = body.get(first_token_len..).unwrap_or_default();
            check_text(rest, number, column_at(rest_at), strict, sink)?;
        }
        if let Some(h) = hash {
            let column = column_at(lead.saturating_add(h));
            decide(Rule::TrailingComment, strict, number, column, sink)?;
            check_text(
                body.get(h..).unwrap_or_default(),
                number,
                column,
                strict,
                sink,
            )?;
        }
        (class, trimmed)
    };

    if raw.len() > MAX_LINE_BYTES {
        let rule = Rule::LineTooLong { len: raw.len() };
        decide(rule, strict, number, column_at(MAX_LINE_BYTES), sink)?;
    }
    match terminator {
        Terminator::Crlf => decide(Rule::Crlf, strict, number, column_at(raw.len()), sink)?,
        Terminator::LoneCr => decide(Rule::LoneCr, strict, number, column_at(raw.len()), sink)?,
        Terminator::Lf | Terminator::None => {}
    }

    Ok(Line {
        number,
        offset,
        column: column_at(lead),
        content,
        class,
    })
}

/// Applies the text rules to the bytes of a comment or `TITLE` value: ill-formed UTF-8
/// is an error in both modes, valid non-ASCII is a warning (strict: an error).
/// `column` is the 1-based column of `bytes[0]`.
///
/// # Errors
///
/// `InvalidUtf8`, or `Strict(NonAsciiText)` in strict mode.
pub fn check_text(
    bytes: &[u8],
    line: u32,
    column: u32,
    strict: bool,
    sink: &mut Sink,
) -> Result<(), ParseError> {
    match core::str::from_utf8(bytes) {
        Err(invalid) => decide(
            Rule::CommentInvalidUtf8,
            strict,
            line,
            advance(column, invalid.valid_up_to()),
            sink,
        ),
        Ok(_) => match bytes.iter().position(|b| !b.is_ascii()) {
            Some(i) => decide(
                Rule::CommentNonAscii,
                strict,
                line,
                advance(column, i),
                sink,
            ),
            None => Ok(()),
        },
    }
}

#[cfg(test)]
#[allow(
    clippy::arithmetic_side_effects,
    reason = "test code; overflow cannot occur on these literals"
)]
mod tests {
    use super::*;
    use crate::parse::diag::{NumberError, ParseErrorKind, Warning, WarningKind};
    use alloc::vec;

    type Scan<'a> = (Result<Vec<Line<'a>>, ParseError>, Vec<Warning>);

    fn scan(src: &[u8], strict: bool) -> Scan<'_> {
        let opts = ParseOptions {
            strict,
            ..ParseOptions::default()
        };
        let mut sink = Sink::new();
        let result = scan_lines(src, &opts, &mut sink);
        (result, sink.into_warnings())
    }

    fn warning(line: u32, column: u32, kind: WarningKind) -> Warning {
        Warning { line, column, kind }
    }

    fn error(line: u32, column: u32, kind: ParseErrorKind) -> ParseError {
        ParseError { line, column, kind }
    }

    fn strict_err(line: u32, column: u32, kind: WarningKind) -> ParseError {
        error(line, column, ParseErrorKind::Strict(kind))
    }

    /// Both modes accept silently and give the same lines.
    fn assert_silent(src: &[u8]) -> Vec<Line<'_>> {
        let (lenient, lenient_warnings) = scan(src, false);
        let (strict, strict_warnings) = scan(src, true);
        assert!(lenient_warnings.is_empty(), "{lenient_warnings:?}");
        assert!(strict_warnings.is_empty(), "{strict_warnings:?}");
        assert_eq!(lenient, strict);
        lenient.expect("accepted")
    }

    /// Lenient accepts with exactly this warning; strict gives exactly this error.
    fn assert_warns_then_errors(src: &[u8], warn: Warning) -> Vec<Line<'_>> {
        let (lenient, warnings) = scan(src, false);
        assert_eq!(warnings, vec![warn.clone()]);
        let (strict, _) = scan(src, true);
        assert_eq!(strict, Err(strict_err(warn.line, warn.column, warn.kind)));
        lenient.expect("lenient accepts")
    }

    /// Both modes give exactly this error.
    fn assert_errors_both(src: &[u8], expected: ParseError) {
        assert_eq!(scan(src, false).0, Err(expected.clone()));
        assert_eq!(scan(src, true).0, Err(expected));
    }

    #[test]
    fn bom_lenient_warns_strict_errors() {
        let lines = assert_warns_then_errors(
            b"\xEF\xBB\xBFLUT_3D_SIZE 2\n",
            warning(1, 1, WarningKind::Bom),
        );
        assert_eq!(lines.len(), 1);
        let line = lines.first().expect("one line");
        assert_eq!(line.number, 1);
        assert_eq!(line.offset, 3);
        assert_eq!(line.column, 1);
        assert_eq!(line.content, b"LUT_3D_SIZE 2");
        assert_eq!(line.class, LineClass::Keyword);
    }

    #[test]
    fn bom_only_at_start() {
        assert_errors_both(b"abc\xEF\xBB\xBF\n", error(1, 4, ParseErrorKind::NonAscii));
        assert_errors_both(b"\n\xEF\xBB\xBF\n", error(2, 1, ParseErrorKind::NonAscii));
    }

    #[test]
    fn bom_only_input_has_no_lines() {
        let (lenient, warnings) = scan(b"\xEF\xBB\xBF", false);
        assert_eq!(lenient, Ok(Vec::new()));
        assert_eq!(warnings, vec![warning(1, 1, WarningKind::Bom)]);
    }

    #[test]
    fn crlf_lenient_warns_strict_errors() {
        let lines = assert_warns_then_errors(b"# a\r\n", warning(1, 4, WarningKind::Crlf));
        assert_eq!(lines.len(), 1);
        assert_eq!(lines.first().expect("one line").content, b"# a");
    }

    #[test]
    fn lone_cr_is_a_terminator() {
        let src = b"# a\r# b\r";
        let lines = assert_warns_then_errors(src, warning(1, 4, WarningKind::LoneCr));
        assert_eq!(lines.len(), 2);
        let second = lines.get(1).expect("second line");
        assert_eq!(second.number, 2);
        assert_eq!(second.content, b"# b");
        assert_eq!(second.offset, 4);
    }

    #[test]
    fn mixed_terminators_number_lines_once_each() {
        let (result, warnings) = scan(b"1 0 0\r\n0 1 0\n0 0 1\r1 1 1", false);
        let lines = result.expect("accepted");
        let numbers: Vec<u32> = lines.iter().map(|line| line.number).collect();
        assert_eq!(numbers, vec![1, 2, 3, 4]);
        assert_eq!(
            warnings,
            vec![
                warning(1, 6, WarningKind::Crlf),
                warning(3, 6, WarningKind::LoneCr)
            ]
        );
    }

    #[test]
    fn line_250_accepts() {
        let mut src = b"#".to_vec();
        src.extend(core::iter::repeat_n(b'x', 249));
        assert_eq!(src.len(), 250);
        let mut with_lf = src.clone();
        with_lf.push(b'\n');
        assert_eq!(assert_silent(&with_lf).len(), 1);
        assert_eq!(assert_silent(&src).len(), 1);
    }

    #[test]
    fn line_251_lenient_warns_strict_errors() {
        let mut src = b"#".to_vec();
        src.extend(core::iter::repeat_n(b'x', 250));
        src.push(b'\n');
        let (lenient, warnings) = scan(&src, false);
        assert_eq!(lenient.expect("accepted").len(), 1);
        assert_eq!(warnings, vec![warning(1, 251, WarningKind::LineTooLong)]);
        assert_eq!(
            scan(&src, true).0,
            Err(error(1, 251, ParseErrorKind::LineTooLong { len: 251 }))
        );
    }

    #[test]
    fn crlf_does_not_count_toward_250() {
        let mut src = b"#".to_vec();
        src.extend(core::iter::repeat_n(b'x', 249));
        src.extend_from_slice(b"\r\n");
        let (lenient, warnings) = scan(&src, false);
        assert_eq!(lenient.expect("accepted").len(), 1);
        assert_eq!(warnings, vec![warning(1, 251, WarningKind::Crlf)]);
        assert_eq!(
            scan(&src, true).0,
            Err(strict_err(1, 251, WarningKind::Crlf))
        );
    }

    #[test]
    fn non_ascii_outside_comment_errors_both_modes() {
        assert_errors_both(
            b"LUT_3D_SIZE 2\n1 0 \xC3\xA9\n",
            error(2, 5, ParseErrorKind::NonAscii),
        );
        assert_errors_both(b"\xC3\xA9\n", error(1, 1, ParseErrorKind::NonAscii));
    }

    #[test]
    fn comment_non_ascii_valid() {
        let lines =
            assert_warns_then_errors(b"# caf\xC3\xA9\n", warning(1, 6, WarningKind::NonAsciiText));
        assert_eq!(lines.first().expect("one line").class, LineClass::Comment);
    }

    #[test]
    fn comment_invalid_utf8_errors_both_modes() {
        assert_errors_both(b"# ab\xFF\n", error(1, 5, ParseErrorKind::InvalidUtf8));
        assert_errors_both(b"# \xC3\n", error(1, 3, ParseErrorKind::InvalidUtf8));
    }

    #[test]
    fn indented_comment() {
        for src in [&b" # note\n"[..], &b"\t# note\n"[..]] {
            let lines = assert_warns_then_errors(src, warning(1, 1, WarningKind::IndentedComment));
            let line = lines.first().expect("one line");
            assert_eq!(line.class, LineClass::Comment);
            assert_eq!(line.content, b"# note");
            assert_eq!(line.column, 2);
        }
        let lines = assert_silent(b"# note\n");
        assert_eq!(lines.first().expect("one line").column, 1);
    }

    #[test]
    fn trailing_comment_is_stripped() {
        let lines = assert_warns_then_errors(
            b"1 0 0 # note\n",
            warning(1, 7, WarningKind::TrailingComment),
        );
        let line = lines.first().expect("one line");
        assert_eq!(line.class, LineClass::Data);
        assert_eq!(line.content, b"1 0 0");
        let lines = assert_warns_then_errors(
            b"LUT_3D_SIZE 2#x\n",
            warning(1, 14, WarningKind::TrailingComment),
        );
        assert_eq!(lines.first().expect("one line").content, b"LUT_3D_SIZE 2");
    }

    #[test]
    fn trailing_comment_text_is_checked() {
        let src = b"1 0 0 # \xFF\n";
        assert_eq!(
            scan(src, false).0,
            Err(error(1, 9, ParseErrorKind::InvalidUtf8))
        );
        // Strict mode stops at the comment itself, which comes first.
        assert_eq!(
            scan(src, true).0,
            Err(strict_err(1, 7, WarningKind::TrailingComment))
        );
    }

    #[test]
    fn blank_line_strict_warns_not_errors() {
        for src in [&b"\n"[..], &b"  \t\n"[..]] {
            let (lenient, lenient_warnings) = scan(src, false);
            let lines = lenient.expect("accepted");
            assert_eq!(lines.first().expect("one line").class, LineClass::Blank);
            assert!(lenient_warnings.is_empty());
            let (strict, strict_warnings) = scan(src, true);
            assert_eq!(strict, Ok(lines));
            assert_eq!(strict_warnings, vec![warning(1, 1, WarningKind::BlankLine)]);
        }
    }

    #[test]
    fn padding_is_free() {
        let lines = assert_silent(b"  LUT_3D_SIZE 2 \t\n\t1 0 0  \n");
        assert_eq!(lines.len(), 2);
        let first = lines.first().expect("first");
        assert_eq!(first.content, b"LUT_3D_SIZE 2");
        assert_eq!(first.class, LineClass::Keyword);
        assert_eq!(first.column, 3);
        let second = lines.get(1).expect("second");
        assert_eq!(second.content, b"1 0 0");
        assert_eq!(second.class, LineClass::Data);
        assert_eq!(second.column, 2);
    }

    #[test]
    fn first_byte_decides_the_class() {
        for (src, class) in [
            (&b"TITLE x"[..], LineClass::Keyword),
            (&b"title x"[..], LineClass::Keyword),
            (&b"0 0 0"[..], LineClass::Data),
            (&b"-1 0 0"[..], LineClass::Data),
            (&b"+1 0 0"[..], LineClass::Data),
            (&b".5 0 0"[..], LineClass::Data),
            (&b"# c"[..], LineClass::Comment),
        ] {
            let lines = assert_silent(src);
            assert_eq!(lines.first().expect("one line").class, class, "{src:?}");
        }
    }

    #[test]
    fn stray_first_byte_is_a_bad_character() {
        let bad = |line, column| {
            error(
                line,
                column,
                ParseErrorKind::BadNumber {
                    reason: NumberError::BadCharacter,
                },
            )
        };
        assert_errors_both(b"=1\n", bad(1, 1));
        assert_errors_both(b"# ok\n  ;\n", bad(2, 3));
    }

    #[test]
    fn no_trailing_newline_is_a_line() {
        let lines = assert_silent(b"1 0 0");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines.first().expect("one line").number, 1);
        assert_eq!(assert_silent(b"1 0 0\n").len(), 1);
        assert_eq!(assert_silent(b"1 0 0\n0 0 0").len(), 2);
    }

    #[test]
    fn empty_input_no_lines() {
        let (result, warnings) = scan(b"", false);
        assert_eq!(result, Ok(Vec::new()));
        assert!(warnings.is_empty());
    }

    #[test]
    fn warning_once_per_kind() {
        let src: Vec<u8> = core::iter::repeat_n(b'\n', 100_000).collect();
        let (result, warnings) = scan(&src, true);
        assert_eq!(result.expect("blank lines warn in strict").len(), 100_000);
        assert_eq!(warnings, vec![warning(1, 1, WarningKind::BlankLine)]);

        let src: Vec<u8> = core::iter::repeat_n(&b"\r\n"[..], 1000)
            .flatten()
            .copied()
            .collect();
        let (_, warnings) = scan(&src, false);
        assert_eq!(warnings, vec![warning(1, 1, WarningKind::Crlf)]);
    }

    #[test]
    fn strict_stops_at_first_error() {
        let (result, warnings) = scan(b"\n# a\r\n \n# \xFF\n", true);
        assert_eq!(result, Err(strict_err(2, 4, WarningKind::Crlf)));
        assert_eq!(warnings, vec![warning(1, 1, WarningKind::BlankLine)]);
    }

    #[test]
    fn lone_cr_after_250_bytes_only_warns_lone_cr() {
        let mut src = b"#".to_vec();
        src.extend(core::iter::repeat_n(b'x', 249));
        src.push(b'\r');
        let lines = assert_warns_then_errors(&src, warning(1, 251, WarningKind::LoneCr));
        assert_eq!(lines.len(), 1);
    }

    #[test]
    fn final_251_byte_line_without_terminator() {
        let mut src = b"#".to_vec();
        src.extend(core::iter::repeat_n(b'x', 250));
        let (lenient, warnings) = scan(&src, false);
        assert_eq!(lenient.expect("accepted").len(), 1);
        assert_eq!(warnings, vec![warning(1, 251, WarningKind::LineTooLong)]);
        assert_eq!(
            scan(&src, true).0,
            Err(error(1, 251, ParseErrorKind::LineTooLong { len: 251 }))
        );
    }

    #[test]
    fn columns_count_leading_padding() {
        assert_errors_both(b"  \xC3\xA9\n", error(1, 3, ParseErrorKind::NonAscii));
        // In a comment line the text check runs before the indentation rule, so strict mode
        // reports the text first.
        let src = b" # caf\xC3\xA9\n";
        let (lenient, warnings) = scan(src, false);
        assert!(lenient.is_ok());
        assert_eq!(
            warnings,
            vec![
                warning(1, 7, WarningKind::NonAsciiText),
                warning(1, 1, WarningKind::IndentedComment)
            ]
        );
        assert_eq!(
            scan(src, true).0,
            Err(strict_err(1, 7, WarningKind::NonAsciiText))
        );
        assert_errors_both(b" # \xFF\n", error(1, 4, ParseErrorKind::InvalidUtf8));
        let (lenient, warnings) = scan(b"  1 0 0 # x\n", false);
        assert!(lenient.is_ok());
        assert_eq!(warnings, vec![warning(1, 9, WarningKind::TrailingComment)]);
        assert_eq!(
            scan(b"  1 0 0 # x\n", true).0,
            Err(strict_err(1, 9, WarningKind::TrailingComment))
        );
    }

    #[test]
    fn title_text_valid_non_ascii() {
        let lines = assert_warns_then_errors(
            b"TITLE \"caf\xC3\xA9\"\n",
            warning(1, 11, WarningKind::NonAsciiText),
        );
        let line = lines.first().expect("one line");
        assert_eq!(line.class, LineClass::Keyword);
        assert_eq!(line.content, b"TITLE \"caf\xC3\xA9\"");
    }

    #[test]
    fn title_text_keeps_hash() {
        for src in [
            &b"TITLE \"a # b\"\n"[..],
            b"  title a # b  \n",
            b"TITLE # b\n",
        ] {
            let lines = assert_silent(src);
            let line = lines.first().expect("one line");
            assert_eq!(line.class, LineClass::Keyword);
            assert!(line.content.ends_with(b"b") || line.content.ends_with(b"b\""));
            assert!(line.content.contains(&b'#'));
        }
        assert_eq!(
            assert_silent(b"TITLE \"a # b\"\n")
                .first()
                .expect("line")
                .content,
            b"TITLE \"a # b\""
        );
    }

    #[test]
    fn title_text_invalid_utf8_errors_both_modes() {
        assert_errors_both(
            b"TITLE \"ab\xFF\"\n",
            error(1, 10, ParseErrorKind::InvalidUtf8),
        );
    }

    #[test]
    fn title_rule_is_only_for_the_title_keyword() {
        assert_errors_both(
            b"DOMAIN_MIN 0 \xC3\xA9\n",
            error(1, 14, ParseErrorKind::NonAscii),
        );
        // `TITLEX` is not the keyword, so its `#` still starts a trailing comment.
        let lines = assert_warns_then_errors(
            b"TITLEX \"a # b\"\n",
            warning(1, 11, WarningKind::TrailingComment),
        );
        assert_eq!(lines.first().expect("one line").content, b"TITLEX \"a");
    }

    #[test]
    fn title_after_a_tab() {
        let lines = assert_warns_then_errors(
            b"TITLE\t\"caf\xC3\xA9\"\n",
            warning(1, 11, WarningKind::NonAsciiText),
        );
        assert_eq!(
            lines.first().expect("line").content,
            b"TITLE\t\"caf\xC3\xA9\""
        );
        let lines = assert_silent(b"TITLE\t\"a # b\"\n");
        let line = lines.first().expect("line");
        assert_eq!(line.class, LineClass::Keyword);
        assert_eq!(line.content, b"TITLE\t\"a # b\"");
    }

    #[test]
    fn title_text_column_counts_padding() {
        let lines = assert_warns_then_errors(
            b"  TITLE \"caf\xC3\xA9\"\n",
            warning(1, 13, WarningKind::NonAsciiText),
        );
        assert_eq!(
            lines.first().expect("line").content,
            b"TITLE \"caf\xC3\xA9\""
        );
        // Trailing padding must not switch the text check off.
        let lines = assert_warns_then_errors(
            b"TITLE \"caf\xC3\xA9\"  \n",
            warning(1, 11, WarningKind::NonAsciiText),
        );
        assert_eq!(
            lines.first().expect("line").content,
            b"TITLE \"caf\xC3\xA9\""
        );
        assert_errors_both(
            b"  TITLE \"ab\xFF\"  \n",
            error(1, 12, ParseErrorKind::InvalidUtf8),
        );
    }

    #[test]
    fn title_hash_near_the_closing_quote() {
        for value in [&b"TITLE \"a#\""[..], b"TITLE \"a\"#x", b"TITLE \"a\" # x"] {
            let mut src = value.to_vec();
            src.push(b'\n');
            let lines = assert_silent(&src);
            assert_eq!(lines.len(), 1);
            assert_eq!(lines.first().expect("line").content, value);
        }
    }

    #[test]
    fn title_after_line_one() {
        let lines = assert_warns_then_errors(
            b"# a\nTITLE \"caf\xC3\xA9\"",
            warning(2, 11, WarningKind::NonAsciiText),
        );
        assert_eq!(lines.get(1).expect("second line").number, 2);
        let lines = assert_warns_then_errors(
            b"LUT_3D_SIZE 2\n0 0 0\n1 1 1\nTITLE \"caf\xC3\xA9\"\n",
            warning(4, 11, WarningKind::NonAsciiText),
        );
        assert_eq!(lines.get(3).expect("fourth line").number, 4);
        let lines = assert_silent(b"0 0 0\nTITLE \"a # b\"\n");
        assert_eq!(
            lines.get(1).expect("second line").content,
            b"TITLE \"a # b\""
        );
    }

    #[test]
    fn title_rule_needs_title_as_the_first_token() {
        let lines = assert_warns_then_errors(
            b"LUT_3D_SIZE 2 # TITLE \"x\"\n",
            warning(1, 15, WarningKind::TrailingComment),
        );
        assert_eq!(lines.first().expect("line").content, b"LUT_3D_SIZE 2");
        let lines = assert_warns_then_errors(
            b"LUT_3D_SIZE 2 TITLE # x\n",
            warning(1, 21, WarningKind::TrailingComment),
        );
        assert_eq!(lines.first().expect("line").content, b"LUT_3D_SIZE 2 TITLE");
    }

    #[test]
    fn title_text_check_covers_text_after_a_hash() {
        let lines = assert_warns_then_errors(
            b"TITLE \"a\" # caf\xC3\xA9\n",
            warning(1, 16, WarningKind::NonAsciiText),
        );
        assert_eq!(
            lines.first().expect("line").content,
            b"TITLE \"a\" # caf\xC3\xA9"
        );
        assert_errors_both(
            b"TITLE \"a\" # \xFF\n",
            error(1, 13, ParseErrorKind::InvalidUtf8),
        );
    }

    #[test]
    fn title_keyword_in_any_case() {
        for keyword in [&b"Title"[..], b"tItLe", b"title", b"TITLE"] {
            let mut src = keyword.to_vec();
            src.extend_from_slice(b" \"caf\xC3\xA9\"\n");
            let lines = assert_warns_then_errors(&src, warning(1, 11, WarningKind::NonAsciiText));
            assert_eq!(lines.first().expect("line").class, LineClass::Keyword);
        }
    }

    #[test]
    fn title_must_be_a_whole_token() {
        // A quote or a `#` touching `TITLE` makes a different token, not the keyword.
        assert_errors_both(
            b"TITLE\"caf\xC3\xA9\"\n",
            error(1, 10, ParseErrorKind::NonAscii),
        );
        let lines = assert_warns_then_errors(
            b"TITLE\"a#b\"\n",
            warning(1, 8, WarningKind::TrailingComment),
        );
        assert_eq!(lines.first().expect("line").content, b"TITLE\"a");
        let lines =
            assert_warns_then_errors(b"TITLE#x\n", warning(1, 6, WarningKind::TrailingComment));
        assert_eq!(lines.first().expect("line").content, b"TITLE");
    }

    #[test]
    fn title_as_another_keywords_value_is_not_the_keyword() {
        assert_errors_both(
            b"DOMAIN_MIN TITLE \"caf\xC3\xA9\"\n",
            error(1, 22, ParseErrorKind::NonAscii),
        );
        let lines = assert_warns_then_errors(
            b"LUT_3D_SIZE TITLE # x\n",
            warning(1, 19, WarningKind::TrailingComment),
        );
        assert_eq!(lines.first().expect("line").content, b"LUT_3D_SIZE TITLE");
    }

    #[test]
    fn tokens_carry_columns() {
        let lines = assert_silent(b"  1  0.5\t-2  \n");
        let line = lines.first().expect("one line");
        let found: Vec<(&[u8], u32)> = tokens(line).map(|t| (t.text, t.column)).collect();
        assert_eq!(
            found,
            vec![(&b"1"[..], 3), (&b"0.5"[..], 6), (&b"-2"[..], 10)]
        );
    }

    #[test]
    fn check_text_applies_both_rules() {
        let mut sink = Sink::new();
        assert_eq!(check_text(b"plain", 4, 10, false, &mut sink), Ok(()));
        assert!(sink.warnings().is_empty());
        assert_eq!(check_text(b"caf\xC3\xA9", 4, 10, false, &mut sink), Ok(()));
        assert_eq!(sink.warnings(), [warning(4, 13, WarningKind::NonAsciiText)]);
        assert_eq!(
            check_text(b"caf\xC3\xA9", 4, 10, true, &mut Sink::new()),
            Err(strict_err(4, 13, WarningKind::NonAsciiText))
        );
        for strict in [false, true] {
            assert_eq!(
                check_text(b"ab\xFF", 4, 10, strict, &mut Sink::new()),
                Err(error(4, 12, ParseErrorKind::InvalidUtf8))
            );
        }
    }

    #[test]
    fn scanner_streams() {
        let inputs: [&[u8]; 12] = [
            b"",
            b"\xEF\xBB\xBFLUT_3D_SIZE 2\n",
            b"\xEF\xBB\xBF",
            b"# a\r\n",
            b"# a\r# b\r",
            b"1 0 0\r\n0 1 0\n0 0 1\r1 1 1",
            b"\n# a\r\n \n# \xFF\n",
            b"  LUT_3D_SIZE 2 \t\n\t1 0 0  \n",
            b"1 0 0 # note\n",
            b"TITLE \"a # b\"\n",
            b"=1\n",
            b"# ok\n  ;\n",
        ];
        for strict in [false, true] {
            for src in inputs {
                let opts = ParseOptions {
                    strict,
                    ..ParseOptions::default()
                };
                let mut collected_sink = Sink::new();
                let collected = scan_lines(src, &opts, &mut collected_sink);

                let mut sink = Sink::new();
                let mut scanner = LineScanner::new(src, strict);
                let mut lines = Vec::new();
                let mut failure = None;
                while let Some(next) = scanner.next_line(&mut sink) {
                    match next {
                        Ok(line) => lines.push(line),
                        Err(error) => {
                            failure = Some(error);
                            break;
                        }
                    }
                }
                // After an error, and at the end of the input, the scanner stays empty.
                assert!(scanner.next_line(&mut sink).is_none(), "{src:?}");
                assert!(scanner.next_line(&mut sink).is_none(), "{src:?}");
                let streamed = match failure {
                    Some(error) => Err(error),
                    None => Ok(lines),
                };
                assert_eq!(streamed, collected, "{src:?} strict={strict}");
                assert_eq!(sink.warnings(), collected_sink.warnings(), "{src:?}");
            }
        }
    }

    #[test]
    fn end_position() {
        let end = |src: &[u8]| {
            let mut sink = Sink::new();
            let mut scanner = LineScanner::new(src, false);
            while let Some(next) = scanner.next_line(&mut sink) {
                assert!(next.is_ok(), "{src:?}");
            }
            scanner.end()
        };
        assert_eq!(end(b""), (1, 1));
        assert_eq!(end(b"\xEF\xBB\xBF"), (1, 1));
        assert_eq!(end(b"TITLE \"x\"\n"), (2, 1));
        assert_eq!(end(b"TITLE \"x\""), (1, 10));
        assert_eq!(end(b"\xEF\xBB\xBF# a"), (1, 4));
        assert_eq!(end(b"# a\n# b"), (2, 4));
        assert_eq!(end(b"# a\r\n"), (2, 1));
        assert_eq!(end(b"# a\r"), (2, 1));
        assert_eq!(end(b"\n"), (2, 1));
        assert_eq!(end(b"\n\n"), (3, 1));
        assert_eq!(end(b"1 0 0\n0 0 0"), (2, 6));
    }
}
