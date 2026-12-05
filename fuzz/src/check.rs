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
//! - P2 strict acceptance implies the same lenient result;
//! - P3 a lenient error implies a strict error;
//! - P4 warnings are deduplicated;
//! - P5 the model is consistent;
//! - P6 parsing is deterministic.

use lut_rs::{
    Body, Cube, Dialect, Domain, Lut1d, ParseError, ParseOptions, Parsed, VideoRange, Warning,
    WarningKind, parse,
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
        if !l.warnings.is_empty() {
            return Err(format!(
                "strict accepts but lenient warns: {:?}",
                l.warnings
            ));
        }
        same_cube_bits(&s.cube, &l.cube).map_err(|e| format!("strict and lenient differ: {e}"))?;
        // Corollary: strict can only warn about a blank line.
        if let Some(w) = s.warnings.iter().find(|w| w.kind != WarningKind::BlankLine) {
            return Err(format!(
                "strict accepts with a warning that is not a blank line: {w:?}"
            ));
        }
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
