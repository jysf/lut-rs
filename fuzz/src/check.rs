//! The `parse` property check (SPEC-010).
//!
//! `check` parses a byte slice in lenient and in strict mode with the default options and
//! panics if a property fails. The fuzz targets and `tests/properties.rs` both run it: the
//! fuzzer turns a panic into a crash and the tests turn it into a failure. Each property
//! follows from a rule the reader already has; the check adds none.
//!
//! This file is brought into the main crate's tests by `#[path]`, and it is compiled by the
//! fuzz crate on the pinned nightly: stable std only, no crate attributes, no environment.
//!
//! - P1 positions are inside the input;
//! - P2 strict acceptance implies the same lenient result, silently, apart from the
//!   `EncodingComment` warning, which both modes give alike (DEC-015);
//! - P3 a lenient error implies a strict error;
//! - P4 warnings are deduplicated;
//! - P5 the model is consistent;
//! - P6 parsing is deterministic.

use lut_rs::{
    Body, Cube, Dialect, Domain, Lut1d, ParseError, ParseOptions, Parsed, Precision, TextError,
    TextField, VideoRange, Warning, WarningKind, WriteError, WriteOptions, WriteTable, parse,
    write,
};

const BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// The length of each line of `src`, as the reader's scanner splits it: a leading byte order
/// mark is removed first, the terminators are LF, CRLF and a lone CR, a final line without a
/// terminator is a line, and the length leaves the terminator out. An input that is empty
/// (or only a byte order mark) has no lines.
pub fn line_lengths(src: &[u8]) -> Vec<usize> {
    let mut rest = if src.starts_with(&BOM) {
        &src[BOM.len()..]
    } else {
        src
    };
    let mut lengths = Vec::new();
    while !rest.is_empty() {
        let end = rest
            .iter()
            .position(|b| *b == b'\n' || *b == b'\r')
            .unwrap_or(rest.len());
        lengths.push(end);
        let terminator = match rest.get(end) {
            None => 0,
            Some(b'\n') => 1,
            // A CR followed by LF is one terminator; any other CR is one by itself.
            Some(_) if rest.get(end + 1) == Some(&b'\n') => 2,
            Some(_) => 1,
        };
        rest = &rest[end + terminator..];
    }
    lengths
}

/// P1 for one position: `Ok` if (`line`, `column`) lies inside `src`.
///
/// With `n` lines: `1 <= line <= n + 1`; on a real line, `1 <= column <= len + 1`; on line
/// `n + 1` (the end-of-input position after a terminator, or on an empty input), column 1.
pub fn check_position(src: &[u8], line: u32, column: u32) -> Result<(), String> {
    let lengths = line_lengths(src);
    let lines = lengths.len();
    let bad = |why: &str| {
        Err(format!(
            "position ({line}, {column}) is outside the input: {why} (the input has {lines} lines)"
        ))
    };
    if line == 0 || column == 0 {
        return bad("positions are 1-based");
    }
    let line_index = usize::try_from(line).unwrap_or(usize::MAX);
    if line_index > lines + 1 {
        return bad("the line is beyond the line after the last");
    }
    if line_index == lines + 1 {
        return if column == 1 {
            Ok(())
        } else {
            bad("the line after the last allows column 1 only")
        };
    }
    let len = lengths[line_index - 1];
    let column_index = usize::try_from(column).unwrap_or(usize::MAX);
    if column_index > len + 1 {
        return bad(&format!("line {line} is {len} bytes long"));
    }
    Ok(())
}

fn bits(entry: &[f32; 3]) -> [u32; 3] {
    entry.map(f32::to_bits)
}

fn same_table(what: &str, a: &[[f32; 3]], b: &[[f32; 3]]) -> Result<(), String> {
    if a.len() != b.len() {
        return Err(format!("{what}: {} entries against {}", a.len(), b.len()));
    }
    for (index, (x, y)) in a.iter().zip(b).enumerate() {
        if bits(x) != bits(y) {
            return Err(format!("{what}: entry {index} is {x:?} against {y:?}"));
        }
    }
    Ok(())
}

fn same_domain(what: &str, a: Domain, b: Domain) -> Result<(), String> {
    if bits(&a.lo()) != bits(&b.lo()) || bits(&a.hi()) != bits(&b.hi()) {
        return Err(format!("{what}: domain {a:?} against {b:?}"));
    }
    Ok(())
}

fn same_1d(what: &str, a: &Lut1d, b: &Lut1d) -> Result<(), String> {
    if a.size() != b.size() {
        return Err(format!("{what}: size {} against {}", a.size(), b.size()));
    }
    same_domain(what, a.domain(), b.domain())?;
    same_table(what, a.table(), b.table())
}

/// P2's comparison: every table entry and domain bound by `to_bits` (so `-0.0` and `0.0`
/// differ), every other field of the cube by `==`.
pub fn same_cube_bits(a: &Cube, b: &Cube) -> Result<(), String> {
    if a.title != b.title {
        return Err(format!("title {:?} against {:?}", a.title, b.title));
    }
    if a.comments != b.comments {
        return Err("comments differ".to_string());
    }
    if a.extra != b.extra {
        return Err("extra keywords differ".to_string());
    }
    if a.dialect != b.dialect {
        return Err(format!("dialect {:?} against {:?}", a.dialect, b.dialect));
    }
    if a.video_range != b.video_range {
        return Err(format!(
            "video range {:?} against {:?}",
            a.video_range, b.video_range
        ));
    }
    if a.encoding != b.encoding {
        return Err(format!(
            "encoding {:?} against {:?}",
            a.encoding, b.encoding
        ));
    }
    match (&a.body, &b.body) {
        (Body::D1(x), Body::D1(y)) => same_1d("1D table", x, y),
        (Body::D3(x), Body::D3(y)) => {
            if x.size() != y.size() {
                return Err(format!("3D size {} against {}", x.size(), y.size()));
            }
            same_domain("3D table", x.domain(), y.domain())?;
            same_table("3D table", x.table(), y.table())
        }
        (
            Body::Shaped {
                shaper: s1,
                lut: l1,
            },
            Body::Shaped {
                shaper: s2,
                lut: l2,
            },
        ) => {
            same_1d("shaper", s1, s2)?;
            if l1.size() != l2.size() {
                return Err(format!("3D size {} against {}", l1.size(), l2.size()));
            }
            same_domain("3D table", l1.domain(), l2.domain())?;
            same_table("3D table", l1.table(), l2.table())
        }
        _ => Err("the bodies are different kinds".to_string()),
    }
}

fn check_warnings(src: &[u8], warnings: &[Warning]) -> Result<(), String> {
    // P1 for each warning, and P4: no two share a kind.
    for (i, w) in warnings.iter().enumerate() {
        check_position(src, w.line, w.column).map_err(|e| format!("warning {w:?}: {e}"))?;
        if warnings[..i].iter().any(|earlier| earlier.kind == w.kind) {
            return Err(format!("two warnings of kind {:?}", w.kind));
        }
    }
    Ok(())
}

/// P5 for one table: finite entries and a length that matches the size.
fn check_table(what: &str, table: &[[f32; 3]], expected_len: usize) -> Result<(), String> {
    if table.len() != expected_len {
        return Err(format!(
            "{what}: {} entries for a table of {expected_len}",
            table.len()
        ));
    }
    if let Some(index) = table.iter().position(|e| e.iter().any(|v| !v.is_finite())) {
        return Err(format!("{what}: entry {index} is not finite"));
    }
    Ok(())
}

fn check_domain(what: &str, domain: Domain) -> Result<(), String> {
    let finite = domain
        .lo()
        .iter()
        .chain(domain.hi().iter())
        .all(|v| v.is_finite());
    if finite {
        Ok(())
    } else {
        Err(format!("{what}: domain {domain:?} is not finite"))
    }
}

fn check_1d(what: &str, lut: &Lut1d) -> Result<(), String> {
    let len = usize::try_from(lut.size()).unwrap_or(usize::MAX);
    check_domain(what, lut.domain())?;
    check_table(what, lut.table(), len)
}

/// P5: the model of an accepted file is consistent.
fn check_model(cube: &Cube) -> Result<(), String> {
    if matches!(cube.body, Body::Shaped { .. }) && cube.dialect != Dialect::Resolve {
        return Err("a shaped body is not Resolve".to_string());
    }
    if cube.dialect == Dialect::Adobe && cube.video_range != VideoRange::default() {
        return Err("an Adobe file carries video-range flags".to_string());
    }
    match &cube.body {
        Body::D1(lut) => check_1d("1D table", lut),
        Body::D3(lut) => {
            let n = usize::from(lut.size());
            check_domain("3D table", lut.domain())?;
            check_table("3D table", lut.table(), n * n * n)
        }
        Body::Shaped { shaper, lut } => {
            check_1d("shaper", shaper)?;
            let n = usize::from(lut.size());
            check_domain("3D table", lut.domain())?;
            check_table("3D table", lut.table(), n * n * n)
        }
    }
}

/// P1 (warnings), P4 and P5 for one accepted result.
pub fn check_parsed(src: &[u8], parsed: &Parsed) -> Result<(), String> {
    check_warnings(src, &parsed.warnings)?;
    check_model(&parsed.cube)
}

/// P2 and P3 for the two modes' results on the same bytes.
pub fn check_modes(
    lenient: &Result<Parsed, ParseError>,
    strict: &Result<Parsed, ParseError>,
) -> Result<(), String> {
    // P2: strict acceptance implies the same lenient result, silently.
    if let Ok(s) = strict {
        let Ok(l) = lenient else {
            return Err("strict accepts but lenient refuses".to_string());
        };
        // The encoding comment is the one warning that is not an error in strict mode, so it
        // is the one the lenient result may carry when strict accepts.
        if let Some(w) = l
            .warnings
            .iter()
            .find(|w| w.kind != WarningKind::EncodingComment)
        {
            return Err(format!("strict accepts but lenient warns: {w:?}"));
        }
        // Corollary: strict can only warn about a blank line or the encoding comment.
        if let Some(w) = s.warnings.iter().find(|w| {
            !matches!(
                w.kind,
                WarningKind::BlankLine | WarningKind::EncodingComment
            )
        }) {
            return Err(format!(
                "strict accepts with a warning that is not a blank line or the encoding comment: {w:?}"
            ));
        }
        // The encoding warnings are the same in both modes, positions included.
        let encoding_warnings = |warnings: &[Warning]| -> Vec<Warning> {
            warnings
                .iter()
                .filter(|w| w.kind == WarningKind::EncodingComment)
                .cloned()
                .collect()
        };
        let (lenient_enc, strict_enc) = (
            encoding_warnings(&l.warnings),
            encoding_warnings(&s.warnings),
        );
        if lenient_enc != strict_enc {
            return Err(format!(
                "the encoding warnings differ: lenient {lenient_enc:?}, strict {strict_enc:?}"
            ));
        }
        same_cube_bits(&s.cube, &l.cube).map_err(|e| format!("strict and lenient differ: {e}"))?;
    }
    // P3: a lenient error implies a strict error.
    if lenient.is_err() && strict.is_ok() {
        return Err("lenient refuses but strict accepts".to_string());
    }
    Ok(())
}

/// P6: two parses of the same bytes in the same mode are equal.
pub fn check_same(
    first: &Result<Parsed, ParseError>,
    second: &Result<Parsed, ParseError>,
) -> Result<(), String> {
    if first != second {
        return Err("parsing the same bytes twice gave different results".to_string());
    }
    Ok(())
}

type Outcome = Result<Parsed, ParseError>;

/// A stand-in for `parse` that the main crate's tests can install to give `check` a result the
/// real parser never gives. Only compiled into test targets; the fuzz crate never has it.
#[cfg(test)]
pub type TestParse = fn(&[u8], bool) -> Outcome;

#[cfg(test)]
thread_local! {
    static TEST_PARSE: std::cell::Cell<Option<TestParse>> = const { std::cell::Cell::new(None) };
}

/// Installs (or, with `None`, removes) the stand-in for the calling thread.
#[cfg(test)]
pub fn set_test_parse(replacement: Option<TestParse>) {
    TEST_PARSE.with(|cell| cell.set(replacement));
}

fn run(src: &[u8], strict: bool) -> Outcome {
    #[cfg(test)]
    if let Some(replacement) = TEST_PARSE.with(std::cell::Cell::get) {
        return replacement(src, strict);
    }
    parse(
        src,
        &ParseOptions {
            strict,
            ..ParseOptions::default()
        },
    )
}

/// The decision, with no parsing in it: P1 to P6 over the four results for `src` (lenient and
/// strict, and each parsed a second time), as the first failure's description.
pub fn check_results(
    src: &[u8],
    lenient: &Outcome,
    strict: &Outcome,
    lenient_again: &Outcome,
    strict_again: &Outcome,
) -> Result<(), String> {
    for (mode, result) in [("lenient", lenient), ("strict", strict)] {
        match result {
            Ok(parsed) => check_parsed(src, parsed).map_err(|e| format!("{mode}: {e}"))?,
            // P1 for the error.
            Err(e) => check_position(src, e.line, e.column).map_err(|m| format!("{mode}: {m}"))?,
        }
    }
    check_modes(lenient, strict)?;
    check_same(lenient_again, lenient).map_err(|e| format!("lenient: {e}"))?;
    check_same(strict_again, strict).map_err(|e| format!("strict: {e}"))
}

/// Every property on `src`: parses it twice in each mode and decides with `check_results`.
pub fn check_all(src: &[u8]) -> Result<(), String> {
    let lenient = run(src, false);
    let strict = run(src, true);
    check_results(src, &lenient, &strict, &run(src, false), &run(src, true))
}

/// Panics, naming the input, if any of P1 to P6 fails on `src`.
pub fn check(src: &[u8]) {
    if let Err(message) = check_all(src) {
        let shown = &src[..src.len().min(512)];
        panic!(
            "property failed: {message}; input ({} bytes): {shown:?}",
            src.len()
        );
    }
}

// ── The writer properties W1 to W4 (SPEC-011) ───────────────────────────────────────────────

/// The reader's magnitude limit, restated from the spec on purpose: `explain_refusal` is the
/// oracle for the writer, so it must not read the writer's constants.
const WRITE_MAX_MAGNITUDE: f32 = 1e37;

/// The longest line the reader takes without a warning.
const WRITE_MAX_LINE: usize = 250;

/// The nine keywords, spelled out from the spec rather than taken from the reader.
const KNOWN_KEYWORDS: [&str; 9] = [
    "TITLE",
    "DOMAIN_MIN",
    "DOMAIN_MAX",
    "LUT_1D_SIZE",
    "LUT_3D_SIZE",
    "LUT_1D_INPUT_RANGE",
    "LUT_3D_INPUT_RANGE",
    "LUT_IN_VIDEO_RANGE",
    "LUT_OUT_VIDEO_RANGE",
];

/// The words the reader takes for numbers, so a line that starts with one is a data row.
const NUMBER_WORDS: [&str; 3] = ["nan", "inf", "infinity"];

fn too_large(v: f32) -> bool {
    v.abs() > WRITE_MAX_MAGNITUDE
}

fn key_reason(key: &str) -> Option<TextError> {
    let b = key.as_bytes();
    let shape_bad = b.is_empty()
        || b.iter()
            .any(|x| matches!(x, b' ' | b'\t' | b'#' | b'\n' | b'\r'))
        || !b[0].is_ascii_alphabetic()
        || KNOWN_KEYWORDS.iter().any(|k| k.eq_ignore_ascii_case(key))
        || NUMBER_WORDS.iter().any(|k| k.eq_ignore_ascii_case(key));
    if shape_bad {
        Some(TextError::NotUnknownKeyword)
    } else if !key.is_ascii() {
        Some(TextError::NonAscii)
    } else {
        None
    }
}

fn rest_reason(rest: &str) -> Option<TextError> {
    let b = rest.as_bytes();
    if b.iter().any(|x| matches!(x, b'\n' | b'\r')) {
        Some(TextError::LineBreak)
    } else if b.contains(&b'#') {
        Some(TextError::Hash)
    } else if matches!(b.first(), Some(b' ' | b'\t')) || matches!(b.last(), Some(b' ' | b'\t')) {
        Some(TextError::Padding)
    } else if !rest.is_ascii() {
        Some(TextError::NonAscii)
    } else {
        None
    }
}

/// The tables in output order with their domains: the shaper (a 1D table) before the 3D table.
fn output_tables(cube: &Cube) -> Vec<(WriteTable, Domain, Vec<[f32; 3]>)> {
    match &cube.body {
        Body::D1(l) => vec![(WriteTable::Lut1d, l.domain(), l.table().to_vec())],
        Body::D3(l) => vec![(WriteTable::Lut3d, l.domain(), l.table().to_vec())],
        Body::Shaped { shaper, lut } => vec![
            (WriteTable::Lut1d, shaper.domain(), shaper.table().to_vec()),
            (WriteTable::Lut3d, lut.domain(), lut.table().to_vec()),
        ],
    }
}

/// The spec's refusal tables as a pure function: the first refusal, in the order "Refusals and
/// their order" gives, or `None` when `write` must accept. Written from the spec, not from
/// `src/write.rs`; it is the oracle for W2.
pub fn explain_refusal(cube: &Cube, opts: &WriteOptions) -> Option<WriteError> {
    if let Precision::Fixed(n) = opts.precision
        && n > 9
    {
        return Some(WriteError::Precision { decimals: n });
    }
    if opts.dialect == Dialect::Adobe {
        if matches!(cube.body, Body::Shaped { .. }) {
            return Some(WriteError::ShaperNeedsResolve);
        }
        if cube.video_range.input || cube.video_range.output {
            return Some(WriteError::VideoRangeNeedsResolve);
        }
    }
    let text = |field: TextField, reason: TextError| Some(WriteError::Text { field, reason });
    for (index, c) in cube.comments.iter().enumerate() {
        let field = TextField::Comment { index };
        if c.contains('\n') || c.contains('\r') {
            return text(field, TextError::LineBreak);
        }
        if 1 + c.len() > WRITE_MAX_LINE {
            return text(field, TextError::TooLong { len: 1 + c.len() });
        }
        // The reader would take it for the encoding comment: after spaces and tabs it starts
        // with `lut-rs v`. Restated from DEC-015, not from the crate's matcher.
        if c.trim_start_matches([' ', '\t']).starts_with("lut-rs v") {
            return text(field, TextError::EncodingMarker);
        }
    }
    if let Some(t) = &cube.title {
        if t.contains('"') {
            return text(TextField::Title, TextError::Quote);
        }
        if t.contains('\n') || t.contains('\r') {
            return text(TextField::Title, TextError::LineBreak);
        }
        if 8 + t.len() > WRITE_MAX_LINE {
            return text(TextField::Title, TextError::TooLong { len: 8 + t.len() });
        }
    }
    let tables = output_tables(cube);
    if opts.dialect == Dialect::Resolve {
        for (table, domain, _) in &tables {
            let (lo, hi) = (domain.lo().map(f32::to_bits), domain.hi().map(f32::to_bits));
            if lo.iter().any(|b| *b != lo[0]) || hi.iter().any(|b| *b != hi[0]) {
                return Some(WriteError::PerChannelDomain { table: *table });
            }
        }
    }
    for (table, domain, _) in &tables {
        if domain
            .lo()
            .iter()
            .chain(domain.hi().iter())
            .any(|v| too_large(*v))
        {
            return Some(WriteError::DomainTooLarge { table: *table });
        }
    }
    for (index, (key, rest)) in cube.extra.iter().enumerate() {
        if let Some(reason) = key_reason(key) {
            return text(TextField::ExtraKey { index }, reason);
        }
        let field = TextField::ExtraRest { index };
        if let Some(reason) = rest_reason(rest) {
            return text(field, reason);
        }
        let len = key.len() + if rest.is_empty() { 0 } else { 1 + rest.len() };
        if len > WRITE_MAX_LINE {
            return text(field, TextError::TooLong { len });
        }
    }
    for (table, _, values) in &tables {
        for (index, entry) in values.iter().enumerate() {
            for (channel, v) in entry.iter().enumerate() {
                if too_large(*v) {
                    return Some(WriteError::ValueTooLarge {
                        table: *table,
                        index,
                        channel: channel as u8,
                    });
                }
            }
        }
    }
    None
}

/// Every table value in output order, the shaper first.
fn flat_values(cube: &Cube) -> Vec<f32> {
    output_tables(cube)
        .into_iter()
        .flat_map(|(_, _, t)| t.into_iter().flatten())
        .collect()
}

type Shape = Vec<(WriteTable, u32, [u32; 3], [u32; 3])>;

fn shape_of(c: &Cube) -> Shape {
    let one = |t: WriteTable, size: u32, d: Domain| {
        (t, size, d.lo().map(f32::to_bits), d.hi().map(f32::to_bits))
    };
    match &c.body {
        Body::D1(l) => vec![one(WriteTable::Lut1d, l.size(), l.domain())],
        Body::D3(l) => vec![one(WriteTable::Lut3d, u32::from(l.size()), l.domain())],
        Body::Shaped { shaper, lut } => vec![
            one(WriteTable::Lut1d, shaper.size(), shaper.domain()),
            one(WriteTable::Lut3d, u32::from(lut.size()), lut.domain()),
        ],
    }
}

/// Everything but the table values: the text fields, the flags, the body kind, the sizes and
/// the domains, by bits.
fn same_shape(a: &Cube, b: &Cube) -> Result<(), String> {
    if a.title != b.title || a.comments != b.comments || a.extra != b.extra {
        return Err("title, comments or extra differ".to_string());
    }
    if a.encoding != b.encoding {
        return Err(format!(
            "encoding {:?} against {:?}",
            a.encoding, b.encoding
        ));
    }
    if a.dialect != b.dialect || a.video_range != b.video_range {
        return Err(format!(
            "dialect or video range differ: {:?} {:?} against {:?} {:?}",
            a.dialect, a.video_range, b.dialect, b.video_range
        ));
    }
    if shape_of(a) != shape_of(b) {
        return Err(format!(
            "body shape differs: {:?} against {:?}",
            shape_of(a),
            shape_of(b)
        ));
    }
    Ok(())
}

/// The distance from `v` to the next `f32` away from zero, in `f64`.
fn ulp_of(v: f32) -> f64 {
    let magnitude = f32::from_bits(v.to_bits() & 0x7FFF_FFFF);
    let next = f32::from_bits(magnitude.to_bits() + 1);
    f64::from(next) - f64::from(magnitude)
}

/// W3's bound for one value: `|v' - v| <= 0.5 * 10^-n + ulp(v')`, in `f64`.
pub fn within_fixed_bound(v: f32, read: f32, decimals: u8) -> bool {
    let bound = 0.5 * 10f64.powi(-i32::from(decimals)) + ulp_of(read);
    (f64::from(read) - f64::from(v)).abs() <= bound
}

fn all_ascii_texts(cube: &Cube) -> bool {
    cube.title.as_deref().is_none_or(str::is_ascii) && cube.comments.iter().all(|c| c.is_ascii())
}

/// W1 to W4 for one write, as a pure decision over results the caller computed: the first
/// write, a second write of the same cube, and, when the first was accepted, the text read
/// back in lenient and in strict mode. No writing and no parsing happens here.
pub fn check_write_results(
    cube: &Cube,
    opts: &WriteOptions,
    first: &Result<String, WriteError>,
    second: &Result<String, WriteError>,
    lenient: Option<&Outcome>,
    strict: Option<&Outcome>,
) -> Result<(), String> {
    // W4: the same cube gives the same bytes (or the same refusal) twice.
    if first != second {
        return Err("W4: two writes of the same cube differ".to_string());
    }
    // W2: the refusal the spec predicts, exactly.
    let predicted = explain_refusal(cube, opts);
    let text = match (first, &predicted) {
        (Err(got), Some(want)) if got == want => return Ok(()),
        (Err(got), Some(want)) => {
            return Err(format!("W2: refused with {got:?}, the spec says {want:?}"));
        }
        (Err(got), None) => return Err(format!("W2: refused with {got:?}, the spec accepts")),
        (Ok(_), Some(want)) => {
            return Err(format!("W2: accepted, the spec refuses with {want:?}"));
        }
        (Ok(text), None) => text,
    };
    // The shape of the text itself.
    if text.contains('\r') {
        return Err("W1: the text contains a CR".to_string());
    }
    if !text.ends_with('\n') {
        return Err("W1: the text does not end with LF".to_string());
    }
    if let Some(line) = text.split('\n').find(|l| l.len() > WRITE_MAX_LINE) {
        return Err(format!("W1: a line is {} bytes", line.len()));
    }
    let (Some(lenient), Some(strict)) = (lenient, strict) else {
        return Err("the read-back results are missing for an accepted write".to_string());
    };
    let lenient = lenient
        .as_ref()
        .map_err(|e| format!("W1: the reader refuses the written text: {e:?}"))?;
    // What the reader must give back: the cube, in the dialect that was written.
    let mut expected = cube.clone();
    expected.dialect = opts.dialect;
    let kind = match opts.precision {
        Precision::RoundTrip => {
            same_cube_bits(&lenient.cube, &expected).map_err(|e| format!("W1: {e}"))?;
            "W1"
        }
        Precision::Fixed(n) => {
            same_shape(&lenient.cube, &expected).map_err(|e| format!("W3: {e}"))?;
            let (want, got) = (flat_values(&expected), flat_values(&lenient.cube));
            if want.len() != got.len() {
                return Err("W3: the value counts differ".to_string());
            }
            for (i, (v, r)) in want.iter().zip(&got).enumerate() {
                if !within_fixed_bound(*v, *r, n) {
                    return Err(format!(
                        "W3: value {i} is {v:?}, read back as {r:?}, Fixed({n})"
                    ));
                }
            }
            "W3"
        }
    };
    // Warnings: only the two the spec allows, and none for ASCII text without extra lines.
    for w in &lenient.warnings {
        if !matches!(
            w.kind,
            WarningKind::NonAsciiText | WarningKind::UnknownKeyword
        ) {
            return Err(format!("{kind}: unexpected warning {w:?}"));
        }
    }
    if all_ascii_texts(cube) && cube.extra.is_empty() {
        if !lenient.warnings.is_empty() {
            return Err(format!(
                "{kind}: warnings on a clean file: {:?}",
                lenient.warnings
            ));
        }
        let strict = strict
            .as_ref()
            .map_err(|e| format!("{kind}: strict mode refuses a clean file: {e:?}"))?;
        if !strict.warnings.is_empty() {
            return Err(format!("{kind}: strict warnings: {:?}", strict.warnings));
        }
        same_cube_bits(&strict.cube, &lenient.cube)
            .map_err(|e| format!("{kind}: strict and lenient differ: {e}"))?;
    }
    Ok(())
}

/// The options the round trip is specified under.
fn readback_options(strict: bool) -> ParseOptions {
    ParseOptions {
        strict,
        max_3d_size: 256,
        max_1d_size: 65_536,
    }
}

/// W1 to W4 for `write(cube, {dialect, precision})`: writes twice, hands each text to `tamper`
/// (the identity in `check_write`; the fuzz target's test-only fault hook changes a byte),
/// reads the result back in both modes and decides with `check_write_results`.
pub fn check_write_with(
    cube: &Cube,
    dialect: Dialect,
    precision: Precision,
    tamper: &dyn Fn(String) -> String,
) -> Result<(), String> {
    let opts = WriteOptions { dialect, precision };
    let first = write(cube, &opts).map(tamper);
    let second = write(cube, &opts).map(tamper);
    let (lenient, strict) = match &first {
        Ok(text) => (
            Some(parse(text.as_bytes(), &readback_options(false))),
            Some(parse(text.as_bytes(), &readback_options(true))),
        ),
        Err(_) => (None, None),
    };
    check_write_results(
        cube,
        &opts,
        &first,
        &second,
        lenient.as_ref(),
        strict.as_ref(),
    )
}

/// Panics, naming the cube, if any of W1 to W4 fails.
pub fn check_write(cube: &Cube, dialect: Dialect, precision: Precision) {
    if let Err(message) = check_write_with(cube, dialect, precision, &|text| text) {
        panic!("write property failed: {message}; {dialect:?} {precision:?}; cube: {cube:?}");
    }
}

/// The byte count DEC-016 gives for a cube, written out from its table: `9` plus both token
/// lengths, plus `28 + 12 * entries` for each table. It does not share code with the library.
fn canonical_len(cube: &Cube) -> usize {
    let tables = match &cube.body {
        Body::D1(lut) => 28 + 12 * lut.table().len(),
        Body::D3(lut) => 28 + 12 * lut.table().len(),
        Body::Shaped { shaper, lut } => 56 + 12 * (shaper.table().len() + lut.table().len()),
    };
    9 + cube.encoding.input.to_string().len() + cube.encoding.output.to_string().len() + tables
}

/// K1 to K4 for `cube.canonical_bytes()` (SPEC-037, DEC-016). `tamper` is handed the bytes of
/// the clone with other file text before K3 compares them (the identity in `check_canonical`;
/// the fuzz target's test-only fault hook changes a byte, so K3 must fire).
///
/// - K1 the bytes start with `LRCB` and `Cube::CANONICAL_VERSION`;
/// - K2 the length is DEC-016's formula;
/// - K3 a clone with its title, comments and unknown keywords replaced gives the same bytes;
/// - K4 when the cube, with its comments cleared, writes in its own dialect with
///   `Precision::RoundTrip`, the read-back gives the same bytes.
pub fn check_canonical_with(
    cube: &Cube,
    tamper: &dyn Fn(Vec<u8>) -> Vec<u8>,
) -> Result<(), String> {
    let bytes = cube.canonical_bytes();
    if bytes.get(..5) != Some(&[b'L', b'R', b'C', b'B', Cube::CANONICAL_VERSION][..]) {
        return Err(format!(
            "K1: the bytes start with {:?}",
            bytes.get(..5).unwrap_or(&bytes)
        ));
    }
    let want = canonical_len(cube);
    if bytes.len() != want {
        return Err(format!(
            "K2: {} bytes, the formula gives {want}",
            bytes.len()
        ));
    }
    let mut other = cube.clone();
    other.title = Some("another title".to_string());
    other.comments = vec![" another".to_string()];
    other.extra = vec![("FUZZ_KEY".to_string(), "value".to_string())];
    if tamper(other.canonical_bytes()) != bytes {
        return Err("K3: the file text changed the bytes".to_string());
    }
    let mut plain = cube.clone();
    plain.comments.clear();
    let opts = WriteOptions {
        dialect: plain.dialect,
        precision: Precision::RoundTrip,
    };
    if let Ok(text) = write(&plain, &opts) {
        match parse(text.as_bytes(), &readback_options(false)) {
            Ok(back) if back.cube.canonical_bytes() == bytes => {}
            Ok(_) => return Err("K4: the read-back gives other bytes".to_string()),
            Err(e) => return Err(format!("K4: the reader refuses the written text: {e:?}")),
        }
    }
    Ok(())
}

/// Panics with `canonical property failed:` if any of K1 to K4 fails.
pub fn check_canonical(cube: &Cube) {
    if let Err(message) = check_canonical_with(cube, &|bytes| bytes) {
        panic!("canonical property failed: {message}; cube: {cube:?}");
    }
}
