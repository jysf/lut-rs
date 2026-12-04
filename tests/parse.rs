//! Behaviour of `parse` over small literal inputs (SPEC-008).
//!
//! Every test runs both modes unless its name says otherwise and asserts exact values:
//! the error kind, line and column, and the warnings in order. The file reads no files,
//! so it runs on the host, on the MSRV toolchain and under wasmtime (DEC-012).
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "test code over small, fixed-size inputs"
)]

use lut_rs::{
    Body, Cube, Dialect, Domain, DomainError, Lut1d, Lut3d, NumberError, ParseError,
    ParseErrorKind, ParseOptions, Parsed, VideoRange, Warning, WarningKind, parse,
};

const ROWS: &str = "0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
const BASE: &str = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";

/// `header` (each line ends with `\n`) followed by the eight rows of a 2-point table.
fn file(header: &str) -> String {
    format!("{header}{ROWS}")
}

fn opts(strict: bool) -> ParseOptions {
    ParseOptions {
        strict,
        ..ParseOptions::default()
    }
}

fn run(src: &str, strict: bool) -> Result<Parsed, ParseError> {
    parse(src.as_bytes(), &opts(strict))
}

fn lenient(src: &str) -> Result<Parsed, ParseError> {
    run(src, false)
}

fn strict(src: &str) -> Result<Parsed, ParseError> {
    run(src, true)
}

fn err(line: u32, column: u32, kind: ParseErrorKind) -> ParseError {
    ParseError { line, column, kind }
}

fn strict_err(line: u32, column: u32, kind: WarningKind) -> ParseError {
    err(line, column, ParseErrorKind::Strict(kind))
}

fn warn(line: u32, column: u32, kind: WarningKind) -> Warning {
    Warning { line, column, kind }
}

fn bad_char() -> ParseErrorKind {
    ParseErrorKind::BadNumber {
        reason: NumberError::BadCharacter,
    }
}

fn row_count(expected: usize, found: usize) -> ParseErrorKind {
    ParseErrorKind::RowCount { expected, found }
}

fn value_count(expected: usize, found: usize) -> ParseErrorKind {
    ParseErrorKind::ValueCount { expected, found }
}

fn inverted(channel: u8) -> ParseErrorKind {
    ParseErrorKind::BadDomain {
        reason: DomainError::Inverted { channel },
    }
}

/// Both modes give exactly this error.
fn both_err(src: &str, expected: ParseError) {
    assert_eq!(lenient(src), Err(expected.clone()), "lenient: {src:?}");
    assert_eq!(strict(src), Err(expected), "strict: {src:?}");
}

/// Both modes accept with no warnings and the same cube.
fn both_ok(src: &str) -> Parsed {
    let l = lenient(src).expect("lenient accepts");
    let s = strict(src).expect("strict accepts");
    assert_eq!(l.warnings, Vec::new(), "lenient warnings: {src:?}");
    assert_eq!(s.warnings, Vec::new(), "strict warnings: {src:?}");
    assert_eq!(l, s);
    l
}

/// Lenient accepts with exactly these warnings; strict gives exactly this error.
fn warns_then_errors(src: &str, warnings: &[Warning], strict_error: ParseError) -> Parsed {
    let l = lenient(src).expect("lenient accepts");
    assert_eq!(l.warnings, warnings, "lenient warnings: {src:?}");
    assert_eq!(strict(src), Err(strict_error), "strict: {src:?}");
    l
}

fn d3(parsed: &Parsed) -> &Lut3d {
    match &parsed.cube.body {
        Body::D3(lut) => lut,
        other => panic!("expected a 3D body, got {other:?}"),
    }
}

fn d1(parsed: &Parsed) -> &Lut1d {
    match &parsed.cube.body {
        Body::D1(lut) => lut,
        other => panic!("expected a 1D body, got {other:?}"),
    }
}

fn domain(lo: [f32; 3], hi: [f32; 3]) -> Domain {
    Domain::new(lo, hi).expect("test domain is valid")
}

// ---------------------------------------------------------------- surface

#[test]
fn parse_signature_and_defaults() {
    let _signature: fn(&[u8], &ParseOptions) -> Result<Parsed, ParseError> = parse;
    let parsed = both_ok(BASE);
    assert_eq!(
        parsed.cube.body,
        Body::D3(Lut3d::identity(2).expect("size"))
    );
    assert_eq!(d3(&parsed).domain(), Domain::UNIT);
    assert_eq!(parsed.cube.title, None);
    assert_eq!(parsed.cube.comments, Vec::<String>::new());
    assert_eq!(parsed.cube.extra, Vec::<(String, String)>::new());
    assert_eq!(parsed.cube.dialect, Dialect::Adobe);
    assert_eq!(parsed.cube.video_range, VideoRange::default());
    assert_eq!(parsed.warnings, Vec::new());
}

#[test]
fn cube_new() {
    let body = Body::D3(Lut3d::identity(2).expect("size"));
    let cube = Cube::new(body.clone());
    assert_eq!(cube.body, body);
    assert_eq!(cube.title, None);
    assert_eq!(cube.comments, Vec::<String>::new());
    assert_eq!(cube.extra, Vec::<(String, String)>::new());
    let one_d = Cube::new(Body::D1(Lut1d::identity(2).expect("size")));
    assert_eq!(one_d.body, Body::D1(Lut1d::identity(2).expect("size")));
}

#[test]
fn types_are_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Cube>();
    assert_send_sync::<Body>();
    assert_send_sync::<Dialect>();
    assert_send_sync::<VideoRange>();
    assert_send_sync::<Parsed>();
}

// ---------------------------------------------------------------- bodies

#[test]
fn body_1d() {
    let src = "LUT_1D_SIZE 3\n0 0 0\n0.5 0.25 0.125\n1 1 1\n";
    let parsed = both_ok(src);
    let expected = Lut1d::from_table(
        3,
        Domain::UNIT,
        vec![[0.0, 0.0, 0.0], [0.5, 0.25, 0.125], [1.0, 1.0, 1.0]].into_boxed_slice(),
    )
    .expect("table");
    assert_eq!(parsed.cube.body, Body::D1(expected));
    assert_eq!(d1(&parsed).size(), 3);
}

#[test]
fn body_3d_red_fastest() {
    let mut src = String::from("LUT_3D_SIZE 2\n");
    for i in 0..8 {
        src.push_str(&format!("{i} {i}.5 {i}.25\n"));
    }
    let parsed = both_ok(&src);
    let lut = d3(&parsed);
    assert_eq!(lut.size(), 2);
    for (i, entry) in lut.table().iter().enumerate() {
        let i = i as f32;
        assert_eq!(*entry, [i, i + 0.5, i + 0.25]);
    }
}

#[test]
fn size_limits_apply() {
    both_err(
        "LUT_3D_SIZE 66\n",
        err(
            1,
            13,
            ParseErrorKind::TooLarge {
                size: 66,
                limit: 65,
            },
        ),
    );
    let mut src = String::from("LUT_3D_SIZE 66\n");
    for _ in 0..(66_usize * 66 * 66) {
        src.push_str("0 0 0\n");
    }
    for strict in [false, true] {
        let raised = ParseOptions {
            strict,
            max_3d_size: 66,
            ..ParseOptions::default()
        };
        let parsed = parse(src.as_bytes(), &raised).expect("accepted with a raised limit");
        assert_eq!(d3(&parsed).size(), 66);
        assert_eq!(d3(&parsed).table().len(), 287_496);
    }
    // The 1D limit is checked the same way.
    for strict in [false, true] {
        let low = ParseOptions {
            strict,
            max_1d_size: 4,
            ..ParseOptions::default()
        };
        assert_eq!(
            parse(b"LUT_1D_SIZE 5\n", &low),
            Err(err(1, 13, ParseErrorKind::TooLarge { size: 5, limit: 4 }))
        );
    }
}

#[test]
fn size_token_leading_zeros() {
    let parsed = both_ok(&BASE.replace("LUT_3D_SIZE 2", "LUT_3D_SIZE 00000000002"));
    assert_eq!(d3(&parsed).size(), 2);
    let parsed = both_ok("LUT_1D_SIZE 0000000000002\n0 0 0\n1 1 1\n");
    assert_eq!(d1(&parsed).size(), 2);
}

// ---------------------------------------------------------------- words as numbers

#[test]
fn nan_row_in_header_and_after_data() {
    // In the header: the row ends the header, so a missing size is reported first.
    both_err("nan 0 0\n", err(1, 1, ParseErrorKind::MissingSize));
    // After the size and before any other row.
    both_err(&file("LUT_3D_SIZE 2\nnan 0 0\n"), err(2, 1, bad_char()));
    // Between rows, and after the last row.
    both_err("LUT_3D_SIZE 2\n0 0 0\nnan 0 0\n", err(3, 1, bad_char()));
    both_err(&format!("{BASE}nan 0 0\n"), err(10, 1, bad_char()));
    // Not at the first token.
    both_err("LUT_3D_SIZE 2\n0 nan 0\n", err(2, 3, bad_char()));
}

#[test]
fn number_words_any_case() {
    for word in [
        "nan", "NaN", "NAN", "inf", "INF", "Inf", "infinity", "Infinity", "INFINITY",
    ] {
        both_err(
            &format!("LUT_3D_SIZE 2\n0 0 0\n{word} 0 0\n"),
            err(3, 1, bad_char()),
        );
    }
}

#[test]
fn number_word_must_be_whole_token() {
    for word in [
        "info",
        "INFO",
        "nano",
        "nanx",
        "infinity2",
        "infinit",
        "in",
        "na",
    ] {
        let src = file(&format!("LUT_3D_SIZE 2\n{word} 1 2 3\n"));
        let parsed = warns_then_errors(
            &src,
            &[warn(2, 1, WarningKind::UnknownKeyword)],
            strict_err(2, 1, WarningKind::UnknownKeyword),
        );
        assert_eq!(
            parsed.cube.extra,
            vec![(word.to_string(), "1 2 3".to_string())]
        );
    }
}

// ---------------------------------------------------------------- unknown keywords

#[test]
fn unknown_keyword_key_and_rest() {
    let src = file("LUT_3D_SIZE 2\nFoo_Bar   1  2\t3\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(2, 1, WarningKind::UnknownKeyword)],
        strict_err(2, 1, WarningKind::UnknownKeyword),
    );
    assert_eq!(
        parsed.cube.extra,
        vec![("Foo_Bar".to_string(), "1  2\t3".to_string())]
    );
    // An indented keyword is reported at the key, and the padding is not in the rest.
    let src = file("LUT_3D_SIZE 2\n \t Foo_Bar \t 1 2  \n");
    let parsed = warns_then_errors(
        &src,
        &[warn(2, 4, WarningKind::UnknownKeyword)],
        strict_err(2, 4, WarningKind::UnknownKeyword),
    );
    assert_eq!(
        parsed.cube.extra,
        vec![("Foo_Bar".to_string(), "1 2".to_string())]
    );
}

#[test]
fn unknown_keyword_without_rest() {
    let src = file("LUT_3D_SIZE 2\nFOO\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(2, 1, WarningKind::UnknownKeyword)],
        strict_err(2, 1, WarningKind::UnknownKeyword),
    );
    assert_eq!(parsed.cube.extra, vec![("FOO".to_string(), String::new())]);
}

#[test]
fn unknown_keywords_all_kept_one_warning() {
    let src = file("LUT_3D_SIZE 2\nFOO 1\nBAR 2\nFOO 3\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(2, 1, WarningKind::UnknownKeyword)],
        strict_err(2, 1, WarningKind::UnknownKeyword),
    );
    assert_eq!(
        parsed.cube.extra,
        vec![
            ("FOO".to_string(), "1".to_string()),
            ("BAR".to_string(), "2".to_string()),
            ("FOO".to_string(), "3".to_string()),
        ]
    );
    // The repeat rule does not apply to them, even before the size keyword.
    let parsed = lenient(&file("FOO 1\nFOO 1\nLUT_3D_SIZE 2\n")).expect("accepted");
    assert_eq!(parsed.cube.extra.len(), 2);
}

#[test]
fn unknown_keyword_with_trailing_comment() {
    let src = file("LUT_3D_SIZE 2\nFOO 1 # note\n");
    let parsed = warns_then_errors(
        &src,
        &[
            warn(2, 7, WarningKind::TrailingComment),
            warn(2, 1, WarningKind::UnknownKeyword),
        ],
        strict_err(2, 7, WarningKind::TrailingComment),
    );
    assert_eq!(
        parsed.cube.extra,
        vec![("FOO".to_string(), "1".to_string())]
    );
}

// ---------------------------------------------------------------- Resolve dialect (SPEC-009)

/// The two shaper rows used when a test does not care about their values.
const SHAPER_ROWS: &str = "0 0 0\n1 1 1\n";

/// `header`, a 2-entry shaper, then the eight 3D rows.
fn shaped_file(header: &str) -> String {
    format!("{header}{SHAPER_ROWS}{ROWS}")
}

/// `header` then the two rows of a 2-point 1D table.
fn file_1d(header: &str) -> String {
    format!("{header}{SHAPER_ROWS}")
}

fn shaped(parsed: &Parsed) -> (&Lut1d, &Lut3d) {
    match &parsed.cube.body {
        Body::Shaped { shaper, lut } => (shaper, lut),
        other => panic!("expected a shaped body, got {other:?}"),
    }
}

fn range(lo: f32, hi: f32) -> Domain {
    domain([lo; 3], [hi; 3])
}

fn flags(input: bool, output: bool) -> VideoRange {
    VideoRange { input, output }
}

fn run_with(src: &str, opts: &ParseOptions) -> Result<Parsed, ParseError> {
    parse(src.as_bytes(), opts)
}

/// Both modes give exactly this error, with `opts` limits.
fn both_err_with(src: &str, expected: &ParseError, limits: (u16, u32)) {
    for strict in [false, true] {
        let opts = ParseOptions {
            strict,
            max_3d_size: limits.0,
            max_1d_size: limits.1,
        };
        assert_eq!(run_with(src, &opts).as_ref(), Err(expected), "{src:?}");
    }
}

// ---- detection

#[test]
fn detect_each_resolve_keyword() {
    for header in [
        "LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\n",
        "LUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE\n",
        "LUT_3D_SIZE 2\nLUT_OUT_VIDEO_RANGE\n",
        // Before the size keyword, too.
        "LUT_IN_VIDEO_RANGE\nLUT_3D_SIZE 2\n",
        "LUT_OUT_VIDEO_RANGE\nLUT_3D_SIZE 2\n",
        "LUT_3D_INPUT_RANGE 0 1\nLUT_3D_SIZE 2\n",
    ] {
        let parsed = both_ok(&file(header));
        assert_eq!(parsed.cube.dialect, Dialect::Resolve, "{header:?}");
    }
    for header in [
        "LUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\n",
        "LUT_1D_INPUT_RANGE 0 1\nLUT_1D_SIZE 2\n",
        "LUT_1D_SIZE 2\nLUT_IN_VIDEO_RANGE\n",
    ] {
        let parsed = both_ok(&file_1d(header));
        assert_eq!(parsed.cube.dialect, Dialect::Resolve, "{header:?}");
    }
    // A range for a table the file does not have still makes the file Resolve.
    let parsed = warns_then_errors(
        &file("LUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\n"),
        &[warn(2, 1, WarningKind::UnusedRange)],
        strict_err(2, 1, WarningKind::UnusedRange),
    );
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    let parsed = warns_then_errors(
        &file_1d("LUT_1D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\n"),
        &[warn(2, 1, WarningKind::UnusedRange)],
        strict_err(2, 1, WarningKind::UnusedRange),
    );
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
}

#[test]
fn detect_both_sizes() {
    for header in [
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n",
        "LUT_3D_SIZE 2\nLUT_1D_SIZE 2\n",
    ] {
        let parsed = both_ok(&shaped_file(header));
        assert_eq!(parsed.cube.dialect, Dialect::Resolve, "{header:?}");
        assert_eq!(parsed.cube.video_range, VideoRange::default());
        let (shaper, lut) = shaped(&parsed);
        assert_eq!(shaper.size(), 2);
        assert_eq!(lut.size(), 2);
    }
}

#[test]
fn one_size_is_adobe() {
    let parsed = both_ok(BASE);
    assert_eq!(parsed.cube.dialect, Dialect::Adobe);
    let parsed = both_ok("LUT_1D_SIZE 2\n0 0 0\n1 1 1\n");
    assert_eq!(parsed.cube.dialect, Dialect::Adobe);
    assert_eq!(parsed.cube.video_range, VideoRange::default());
}

#[test]
fn no_dialect_keyword_is_adobe() {
    // No `DOMAIN_*` and no Resolve keyword: Adobe (DEC-005 read literally).
    let parsed = both_ok(BASE);
    assert_eq!(parsed.cube.dialect, Dialect::Adobe);
    // `DOMAIN_*` alone is Adobe, with the domain applied.
    let parsed = both_ok(&file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 2 2 2\n"));
    assert_eq!(parsed.cube.dialect, Dialect::Adobe);
    assert_eq!(d3(&parsed).domain(), range(0.0, 2.0));
    assert_eq!(parsed.cube.video_range, VideoRange::default());
}

#[test]
fn keyword_after_data_does_not_change_dialect() {
    for line in [
        "LUT_IN_VIDEO_RANGE",
        "LUT_OUT_VIDEO_RANGE",
        "LUT_3D_INPUT_RANGE 0 2",
        "LUT_1D_INPUT_RANGE 0 2",
        "LUT_1D_SIZE 2",
    ] {
        let src = format!("{BASE}{line}\n");
        let parsed = warns_then_errors(
            &src,
            &[warn(10, 1, WarningKind::KeywordAfterData)],
            strict_err(10, 1, WarningKind::KeywordAfterData),
        );
        assert_eq!(parsed.cube.dialect, Dialect::Adobe, "{line}");
        assert_eq!(parsed.cube.video_range, VideoRange::default(), "{line}");
        assert_eq!(
            parsed.cube.body,
            Body::D3(Lut3d::identity(2).expect("size"))
        );
    }
    // After the data, a `DOMAIN_*` line is no mix either.
    let src = format!(
        "{}DOMAIN_MIN 0 0 0\n",
        file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\n")
    );
    let parsed = warns_then_errors(
        &src,
        &[warn(11, 1, WarningKind::KeywordAfterData)],
        strict_err(11, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    // And a Resolve keyword after the data does not complete a mix with a header `DOMAIN_*`.
    let src = format!(
        "{}LUT_IN_VIDEO_RANGE\n",
        file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\n")
    );
    let parsed = warns_then_errors(
        &src,
        &[warn(11, 1, WarningKind::KeywordAfterData)],
        strict_err(11, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(parsed.cube.dialect, Dialect::Adobe);
    assert_eq!(parsed.cube.video_range, VideoRange::default());
}

#[test]
fn keyword_after_the_first_data_row_does_not_change_dialect() {
    // The very first data row ends the header, so the keyword on the next line is late.
    for line in [
        "LUT_IN_VIDEO_RANGE",
        "LUT_3D_INPUT_RANGE 0 2",
        "LUT_1D_SIZE 2",
    ] {
        let src = format!(
            "LUT_3D_SIZE 2\n0 0 0\n{line}\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n"
        );
        let parsed = warns_then_errors(
            &src,
            &[warn(3, 1, WarningKind::KeywordAfterData)],
            strict_err(3, 1, WarningKind::KeywordAfterData),
        );
        assert_eq!(parsed.cube.dialect, Dialect::Adobe, "{line}");
        assert_eq!(parsed.cube.video_range, VideoRange::default(), "{line}");
        assert_eq!(d3(&parsed).domain(), Domain::UNIT, "{line}");
    }
}

#[test]
fn resolve_keyword_token_must_be_whole() {
    // A longer or shorter token is an unknown keyword, which does not make the file Resolve.
    for token in [
        "LUT_IN_VIDEO_RANGE2",
        "LUT_IN_VIDEO_RANG",
        "XLUT_OUT_VIDEO_RANGE",
        "LUT_3D_INPUT_RANGES 0 1",
        "LUT_1D_INPUT_RANG 0 1",
    ] {
        let src = file(&format!("LUT_3D_SIZE 2\n{token}\n"));
        let parsed = warns_then_errors(
            &src,
            &[warn(2, 1, WarningKind::UnknownKeyword)],
            strict_err(2, 1, WarningKind::UnknownKeyword),
        );
        assert_eq!(parsed.cube.dialect, Dialect::Adobe, "{token}");
        assert_eq!(parsed.cube.video_range, VideoRange::default(), "{token}");
    }
    // Tabs end the token, and a trailing comment is a trailing comment.
    let parsed = both_ok(&file("LUT_3D_SIZE 2\nLUT_OUT_VIDEO_RANGE\t\n"));
    assert_eq!(parsed.cube.video_range, flags(false, true));
    let src = file("LUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE # note\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(2, 20, WarningKind::TrailingComment)],
        strict_err(2, 20, WarningKind::TrailingComment),
    );
    assert_eq!(parsed.cube.video_range, flags(true, false));
}

#[test]
fn cube_new_dialect() {
    let d3_body = Body::D3(Lut3d::identity(2).expect("size"));
    let d1_body = Body::D1(Lut1d::identity(2).expect("size"));
    let shaped_body = Body::Shaped {
        shaper: Lut1d::identity(2).expect("size"),
        lut: Lut3d::identity(2).expect("size"),
    };
    for (body, dialect) in [
        (d3_body, Dialect::Adobe),
        (d1_body, Dialect::Adobe),
        (shaped_body, Dialect::Resolve),
    ] {
        let cube = Cube::new(body);
        assert_eq!(cube.dialect, dialect);
        assert_eq!(cube.video_range, VideoRange::default());
        assert_eq!(cube.video_range, flags(false, false));
    }
}

// ---- the mix rule

#[test]
fn mix_domain_then_range() {
    let src = file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nLUT_3D_INPUT_RANGE 0 2\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(3, 1, WarningKind::DialectMix)],
        strict_err(3, 1, WarningKind::DialectMix),
    );
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    assert_eq!(d3(&parsed).domain(), range(0.0, 2.0));
    // Indented, with DOMAIN_MAX and every Resolve keyword: the position is the completing
    // keyword token.
    for resolve in [
        "  LUT_3D_INPUT_RANGE 0 2",
        "LUT_1D_INPUT_RANGE 0 2",
        "LUT_IN_VIDEO_RANGE",
        "LUT_OUT_VIDEO_RANGE",
    ] {
        let column = if resolve.starts_with(' ') { 3 } else { 1 };
        let src = file(&format!("LUT_3D_SIZE 2\nDOMAIN_MAX 1 1 1\n{resolve}\n"));
        let l = lenient(&src).expect("lenient accepts");
        assert_eq!(
            l.warnings[0],
            warn(3, column, WarningKind::DialectMix),
            "{resolve}"
        );
        assert_eq!(
            strict(&src),
            Err(strict_err(3, column, WarningKind::DialectMix)),
            "{resolve}"
        );
    }
}

#[test]
fn mix_range_then_domain() {
    let src = file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\nDOMAIN_MIN 0 0 0\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(3, 1, WarningKind::DialectMix)],
        strict_err(3, 1, WarningKind::DialectMix),
    );
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    assert_eq!(d3(&parsed).domain(), range(0.0, 2.0));
    for resolve in [
        "LUT_IN_VIDEO_RANGE",
        "LUT_OUT_VIDEO_RANGE",
        "LUT_1D_INPUT_RANGE 0 1",
    ] {
        for domain_line in ["DOMAIN_MIN 0 0 0", "DOMAIN_MAX 1 1 1", "  DOMAIN_MAX 1 1 1"] {
            let column = if domain_line.starts_with(' ') { 3 } else { 1 };
            let src = file(&format!("LUT_3D_SIZE 2\n{resolve}\n{domain_line}\n"));
            let l = lenient(&src).expect("lenient accepts");
            assert_eq!(
                l.warnings[0],
                warn(3, column, WarningKind::DialectMix),
                "{src:?}"
            );
            assert_eq!(
                strict(&src),
                Err(strict_err(3, column, WarningKind::DialectMix)),
                "{src:?}"
            );
        }
    }
}

#[test]
fn mix_domain_then_second_size() {
    // The first size keyword is not a mix; the second one completes it.
    let src = shaped_file("DOMAIN_MIN 0 0 0\nLUT_1D_SIZE 2\nLUT_3D_SIZE 2\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(3, 1, WarningKind::DialectMix)],
        strict_err(3, 1, WarningKind::DialectMix),
    );
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    let src = shaped_file("DOMAIN_MAX 1 1 1\nLUT_3D_SIZE 2\n  LUT_1D_SIZE 2\n");
    warns_then_errors(
        &src,
        &[warn(3, 3, WarningKind::DialectMix)],
        strict_err(3, 3, WarningKind::DialectMix),
    );
}

#[test]
fn mix_both_sizes_then_domain() {
    let src = shaped_file("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(3, 1, WarningKind::DialectMix)],
        strict_err(3, 1, WarningKind::DialectMix),
    );
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    // One size keyword and a `DOMAIN_*` line are not a mix.
    let parsed = both_ok(&file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\n"));
    assert_eq!(parsed.cube.dialect, Dialect::Adobe);
    let src = shaped_file("LUT_3D_SIZE 2\nLUT_1D_SIZE 2\n  DOMAIN_MAX 1 1 1\n");
    warns_then_errors(
        &src,
        &[warn(3, 3, WarningKind::DialectMix)],
        strict_err(3, 3, WarningKind::DialectMix),
    );
}

#[test]
fn mix_domain_values_ignored() {
    // An inverted `DOMAIN_MIN` and `DOMAIN_MAX` next to a range: Ok, with the range's domain.
    let src = file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\nDOMAIN_MIN 5 5 5\nDOMAIN_MAX 0 0 0\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(3, 1, WarningKind::DialectMix)],
        strict_err(3, 1, WarningKind::DialectMix),
    );
    assert_eq!(d3(&parsed).domain(), range(0.0, 2.0));
    // The same with the `DOMAIN_*` lines first.
    let src = file("LUT_3D_SIZE 2\nDOMAIN_MIN 5 5 5\nDOMAIN_MAX 0 0 0\nLUT_3D_INPUT_RANGE 0 2\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(4, 1, WarningKind::DialectMix)],
        strict_err(4, 1, WarningKind::DialectMix),
    );
    assert_eq!(d3(&parsed).domain(), range(0.0, 2.0));
    // No range: the table keeps the unit domain, whatever the `DOMAIN_*` values are.
    let src = file("LUT_3D_SIZE 2\nDOMAIN_MIN -1 -1 -1\nDOMAIN_MAX 2 2 2\nLUT_IN_VIDEO_RANGE\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(4, 1, WarningKind::DialectMix)],
        strict_err(4, 1, WarningKind::DialectMix),
    );
    assert_eq!(d3(&parsed).domain(), Domain::UNIT);
    let src = file("LUT_3D_SIZE 2\nDOMAIN_MIN 2 2 2\nLUT_OUT_VIDEO_RANGE\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(3, 1, WarningKind::DialectMix)],
        strict_err(3, 1, WarningKind::DialectMix),
    );
    assert_eq!(d3(&parsed).domain(), Domain::UNIT);
    // A shaper next to `DOMAIN_*`: both tables keep the unit domain.
    let src = shaped_file("DOMAIN_MIN -1 -1 -1\nDOMAIN_MAX 3 3 3\nLUT_1D_SIZE 2\nLUT_3D_SIZE 2\n");
    let parsed = lenient(&src).expect("lenient accepts");
    let (shaper, lut) = shaped(&parsed);
    assert_eq!(shaper.domain(), Domain::UNIT);
    assert_eq!(lut.domain(), Domain::UNIT);
}

#[test]
fn mix_domain_value_still_converted() {
    // Lenient: the `DOMAIN_*` values are read on their line, so a bad number is a bad number.
    let src = file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\nDOMAIN_MIN 0 nan 0\n");
    assert_eq!(lenient(&src), Err(err(3, 14, bad_char())));
    // Strict: the mix rule comes before the values, so it is the mix that is refused.
    assert_eq!(strict(&src), Err(strict_err(3, 1, WarningKind::DialectMix)));
    // `DOMAIN_*` first: no mix yet, so the bad number is reported in both modes.
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 nan 0\nLUT_3D_INPUT_RANGE 0 1\n"),
        err(2, 14, bad_char()),
    );
    // The value count is checked on a `DOMAIN_*` line in a Resolve file too (lenient).
    let src = file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\nDOMAIN_MAX 1 1\n");
    assert_eq!(lenient(&src), Err(err(3, 15, value_count(3, 2))));
    assert_eq!(strict(&src), Err(strict_err(3, 1, WarningKind::DialectMix)));
}

#[test]
fn mix_then_repeat() {
    let src = file("LUT_3D_INPUT_RANGE 0 1\nDOMAIN_MIN 0 0 0\nDOMAIN_MIN 0 0 0\nLUT_3D_SIZE 2\n");
    assert_eq!(strict(&src), Err(strict_err(2, 1, WarningKind::DialectMix)));
    // Lenient: the mix is a warning on line 2, and the repeat on line 3 is the error.
    assert_eq!(
        lenient(&src),
        Err(err(3, 1, ParseErrorKind::RepeatedKeyword))
    );
    // The same repeat without the mix: `DOMAIN_MIN` twice in an Adobe file.
    both_err(
        &file("DOMAIN_MIN 0 0 0\nDOMAIN_MIN 0 0 0\nLUT_3D_SIZE 2\n"),
        err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
}

#[test]
fn mix_warned_once() {
    let src = file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 1 1 1\n");
    let parsed = lenient(&src).expect("lenient accepts");
    assert_eq!(parsed.warnings, [warn(3, 1, WarningKind::DialectMix)]);
    let src = file(
        "DOMAIN_MIN 0 0 0\nDOMAIN_MAX 1 1 1\nLUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE\nLUT_OUT_VIDEO_RANGE\n",
    );
    let parsed = lenient(&src).expect("lenient accepts");
    assert_eq!(parsed.warnings, [warn(4, 1, WarningKind::DialectMix)]);
}

#[test]
fn mix_checked_after_the_case_rule() {
    // Lenient: the spelling warns first, then the mix, both at the keyword token.
    let src = file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\ndomain_min 0 0 0\n");
    let parsed = lenient(&src).expect("lenient accepts");
    assert_eq!(
        parsed.warnings,
        [
            warn(3, 1, WarningKind::KeywordCase),
            warn(3, 1, WarningKind::DialectMix)
        ]
    );
    // Strict: the case rule refuses the line before the mix rule sees it.
    assert_eq!(
        strict(&src),
        Err(strict_err(3, 1, WarningKind::KeywordCase))
    );
}

// ---- input ranges

#[test]
fn range_3d_applies_to_all_channels() {
    let parsed = both_ok(&file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE -0.5 1.5\n"));
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    assert_eq!(d3(&parsed).domain(), range(-0.5, 1.5));
    assert_eq!(d3(&parsed).domain().lo(), [-0.5; 3]);
    assert_eq!(d3(&parsed).domain().hi(), [1.5; 3]);
    assert_eq!(
        d3(&parsed).table(),
        Lut3d::identity(2).expect("size").table()
    );
}

#[test]
fn range_1d_on_d1() {
    let parsed = both_ok(&file_1d("LUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE -0.5 1.5\n"));
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    assert_eq!(d1(&parsed).domain(), range(-0.5, 1.5));
    // Values go through the number grammar: `+0.5` and `2.` are lenient-only.
    let src = file_1d("LUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE +0.5 2.\n");
    let l = lenient(&src).expect("lenient accepts");
    assert_eq!(l.warnings, [warn(2, 26, WarningKind::NumberTrailingDot)]);
    assert_eq!(d1(&l).domain(), range(0.5, 2.0));
    assert_eq!(strict(&src), Err(err(2, 20, bad_char())));
}

#[test]
fn range_before_size() {
    let parsed = both_ok(&file("LUT_3D_INPUT_RANGE 0 2\nLUT_3D_SIZE 2\n"));
    assert_eq!(d3(&parsed).domain(), range(0.0, 2.0));
    let parsed = both_ok(&file_1d("LUT_1D_INPUT_RANGE 0 2\nLUT_1D_SIZE 2\n"));
    assert_eq!(d1(&parsed).domain(), range(0.0, 2.0));
    let parsed = both_ok(&shaped_file(
        "LUT_3D_INPUT_RANGE 0 2\nLUT_1D_INPUT_RANGE -1 3\nLUT_1D_SIZE 2\nLUT_3D_SIZE 2\n",
    ));
    let (shaper, lut) = shaped(&parsed);
    assert_eq!(shaper.domain(), range(-1.0, 3.0));
    assert_eq!(lut.domain(), range(0.0, 2.0));
}

#[test]
fn range_value_count() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0\n"),
        err(2, 21, value_count(2, 1)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1 2\n"),
        err(2, 24, value_count(2, 3)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE\n"),
        err(2, 19, value_count(2, 0)),
    );
    both_err(
        &file_1d("LUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE 0\n"),
        err(2, 21, value_count(2, 1)),
    );
    both_err(
        &file_1d("LUT_1D_SIZE 2\n  LUT_1D_INPUT_RANGE 0 1 2 3\n"),
        err(2, 26, value_count(2, 4)),
    );
    // The first two values are converted before the count is judged.
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 nan 1\n"),
        err(2, 22, bad_char()),
    );
}

#[test]
fn range_inverted_at_hi_token() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 1.5 -0.5\n"),
        err(2, 24, inverted(0)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\n  LUT_3D_INPUT_RANGE 2 1\n"),
        err(2, 24, inverted(0)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE\t2\t1\n"),
        err(2, 22, inverted(0)),
    );
    both_err(
        &file_1d("LUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE 1 0\n"),
        err(2, 22, inverted(0)),
    );
    // Before the size keyword, in a shaped file.
    both_err(
        &shaped_file("LUT_1D_INPUT_RANGE 3 2\nLUT_1D_SIZE 2\nLUT_3D_SIZE 2\n"),
        err(1, 22, inverted(0)),
    );
}

#[test]
fn range_equal_bounds() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 1 1\n"),
        err(2, 22, inverted(0)),
    );
    both_err(
        &file_1d("LUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE -0 0\n"),
        err(2, 23, inverted(0)),
    );
    // One step above the lower bound is a range.
    both_ok(&file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 0.0001\n"));
}

#[test]
fn range_inverted_checked_on_its_line() {
    // The bad row on line 3 would be reported if the range were judged at the end of the header.
    both_err(
        "LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 1.5 -0.5\nnan 0 0\n",
        err(2, 24, inverted(0)),
    );
    // A strict-only error on the next header line does not come first either.
    both_err(
        "LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 2 1\nFOO 1\n",
        err(2, 22, inverted(0)),
    );
    // With no rows at all, the range, not the row count.
    both_err(
        "LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 2 1\n",
        err(2, 22, inverted(0)),
    );
    // The two values are converted before the pair is checked.
    both_err(
        "LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 2 1x\n",
        err(2, 23, bad_char()),
    );
}

#[test]
fn range_inverted_even_if_unused() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE 1 0\n"),
        err(2, 22, inverted(0)),
    );
    both_err(
        &file_1d("LUT_1D_SIZE 2\nLUT_3D_INPUT_RANGE 3 3\n"),
        err(2, 22, inverted(0)),
    );
}

#[test]
fn range_repeated() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\nLUT_3D_INPUT_RANGE 0 2\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &file_1d("LUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\nLUT_1D_INPUT_RANGE 0 1\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
    // Any case, lenient only (strict stops at the spelling), and before the values.
    assert_eq!(
        lenient(&file(
            "LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\nlut_3d_input_range nan\n"
        )),
        Err(err(3, 1, ParseErrorKind::RepeatedKeyword))
    );
    // The 1D and 3D ranges are different keywords.
    both_ok(&shaped_file(
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\nLUT_3D_INPUT_RANGE 0 1\n",
    ));
}

// ---- unused ranges

#[test]
fn unused_3d_range_on_d1() {
    let src = file_1d("LUT_1D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(2, 1, WarningKind::UnusedRange)],
        strict_err(2, 1, WarningKind::UnusedRange),
    );
    assert_eq!(d1(&parsed).domain(), Domain::UNIT);
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
}

#[test]
fn unused_1d_range_on_d3() {
    let src = file("LUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE 0 2\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(2, 1, WarningKind::UnusedRange)],
        strict_err(2, 1, WarningKind::UnusedRange),
    );
    assert_eq!(d3(&parsed).domain(), Domain::UNIT);
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
}

#[test]
fn shaped_uses_both_ranges() {
    for header in [
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE -1 3\nLUT_3D_INPUT_RANGE 0 2\n",
        "LUT_3D_SIZE 2\nLUT_1D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\nLUT_1D_INPUT_RANGE -1 3\n",
    ] {
        let parsed = both_ok(&shaped_file(header));
        let (shaper, lut) = shaped(&parsed);
        assert_eq!(shaper.domain(), range(-1.0, 3.0), "{header:?}");
        assert_eq!(lut.domain(), range(0.0, 2.0), "{header:?}");
    }
    // One range of the two: the other table keeps the unit domain, and nothing is unused.
    let parsed = both_ok(&shaped_file(
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE -1 3\n",
    ));
    let (shaper, lut) = shaped(&parsed);
    assert_eq!(shaper.domain(), range(-1.0, 3.0));
    assert_eq!(lut.domain(), Domain::UNIT);
    let parsed = both_ok(&shaped_file(
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\n",
    ));
    let (shaper, lut) = shaped(&parsed);
    assert_eq!(shaper.domain(), Domain::UNIT);
    assert_eq!(lut.domain(), range(0.0, 2.0));
}

#[test]
fn unused_range_position_is_the_keyword() {
    // Not the first data row, not a later header line, not the value token.
    let src = file("LUT_3D_SIZE 2\n  LUT_1D_INPUT_RANGE 0 1\nTITLE \"x\"\n");
    warns_then_errors(
        &src,
        &[warn(2, 3, WarningKind::UnusedRange)],
        strict_err(2, 3, WarningKind::UnusedRange),
    );
    // Before the size keyword: the keyword's own line.
    let src = file("LUT_1D_INPUT_RANGE 0 1\nLUT_3D_SIZE 2\n");
    warns_then_errors(
        &src,
        &[warn(1, 1, WarningKind::UnusedRange)],
        strict_err(1, 1, WarningKind::UnusedRange),
    );
    let src = file_1d("LUT_1D_SIZE 2\nTITLE \"x\"\nLUT_3D_INPUT_RANGE 0 1\n\n");
    let l = lenient(&src).expect("lenient accepts");
    assert_eq!(l.warnings, [warn(3, 1, WarningKind::UnusedRange)]);
}

#[test]
fn unused_range_is_judged_when_the_header_ends() {
    // A strict error on a later header line comes first in file order.
    let src = file("LUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\nFOO 1\n");
    assert_eq!(
        strict(&src),
        Err(strict_err(3, 1, WarningKind::UnknownKeyword))
    );
    let l = lenient(&src).expect("lenient accepts");
    assert_eq!(
        l.warnings,
        [
            warn(3, 1, WarningKind::UnknownKeyword),
            warn(2, 1, WarningKind::UnusedRange)
        ]
    );
    // A missing size is reported before the unused range.
    both_err(
        &format!("LUT_1D_INPUT_RANGE 0 1\n{ROWS}"),
        err(2, 1, ParseErrorKind::MissingSize),
    );
    // The unused range is judged before the first data row's own errors.
    let src = "LUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\nnan 0 0\n";
    assert_eq!(strict(src), Err(strict_err(2, 1, WarningKind::UnusedRange)));
    assert_eq!(lenient(src), Err(err(3, 1, bad_char())));
}

// ---- video-range flags

#[test]
fn video_flags_set_fields() {
    for (header, expected) in [
        ("LUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE\n", flags(true, false)),
        ("LUT_3D_SIZE 2\nLUT_OUT_VIDEO_RANGE\n", flags(false, true)),
        (
            "LUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE\nLUT_OUT_VIDEO_RANGE\n",
            flags(true, true),
        ),
        (
            "LUT_OUT_VIDEO_RANGE\nLUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE\n",
            flags(true, true),
        ),
    ] {
        let parsed = both_ok(&file(header));
        assert_eq!(parsed.cube.video_range, expected, "{header:?}");
        assert_eq!(parsed.cube.dialect, Dialect::Resolve, "{header:?}");
        assert_eq!(d3(&parsed).domain(), Domain::UNIT, "{header:?}");
    }
    // On a 1D table and on a shaped one.
    let parsed = both_ok(&file_1d("LUT_1D_SIZE 2\nLUT_OUT_VIDEO_RANGE\n"));
    assert_eq!(parsed.cube.video_range, flags(false, true));
    let parsed = both_ok(&shaped_file(
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE\n",
    ));
    assert_eq!(parsed.cube.video_range, flags(true, false));
    // Without a flag the field stays false, whatever else is Resolve.
    let parsed = both_ok(&file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\n"));
    assert_eq!(parsed.cube.video_range, flags(false, false));
}

#[test]
fn video_flag_with_value_is_value_count() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE 1\n"),
        err(2, 20, value_count(0, 1)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_OUT_VIDEO_RANGE 0 1\n"),
        err(2, 21, value_count(0, 2)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_OUT_VIDEO_RANGE nan\n"),
        err(2, 21, value_count(0, 1)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\n  LUT_IN_VIDEO_RANGE\t1\n"),
        err(2, 22, value_count(0, 1)),
    );
}

#[test]
fn video_flag_repeated() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE\nLUT_IN_VIDEO_RANGE\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_OUT_VIDEO_RANGE\nLUT_OUT_VIDEO_RANGE\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
    // Before the value count, so a value on the repeat is still a repeat.
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_IN_VIDEO_RANGE\nLUT_IN_VIDEO_RANGE 1\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
}

#[test]
fn video_flag_any_case() {
    for (line, expected) in [
        ("lut_in_video_range", flags(true, false)),
        ("Lut_Out_Video_Range", flags(false, true)),
    ] {
        let src = file(&format!("LUT_3D_SIZE 2\n{line}\n"));
        let parsed = warns_then_errors(
            &src,
            &[warn(2, 1, WarningKind::KeywordCase)],
            strict_err(2, 1, WarningKind::KeywordCase),
        );
        assert_eq!(parsed.cube.video_range, expected, "{line}");
        assert_eq!(parsed.cube.dialect, Dialect::Resolve, "{line}");
    }
    let src = file("LUT_3D_SIZE 2\nlut_3d_input_range 0 2\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(2, 1, WarningKind::KeywordCase)],
        strict_err(2, 1, WarningKind::KeywordCase),
    );
    assert_eq!(d3(&parsed).domain(), range(0.0, 2.0));
}

// ---- the shaper

#[test]
fn shaper_rows_first_in_both_keyword_orders() {
    let shaper_rows = "0 0 0\n0.25 0.5 0.75\n1 1 1\n";
    for header in [
        "LUT_1D_SIZE 3\nLUT_3D_SIZE 2\n",
        "LUT_3D_SIZE 2\nLUT_1D_SIZE 3\n",
    ] {
        let src = format!("{header}{shaper_rows}{ROWS}");
        let parsed = both_ok(&src);
        let (shaper, lut) = shaped(&parsed);
        assert_eq!(shaper.size(), 3, "{header:?}");
        assert_eq!(
            shaper.table(),
            [[0.0, 0.0, 0.0], [0.25, 0.5, 0.75], [1.0, 1.0, 1.0]],
            "{header:?}"
        );
        assert_eq!(lut, &Lut3d::identity(2).expect("size"), "{header:?}");
        assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    }
}

#[test]
fn shaper_row_count_total() {
    // The expected count is N1 + N3^3, both for too many and too few.
    let src = shaped_file("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n");
    both_ok(&src);
    let extra = format!("{src}0.5 0.5 0.5\n");
    both_err(&extra, err(13, 1, row_count(10, 11)));
    let extra = format!("{src}0.5 0.5 0.5\n0.5 0.5 0.5\n");
    both_err(&extra, err(13, 1, row_count(10, 12)));
    // Eight rows would be right for the 3D table alone.
    both_err(
        &format!("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n{ROWS}"),
        err(2, 13, row_count(10, 8)),
    );
    // Three-point shaper and 3-point lut: 3 + 27.
    both_err(
        "LUT_1D_SIZE 3\nLUT_3D_SIZE 3\n0 0 0\n",
        err(1, 13, row_count(30, 1)),
    );
}

#[test]
fn shaper_too_few_in_shaper_points_at_1d_size() {
    // Fewer rows than the shaper holds: the 1D size's value token, whatever the keyword order.
    both_err(
        "LUT_1D_SIZE 3\nLUT_3D_SIZE 2\n0 0 0\n1 1 1\n",
        err(1, 13, row_count(11, 2)),
    );
    both_err(
        "LUT_3D_SIZE 2\nLUT_1D_SIZE 3\n0 0 0\n1 1 1\n",
        err(2, 13, row_count(11, 2)),
    );
    both_err(
        "LUT_1D_SIZE 2\n  LUT_3D_SIZE 2\n0 0 0\n",
        err(1, 13, row_count(10, 1)),
    );
    // No rows at all.
    both_err(
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n",
        err(1, 13, row_count(10, 0)),
    );
}

#[test]
fn shaper_too_few_in_lut_points_at_3d_size() {
    both_err(
        &format!(
            "LUT_1D_SIZE 3\nLUT_3D_SIZE 2\n0 0 0\n1 1 1\n1 1 1\n{}",
            "0 0 0\n".repeat(4)
        ),
        err(2, 13, row_count(11, 7)),
    );
    both_err(
        &format!(
            "LUT_3D_SIZE 2\nLUT_1D_SIZE 3\n0 0 0\n1 1 1\n1 1 1\n{}",
            "0 0 0\n".repeat(4)
        ),
        err(1, 13, row_count(11, 7)),
    );
    // One row short of the whole file, in each keyword order.
    both_err(
        &format!("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n{}", "0 0 0\n".repeat(9)),
        err(2, 13, row_count(10, 9)),
    );
    both_err(
        &format!("LUT_3D_SIZE 2\nLUT_1D_SIZE 2\n{}", "0 0 0\n".repeat(9)),
        err(1, 13, row_count(10, 9)),
    );
}

#[test]
fn shaper_too_few_at_boundary() {
    // found == N1: the shaper is complete and the lut has no rows, so the 3D size is blamed.
    both_err(
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n0 0 0\n1 1 1\n",
        err(2, 13, row_count(10, 2)),
    );
    both_err(
        "LUT_3D_SIZE 2\nLUT_1D_SIZE 2\n0 0 0\n1 1 1\n",
        err(1, 13, row_count(10, 2)),
    );
    // found == N1 - 1: the shaper is short, so the 1D size is blamed.
    both_err(
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n0 0 0\n",
        err(1, 13, row_count(10, 1)),
    );
    both_err(
        "LUT_3D_SIZE 2\nLUT_1D_SIZE 2\n0 0 0\n",
        err(2, 13, row_count(10, 1)),
    );
    // found == N1 + 1.
    both_err(
        "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n0 0 0\n1 1 1\n0 0 0\n",
        err(2, 13, row_count(10, 3)),
    );
}

#[test]
fn shaper_too_many() {
    let src = shaped_file("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n");
    both_err(&format!("{src}0 0 0\n"), err(13, 1, row_count(10, 11)));
    both_err(
        &format!("{src}  0 0 0\n0 0 0\n"),
        err(13, 3, row_count(10, 12)),
    );
    // A bad extra row is a bad number first.
    both_err(&format!("{src}0 x 0\n"), err(13, 3, bad_char()));
}

#[test]
fn keyword_between_shaper_and_lut_rows() {
    // Nothing separates the two tables: a keyword there is a keyword after data.
    let src = format!("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n{SHAPER_ROWS}LUT_3D_INPUT_RANGE 0 2\n{ROWS}");
    let parsed = warns_then_errors(
        &src,
        &[warn(5, 1, WarningKind::KeywordAfterData)],
        strict_err(5, 1, WarningKind::KeywordAfterData),
    );
    let (shaper, lut) = shaped(&parsed);
    assert_eq!(shaper.table(), [[0.0; 3], [1.0; 3]]);
    assert_eq!(lut.domain(), Domain::UNIT);
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    // A comment between them is dropped, as any comment after the first data row is.
    let src = format!("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n{SHAPER_ROWS}# between\n{ROWS}");
    let parsed = both_ok(&src);
    assert_eq!(parsed.cube.comments, Vec::<String>::new());
    assert_eq!(shaped(&parsed).1, &Lut3d::identity(2).expect("size"));
}

#[test]
fn shaper_limits_each_size() {
    let big = |n1: u32, n3: u16| format!("LUT_1D_SIZE {n1}\nLUT_3D_SIZE {n3}\n");
    // Each size is checked against its own limit.
    both_err_with(
        &big(3, 2),
        &err(1, 13, ParseErrorKind::TooLarge { size: 3, limit: 2 }),
        (65, 2),
    );
    both_err_with(
        &big(2, 3),
        &err(2, 13, ParseErrorKind::TooLarge { size: 3, limit: 2 }),
        (2, 65_536),
    );
    // The 1D limit does not apply to the 3D size, nor the 3D limit to the 1D size: these reach
    // the row count.
    both_err_with(&big(4, 2), &err(1, 13, row_count(12, 0)), (2, 65_536));
    both_err_with(&big(2, 4), &err(1, 13, row_count(66, 0)), (65, 2));
    // The specification's range applies to the shaper too.
    both_err(
        "LUT_1D_SIZE 1\nLUT_3D_SIZE 2\n",
        err(
            1,
            13,
            ParseErrorKind::SizeOutOfRange {
                size: 1,
                min: 2,
                max: 65_536,
            },
        ),
    );
    both_err(
        "LUT_3D_SIZE 1\nLUT_1D_SIZE 2\n",
        err(
            1,
            13,
            ParseErrorKind::SizeOutOfRange {
                size: 1,
                min: 2,
                max: 256,
            },
        ),
    );
}

#[test]
fn second_size_keyword_is_not_a_repeat() {
    // A second, different size keyword is the shaper, whatever its value.
    both_err(
        &file("LUT_3D_SIZE 2\n  LUT_1D_SIZE 999\n"),
        err(2, 15, row_count(1_007, 8)),
    );
    // The same size keyword twice is still a repeat, in a shaped file too.
    both_err(
        &shaped_file("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nLUT_1D_SIZE 2\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &shaped_file("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nLUT_3D_SIZE 2\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &shaped_file("LUT_3D_SIZE 2\nLUT_1D_SIZE 2\nLUT_3D_SIZE 2\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
}

#[test]
fn rule_table_new_rows() {
    // DialectMix: lenient warns, strict refuses.
    let src = file("LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\nDOMAIN_MIN 0 0 0\n");
    assert_eq!(
        lenient(&src).map(|p| p.warnings),
        Ok(vec![warn(3, 1, WarningKind::DialectMix)])
    );
    assert_eq!(strict(&src), Err(strict_err(3, 1, WarningKind::DialectMix)));
    // UnusedRange: lenient warns, strict refuses.
    let src = file("LUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\n");
    assert_eq!(
        lenient(&src).map(|p| p.warnings),
        Ok(vec![warn(2, 1, WarningKind::UnusedRange)])
    );
    assert_eq!(
        strict(&src),
        Err(strict_err(2, 1, WarningKind::UnusedRange))
    );
    // Both warnings together, in the order first seen.
    let src = file("LUT_3D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\nDOMAIN_MIN 0 0 0\n");
    assert_eq!(
        lenient(&src).map(|p| p.warnings),
        Ok(vec![
            warn(3, 1, WarningKind::DialectMix),
            warn(2, 1, WarningKind::UnusedRange)
        ])
    );
    assert_eq!(strict(&src), Err(strict_err(3, 1, WarningKind::DialectMix)));
}

// ---------------------------------------------------------------- repeated keywords

#[test]
fn repeat_any_case() {
    // Lenient mode only: strict mode stops at the spelling of the second keyword.
    for (header, repeat_line) in [
        ("LUT_3D_SIZE 2\nlut_3d_size 2\n", 2),
        ("LUT_3D_SIZE 2\nTITLE \"a\"\nTitle \"b\"\n", 3),
        ("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDomain_Min 0 0 0\n", 3),
        ("LUT_3D_SIZE 2\nDOMAIN_MAX 1 1 1\ndomain_max 1 1 1\n", 3),
    ] {
        assert_eq!(
            lenient(&file(header)),
            Err(err(repeat_line, 1, ParseErrorKind::RepeatedKeyword)),
            "{header:?}"
        );
    }
}

#[test]
fn repeat_same_value() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_SIZE 2\n"),
        err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MAX 1 1 1\nDOMAIN_MAX 1 1 1\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &file("LUT_1D_SIZE 2\nLUT_1D_SIZE 2\n"),
        err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
}

#[test]
fn repeat_title() {
    both_err(
        &file("TITLE \"a\"\nTITLE \"a\"\nLUT_3D_SIZE 2\n"),
        err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &file("TITLE \"a\"\nTITLE \"b\"\nLUT_3D_SIZE 2\n"),
        err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
}

#[test]
fn repeat_reported_at_second() {
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MIN 0 0 0\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\n  DOMAIN_MIN 0 0 0\n"),
        err(3, 3, ParseErrorKind::RepeatedKeyword),
    );
}

#[test]
fn case_rule_before_repeat() {
    let src = file("LUT_3D_SIZE 2\nlut_3d_size 2\n");
    assert_eq!(
        strict(&src),
        Err(strict_err(2, 1, WarningKind::KeywordCase))
    );
    assert_eq!(
        lenient(&src),
        Err(err(2, 1, ParseErrorKind::RepeatedKeyword))
    );
}

#[test]
fn repeat_before_value() {
    both_err(
        &file("LUT_3D_SIZE 2\nLUT_3D_SIZE 999\n"),
        err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MIN x\n"),
        err(3, 1, ParseErrorKind::RepeatedKeyword),
    );
}

// ---------------------------------------------------------------- values

#[test]
fn value_count_size() {
    both_err("LUT_3D_SIZE\n", err(1, 12, value_count(1, 0)));
    both_err("  LUT_3D_SIZE\n", err(1, 14, value_count(1, 0)));
    both_err("LUT_1D_SIZE\n", err(1, 12, value_count(1, 0)));
    both_err("LUT_3D_SIZE 2 3\n", err(1, 15, value_count(1, 2)));
    both_err("LUT_3D_SIZE 2 3 4\n", err(1, 15, value_count(1, 3)));
    both_err("LUT_1D_SIZE 2\t3\n", err(1, 15, value_count(1, 2)));
}

#[test]
fn value_count_domain() {
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0\n"),
        err(2, 15, value_count(3, 2)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MAX 1 1 1 1\n"),
        err(2, 18, value_count(3, 4)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN\n"),
        err(2, 11, value_count(3, 0)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MAX 1 1 1 1 1 1\n"),
        err(2, 18, value_count(3, 6)),
    );
}

#[test]
fn value_count_row() {
    both_err("LUT_3D_SIZE 2\n0 0\n", err(2, 4, value_count(3, 2)));
    both_err("LUT_3D_SIZE 2\n0\n", err(2, 2, value_count(3, 1)));
    both_err("LUT_3D_SIZE 2\n0 0 0 0\n", err(2, 7, value_count(3, 4)));
    both_err("LUT_3D_SIZE 2\n  0 0 0 0 0\n", err(2, 9, value_count(3, 5)));
    // A short row trailing padding does not move the position: the content is trimmed.
    both_err("LUT_3D_SIZE 2\n0 0   \n", err(2, 4, value_count(3, 2)));
}

#[test]
fn value_left_to_right() {
    both_err("LUT_3D_SIZE 2\n0 nan 0 0\n", err(2, 3, bad_char()));
    both_err("LUT_3D_SIZE 2\n0 0 nan 0\n", err(2, 5, bad_char()));
    both_err("LUT_3D_SIZE 2\n0 0 0 nan\n", err(2, 7, value_count(3, 4)));
    both_err("LUT_3D_SIZE x y\n", err(1, 13, bad_char()));
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 x 0 0\n"),
        err(2, 14, bad_char()),
    );
}

#[test]
fn keywords_and_values_split_on_tabs() {
    let parsed = both_ok(&file(
        "LUT_3D_SIZE\t2\nDOMAIN_MIN\t0\t0\t0\nDOMAIN_MAX\t2\t2 \t2\n",
    ));
    assert_eq!(d3(&parsed).domain(), domain([0.0; 3], [2.0; 3]));
    both_err("LUT_3D_SIZE\t2\t3\n", err(1, 15, value_count(1, 2)));
    both_err("LUT_3D_SIZE\n", err(1, 12, value_count(1, 0)));
    // A tab ends the keyword token: this is the unknown keyword `FOO`, not `FOO\t1`.
    let parsed = lenient(&file("LUT_3D_SIZE 2\nFOO\t1\n")).expect("accepted");
    assert_eq!(
        parsed.cube.extra,
        vec![("FOO".to_string(), "1".to_string())]
    );
}

#[test]
fn size_token_is_digits_only() {
    both_err("LUT_3D_SIZE 2.0\n", err(1, 14, bad_char()));
    both_err("LUT_3D_SIZE +2\n", err(1, 13, bad_char()));
    both_err("LUT_1D_SIZE 2.0\n", err(1, 14, bad_char()));
    both_err("LUT_1D_SIZE 2e0\n", err(1, 14, bad_char()));
}

// ---------------------------------------------------------------- TITLE

/// `title_line` then the size keyword and eight rows.
fn titled(title_line: &str) -> String {
    file(&format!("{title_line}\nLUT_3D_SIZE 2\n"))
}

#[test]
fn title_quoted_keeps_inner_text() {
    let parsed = both_ok(&titled("TITLE \"a  b\t# c\""));
    assert_eq!(parsed.cube.title.as_deref(), Some("a  b\t# c"));
    let parsed = both_ok(&titled("TITLE \" padded \""));
    assert_eq!(parsed.cube.title.as_deref(), Some(" padded "));
    // The keyword may be in any case with a warning; the quoting rules are the same.
    let parsed = lenient(&titled("title \"x\"")).expect("accepted");
    assert_eq!(parsed.cube.title.as_deref(), Some("x"));
    assert_eq!(parsed.warnings, [warn(1, 1, WarningKind::KeywordCase)]);
}

#[test]
fn title_trailing_text() {
    let parsed = warns_then_errors(
        &titled("TITLE \"a\" b"),
        &[warn(1, 11, WarningKind::TitleTrailingText)],
        strict_err(1, 11, WarningKind::TitleTrailingText),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("a"));
    // The column is the first byte after the spaces and tabs that follow the quote.
    let parsed = warns_then_errors(
        &titled("TITLE \"a\" \t b c"),
        &[warn(1, 13, WarningKind::TitleTrailingText)],
        strict_err(1, 13, WarningKind::TitleTrailingText),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("a"));
    // The closing quote is the next quote, not the last one.
    let parsed = warns_then_errors(
        &titled("TITLE \"a\" b \"c\""),
        &[warn(1, 11, WarningKind::TitleTrailingText)],
        strict_err(1, 11, WarningKind::TitleTrailingText),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("a"));
}

#[test]
fn title_trailing_hash_text() {
    let parsed = warns_then_errors(
        &titled("TITLE \"a\" # c"),
        &[warn(1, 11, WarningKind::TitleTrailingText)],
        strict_err(1, 11, WarningKind::TitleTrailingText),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("a"));
    assert!(parsed.cube.comments.is_empty());
    let parsed = warns_then_errors(
        &titled("TITLE \"a\"#c"),
        &[warn(1, 10, WarningKind::TitleTrailingText)],
        strict_err(1, 10, WarningKind::TitleTrailingText),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("a"));
}

#[test]
fn title_empty_quotes() {
    let parsed = both_ok(&titled("TITLE \"\""));
    assert_eq!(parsed.cube.title.as_deref(), Some(""));
}

#[test]
fn title_unterminated() {
    let parsed = warns_then_errors(
        &titled("TITLE \"abc"),
        &[warn(1, 7, WarningKind::UnquotedTitle)],
        strict_err(1, 7, WarningKind::UnquotedTitle),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("abc"));
    let parsed = warns_then_errors(
        &titled("TITLE \"\t"),
        &[warn(1, 7, WarningKind::UnquotedTitle)],
        strict_err(1, 7, WarningKind::UnquotedTitle),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some(""));
}

#[test]
fn title_unquoted_verbatim() {
    let parsed = warns_then_errors(
        &titled("TITLE My \"look\" now"),
        &[warn(1, 7, WarningKind::UnquotedTitle)],
        strict_err(1, 7, WarningKind::UnquotedTitle),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("My \"look\" now"));
    // Only the content's ends are trimmed; the spaces between the words stay.
    let parsed = warns_then_errors(
        &titled("  TITLE   a   b  "),
        &[warn(1, 11, WarningKind::UnquotedTitle)],
        strict_err(1, 11, WarningKind::UnquotedTitle),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("a   b"));
    // A `#` is title text, not a comment.
    let parsed = warns_then_errors(
        &titled("TITLE a # b"),
        &[warn(1, 7, WarningKind::UnquotedTitle)],
        strict_err(1, 7, WarningKind::UnquotedTitle),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("a # b"));
}

#[test]
fn title_bare() {
    for (line, column) in [
        ("TITLE", 6),
        ("TITLE   ", 6),
        ("  TITLE", 8),
        ("TITLE\t", 6),
    ] {
        let parsed = warns_then_errors(
            &titled(line),
            &[warn(1, column, WarningKind::UnquotedTitle)],
            strict_err(1, column, WarningKind::UnquotedTitle),
        );
        assert_eq!(parsed.cube.title.as_deref(), Some(""), "{line:?}");
    }
}

#[test]
fn title_after_tab() {
    let parsed = both_ok(&titled("TITLE\t\"x\""));
    assert_eq!(parsed.cube.title.as_deref(), Some("x"));
    let parsed = both_ok(&titled("TITLE \t \"x y\""));
    assert_eq!(parsed.cube.title.as_deref(), Some("x y"));
    let parsed = warns_then_errors(
        &titled("TITLE\tMy look"),
        &[warn(1, 7, WarningKind::UnquotedTitle)],
        strict_err(1, 7, WarningKind::UnquotedTitle),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("My look"));
}

#[test]
fn title_single_quote_is_text() {
    let parsed = warns_then_errors(
        &titled("TITLE 'x'"),
        &[warn(1, 7, WarningKind::UnquotedTitle)],
        strict_err(1, 7, WarningKind::UnquotedTitle),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("'x'"));
}

#[test]
fn title_curly_quotes_are_text() {
    let parsed = warns_then_errors(
        &titled("TITLE \u{201c}x\u{201d}"),
        &[
            warn(1, 7, WarningKind::NonAsciiText),
            warn(1, 7, WarningKind::UnquotedTitle),
        ],
        strict_err(1, 7, WarningKind::NonAsciiText),
    );
    assert_eq!(parsed.cube.title.as_deref(), Some("\u{201c}x\u{201d}"));
}

#[test]
fn title_long_line() {
    let text = "x".repeat(250);
    let src = titled(&format!("TITLE \"{text}\""));
    let parsed = lenient(&src).expect("accepted");
    assert_eq!(parsed.warnings, [warn(1, 251, WarningKind::LineTooLong)]);
    assert_eq!(parsed.cube.title.as_deref(), Some(text.as_str()));
    assert_eq!(
        strict(&src),
        Err(err(1, 251, ParseErrorKind::LineTooLong { len: 258 }))
    );
}

#[test]
fn title_after_data() {
    let src = format!("{BASE}TITLE \"x\"\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(10, 1, WarningKind::KeywordAfterData)],
        strict_err(10, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(parsed.cube.title, None);
}

#[test]
fn title_token_must_be_whole() {
    // `TITLE"x"` is one unknown keyword, not a title.
    let parsed = warns_then_errors(
        &titled("TITLE\"x\""),
        &[warn(1, 1, WarningKind::UnknownKeyword)],
        strict_err(1, 1, WarningKind::UnknownKeyword),
    );
    assert_eq!(parsed.cube.title, None);
    assert_eq!(
        parsed.cube.extra,
        vec![("TITLE\"x\"".to_string(), String::new())]
    );
}

// ---------------------------------------------------------------- comments

#[test]
fn header_comments_kept_in_order() {
    let src = file("# one\nLUT_3D_SIZE 2\n\n# two\nTITLE \"t\"\n#three\nDOMAIN_MIN 0 0 0\n");
    let parsed = lenient(&src).expect("accepted");
    assert_eq!(parsed.warnings, Vec::new());
    assert_eq!(parsed.cube.comments, [" one", " two", "three"]);
    let parsed = strict(&src).expect("strict accepts a blank line with a warning");
    assert_eq!(parsed.warnings, [warn(3, 1, WarningKind::BlankLine)]);
    assert_eq!(parsed.cube.comments, [" one", " two", "three"]);
}

#[test]
fn comment_text_verbatim() {
    let parsed = both_ok(&file(
        "#\n#  two spaces\n#trailing  \n# #hash\nLUT_3D_SIZE 2\n",
    ));
    assert_eq!(
        parsed.cube.comments,
        ["", "  two spaces", "trailing  ", " #hash"]
    );
}

#[test]
fn comment_boundary() {
    let src = "LUT_3D_SIZE 2\n# kept\n0 0 0\n# dropped\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n# also dropped\n";
    let parsed = both_ok(src);
    assert_eq!(parsed.cube.comments, [" kept"]);
    let parsed = both_ok(
        "# first\nLUT_3D_SIZE 2\n# last\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n",
    );
    assert_eq!(parsed.cube.comments, [" first", " last"]);
}

#[test]
fn trailing_comment_not_stored() {
    let parsed = warns_then_errors(
        &file("LUT_3D_SIZE 2 # note\n"),
        &[warn(1, 15, WarningKind::TrailingComment)],
        strict_err(1, 15, WarningKind::TrailingComment),
    );
    assert_eq!(parsed.cube.comments, Vec::<String>::new());
    let src = "LUT_3D_SIZE 2\n0 0 0 # one\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    let parsed = warns_then_errors(
        src,
        &[warn(2, 7, WarningKind::TrailingComment)],
        strict_err(2, 7, WarningKind::TrailingComment),
    );
    assert_eq!(parsed.cube.comments, Vec::<String>::new());
}

#[test]
fn indented_comment_text() {
    let parsed = warns_then_errors(
        &file(" # a\n\t#b\nLUT_3D_SIZE 2\n"),
        &[warn(1, 1, WarningKind::IndentedComment)],
        strict_err(1, 1, WarningKind::IndentedComment),
    );
    assert_eq!(parsed.cube.comments, [" a", "b"]);
}

// ---------------------------------------------------------------- domain

#[test]
fn domain_defaults() {
    let parsed = both_ok(BASE);
    assert_eq!(d3(&parsed).domain(), domain([0.0; 3], [1.0; 3]));
    let parsed = both_ok("LUT_1D_SIZE 2\n0 0 0\n1 1 1\n");
    assert_eq!(d1(&parsed).domain(), domain([0.0; 3], [1.0; 3]));
}

#[test]
fn domain_one_sided() {
    let parsed = both_ok(&file("LUT_3D_SIZE 2\nDOMAIN_MIN -1 -2 -3\n"));
    assert_eq!(d3(&parsed).domain(), domain([-1.0, -2.0, -3.0], [1.0; 3]));
    let parsed = both_ok(&file("DOMAIN_MAX 2 3 4\nLUT_3D_SIZE 2\n"));
    assert_eq!(d3(&parsed).domain(), domain([0.0; 3], [2.0, 3.0, 4.0]));
}

#[test]
fn domain_min_then_max_valid() {
    let parsed = both_ok(&file("LUT_3D_SIZE 2\nDOMAIN_MIN 2 2 2\nDOMAIN_MAX 3 3 3\n"));
    assert_eq!(d3(&parsed).domain(), domain([2.0; 3], [3.0; 3]));
    let parsed = both_ok(&file("LUT_3D_SIZE 2\nDOMAIN_MAX 3 3 3\nDOMAIN_MIN 2 2 2\n"));
    assert_eq!(d3(&parsed).domain(), domain([2.0; 3], [3.0; 3]));
}

#[test]
fn domain_max_then_min() {
    // The error is on the line that came later, whichever keyword it holds.
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0.5 0 0\nTITLE \"a\"\nDOMAIN_MAX 0 1 1\n"),
        err(4, 12, inverted(0)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MAX 0 1 1\nTITLE \"a\"\n  DOMAIN_MIN 0.5 0 0\n"),
        err(4, 14, inverted(0)),
    );
    // One line only: the default bound on the other side.
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 2 0 0\n"),
        err(2, 12, inverted(0)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MAX 1 0 1\n"),
        err(2, 14, inverted(1)),
    );
}

#[test]
fn domain_inverted_each_channel() {
    for channel in 0_u8..3 {
        let mut min = [0, 0, 0];
        min[usize::from(channel)] = 2;
        let src = file(&format!(
            "LUT_3D_SIZE 2\nDOMAIN_MIN {} {} {}\nDOMAIN_MAX 1 1 1\n",
            min[0], min[1], min[2]
        ));
        both_err(&src, err(3, 12 + 2 * u32::from(channel), inverted(channel)));
    }
    // The lowest offending channel is the one reported.
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 3 0 3\nDOMAIN_MAX 1 1 1\n"),
        err(3, 12, inverted(0)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 3 3\nDOMAIN_MAX 1 1 1\n"),
        err(3, 14, inverted(1)),
    );
}

#[test]
fn domain_equal_bounds() {
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0.5\nDOMAIN_MAX 1 1 0.5\n"),
        err(3, 16, inverted(2)),
    );
    both_err(
        &file("LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 0 1 1\n"),
        err(3, 12, inverted(0)),
    );
}

#[test]
fn domain_on_1d() {
    let src = "LUT_1D_SIZE 2\nDOMAIN_MIN -1 -1 -1\nDOMAIN_MAX 2 3 4\n0 0 0\n1 1 1\n";
    let parsed = both_ok(src);
    assert_eq!(d1(&parsed).domain(), domain([-1.0; 3], [2.0, 3.0, 4.0]));
    both_err(
        "LUT_1D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 1 0 1\n0 0 0\n1 1 1\n",
        err(3, 14, inverted(1)),
    );
}

#[test]
fn domain_after_data_ignored() {
    let src = format!("{BASE}DOMAIN_MAX 5 5 5\nDOMAIN_MIN 9 9 9\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(10, 1, WarningKind::KeywordAfterData)],
        strict_err(10, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(d3(&parsed).domain(), Domain::UNIT);
}

#[test]
fn domain_checked_before_row_count() {
    both_err("LUT_3D_SIZE 2\nDOMAIN_MIN 2 0 0\n", err(2, 12, inverted(0)));
    // With rows missing and a later bad row, the first error in file order still wins.
    both_err(
        "LUT_3D_SIZE 2\nDOMAIN_MIN 2 0 0\n0 0 0\n",
        err(2, 12, inverted(0)),
    );
}

// ---------------------------------------------------------------- missing size

#[test]
fn data_before_size() {
    both_err("0 0 0\n", err(1, 1, ParseErrorKind::MissingSize));
    both_err("# c\n  0 0 0\n", err(2, 3, ParseErrorKind::MissingSize));
    both_err(
        &format!("0 0 0\n{BASE}"),
        err(1, 1, ParseErrorKind::MissingSize),
    );
    // The domain is not looked at first: this file has both problems.
    both_err(
        "DOMAIN_MIN 2 2 2\n0 0 0\n",
        err(2, 1, ParseErrorKind::MissingSize),
    );
}

#[test]
fn empty_input() {
    for strict in [false, true] {
        assert_eq!(
            parse(b"", &opts(strict)),
            Err(err(1, 1, ParseErrorKind::MissingSize))
        );
    }
}

#[test]
fn comments_only() {
    both_err("# a\n# b\n", err(3, 1, ParseErrorKind::MissingSize));
    both_err("# a\n# b", err(2, 4, ParseErrorKind::MissingSize));
    both_err("# a\n\n", err(3, 1, ParseErrorKind::MissingSize));
    both_err("TITLE \"x\"", err(1, 10, ParseErrorKind::MissingSize));
    both_err("TITLE \"x\"\n", err(2, 1, ParseErrorKind::MissingSize));
    // A lone CR ends the line too; strict mode refuses it first.
    assert_eq!(
        lenient("# a\r"),
        Err(err(2, 1, ParseErrorKind::MissingSize))
    );
    assert_eq!(strict("# a\r"), Err(strict_err(1, 4, WarningKind::LoneCr)));
}

#[test]
fn bom_only() {
    let bom = b"\xEF\xBB\xBF";
    assert_eq!(
        parse(bom, &opts(false)),
        Err(err(1, 1, ParseErrorKind::MissingSize))
    );
    assert_eq!(
        parse(bom, &opts(true)),
        Err(strict_err(1, 1, WarningKind::Bom))
    );
    // A BOM does not move the end-of-input column of line 1.
    assert_eq!(
        parse(b"\xEF\xBB\xBF# a", &opts(false)),
        Err(err(1, 4, ParseErrorKind::MissingSize))
    );
}

// ---------------------------------------------------------------- row count

#[test]
fn rows_short_at_size_token() {
    let short = "0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n";
    both_err(
        &format!("LUT_3D_SIZE 2\n{short}"),
        err(1, 13, row_count(8, 7)),
    );
    both_err(
        &format!("# c\n  LUT_3D_SIZE 2\n{short}"),
        err(2, 15, row_count(8, 7)),
    );
    both_err(
        &format!("TITLE \"a\"\nLUT_3D_SIZE 2\n{short}"),
        err(2, 13, row_count(8, 7)),
    );
}

#[test]
fn rows_none() {
    both_err("LUT_3D_SIZE 2\n", err(1, 13, row_count(8, 0)));
    both_err("LUT_1D_SIZE 3\n0 0 0\n", err(1, 13, row_count(3, 1)));
    both_err("LUT_1D_SIZE 3\n", err(1, 13, row_count(3, 0)));
}

#[test]
fn rows_extra_at_first_extra() {
    both_err(&format!("{BASE}0.5 0.5 0.5\n"), err(10, 1, row_count(8, 9)));
    both_err(
        &format!("{BASE}  0.5 0.5 0.5\n0.5 0.5 0.5\n"),
        err(10, 3, row_count(8, 10)),
    );
    both_err(
        "LUT_1D_SIZE 2\n0 0 0\n0.5 0.5 0.5\n1 1 1\n",
        err(4, 1, row_count(2, 3)),
    );
}

#[test]
fn rows_extra_counts_all() {
    both_err(
        &format!("{BASE}0 0 0\n0 0 0\n0 0 0\n0 0 0\n"),
        err(10, 1, row_count(8, 12)),
    );
}

#[test]
fn bad_number_in_extra_row_wins() {
    both_err(&format!("{BASE}0 0 0\n0 x 0\n"), err(11, 3, bad_char()));
    both_err(&format!("{BASE}0 0 0 0\n"), err(10, 7, value_count(3, 4)));
}

#[test]
fn later_strict_error_wins_over_row_count() {
    let src = format!("{BASE}0 0 0 # c\n");
    assert_eq!(lenient(&src), Err(err(10, 1, row_count(8, 9))));
    assert_eq!(
        strict(&src),
        Err(strict_err(10, 7, WarningKind::TrailingComment))
    );
}

#[test]
fn row_count_3d_is_cubed() {
    both_err(
        "LUT_3D_SIZE 3\n0 0 0\n0 0 0\n0 0 0\n",
        err(1, 13, row_count(27, 3)),
    );
    let mut src = String::from("LUT_3D_SIZE 3\n");
    for _ in 0..27 {
        src.push_str("0 0 0\n");
    }
    assert_eq!(d3(&both_ok(&src)).size(), 3);
    both_err(
        "LUT_1D_SIZE 3\n0 0 0\n0 0 0\n0 0 0\n0 0 0\n",
        err(5, 1, row_count(3, 4)),
    );
}

#[test]
fn declared_count_is_not_reserved() {
    // A 20-byte file that declares 65^3 rows must fail cheaply on any host, including wasm.
    both_err("LUT_3D_SIZE 65\n0 0 0\n", err(1, 13, row_count(274_625, 1)));
}

// ---------------------------------------------------------------- keywords after data

#[test]
fn keyword_after_data_ignored() {
    let src = format!("{BASE}DOMAIN_MAX 5 5 5\nFOO 1\nTITLE \"x\"\nLUT_3D_SIZE 3\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(10, 1, WarningKind::KeywordAfterData)],
        strict_err(10, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(d3(&parsed).domain(), Domain::UNIT);
    assert_eq!(d3(&parsed).size(), 2);
    assert_eq!(parsed.cube.extra, Vec::<(String, String)>::new());
    assert_eq!(parsed.cube.title, None);
}

#[test]
fn keyword_after_data_skips_case_rule() {
    let src = format!("{BASE}lut_3d_size 2\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(10, 1, WarningKind::KeywordAfterData)],
        strict_err(10, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(d3(&parsed).size(), 2);
    // No repeat rule and no value conversion either.
    let src = format!("{BASE}LUT_3D_SIZE 2\nDOMAIN_MIN x\n");
    warns_then_errors(
        &src,
        &[warn(10, 1, WarningKind::KeywordAfterData)],
        strict_err(10, 1, WarningKind::KeywordAfterData),
    );
}

#[test]
fn unknown_keyword_after_data() {
    let src = format!("{BASE}FOO 1\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(10, 1, WarningKind::KeywordAfterData)],
        strict_err(10, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(parsed.cube.extra, Vec::<(String, String)>::new());
    let src = format!("{BASE}  FOO 1\n");
    warns_then_errors(
        &src,
        &[warn(10, 3, WarningKind::KeywordAfterData)],
        strict_err(10, 3, WarningKind::KeywordAfterData),
    );
}

#[test]
fn keyword_after_data_once() {
    let src = format!("{BASE}FOO 1\nBAR 2\nDOMAIN_MIN 0 0 0\n");
    let parsed = lenient(&src).expect("accepted");
    assert_eq!(
        parsed.warnings,
        [warn(10, 1, WarningKind::KeywordAfterData)]
    );
}

#[test]
fn keyword_between_rows() {
    // Mid-table counts as after data too.
    let src = "LUT_3D_SIZE 2\n0 0 0\nFOO 1\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    let parsed = warns_then_errors(
        src,
        &[warn(3, 1, WarningKind::KeywordAfterData)],
        strict_err(3, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(d3(&parsed).table().len(), 8);
}

// ---------------------------------------------------------------- order

#[test]
fn errors_in_file_order() {
    let src =
        "LUT_3D_SIZE 2\nLUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\r\n1 1 1\n";
    both_err(src, err(2, 1, ParseErrorKind::RepeatedKeyword));
    // The same file without the repeat: only strict mode reports line 9.
    let fixed = src.replacen("LUT_3D_SIZE 2\n", "", 1);
    assert!(lenient(&fixed).is_ok());
    assert_eq!(strict(&fixed), Err(strict_err(8, 6, WarningKind::Crlf)));
}

#[test]
fn warnings_in_order_first_seen() {
    let src = "\u{feff}# a\r\nLUT_3D_SIZE 2\nFOO 1\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\nBAR\n";
    let parsed = lenient(src).expect("accepted");
    assert_eq!(
        parsed.warnings,
        [
            warn(1, 1, WarningKind::Bom),
            warn(1, 4, WarningKind::Crlf),
            warn(3, 1, WarningKind::UnknownKeyword),
            warn(12, 1, WarningKind::KeywordAfterData),
        ]
    );
}

// ---------------------------------------------------------------- rework 1 (verify round 1)

#[test]
fn repeat_title_before_value() {
    // The repeat is checked before the value's quoting, in both modes.
    both_err(
        &file("TITLE \"a\"\nTITLE b\nLUT_3D_SIZE 2\n"),
        err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
}

#[test]
fn domain_checked_at_first_data_row() {
    // The domain is decided when the header ends, before a bad value later in the data.
    both_err(
        "LUT_3D_SIZE 2\nDOMAIN_MIN 0 1 0\nDOMAIN_MAX 1 0 1\nnan 0 0\n",
        err(3, 14, inverted(1)),
    );
}

#[test]
fn keyword_after_data_value_ignored() {
    let src = format!("{BASE}LUT_3D_SIZE 999\n");
    let parsed = warns_then_errors(
        &src,
        &[warn(10, 1, WarningKind::KeywordAfterData)],
        strict_err(10, 1, WarningKind::KeywordAfterData),
    );
    assert_eq!(d3(&parsed).size(), 2);
}

#[test]
fn scanner_and_reader_rules_run_line_by_line() {
    // Line 2's reader warning comes before line 3's scanner warning.
    let src = file("LUT_3D_SIZE 2\nFOO 1\n# caf\u{e9}\n");
    let parsed = lenient(&src).expect("accepted");
    assert_eq!(
        parsed.warnings,
        [
            warn(2, 1, WarningKind::UnknownKeyword),
            warn(3, 6, WarningKind::NonAsciiText)
        ]
    );
    // The reader's error on line 2 comes before the scanner's error on line 3.
    let src = b"LUT_3D_SIZE 2\nLUT_3D_SIZE 2\n0 0 \xC3\xA9\n";
    for strict in [false, true] {
        assert_eq!(
            parse(src, &opts(strict)),
            Err(err(2, 1, ParseErrorKind::RepeatedKeyword))
        );
    }
}
