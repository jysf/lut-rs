//! The `parse` properties P1 to P6 (SPEC-010), run over the tier-1 corpus and over generated
//! files. The check and the generator are the fuzz crate's own source files, brought in by
//! path, so what the fuzzer asserts is what runs here on stable, on the MSRV toolchain and
//! under wasmtime (DEC-012). The file reads no files at run time: the corpus is embedded.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    reason = "test code over small, fixed-size inputs"
)]

#[allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    dead_code,
    reason = "shared with the fuzz crate; test tooling, not library code"
)]
#[path = "../fuzz/src/check.rs"]
mod check;

#[allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    dead_code,
    reason = "shared with the fuzz crate; test tooling, not library code"
)]
#[path = "../fuzz/src/generate.rs"]
mod generate;

use check::{
    check, check_modes, check_parsed, check_position, check_results, check_same, line_lengths,
    same_cube_bits, set_test_parse,
};
use generate::{choice_names, generate, generate_counted};
use lut_rs::{
    Body, Cube, Dialect, Domain, Lut1d, ParseErrorKind, ParseOptions, VideoRange, Warning,
    WarningKind, parse,
};
use std::collections::{BTreeMap, BTreeSet};

macro_rules! tier1 {
    ($($name:literal),* $(,)?) => {
        vec![$(($name, &include_bytes!(concat!("corpus/tier1/", $name))[..])),*]
    };
}

/// Every committed tier-1 file, embedded.
fn tier1() -> Vec<(&'static str, &'static [u8])> {
    tier1![
        "blank_lines.cube",
        "bom.cube",
        "comment_indented.cube",
        "comment_indented_tab.cube",
        "comment_invalid_utf8.cube",
        "comment_mentions_lut_rs.cube",
        "comment_non_ascii.cube",
        "comment_trailing.cube",
        "comments.cube",
        "crlf.cube",
        "domain_and_range.cube",
        "domain_and_shaper.cube",
        "domain_min_eq_max.cube",
        "domain_min_ge_max.cube",
        "domain_only.cube",
        "encoding_after_data.cube",
        "encoding_duplicate.cube",
        "encoding_malformed.cube",
        "encoding_unknown_side.cube",
        "encoding_valid.cube",
        "encoding_version.cube",
        "gamma2_17.cube",
        "identity_17.cube",
        "identity_1d_17.cube",
        "identity_1d_2.cube",
        "identity_2.cube",
        "identity_33.cube",
        "input_range_1d.cube",
        "input_range_inverted.cube",
        "input_range_only.cube",
        "input_range_unused.cube",
        "invert_17.cube",
        "keyword_after_data.cube",
        "keyword_case.cube",
        "keyword_repeated.cube",
        "keyword_unknown.cube",
        "lone_cr.cube",
        "long_line.cube",
        "long_line_250.cube",
        "no_trailing_newline.cube",
        "non_ascii.cube",
        "number_1e37.cube",
        "number_hex.cube",
        "number_inf.cube",
        "number_leading_dot.cube",
        "number_leading_zeros.cube",
        "number_nan.cube",
        "number_negative_zero.cube",
        "number_plus_sign.cube",
        "number_too_large.cube",
        "number_trailing_dot.cube",
        "out_of_range.cube",
        "rows_1d_wrong.cube",
        "rows_extra.cube",
        "rows_shaper_short.cube",
        "rows_short.cube",
        "saturation_half_17.cube",
        "shaper_3d.cube",
        "shaper_3d_reversed.cube",
        "shaper_ranges.cube",
        "size_1.cube",
        "size_1d_65537.cube",
        "size_257.cube",
        "size_huge.cube",
        "swap_rb_17.cube",
        "title_quoted.cube",
        "title_unquoted.cube",
        "video_range.cube",
        "whitespace_padding.cube",
    ]
}

const MANIFEST: &str = include_str!("corpus/tier1/MANIFEST.tsv");

fn opts(strict: bool) -> ParseOptions {
    ParseOptions {
        strict,
        ..ParseOptions::default()
    }
}

fn file(name: &str) -> &'static [u8] {
    for (n, bytes) in tier1() {
        if n == name {
            return bytes;
        }
    }
    panic!("no tier-1 file named {name}");
}

#[test]
fn corpus_satisfies_properties() {
    let files = tier1();
    let listed: BTreeSet<&str> = MANIFEST
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("file\t"))
        .filter_map(|l| l.split('\t').next())
        .collect();
    let embedded: BTreeSet<&str> = files.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        listed, embedded,
        "the embedded list must match the manifest"
    );
    assert_eq!(files.len(), 69);
    for (name, bytes) in files {
        let outcome = std::panic::catch_unwind(|| check(bytes));
        assert!(outcome.is_ok(), "properties failed on {name}");
    }
}

/// A fixed xorshift stream: 512 bytes per seed, the same on every run and every target.
fn seed_bytes(seed: u64) -> Vec<u8> {
    let mut x = (seed + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut out = Vec::with_capacity(512);
    for _ in 0..512 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push(u8::try_from((x >> 32) & 0xFF).unwrap_or(0));
    }
    out
}

#[test]
fn generated_files_satisfy_properties() {
    for i in 0..2000_u64 {
        let bytes = seed_bytes(i);
        let generated = generate(&bytes);
        let outcome = std::panic::catch_unwind(|| check(&generated));
        assert!(
            outcome.is_ok(),
            "properties failed on seed {i}: {generated:?}"
        );
    }
}

#[test]
fn generator_is_deterministic_and_empty_input_is_empty() {
    assert_eq!(generate(&[]), Vec::<u8>::new());
    for i in 0..50_u64 {
        let bytes = seed_bytes(i);
        assert_eq!(generate(&bytes), generate(&bytes));
    }
}

#[test]
fn generator_reaches_every_choice() {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for i in 0..2000_u64 {
        let _ = generate_counted(&seed_bytes(i), &mut counts);
    }
    let names = choice_names();
    let known: BTreeSet<&String> = names.iter().collect();
    for name in counts.keys() {
        assert!(known.contains(name), "counted choice {name} is not listed");
    }
    let missing: Vec<&String> = names
        .iter()
        .filter(|n| counts.get(*n).copied().unwrap_or(0) == 0)
        .collect();
    assert!(missing.is_empty(), "choices never taken: {missing:?}");
}

/// The generator reaches the deep paths: a row count tied to the declared size gives files
/// that parse, for every body, and not a stream of `RowCount` errors.
#[test]
fn generator_reaches_the_deep_paths() {
    let mut lenient_ok = 0_u32;
    let mut strict_ok = 0_u32;
    let (mut d1, mut d3, mut shaped, mut resolve) = (0_u32, 0_u32, 0_u32, 0_u32);
    let mut row_count_errors = 0_u32;
    for i in 0..2000_u64 {
        let generated = generate(&seed_bytes(i));
        match parse(&generated, &opts(false)) {
            Ok(parsed) => {
                lenient_ok += 1;
                match parsed.cube.body {
                    Body::D1(_) => d1 += 1,
                    Body::D3(_) => d3 += 1,
                    Body::Shaped { .. } => shaped += 1,
                }
                if parsed.cube.dialect == Dialect::Resolve {
                    resolve += 1;
                }
            }
            Err(e) => {
                if matches!(e.kind, ParseErrorKind::RowCount { .. }) {
                    row_count_errors += 1;
                }
            }
        }
        if parse(&generated, &opts(true)).is_ok() {
            strict_ok += 1;
        }
    }
    assert!(lenient_ok >= 200, "lenient ok: {lenient_ok}");
    assert!(strict_ok >= 50, "strict ok: {strict_ok}");
    assert!(d1 >= 20 && d3 >= 20 && shaped >= 5, "{d1} {d3} {shaped}");
    assert!(resolve >= 5, "resolve: {resolve}");
    assert!(
        row_count_errors < 1000,
        "row count errors: {row_count_errors}"
    );
}

#[test]
fn position_check_rejects_wrong_positions() {
    // Three lines of length 2, 3 and 1.
    let src = b"ab\ncde\nf\n";
    assert_eq!(line_lengths(src), vec![2, 3, 1]);
    for (line, column) in [(0, 1), (1, 0), (5, 1), (2, 5), (4, 2)] {
        assert!(
            check_position(src, line, column).is_err(),
            "({line}, {column}) must be rejected"
        );
    }
    for (line, column) in [(4, 1), (1, 3), (2, 4), (3, 2), (1, 1)] {
        assert_eq!(
            check_position(src, line, column),
            Ok(()),
            "({line}, {column}) must be accepted"
        );
    }
    // A byte order mark is not counted in line 1's columns.
    let bom = b"\xEF\xBB\xBFab\ncde\nf\n";
    assert_eq!(line_lengths(bom), vec![2, 3, 1]);
    assert_eq!(check_position(bom, 1, 3), Ok(()));
    assert!(check_position(bom, 1, 6).is_err());
    // A BOM alone is no line, so only line 1, column 1 is inside it.
    assert_eq!(line_lengths(b"\xEF\xBB\xBF"), Vec::<usize>::new());
    assert_eq!(check_position(b"\xEF\xBB\xBF", 1, 1), Ok(()));
    assert!(check_position(b"\xEF\xBB\xBF", 1, 2).is_err());
    assert!(check_position(b"\xEF\xBB\xBF", 2, 1).is_err());
    // An empty input has no lines.
    assert_eq!(line_lengths(b""), Vec::<usize>::new());
    assert_eq!(check_position(b"", 1, 1), Ok(()));
    assert!(check_position(b"", 2, 1).is_err());
    assert!(check_position(b"", 1, 2).is_err());
}

#[test]
fn position_check_counts_lines_as_the_scanner_does() {
    // A lone CR ends a line, a CRLF is one terminator, a last line needs none.
    assert_eq!(line_lengths(b"a\rbc\rd"), vec![1, 2, 1]);
    assert_eq!(line_lengths(b"a\r\nbc\r\nd"), vec![1, 2, 1]);
    assert_eq!(line_lengths(b"a\r\rb"), vec![1, 0, 1]);
    assert_eq!(line_lengths(b"a\n\nb\n"), vec![1, 0, 1]);
    assert_eq!(line_lengths(b"\n"), vec![0]);
    assert_eq!(line_lengths(b"abc"), vec![3]);
    // The last line has no terminator: its column can reach len + 1, and no later line
    // exists except the "n + 1" position.
    assert_eq!(check_position(b"a\rbc\rd", 3, 2), Ok(()));
    assert!(check_position(b"a\rbc\rd", 3, 3).is_err());
    assert_eq!(check_position(b"a\rbc\rd", 4, 1), Ok(()));
    assert!(check_position(b"a\rbc\rd", 5, 1).is_err());
    // A CR is not LF-only: the second line of a lone-CR file is line 2.
    assert_eq!(check_position(b"a\rbc", 2, 3), Ok(()));
    // The BOM bytes elsewhere are ordinary bytes.
    assert_eq!(line_lengths(b"a\xEF\xBB\xBF"), vec![4]);
    assert_eq!(line_lengths(b"\xEF\xBB\xBF\xEF\xBB\xBF"), vec![3]);
}

#[test]
fn positions_the_reader_reports_pass_the_check() {
    // The reader's own boundary positions: 251 on a long line, just past the end of a final
    // unterminated line, and the end-of-input position.
    let mut long = b"# ".to_vec();
    long.extend(std::iter::repeat_n(b'x', 260));
    long.extend_from_slice(b"\nLUT_3D_SIZE 2\n");
    for strict in [false, true] {
        match parse(&long, &opts(strict)) {
            Ok(parsed) => {
                for w in &parsed.warnings {
                    assert_eq!(check_position(&long, w.line, w.column), Ok(()), "{w:?}");
                }
            }
            Err(e) => assert_eq!(check_position(&long, e.line, e.column), Ok(()), "{e:?}"),
        }
    }
    check(&long);
    check(b"TITLE \"x\"");
    check(b"TITLE \"x\"\n");
    check(b"");
    check(b"\xEF\xBB\xBF");
}

fn cube_1d(table: [[f32; 3]; 2]) -> Cube {
    let lut = Lut1d::from_table(2, Domain::UNIT, Box::new(table)).expect("a valid 2-point table");
    Cube::new(Body::D1(lut))
}

#[test]
fn strict_ok_implies_lenient_same_cube() {
    // A negative zero: strict and lenient both accept, silently.
    let name = "number_negative_zero.cube";
    let strict = parse(file(name), &opts(true)).expect("strict accepts");
    let lenient = parse(file(name), &opts(false)).expect("lenient accepts");
    assert_eq!(strict.warnings, vec![]);
    assert_eq!(lenient.warnings, vec![]);
    assert_eq!(same_cube_bits(&strict.cube, &lenient.cube), Ok(()));
    check(file(name));
    // Blank lines: strict warns, lenient is silent.
    let name = "blank_lines.cube";
    let strict = parse(file(name), &opts(true)).expect("strict accepts");
    let lenient = parse(file(name), &opts(false)).expect("lenient accepts");
    assert_eq!(
        strict.warnings,
        vec![Warning {
            line: 2,
            column: 1,
            kind: WarningKind::BlankLine
        }]
    );
    assert_eq!(lenient.warnings, vec![]);
    assert_eq!(same_cube_bits(&strict.cube, &lenient.cube), Ok(()));
    check(file(name));
}

#[test]
fn cube_comparison_is_bitwise_and_covers_every_field() {
    let zero = [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0]];
    let neg = [[-0.0, 0.0, 0.0], [1.0, 1.0, 1.0]];
    assert_eq!(same_cube_bits(&cube_1d(zero), &cube_1d(zero)), Ok(()));
    // -0.0 == 0.0 as floats; the comparison must still tell them apart.
    assert_eq!(-0.0_f32, 0.0_f32);
    assert!(same_cube_bits(&cube_1d(zero), &cube_1d(neg)).is_err());
    // Every non-table field.
    let base = cube_1d(zero);
    let mut c = base.clone();
    c.title = Some("t".to_string());
    assert!(same_cube_bits(&base, &c).is_err());
    let mut c = base.clone();
    c.comments.push("c".to_string());
    assert!(same_cube_bits(&base, &c).is_err());
    let mut c = base.clone();
    c.extra.push(("K".to_string(), "v".to_string()));
    assert!(same_cube_bits(&base, &c).is_err());
    let mut c = base.clone();
    c.dialect = Dialect::Resolve;
    assert!(same_cube_bits(&base, &c).is_err());
    let mut c = base.clone();
    c.video_range = VideoRange {
        input: true,
        output: false,
    };
    assert!(same_cube_bits(&base, &c).is_err());
    // The domain, bit for bit.
    let wide = Domain::new([-0.0, 0.0, 0.0], [1.0, 1.0, 1.0]).expect("domain");
    let lut = Lut1d::from_table(2, wide, Box::new(zero)).expect("table");
    assert!(same_cube_bits(&base, &Cube::new(Body::D1(lut))).is_err());
    // A different body.
    let d3 = lut_rs::Lut3d::identity(2).expect("identity");
    assert!(same_cube_bits(&base, &Cube::new(Body::D3(d3))).is_err());
}

#[test]
fn lenient_error_implies_strict_error_not_conversely() {
    // `+5` in a row: lenient accepts it, strict refuses it. The converse direction is false,
    // and the check accepts it.
    let src = b"LUT_3D_SIZE 2\n+5 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    assert!(parse(src, &opts(false)).is_ok());
    let err = parse(src, &opts(true)).expect_err("strict refuses +5");
    assert_eq!((err.line, err.column), (2, 1));
    check(src);
    // And a lenient error is a strict error.
    let bad = b"LUT_3D_SIZE 2\nnan 0 0\n";
    let lenient = parse(bad, &opts(false)).expect_err("lenient refuses nan");
    let strict = parse(bad, &opts(true)).expect_err("strict refuses nan");
    assert_eq!(lenient, strict);
    check(bad);
}

fn parsed_of(src: &[u8], strict: bool) -> lut_rs::Parsed {
    parse(src, &opts(strict)).expect("the input parses")
}

const SMALL: &[u8] = b"LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";

/// The pure parts of the check refuse a result the parser never gives, so a checker that is
/// too loose is caught without a parser fault (P2, P3, P4, P5, P6).
#[test]
fn the_check_refuses_results_the_parser_never_gives() {
    let ok = Ok(parsed_of(SMALL, false));
    assert_eq!(check_modes(&ok, &Ok(parsed_of(SMALL, true))), Ok(()));
    // P2: strict accepts, lenient accepts with a warning.
    let mut warned = parsed_of(SMALL, false);
    warned.warnings.push(Warning {
        line: 1,
        column: 1,
        kind: WarningKind::Crlf,
    });
    assert!(check_modes(&Ok(warned), &Ok(parsed_of(SMALL, true))).is_err());
    // P2: strict accepts, lenient refuses.
    let refusal = parse(b"", &opts(false));
    assert!(refusal.is_err());
    assert!(check_modes(&refusal, &Ok(parsed_of(SMALL, true))).is_err());
    // P2: the cubes differ in a field other than the table.
    let mut titled = parsed_of(SMALL, false);
    titled.cube.title = Some("t".to_string());
    assert!(check_modes(&Ok(titled), &Ok(parsed_of(SMALL, true))).is_err());
    // P2 corollary: a strict warning that is not a blank line.
    let mut crlf = parsed_of(SMALL, true);
    crlf.warnings.push(Warning {
        line: 1,
        column: 1,
        kind: WarningKind::Crlf,
    });
    assert!(check_modes(&ok, &Ok(crlf)).is_err());
    // P2 corollary: a blank-line warning in strict mode is fine.
    let blank = parse(file("blank_lines.cube"), &opts(true));
    assert_eq!(
        check_modes(&parse(file("blank_lines.cube"), &opts(false)), &blank),
        Ok(())
    );
    // P3: lenient refuses, strict accepts. The other direction is allowed.
    assert!(check_modes(&refusal, &Ok(parsed_of(SMALL, true))).is_err());
    let plus = b"LUT_3D_SIZE 2\n+5 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    assert_eq!(
        check_modes(&parse(plus, &opts(false)), &parse(plus, &opts(true))),
        Ok(())
    );
    // P4: two warnings of one kind.
    let mut twice = parsed_of(file("blank_lines.cube"), true);
    let first = twice.warnings[0].clone();
    twice.warnings.push(first);
    assert!(check_parsed(file("blank_lines.cube"), &twice).is_err());
    // P1 on a warning: outside the input.
    let mut outside = parsed_of(SMALL, false);
    outside.warnings.push(Warning {
        line: 99,
        column: 1,
        kind: WarningKind::Crlf,
    });
    assert!(check_parsed(SMALL, &outside).is_err());
    // P5: a shaped body that is not Resolve, and an Adobe file with video-range flags.
    let mut shaper = parsed_of(file("shaper_3d.cube"), false);
    assert_eq!(check_parsed(file("shaper_3d.cube"), &shaper), Ok(()));
    shaper.cube.dialect = Dialect::Adobe;
    assert!(check_parsed(file("shaper_3d.cube"), &shaper).is_err());
    let mut flags = parsed_of(SMALL, false);
    flags.cube.video_range = VideoRange {
        input: false,
        output: true,
    };
    assert!(check_parsed(SMALL, &flags).is_err());
    // P6: two different results are not the same.
    assert_eq!(check_same(&ok, &Ok(parsed_of(SMALL, false))), Ok(()));
    assert!(check_same(&ok, &refusal).is_err());
    assert!(check_same(&ok, &Ok(parsed_of(file("identity_1d_2.cube"), false))).is_err());
}

// ---- the decision, end to end (rework 1)

type Outcome = Result<lut_rs::Parsed, lut_rs::ParseError>;

fn outcomes(src: &[u8]) -> (Outcome, Outcome) {
    (parse(src, &opts(false)), parse(src, &opts(true)))
}

fn bad_position(line: u32, column: u32) -> Outcome {
    Err(lut_rs::ParseError {
        line,
        column,
        kind: ParseErrorKind::NonAscii,
    })
}

fn decide(
    src: &[u8],
    lenient: &Outcome,
    strict: &Outcome,
    again: (&Outcome, &Outcome),
) -> Result<(), String> {
    check_results(src, lenient, strict, again.0, again.1)
}

#[test]
fn check_results_accepts_a_valid_pair() {
    for src in [
        SMALL,
        file("blank_lines.cube"),
        file("crlf.cube"),
        b"",
        b"LUT_3D_SIZE 2\n",
    ] {
        let (lenient, strict) = outcomes(src);
        assert_eq!(decide(src, &lenient, &strict, (&lenient, &strict)), Ok(()));
    }
}

#[test]
fn check_results_applies_p1_to_an_error_in_either_mode() {
    let src = b"ab\n";
    let inside = bad_position(1, 1);
    let outside = bad_position(1, 99);
    // The lenient error is outside the input.
    let message = decide(src, &outside, &inside, (&outside, &inside)).expect_err("P1 fails");
    assert!(
        message.starts_with("lenient: position (1, 99)"),
        "{message}"
    );
    // The strict error is outside the input, the lenient one is inside.
    let message = decide(src, &inside, &outside, (&inside, &outside)).expect_err("P1 fails");
    assert!(message.starts_with("strict: position (1, 99)"), "{message}");
    // Line 0, and a line beyond n + 1.
    let zero = bad_position(0, 1);
    assert!(decide(src, &zero, &inside, (&zero, &inside)).is_err());
    let far = bad_position(3, 1);
    assert!(decide(src, &inside, &far, (&inside, &far)).is_err());
    // Both inside: fine.
    assert_eq!(decide(src, &inside, &inside, (&inside, &inside)), Ok(()));
}

#[test]
fn check_results_applies_p6_to_each_mode() {
    let (lenient, strict) = outcomes(SMALL);
    let other = outcomes(file("identity_1d_2.cube")).0;
    let message = decide(SMALL, &lenient, &strict, (&other, &strict)).expect_err("P6 fails");
    assert!(
        message.starts_with("lenient: parsing the same bytes twice"),
        "{message}"
    );
    let message = decide(SMALL, &lenient, &strict, (&lenient, &other)).expect_err("P6 fails");
    assert!(
        message.starts_with("strict: parsing the same bytes twice"),
        "{message}"
    );
    // An error that differs from the first one is also a difference.
    let err_a = bad_position(1, 1);
    let err_b = bad_position(1, 2);
    assert!(decide(b"ab\n", &err_a, &err_a, (&err_b, &err_a)).is_err());
}

#[test]
fn check_results_applies_p2_and_p3() {
    let (lenient, strict) = outcomes(SMALL);
    let refusal = bad_position(1, 1);
    // Strict accepts, lenient refuses: P2 (and P3's contrapositive).
    assert!(decide(SMALL, &refusal, &strict, (&refusal, &strict)).is_err());
    // Lenient accepts, strict refuses: allowed.
    assert_eq!(
        decide(SMALL, &lenient, &refusal, (&lenient, &refusal)),
        Ok(())
    );
}

fn violating_parse(_src: &[u8], _strict: bool) -> Outcome {
    bad_position(99, 1)
}

fn nondeterministic_parse(_src: &[u8], _strict: bool) -> Outcome {
    use std::sync::atomic::{AtomicU32, Ordering};
    // A different (valid) column on every call, so no two parses agree.
    static CALLS: AtomicU32 = AtomicU32::new(0);
    bad_position(1, CALLS.fetch_add(1, Ordering::Relaxed) % 3 + 1)
}

#[test]
#[should_panic(expected = "property failed: lenient: position (99, 1)")]
fn check_panics_on_a_p1_violation() {
    set_test_parse(Some(violating_parse));
    check(b"ab\n");
}

#[test]
#[should_panic(expected = "parsing the same bytes twice")]
fn check_panics_on_a_p6_violation() {
    set_test_parse(Some(nondeterministic_parse));
    check(b"ab\n");
}

#[test]
fn check_does_not_panic_without_a_violation() {
    set_test_parse(None);
    check(SMALL);
    check(b"");
}

// ---- the bitwise comparison covers every table and domain

fn table3(first: [f32; 3]) -> Box<[[f32; 3]]> {
    let mut rows = vec![[0.0_f32; 3]; 8];
    rows[0] = first;
    rows.into_boxed_slice()
}

fn lut3(first: [f32; 3], domain: Domain) -> lut_rs::Lut3d {
    lut_rs::Lut3d::from_table(2, domain, table3(first)).expect("a valid 2-point table")
}

fn d3(first: [f32; 3], domain: Domain) -> Cube {
    Cube::new(Body::D3(lut3(first, domain)))
}

fn d1(first: [f32; 3], domain: Domain) -> Lut1d {
    Lut1d::from_table(2, domain, Box::new([first, [1.0, 1.0, 1.0]])).expect("a valid table")
}

fn shaped(shaper: Lut1d, lut: lut_rs::Lut3d) -> Cube {
    let mut cube = Cube::new(Body::Shaped { shaper, lut });
    cube.dialect = Dialect::Resolve;
    cube
}

#[test]
fn bitwise_comparison_covers_3d_and_shaped_bodies() {
    let zero = [0.0_f32; 3];
    let neg = [-0.0_f32, 0.0, 0.0];
    let unit = Domain::UNIT;
    let wide = Domain::new([-0.0, 0.0, 0.0], [1.0, 1.0, 1.0]).expect("domain");
    let other = Domain::new([0.0, 0.0, 0.0], [1.0, 1.0, 2.0]).expect("domain");

    // 3D: the same, a differing table bit (-0.0 against 0.0), a differing domain bit, a value.
    assert_eq!(same_cube_bits(&d3(zero, unit), &d3(zero, unit)), Ok(()));
    assert!(same_cube_bits(&d3(zero, unit), &d3(neg, unit)).is_err());
    assert!(same_cube_bits(&d3(zero, unit), &d3(zero, wide)).is_err());
    assert!(same_cube_bits(&d3(zero, unit), &d3(zero, other)).is_err());
    assert!(same_cube_bits(&d3(zero, unit), &d3([0.5, 0.0, 0.0], unit)).is_err());
    // 3D: a size difference.
    let size3 = Cube::new(Body::D3(lut_rs::Lut3d::identity(3).expect("identity")));
    let size2 = Cube::new(Body::D3(lut_rs::Lut3d::identity(2).expect("identity")));
    assert!(same_cube_bits(&size2, &size3).is_err());

    // Shaped: the same, then each part in turn.
    let base = || shaped(d1(zero, unit), lut3(zero, unit));
    assert_eq!(same_cube_bits(&base(), &base()), Ok(()));
    assert!(same_cube_bits(&base(), &shaped(d1(neg, unit), lut3(zero, unit))).is_err());
    assert!(same_cube_bits(&base(), &shaped(d1(zero, wide), lut3(zero, unit))).is_err());
    assert!(same_cube_bits(&base(), &shaped(d1(zero, unit), lut3(neg, unit))).is_err());
    assert!(same_cube_bits(&base(), &shaped(d1(zero, unit), lut3(zero, wide))).is_err());
    assert!(same_cube_bits(&base(), &shaped(d1(zero, unit), lut3(zero, other))).is_err());
    let size3_lut = lut_rs::Lut3d::identity(3).expect("identity");
    assert!(same_cube_bits(&base(), &shaped(d1(zero, unit), size3_lut)).is_err());
    let shaper3 = Lut1d::identity(3).expect("identity");
    assert!(same_cube_bits(&base(), &shaped(shaper3, lut3(zero, unit))).is_err());

    // Different kinds of body.
    let one_d = Cube::new(Body::D1(d1(zero, unit)));
    assert!(same_cube_bits(&one_d, &d3(zero, unit)).is_err());
    assert!(same_cube_bits(&d3(zero, unit), &base()).is_err());
    assert!(same_cube_bits(&one_d, &base()).is_err());
}

#[test]
fn check_results_applies_p1_p4_and_p5_to_an_accepted_result() {
    let (lenient, strict) = outcomes(SMALL);
    let with = |edit: &dyn Fn(&mut lut_rs::Parsed)| -> Outcome {
        let mut parsed = lenient.clone().expect("the input parses");
        edit(&mut parsed);
        Ok(parsed)
    };
    let warning = |line: u32, kind: WarningKind| Warning {
        line,
        column: 1,
        kind,
    };
    // P1: a warning outside the input.
    let outside = with(&|p| p.warnings.push(warning(99, WarningKind::Crlf)));
    let message = decide(SMALL, &outside, &strict, (&outside, &strict)).expect_err("P1 fails");
    assert!(message.starts_with("lenient: warning"), "{message}");
    // P4: two warnings of one kind.
    let twice = with(&|p| {
        p.warnings.push(warning(1, WarningKind::Crlf));
        p.warnings.push(warning(2, WarningKind::Crlf));
    });
    assert!(decide(SMALL, &twice, &strict, (&twice, &strict)).is_err());
    // P5: a shaped body that is not Resolve.
    let shaper = parse(file("shaper_3d.cube"), &opts(false));
    let mut broken = shaper.expect("the input parses");
    broken.cube.dialect = Dialect::Adobe;
    let broken = Ok(broken);
    assert!(decide(file("shaper_3d.cube"), &broken, &broken, (&broken, &broken)).is_err());
}

/// A table that is a prefix of another (all zeros, sizes 2 and 3) differs in size and in
/// length only, so each of the two comparisons has to report it.
#[test]
fn bitwise_comparison_tells_a_prefix_table_from_the_longer_one() {
    let unit = Domain::UNIT;
    let zeros_1d = |size: u32| {
        let rows = vec![[0.0_f32; 3]; usize::try_from(size).expect("small")];
        Lut1d::from_table(size, unit, rows.into_boxed_slice()).expect("a valid table")
    };
    let zeros_3d = |size: u16| {
        let n = usize::from(size);
        let rows = vec![[0.0_f32; 3]; n * n * n];
        lut_rs::Lut3d::from_table(size, unit, rows.into_boxed_slice()).expect("a valid table")
    };
    let d1 = |size| Cube::new(Body::D1(zeros_1d(size)));
    assert!(same_cube_bits(&d1(2), &d1(3)).is_err());
    let d3 = |size| Cube::new(Body::D3(zeros_3d(size)));
    assert!(same_cube_bits(&d3(2), &d3(3)).is_err());
    let shaped = |shaper, lut| shaped(zeros_1d(shaper), zeros_3d(lut));
    assert!(same_cube_bits(&shaped(2, 2), &shaped(3, 2)).is_err());
    assert!(same_cube_bits(&shaped(2, 2), &shaped(2, 3)).is_err());
    assert_eq!(same_cube_bits(&shaped(2, 3), &shaped(2, 3)), Ok(()));
}

// ── The writer properties W1 to W4 (SPEC-011) ───────────────────────────────────────────────

use check::{check_write, check_write_results, explain_refusal};
use generate::{cube_choice_names, generate_cube, generate_cube_counted};
use lut_rs::{Lut3d, Precision, TextError, TextField, WriteError, WriteOptions, write};

fn read_opts(strict: bool) -> ParseOptions {
    ParseOptions {
        strict,
        max_3d_size: 256,
        max_1d_size: 65_536,
    }
}

#[test]
fn write_properties_on_generated_files() {
    let (mut parsed, mut accepted) = (0_u32, 0_u32);
    for i in 0..2000_u64 {
        let generated = generate(&seed_bytes(i));
        let Ok(ok) = parse(&generated, &read_opts(false)) else {
            continue;
        };
        parsed += 1;
        let cube = ok.cube;
        for precision in [Precision::RoundTrip, Precision::Fixed(6)] {
            let outcome = std::panic::catch_unwind(|| check_write(&cube, cube.dialect, precision));
            assert!(
                outcome.is_ok(),
                "write properties failed on seed {i}: {generated:?}"
            );
        }
        if write(
            &cube,
            &WriteOptions {
                dialect: cube.dialect,
                precision: Precision::RoundTrip,
            },
        )
        .is_ok()
        {
            accepted += 1;
        }
    }
    assert!(parsed >= 200, "files that parsed: {parsed}");
    assert!(accepted >= 150, "files that were written: {accepted}");
}

#[test]
fn write_properties_on_generated_cubes() {
    let (mut accepted, mut refused) = (0_u32, 0_u32);
    let mut reasons: BTreeSet<String> = BTreeSet::new();
    for i in 0..2000_u64 {
        let (cube, o) = generate_cube(&seed_bytes(i));
        let outcome = std::panic::catch_unwind(|| check_write(&cube, o.dialect, o.precision));
        assert!(
            outcome.is_ok(),
            "write properties failed on seed {i}: {cube:?} {o:?}"
        );
        match write(&cube, &o) {
            Ok(_) => accepted += 1,
            Err(e) => {
                refused += 1;
                let name = format!("{e:?}");
                reasons.insert(name.split([' ', '{', '(']).next().unwrap_or("").to_string());
            }
        }
    }
    assert!(accepted >= 300, "accepted: {accepted}");
    assert!(refused >= 300, "refused: {refused}");
    for kind in [
        "Precision",
        "ShaperNeedsResolve",
        "VideoRangeNeedsResolve",
        "Text",
        "PerChannelDomain",
        "DomainTooLarge",
        "ValueTooLarge",
    ] {
        assert!(
            reasons.contains(kind),
            "never refused with {kind}: {reasons:?}"
        );
    }
}

#[test]
fn cube_generator_reaches_every_choice() {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for i in 0..2000_u64 {
        let _ = generate_cube_counted(&seed_bytes(i), &mut counts);
    }
    let names = cube_choice_names();
    let known: BTreeSet<&String> = names.iter().collect();
    for name in counts.keys() {
        assert!(known.contains(name), "counted choice {name} is not listed");
    }
    let missing: Vec<&String> = names
        .iter()
        .filter(|n| counts.get(*n).copied().unwrap_or(0) == 0)
        .collect();
    assert!(missing.is_empty(), "choices never taken: {missing:?}");
}

#[test]
fn cube_generator_is_deterministic_and_small_for_short_input() {
    for i in 0..50_u64 {
        let bytes = seed_bytes(i);
        let (a, oa) = generate_cube(&bytes);
        let (b, ob) = generate_cube(&bytes);
        assert_eq!(oa, ob);
        same_cube_bits(&a, &b).unwrap();
    }
    // The empty input is the plainest cube: a 1D table, no text.
    let (cube, _) = generate_cube(&[]);
    assert!(cube.title.is_none() && cube.comments.is_empty() && cube.extra.is_empty());
}

fn identity_cube(dialect: lut_rs::Dialect) -> Cube {
    let mut cube = Cube::new(Body::D3(Lut3d::identity(2).unwrap()));
    cube.dialect = dialect;
    cube
}

/// The four decisions on synthetic results: each property fires on a result the writer never
/// gives, and a correct result is accepted.
#[test]
fn check_write_red() {
    let cube = identity_cube(Dialect::Adobe);
    let o = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::RoundTrip,
    };
    let good = write(&cube, &o);
    let text = good.clone().unwrap();
    let lenient = parse(text.as_bytes(), &read_opts(false));
    let strict = parse(text.as_bytes(), &read_opts(true));
    let decide =
        |first: &Result<String, WriteError>, second: &Result<String, WriteError>, text: &str| {
            let lenient = parse(text.as_bytes(), &read_opts(false));
            let strict = parse(text.as_bytes(), &read_opts(true));
            check_write_results(&cube, &o, first, second, Some(&lenient), Some(&strict))
        };

    // A correct result is accepted.
    check_write_results(&cube, &o, &good, &good, Some(&lenient), Some(&strict)).unwrap();

    // W4: the second write differs.
    let other = Ok(text.replace("1 1 1", "1 1 0"));
    let e = check_write_results(&cube, &o, &good, &other, Some(&lenient), Some(&strict));
    assert!(e.unwrap_err().starts_with("W4"));

    // W2: a refusal the spec does not predict, a wrong reason, and an acceptance it refuses.
    let wrong = Err(WriteError::Precision { decimals: 255 });
    let e = check_write_results(&cube, &o, &wrong, &wrong, None, None);
    assert!(e.unwrap_err().starts_with("W2"));
    let mut bad = identity_cube(Dialect::Adobe);
    bad.title = Some("a\"b".to_string());
    let right = Err(WriteError::Text {
        field: TextField::Title,
        reason: TextError::Quote,
    });
    check_write_results(&bad, &o, &right, &right, None, None).unwrap();
    let off = Err(WriteError::Text {
        field: TextField::Title,
        reason: TextError::LineBreak,
    });
    let e = check_write_results(&bad, &o, &off, &off, None, None);
    assert!(e.unwrap_err().starts_with("W2"));
    let e = check_write_results(&bad, &o, &good, &good, Some(&lenient), Some(&strict));
    assert!(e.unwrap_err().starts_with("W2"));

    // W1: the read-back differs, the text has a CR, lacks the final LF, or has a long line.
    let changed = text.replace("1 1 1\n", "1 1 0\n");
    let e = decide(&Ok(changed.clone()), &Ok(changed.clone()), &changed);
    assert!(e.unwrap_err().starts_with("W1"));
    let crlf = text.replace('\n', "\r\n");
    let e = decide(&Ok(crlf.clone()), &Ok(crlf.clone()), &crlf);
    assert!(e.unwrap_err().starts_with("W1"));
    let no_lf = text.trim_end_matches('\n').to_string();
    let e = decide(&Ok(no_lf.clone()), &Ok(no_lf.clone()), &no_lf);
    assert!(e.unwrap_err().starts_with("W1"));
    let long = format!("#{}\n{text}", "x".repeat(250));
    let e = decide(&Ok(long.clone()), &Ok(long.clone()), &long);
    assert!(e.unwrap_err().starts_with("W1"));
    // The reader refuses the text.
    let broken = text.replace("LUT_3D_SIZE 2", "LUT_3D_SIZE 3");
    let e = decide(&Ok(broken.clone()), &Ok(broken.clone()), &broken);
    assert!(e.unwrap_err().starts_with("W1"));
    // A warning the spec does not allow, and strict mode refusing a clean file.
    let lower = text.replace("LUT_3D_SIZE", "lut_3d_size");
    let e = decide(&Ok(lower.clone()), &Ok(lower.clone()), &lower);
    assert!(e.unwrap_err().starts_with("W1"));
    let blank = format!("\n{text}");
    let e = decide(&Ok(blank.clone()), &Ok(blank.clone()), &blank);
    assert!(e.unwrap_err().starts_with("W1"));
    // The read-back results are required for an accepted write.
    assert!(check_write_results(&cube, &o, &good, &good, None, None).is_err());

    // W3: a Fixed(6) read-back beyond the bound, and a changed non-value field.
    let fixed = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::Fixed(6),
    };
    let text6 = write(&cube, &fixed).unwrap();
    let first = Ok(text6.clone());
    let l = parse(text6.as_bytes(), &read_opts(false));
    let s = parse(text6.as_bytes(), &read_opts(true));
    check_write_results(&cube, &fixed, &first, &first, Some(&l), Some(&s)).unwrap();
    // 1e-6 off at Fixed(6), where the bound is 5e-7 plus an ulp: twice the bound, so a bound of 1e-6 or more would pass it.
    let off = text6.replace("1.000000 1.000000 1.000000", "1.000000 1.000000 1.000001");
    let l = parse(off.as_bytes(), &read_opts(false));
    let s = parse(off.as_bytes(), &read_opts(true));
    let e = check_write_results(&cube, &fixed, &first, &first, Some(&l), Some(&s));
    assert!(e.unwrap_err().starts_with("W3"));
    // Within the bound is fine: 1e-7 off at Fixed(6) is below 5e-7.
    let near = text6.replace("1.000000 1.000000 1.000000", "1.000000 1.000000 1.0000001");
    let l = parse(near.as_bytes(), &read_opts(false));
    let s = parse(near.as_bytes(), &read_opts(true));
    check_write_results(&cube, &fixed, &first, &first, Some(&l), Some(&s)).unwrap();
    let retitled = format!("TITLE \"x\"\n{text6}");
    let l = parse(retitled.as_bytes(), &read_opts(false));
    let s = parse(retitled.as_bytes(), &read_opts(true));
    let e = check_write_results(&cube, &fixed, &first, &first, Some(&l), Some(&s));
    assert!(e.unwrap_err().starts_with("W3"));
}

/// `explain_refusal` is the spec's table, checked here against hand-written cases so a copy of
/// the writer's code cannot stand in for it.
#[test]
fn explain_refusal_follows_the_spec_table() {
    let cube = identity_cube(Dialect::Adobe);
    let adobe = |p| WriteOptions {
        dialect: Dialect::Adobe,
        precision: p,
    };
    assert_eq!(explain_refusal(&cube, &adobe(Precision::RoundTrip)), None);
    assert_eq!(
        explain_refusal(&cube, &adobe(Precision::Fixed(10))),
        Some(WriteError::Precision { decimals: 10 })
    );
    let mut c = cube.clone();
    c.extra = vec![("FO\u{d6}".to_string(), String::new())];
    assert_eq!(
        explain_refusal(&c, &adobe(Precision::RoundTrip)),
        Some(WriteError::Text {
            field: TextField::ExtraKey { index: 0 },
            reason: TextError::NonAscii
        })
    );
    c.extra = vec![("INFO".to_string(), "a b".to_string())];
    assert_eq!(explain_refusal(&c, &adobe(Precision::RoundTrip)), None);
    c.extra = vec![("Infinity".to_string(), String::new())];
    assert_eq!(
        explain_refusal(&c, &adobe(Precision::RoundTrip)),
        Some(WriteError::Text {
            field: TextField::ExtraKey { index: 0 },
            reason: TextError::NotUnknownKeyword
        })
    );
}

/// Each W1 condition alone: the read-back results are the clean ones, so only the text's own
/// shape or the warnings can fire. (A real CR or a real long line also makes the reader warn,
/// which would hide a checker that skipped these tests.)
#[test]
fn check_write_red_each_condition_alone() {
    let cube = identity_cube(Dialect::Adobe);
    let o = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::RoundTrip,
    };
    let clean = write(&cube, &o).unwrap();
    let lenient = parse(clean.as_bytes(), &read_opts(false));
    let strict = parse(clean.as_bytes(), &read_opts(true));
    let message = |text: String| {
        let first = Ok(text);
        check_write_results(&cube, &o, &first, &first, Some(&lenient), Some(&strict)).unwrap_err()
    };
    assert_eq!(
        message(clean.replace('\n', "\r\n")),
        "W1: the text contains a CR"
    );
    assert_eq!(
        message(clean.trim_end_matches('\n').to_string()),
        "W1: the text does not end with LF"
    );
    assert_eq!(
        message(format!("#{}\n{clean}", "x".repeat(250))),
        "W1: a line is 251 bytes"
    );
    // A line of exactly 250 bytes is fine.
    let first = Ok(format!("#{}\n{clean}", "x".repeat(249)));
    check_write_results(&cube, &o, &first, &first, Some(&lenient), Some(&strict)).unwrap();

    // Warnings on a clean file, even of an allowed kind.
    let warned = |kind| {
        let mut l = parse(clean.as_bytes(), &read_opts(false)).unwrap();
        l.warnings.push(Warning {
            line: 1,
            column: 1,
            kind,
        });
        Ok(l)
    };
    let l = warned(WarningKind::NonAsciiText);
    let first = Ok(clean.clone());
    let e = check_write_results(&cube, &o, &first, &first, Some(&l), Some(&strict));
    assert!(e.unwrap_err().starts_with("W1: warnings on a clean file"));

    // With an extra line the reader warns `UnknownKeyword`, which is allowed; any other kind is not.
    let mut with_extra = identity_cube(Dialect::Adobe);
    with_extra.extra = vec![("FOO".to_string(), "a b".to_string())];
    let text = write(&with_extra, &o).unwrap();
    let first = Ok(text.clone());
    let l = parse(text.as_bytes(), &read_opts(false));
    let s = parse(text.as_bytes(), &read_opts(true));
    check_write_results(&with_extra, &o, &first, &first, Some(&l), Some(&s)).unwrap();
    let mut l = parse(text.as_bytes(), &read_opts(false)).unwrap();
    l.warnings.push(Warning {
        line: 1,
        column: 1,
        kind: WarningKind::BlankLine,
    });
    let l = Ok(l);
    let e = check_write_results(&with_extra, &o, &first, &first, Some(&l), Some(&s));
    assert!(e.unwrap_err().starts_with("W1: unexpected warning"));
}

// ---- SPEC-012: the encoding comment

/// What `check_modes` is given for one file in each mode.
fn both_modes(name: &str) -> (lut_rs::Parsed, lut_rs::Parsed) {
    (parsed_of(file(name), false), parsed_of(file(name), true))
}

fn encoding_warning(line: u32, column: u32) -> Warning {
    Warning {
        line,
        column,
        kind: WarningKind::EncodingComment,
    }
}

fn other_warning(kind: WarningKind) -> Warning {
    Warning {
        line: 1,
        column: 1,
        kind,
    }
}

/// P2 as amended: when strict accepts, lenient accepts, its warnings are all `EncodingComment`,
/// strict's are `BlankLine` or `EncodingComment`, the `EncodingComment` warnings are equal in
/// both modes (positions included) and the cubes are equal. Each synthetic violation is
/// rejected, in both directions, and each correct result is accepted.
#[test]
fn p2_allows_encoding_warnings_only() {
    let verdict =
        |l: &lut_rs::Parsed, s: &lut_rs::Parsed| check_modes(&Ok(l.clone()), &Ok(s.clone()));
    let differ = "the encoding warnings differ";

    // The real results: a malformed and a duplicate comment warn alike in both modes.
    for name in [
        "encoding_malformed.cube",
        "encoding_version.cube",
        "encoding_duplicate.cube",
        "encoding_valid.cube",
        "encoding_after_data.cube",
    ] {
        let (l, s) = both_modes(name);
        assert_eq!(verdict(&l, &s), Ok(()), "{name}");
        check(file(name));
    }
    let (l, _) = both_modes("encoding_malformed.cube");
    assert_eq!(l.warnings, vec![encoding_warning(2, 32)]);

    // Strict also warns about a blank line: allowed. In lenient mode it is not.
    let (mut l, mut s) = both_modes("encoding_malformed.cube");
    s.warnings.insert(0, other_warning(WarningKind::BlankLine));
    assert_eq!(verdict(&l, &s), Ok(()));
    l.warnings.insert(0, other_warning(WarningKind::BlankLine));
    assert!(
        verdict(&l, &s)
            .unwrap_err()
            .starts_with("strict accepts but lenient warns")
    );

    // A lenient `EncodingComment` that strict lacks, and the reverse.
    let (l, mut s) = both_modes("encoding_malformed.cube");
    s.warnings.clear();
    assert!(verdict(&l, &s).unwrap_err().starts_with(differ));
    let (mut l, s) = both_modes("encoding_malformed.cube");
    l.warnings.clear();
    assert!(verdict(&l, &s).unwrap_err().starts_with(differ));

    // An `EncodingComment` at different positions in the two modes: the line, then the column.
    let (l, mut s) = both_modes("encoding_malformed.cube");
    s.warnings = vec![encoding_warning(3, 32)];
    assert!(verdict(&l, &s).unwrap_err().starts_with(differ));
    s.warnings = vec![encoding_warning(2, 31)];
    assert!(verdict(&l, &s).unwrap_err().starts_with(differ));

    // A lenient `UnknownKeyword` alongside the `EncodingComment`, strict accepting.
    let (mut l, s) = both_modes("encoding_malformed.cube");
    l.warnings.push(other_warning(WarningKind::UnknownKeyword));
    assert!(
        verdict(&l, &s)
            .unwrap_err()
            .starts_with("strict accepts but lenient warns")
    );
    // The same warning on the strict side is refused by the corollary.
    let (l, mut s) = both_modes("encoding_malformed.cube");
    s.warnings.push(other_warning(WarningKind::UnknownKeyword));
    assert!(
        verdict(&l, &s)
            .unwrap_err()
            .starts_with("strict accepts with a warning that is not a blank line or the encoding")
    );

    // The cubes must be equal, `encoding` included.
    let (l, mut s) = both_modes("encoding_valid.cube");
    s.cube.encoding = lut_rs::Encoding::UNKNOWN;
    assert!(
        verdict(&l, &s)
            .unwrap_err()
            .starts_with("strict and lenient differ: encoding")
    );

    // P3 is unchanged: a lenient error with a strict acceptance is refused; the converse is fine.
    let (l, s) = both_modes("encoding_malformed.cube");
    let refusal = bad_position(1, 1);
    assert!(check_modes(&refusal, &Ok(s)).is_err());
    assert_eq!(check_modes(&Ok(l), &refusal), Ok(()));
}

#[test]
fn cube_comparison_covers_the_encoding() {
    let base = cube_1d([[0.0; 3], [1.0; 3]]);
    assert_eq!(same_cube_bits(&base, &base.clone()), Ok(()));
    let mut c = base.clone();
    c.encoding.output = lut_rs::Space::Log(lut_rs::LogCurve::AcesCct);
    assert!(
        same_cube_bits(&base, &c)
            .unwrap_err()
            .starts_with("encoding")
    );
    let mut c = base.clone();
    c.encoding.input = lut_rs::Space::Log(lut_rs::LogCurve::AcesCct);
    assert!(same_cube_bits(&base, &c).is_err());
}

#[test]
fn explain_refusal_knows_the_encoding_marker() {
    let adobe = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::RoundTrip,
    };
    let with = |comments: &[&str]| {
        let mut c = identity_cube(Dialect::Adobe);
        c.comments = comments.iter().map(ToString::to_string).collect();
        c
    };
    let marker = |index| {
        Some(WriteError::Text {
            field: TextField::Comment { index },
            reason: TextError::EncodingMarker,
        })
    };
    for comment in [
        " lut-rs v1: input=unknown output=unknown",
        " lut-rs v2",
        "\tlut-rs v",
        "lut-rs v1",
        " \t lut-rs vx",
    ] {
        assert_eq!(explain_refusal(&with(&[comment]), &adobe), marker(0));
        assert_eq!(explain_refusal(&with(&["ok", comment]), &adobe), marker(1));
    }
    for comment in [
        " lut-rs is x",
        "lut-rsv1",
        " LUT-RS v1",
        "x lut-rs v1",
        " lut-rs  v",
    ] {
        assert_eq!(
            explain_refusal(&with(&[comment]), &adobe),
            None,
            "{comment:?}"
        );
    }
    // A line break and a too-long line are checked first.
    assert_eq!(
        explain_refusal(&with(&[" lut-rs v\n"]), &adobe),
        Some(WriteError::Text {
            field: TextField::Comment { index: 0 },
            reason: TextError::LineBreak
        })
    );
    let long = format!(" lut-rs v{}", "x".repeat(260));
    assert_eq!(
        explain_refusal(&with(&[&long]), &adobe),
        Some(WriteError::Text {
            field: TextField::Comment { index: 0 },
            reason: TextError::TooLong {
                len: 1 + long.len()
            }
        })
    );
    // The checker rejects a write result that disagrees: an accepted marker comment, and a
    // refusal with another reason.
    let cube = with(&[" lut-rs v2"]);
    let accepted = Ok("# lut-rs v2\nLUT_3D_SIZE 2\n".to_string());
    let e = check_write_results(&cube, &adobe, &accepted, &accepted, None, None);
    assert!(e.unwrap_err().starts_with("W2"));
    let wrong = Err(WriteError::Text {
        field: TextField::Comment { index: 0 },
        reason: TextError::LineBreak,
    });
    let e = check_write_results(&cube, &adobe, &wrong, &wrong, None, None);
    assert!(e.unwrap_err().starts_with("W2"));
    let right = Err(marker(0).unwrap());
    check_write_results(&cube, &adobe, &right, &right, None, None).unwrap();
}

/// The W1 round trip covers the encoding: a read-back that drops it, or changes one side, fails.
#[test]
fn check_write_red_encoding_round_trip() {
    let mut cube = identity_cube(Dialect::Adobe);
    cube.encoding = lut_rs::Encoding {
        input: lut_rs::Space::Unknown,
        output: lut_rs::Space::Log(lut_rs::LogCurve::ArriLogC4),
    };
    let o = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::RoundTrip,
    };
    let text = write(&cube, &o).unwrap();
    assert!(text.starts_with("# lut-rs v1: input=unknown output=log/arri-logc4\n"));
    let first = Ok(text.clone());
    let l = parse(text.as_bytes(), &read_opts(false));
    let s = parse(text.as_bytes(), &read_opts(true));
    check_write_results(&cube, &o, &first, &first, Some(&l), Some(&s)).unwrap();
    // The line is dropped from the text, or a side is changed: the read-back differs.
    for tampered in [
        text.replace("# lut-rs v1: input=unknown output=log/arri-logc4\n", ""),
        text.replace("log/arri-logc4", "log/arri-logc3"),
        text.replace("input=unknown", "input=log/acescc"),
    ] {
        let first = Ok(tampered.clone());
        let l = parse(tampered.as_bytes(), &read_opts(false));
        let s = parse(tampered.as_bytes(), &read_opts(true));
        let e = check_write_results(&cube, &o, &first, &first, Some(&l), Some(&s));
        assert!(e.unwrap_err().starts_with("W1: encoding"), "{tampered}");
    }
    // At Fixed(n) the shape comparison covers it too.
    let fixed = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::Fixed(6),
    };
    let text6 = write(&cube, &fixed).unwrap();
    let tampered = text6.replace("log/arri-logc4", "log/arri-logc3");
    let first = Ok(tampered.clone());
    let l = parse(tampered.as_bytes(), &read_opts(false));
    let s = parse(tampered.as_bytes(), &read_opts(true));
    let e = check_write_results(&cube, &fixed, &first, &first, Some(&l), Some(&s));
    assert!(e.unwrap_err().starts_with("W3"));
}

/// The generators reach the encoding paths that matter, not only name each choice: files with an
/// encoding that parse, files whose strict result carries the warning, cubes written with the
/// line, and cubes refused for the marker.
#[test]
fn generators_reach_the_encoding_paths() {
    let (mut with_encoding, mut strict_with_encoding) = (0_u32, 0_u32);
    let (mut lenient_warns, mut strict_warns) = (0_u32, 0_u32);
    for i in 0..2000_u64 {
        let generated = generate(&seed_bytes(i));
        let has_warning = |p: &lut_rs::Parsed| {
            p.warnings
                .iter()
                .any(|w| w.kind == WarningKind::EncodingComment)
        };
        if let Ok(l) = parse(&generated, &opts(false)) {
            with_encoding += u32::from(l.cube.encoding != lut_rs::Encoding::UNKNOWN);
            lenient_warns += u32::from(has_warning(&l));
        }
        if let Ok(s) = parse(&generated, &opts(true)) {
            strict_with_encoding += u32::from(s.cube.encoding != lut_rs::Encoding::UNKNOWN);
            strict_warns += u32::from(has_warning(&s));
        }
    }
    assert!(
        with_encoding >= 50,
        "lenient with an encoding: {with_encoding}"
    );
    assert!(
        strict_with_encoding >= 20,
        "strict with an encoding: {strict_with_encoding}"
    );
    assert!(strict_warns >= 20, "strict warnings: {strict_warns}");
    assert!(lenient_warns >= 50, "lenient warnings: {lenient_warns}");

    // The comment placed after the data is really there, and the reader really ignores it: a
    // generated file whose only `lut-rs v` line follows the first data row reads with the
    // encoding unknown and no `EncodingComment` warning.
    let mut after_data = 0_u32;
    for i in 0..2000_u64 {
        let generated = generate(&seed_bytes(i));
        let text = String::from_utf8_lossy(&generated);
        let lines: Vec<&str> = text.lines().collect();
        let is_row = |l: &&str| l.starts_with(|c: char| c.is_ascii_digit() || "-+.".contains(c));
        let Some(first_row) = lines.iter().position(is_row) else {
            continue;
        };
        let marker_lines: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.trim_start().starts_with("# lut-rs v") || l.starts_with("#lut-rs v"))
            .map(|(at, _)| at)
            .collect();
        if marker_lines.is_empty() || marker_lines.iter().any(|at| *at < first_row) {
            continue;
        }
        if let Ok(l) = parse(&generated, &opts(false)) {
            assert_eq!(l.cube.encoding, lut_rs::Encoding::UNKNOWN, "seed {i}");
            assert!(
                l.warnings
                    .iter()
                    .all(|w| w.kind != WarningKind::EncodingComment),
                "seed {i}: {:?}",
                l.warnings
            );
            after_data += 1;
        }
    }
    assert!(
        after_data >= 5,
        "files with a comment after the data: {after_data}"
    );

    // Every form and token is written, on each side.
    let mut inputs: BTreeSet<String> = BTreeSet::new();
    let mut outputs: BTreeSet<String> = BTreeSet::new();
    let (mut lines, mut refusals, mut written_unknown) = (0_u32, 0_u32, 0_u32);
    for i in 0..2000_u64 {
        let (cube, o) = generate_cube(&seed_bytes(i));
        match write(&cube, &o) {
            Ok(text) => {
                if text.starts_with("# lut-rs v1: ") {
                    inputs.insert(cube.encoding.input.to_string());
                    outputs.insert(cube.encoding.output.to_string());
                    lines += 1;
                } else if cube.encoding == lut_rs::Encoding::UNKNOWN {
                    written_unknown += 1;
                }
            }
            Err(WriteError::Text {
                reason: TextError::EncodingMarker,
                ..
            }) => refusals += 1,
            Err(_) => {}
        }
    }
    assert!(lines >= 100, "cubes written with the line: {lines}");
    assert!(
        written_unknown >= 50,
        "cubes written without it: {written_unknown}"
    );
    assert!(refusals >= 20, "marker refusals: {refusals}");
    // 53 forms: `unknown`, 36 display pairs, 10 log curves, 6 scene-linear primaries. A cube with
    // an `unknown` side and a known one is written with the line, so `unknown` is on both sides.
    for (what, seen) in [("input", &inputs), ("output", &outputs)] {
        assert_eq!(seen.len(), 53, "{what} spaces written: {seen:?}");
    }
}

/// Each menu entry of the file generator builds what its name says, as the real reader sees it:
/// the well-formed comment is well-formed, every malformation is malformed (at the byte the
/// grammar names), and the indented one is well-formed behind a warning. The reach test counts
/// names; this one checks the text behind each name.
#[test]
fn generator_encoding_comments_are_what_they_claim() {
    use generate::encoding_comment_line;
    use lut_rs::__test_support::{Candidate, read_comment};
    let (input, output) = ("display/srgb/srgb", "log/arri-logc4");
    let text = |which: usize| {
        let line = encoding_comment_line(which, input, output);
        line.strip_prefix('#').expect("a comment line").to_string()
    };
    let valid = lut_rs::Encoding {
        input: lut_rs::Space::from_token(input).unwrap(),
        output: lut_rs::Space::from_token(output).unwrap(),
    };
    assert_eq!(
        read_comment(text(4).as_bytes()),
        Candidate::WellFormed(valid)
    );
    // (entry, the offset of the first impossible byte, or the text's length for a prefix)
    let head = " lut-rs v1: input=display/srgb/srgb".len();
    let full = text(4).len();
    for (which, offset) in [
        (5, 9),
        (6, head),
        (7, head + " output=log/".len()),
        (8, text(8).len()),
        (9, text(9).len() - 1),
        (10, 0),
        (11, 0),
        (12, head + 1),
        (13, full),
    ] {
        assert_eq!(
            read_comment(text(which).as_bytes()),
            Candidate::Malformed { offset },
            "entry {which}: {:?}",
            text(which)
        );
    }
    // The indented comment: the reader takes the encoding after an `IndentedComment` warning.
    let line = encoding_comment_line(14, input, output);
    let src = format!("{line}\nLUT_3D_SIZE 2\n{}", "0 0 0\n".repeat(8));
    let parsed = parse(src.as_bytes(), &opts(false)).unwrap();
    assert_eq!(parsed.cube.encoding, valid);
    assert_eq!(
        parsed.warnings.iter().map(|w| w.kind).collect::<Vec<_>>(),
        vec![WarningKind::IndentedComment]
    );
}
