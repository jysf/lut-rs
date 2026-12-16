//! The `.cube` writer (SPEC-011, DEC-007).
//!
//! [`write`] turns a [`Cube`] into the text of one dialect: LF line endings only, one space
//! between values, the same bytes on every platform. Numbers are formatted with `core::fmt`
//! (integer arithmetic only), so this file does no float arithmetic: it compares with
//! `to_bits` and `abs` and nothing else (`numeric-contract-operations`).
//!
//! The writer refuses what the reader would not read back as the same cube, with a named
//! reason, and it never returns partial text.

use crate::encoding::{Candidate, Encoding, comment_text, read_comment};
use crate::model::{Body, Cube, Dialect, Domain, Lut1d, Lut3d};
use crate::parse::diag::Sink;
use crate::parse::keyword::classify_keyword;
use crate::parse::lines::{LineClass, LineScanner, MAX_LINE_BYTES, is_padding};
use crate::parse::number::MAX_MAGNITUDE;
use crate::parse::reader::is_number_word;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write as _};

/// How table values are written.
///
/// `Fixed(n)` writes `n` decimals (0 to 9), rounding the exact binary value half to even.
/// `RoundTrip` writes the shortest digits that read back as the same `f32`. Domains and input
/// ranges always use the `RoundTrip` digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precision {
    /// `n` decimals; `n` is 0 to 9.
    Fixed(u8),
    /// The digits needed to recover the same `f32` exactly.
    RoundTrip,
}

impl Default for Precision {
    /// `Fixed(6)`.
    fn default() -> Self {
        Precision::Fixed(6)
    }
}

/// What to write: the dialect is always explicit, so there is no `Default`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteOptions {
    /// The dialect to write.
    pub dialect: Dialect,
    /// How table values are formatted.
    pub precision: Precision,
}

/// Which table an error is about. A shaper is a [`WriteTable::Lut1d`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteTable {
    /// The 1D table, or the shaper of a shaped body.
    Lut1d,
    /// The 3D table.
    Lut3d,
}

/// Which text a [`TextError`] is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextField {
    /// The comment at `index` in `Cube::comments`.
    Comment {
        /// Position in `comments`.
        index: usize,
    },
    /// The title.
    Title,
    /// The key of the entry at `index` in `Cube::extra`.
    ExtraKey {
        /// Position in `extra`.
        index: usize,
    },
    /// The rest of the line of the entry at `index` in `Cube::extra`.
    ExtraRest {
        /// Position in `extra`.
        index: usize,
    },
}

/// Why a text cannot be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextError {
    /// The text contains LF or CR.
    LineBreak,
    /// The line would be `len` bytes, over the reader's 250.
    TooLong {
        /// The byte length of the line that would be written.
        len: usize,
    },
    /// The title contains a double quote.
    Quote,
    /// The key would not read back as this unknown keyword.
    NotUnknownKeyword,
    /// The rest of an extra line contains `#`.
    Hash,
    /// The rest of an extra line starts or ends with a space or tab.
    Padding,
    /// An extra key or rest holds non-ASCII text.
    NonAscii,
    /// The comment would be read as the `lut-rs` encoding comment.
    EncodingMarker,
}

/// Why [`write()`] refused a cube.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteError {
    /// `Precision::Fixed(decimals)` with `decimals` above 9.
    Precision {
        /// The requested number of decimals.
        decimals: u8,
    },
    /// The Adobe dialect cannot hold a shaped body.
    ShaperNeedsResolve,
    /// The Adobe dialect cannot hold the video-range flags.
    VideoRangeNeedsResolve,
    /// A text that would not read back.
    Text {
        /// Which text.
        field: TextField,
        /// Why not.
        reason: TextError,
    },
    /// The Resolve dialect holds one input range per table, and this domain differs by channel.
    PerChannelDomain {
        /// The table.
        table: WriteTable,
    },
    /// A domain bound is larger in magnitude than the reader accepts.
    DomainTooLarge {
        /// The table.
        table: WriteTable,
    },
    /// A table value is larger in magnitude than the reader accepts.
    ValueTooLarge {
        /// The table.
        table: WriteTable,
        /// The entry index in that table.
        index: usize,
        /// The channel: 0, 1 or 2.
        channel: u8,
    },
}

impl fmt::Display for WriteTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Lut1d => "1D table",
            Self::Lut3d => "3D table",
        })
    }
}

impl fmt::Display for TextField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Comment { index } => write!(f, "comment {index}"),
            Self::Title => f.write_str("title"),
            Self::ExtraKey { index } => write!(f, "extra key {index}"),
            Self::ExtraRest { index } => write!(f, "extra rest {index}"),
        }
    }
}

impl fmt::Display for TextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LineBreak => f.write_str("contains a line break"),
            Self::TooLong { len } => write!(f, "would make a line of {len} bytes, over 250"),
            Self::Quote => f.write_str("contains a double quote"),
            Self::NotUnknownKeyword => f.write_str("would not read back as an unknown keyword"),
            Self::Hash => f.write_str("contains #"),
            Self::Padding => f.write_str("starts or ends with a space or tab"),
            Self::NonAscii => f.write_str("contains non-ASCII text"),
            Self::EncodingMarker => f.write_str("would be read as the lut-rs encoding comment"),
        }
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Precision { decimals } => {
                write!(f, "Fixed({decimals}) is not supported: decimals are 0 to 9")
            }
            Self::ShaperNeedsResolve => {
                f.write_str("the Adobe dialect cannot hold a shaper: write Resolve")
            }
            Self::VideoRangeNeedsResolve => {
                f.write_str("the Adobe dialect cannot hold video-range flags: write Resolve")
            }
            Self::Text { field, reason } => write!(f, "{field} {reason}"),
            Self::PerChannelDomain { table } => write!(
                f,
                "the Resolve dialect holds one input range, but the {table} domain differs by channel"
            ),
            Self::DomainTooLarge { table } => write!(
                f,
                "a {table} domain bound is larger in magnitude than 1e37, which the reader refuses"
            ),
            Self::ValueTooLarge {
                table,
                index,
                channel,
            } => write!(
                f,
                "{table} entry {index}, channel {channel}, is larger in magnitude than 1e37, which the reader refuses"
            ),
        }
    }
}

impl core::error::Error for WriteError {}

// Compile-time proof that the error can cross threads.
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<WriteError>();
};

/// One table of a cube in output order, with the name an error gives it.
struct TableRef<'a> {
    table: WriteTable,
    domain: Domain,
    entries: &'a [[f32; 3]],
}

/// The cube's tables in output order: the shaper (a 1D table) before the 3D table.
fn tables(cube: &Cube) -> Vec<TableRef<'_>> {
    fn one(lut: &Lut1d) -> TableRef<'_> {
        TableRef {
            table: WriteTable::Lut1d,
            domain: lut.domain(),
            entries: lut.table(),
        }
    }
    fn three(lut: &Lut3d) -> TableRef<'_> {
        TableRef {
            table: WriteTable::Lut3d,
            domain: lut.domain(),
            entries: lut.table(),
        }
    }
    match &cube.body {
        Body::D1(lut) => alloc::vec![one(lut)],
        Body::D3(lut) => alloc::vec![three(lut)],
        Body::Shaped { shaper, lut } => alloc::vec![one(shaper), three(lut)],
    }
}

/// Whether the reader would refuse `v`. Table and domain values are finite by construction.
fn too_large(v: f32) -> bool {
    v.abs() > MAX_MAGNITUDE
}

/// Whether the three channels of a bound have the same bits (`-0.0` and `0.0` differ).
fn uniform_bits(v: [f32; 3]) -> bool {
    let [a, b, c] = v.map(f32::to_bits);
    a == b && a == c
}

fn text_error(field: TextField, reason: TextError) -> WriteError {
    WriteError::Text { field, reason }
}

/// Whether a line that starts with this first byte is a keyword line, decided by the reader's
/// own line scanner. A byte the scanner refuses (non-ASCII, a stray character) starts none.
fn starts_a_keyword(first: &[u8]) -> bool {
    let mut sink = Sink::new();
    matches!(
        LineScanner::new(first, false).next_line(&mut sink),
        Some(Ok(line)) if line.class == LineClass::Keyword
    )
}

/// Why `key` would not read back as this unknown keyword, or `None` if it would.
///
/// The reader's own functions decide: the line scanner (what a line starts with), then
/// `classify_keyword` (known keywords in any case), then the number words it reads as data.
fn key_reason(key: &str) -> Option<TextError> {
    let bytes = key.as_bytes();
    let first = bytes.get(..1).unwrap_or_default();
    let breaks_the_token = bytes
        .iter()
        .any(|b| is_padding(*b) || matches!(b, b'#' | b'\n' | b'\r'));
    if bytes.is_empty()
        || breaks_the_token
        || !starts_a_keyword(first)
        || classify_keyword(bytes).0.is_some()
        || is_number_word(bytes)
    {
        return Some(TextError::NotUnknownKeyword);
    }
    if !key.is_ascii() {
        return Some(TextError::NonAscii);
    }
    // The whole key must be one keyword line to the scanner.
    let mut sink = Sink::new();
    let whole = LineScanner::new(bytes, false).next_line(&mut sink);
    match whole {
        Some(Ok(line)) if line.class == LineClass::Keyword && line.content == bytes => None,
        _ => Some(TextError::NotUnknownKeyword),
    }
}

/// Why `rest` cannot follow a key, or `None`. The checks run in this order.
fn rest_reason(rest: &str) -> Option<TextError> {
    let bytes = rest.as_bytes();
    if bytes.iter().any(|b| matches!(b, b'\n' | b'\r')) {
        Some(TextError::LineBreak)
    } else if bytes.contains(&b'#') {
        Some(TextError::Hash)
    } else if bytes.first().is_some_and(|b| is_padding(*b))
        || bytes.last().is_some_and(|b| is_padding(*b))
    {
        Some(TextError::Padding)
    } else if !rest.is_ascii() {
        Some(TextError::NonAscii)
    } else {
        None
    }
}

/// The first refusal, in the order of the docs: precision, dialect against the cube, then each
/// line in output order (comments, title, input ranges, extra lines) and last the table values.
fn refusal(cube: &Cube, opts: &WriteOptions) -> Option<WriteError> {
    if let Precision::Fixed(decimals) = opts.precision
        && decimals > MAX_DECIMALS
    {
        return Some(WriteError::Precision { decimals });
    }
    if opts.dialect == Dialect::Adobe {
        if matches!(cube.body, Body::Shaped { .. }) {
            return Some(WriteError::ShaperNeedsResolve);
        }
        if cube.video_range.input || cube.video_range.output {
            return Some(WriteError::VideoRangeNeedsResolve);
        }
    }
    for (index, comment) in cube.comments.iter().enumerate() {
        let field = TextField::Comment { index };
        if comment.contains(['\n', '\r']) {
            return Some(text_error(field, TextError::LineBreak));
        }
        // `#` and the text.
        let len = comment.len().saturating_add(1);
        if len > MAX_LINE_BYTES {
            return Some(text_error(field, TextError::TooLong { len }));
        }
        // The reader would take it for the encoding comment, well-formed or not.
        if read_comment(comment.as_bytes()) != Candidate::NotOurs {
            return Some(text_error(field, TextError::EncodingMarker));
        }
    }
    if let Some(title) = &cube.title {
        if title.contains('"') {
            return Some(text_error(TextField::Title, TextError::Quote));
        }
        if title.contains(['\n', '\r']) {
            return Some(text_error(TextField::Title, TextError::LineBreak));
        }
        // `TITLE "`, the text and the closing quote.
        let len = title.len().saturating_add(TITLE_FRAME_BYTES);
        if len > MAX_LINE_BYTES {
            return Some(text_error(TextField::Title, TextError::TooLong { len }));
        }
    }
    let tables = tables(cube);
    if opts.dialect == Dialect::Resolve {
        for t in &tables {
            if !uniform_bits(t.domain.lo()) || !uniform_bits(t.domain.hi()) {
                return Some(WriteError::PerChannelDomain { table: t.table });
            }
        }
    }
    for t in &tables {
        let too_big = t
            .domain
            .lo()
            .iter()
            .chain(t.domain.hi().iter())
            .any(|v| too_large(*v));
        if too_big {
            return Some(WriteError::DomainTooLarge { table: t.table });
        }
    }
    for (index, (key, rest)) in cube.extra.iter().enumerate() {
        if let Some(reason) = key_reason(key) {
            return Some(text_error(TextField::ExtraKey { index }, reason));
        }
        let field = TextField::ExtraRest { index };
        if let Some(reason) = rest_reason(rest) {
            return Some(text_error(field, reason));
        }
        // The key, and a space and the rest unless the rest is empty.
        let len = if rest.is_empty() {
            key.len()
        } else {
            key.len().saturating_add(1).saturating_add(rest.len())
        };
        if len > MAX_LINE_BYTES {
            return Some(text_error(field, TextError::TooLong { len }));
        }
    }
    for t in &tables {
        for (index, entry) in t.entries.iter().enumerate() {
            if let Some(channel) = (0_u8..)
                .zip(entry)
                .find_map(|(c, v)| too_large(*v).then_some(c))
            {
                return Some(WriteError::ValueTooLarge {
                    table: t.table,
                    index,
                    channel,
                });
            }
        }
    }
    None
}

/// The most decimals `Fixed` takes.
const MAX_DECIMALS: u8 = 9;

/// The bytes of `TITLE "` and the closing quote.
const TITLE_FRAME_BYTES: usize = 8;

/// Appends formatted text. A `String` never fails to take it.
fn put(out: &mut String, args: fmt::Arguments<'_>) {
    let _ = out.write_fmt(args);
}

/// A `DOMAIN_MIN` or `DOMAIN_MAX` line: three channels, always the `RoundTrip` digits.
fn put_triple(out: &mut String, keyword: &str, v: [f32; 3]) {
    let [a, b, c] = v;
    put(out, format_args!("{keyword} {a} {b} {c}\n"));
}

/// A Resolve input range. After the checks the three channels are bit-identical, so the first
/// speaks for them.
fn put_range(out: &mut String, keyword: &str, domain: Domain) {
    let [lo, _, _] = domain.lo();
    let [hi, _, _] = domain.hi();
    put(out, format_args!("{keyword} {lo} {hi}\n"));
}

fn put_rows(out: &mut String, entries: &[[f32; 3]], precision: Precision) {
    for &[r, g, b] in entries {
        match precision {
            Precision::RoundTrip => put(out, format_args!("{r} {g} {b}\n")),
            Precision::Fixed(n) => {
                let n = usize::from(n);
                put(out, format_args!("{r:.n$} {g:.n$} {b:.n$}\n"));
            }
        }
    }
}

fn differs_from_unit(domain: Domain) -> bool {
    domain.lo().map(f32::to_bits) != Domain::UNIT.lo().map(f32::to_bits)
        || domain.hi().map(f32::to_bits) != Domain::UNIT.hi().map(f32::to_bits)
}

/// The text of a cube that has passed `refusal`.
fn render(cube: &Cube, opts: &WriteOptions) -> String {
    let mut out = String::new();
    // Line 0: the encoding comment, when either side is known (DEC-015).
    if cube.encoding != Encoding::UNKNOWN {
        put(
            &mut out,
            format_args!("#{}\n", comment_text(&cube.encoding)),
        );
    }
    for comment in &cube.comments {
        put(&mut out, format_args!("#{comment}\n"));
    }
    if let Some(title) = &cube.title {
        put(&mut out, format_args!("TITLE \"{title}\"\n"));
    }
    match (opts.dialect, &cube.body) {
        (Dialect::Resolve, body) => {
            if let Body::D1(lut) | Body::Shaped { shaper: lut, .. } = body {
                put(&mut out, format_args!("LUT_1D_SIZE {}\n", lut.size()));
                put_range(&mut out, "LUT_1D_INPUT_RANGE", lut.domain());
            }
            if let Body::D3(lut) | Body::Shaped { lut, .. } = body {
                put(&mut out, format_args!("LUT_3D_SIZE {}\n", lut.size()));
                put_range(&mut out, "LUT_3D_INPUT_RANGE", lut.domain());
            }
            if cube.video_range.input {
                out.push_str("LUT_IN_VIDEO_RANGE\n");
            }
            if cube.video_range.output {
                out.push_str("LUT_OUT_VIDEO_RANGE\n");
            }
        }
        // Dialect `Adobe` (and any later dialect): one table, and a domain only when it is not
        // the unit one.
        (_, body) => {
            let domain = match body {
                Body::D1(lut) => {
                    put(&mut out, format_args!("LUT_1D_SIZE {}\n", lut.size()));
                    Some(lut.domain())
                }
                Body::D3(lut) => {
                    put(&mut out, format_args!("LUT_3D_SIZE {}\n", lut.size()));
                    Some(lut.domain())
                }
                Body::Shaped { .. } => None,
            };
            if let Some(domain) = domain.filter(|d| differs_from_unit(*d)) {
                put_triple(&mut out, "DOMAIN_MIN", domain.lo());
                put_triple(&mut out, "DOMAIN_MAX", domain.hi());
            }
        }
    }
    for (key, rest) in &cube.extra {
        if rest.is_empty() {
            put(&mut out, format_args!("{key}\n"));
        } else {
            put(&mut out, format_args!("{key} {rest}\n"));
        }
    }
    for t in tables(cube) {
        put_rows(&mut out, t.entries, opts.precision);
    }
    out
}

/// Writes `cube` as the text of `opts.dialect`.
///
/// The text is built whole and returned, or the first refusal is: there is never partial text.
/// Every line ends in LF and the bytes are the same on every platform. Writing with
/// [`Precision::RoundTrip`] in the cube's own dialect gives text that [`parse`](crate::parse)
/// reads back as an equal cube, floats compared by bits. Writing the other dialect is a
/// conversion.
///
/// The refusals are checked in this order: the precision, the dialect against the cube, then
/// each line in output order (comments, the title, the Resolve input ranges, the domain and
/// range values, the extra lines) and last the table values.
///
/// A 256^3 table written with `RoundTrip` can reach about 2.4 GB of text: the size is
/// documented, not limited.
///
/// # Errors
///
/// A [`WriteError`] naming the first thing the reader would not read back.
pub fn write(cube: &Cube, opts: &WriteOptions) -> Result<String, WriteError> {
    match refusal(cube, opts) {
        Some(error) => Err(error),
        None => Ok(render(cube, opts)),
    }
}

#[cfg(test)]
mod tests {
    use super::{TextError, WriteError};
    use crate::doc_kinds::check_named_in_section;

    /// Every `WriteError` and `TextError` kind is named in the "Writing" section of
    /// `docs/api-contract.md` (SPEC-013). That section holds prose and a field table, not a
    /// table with one row per kind, so the check is one way: each kind is named. The lists come
    /// from `variant_names!`, whose `match` has no wildcard, so a new variant does not compile
    /// until it is listed here.
    #[test]
    fn api_contract_names_every_write_kind() {
        let write_errors = variant_names!(
            WriteError;
            Precision,
            ShaperNeedsResolve,
            VideoRangeNeedsResolve,
            Text,
            PerChannelDomain,
            DomainTooLarge,
            ValueTooLarge
        );
        let text_errors = variant_names!(
            TextError;
            LineBreak,
            TooLong,
            Quote,
            NotUnknownKeyword,
            Hash,
            Padding,
            NonAscii,
            EncodingMarker
        );
        check_named_in_section("Writing", &write_errors);
        check_named_in_section("Writing", &text_errors);
    }
}
