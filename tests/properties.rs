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
    check, check_modes, check_parsed, check_position, check_same, line_lengths, same_cube_bits,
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
        "comment_non_ascii.cube",
        "comment_trailing.cube",
        "comments.cube",
        "crlf.cube",
        "domain_and_range.cube",
        "domain_and_shaper.cube",
        "domain_min_eq_max.cube",
        "domain_min_ge_max.cube",
        "domain_only.cube",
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
    assert_eq!(files.len(), 62);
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
