//! The brief's "Security" list as literal inputs with exact results (SPEC-010): huge and
//! overflowing sizes, row counts, conflicting sizes, NaN and infinity, overlong lines,
//! non-ASCII bytes and truncated files. No file is read at run time (the two truncation
//! files are embedded), so it runs on the host, on MSRV and under wasmtime.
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

use check::check;
use lut_rs::{
    Body, Dialect, NumberError, ParseError, ParseErrorKind, ParseOptions, Parsed, Warning,
    WarningKind, parse,
};

const ROWS: &str = "0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";

fn options(strict: bool, max_3d_size: u16, max_1d_size: u32) -> ParseOptions {
    ParseOptions {
        strict,
        max_3d_size,
        max_1d_size,
    }
}

fn run(src: &[u8], strict: bool) -> Result<Parsed, ParseError> {
    parse(src, &options(strict, 65, 65_536))
}

fn err(line: u32, column: u32, kind: ParseErrorKind) -> ParseError {
    ParseError { line, column, kind }
}

fn warn(line: u32, column: u32, kind: WarningKind) -> Warning {
    Warning { line, column, kind }
}

/// Both modes, with these limits, give exactly `expected`.
fn both_err_with(src: &[u8], max_3d_size: u16, max_1d_size: u32, expected: &ParseError) {
    for strict in [false, true] {
        let got = parse(src, &options(strict, max_3d_size, max_1d_size));
        assert_eq!(
            got.as_ref(),
            Err(expected),
            "strict {strict}: {} bytes",
            src.len()
        );
    }
}

/// Both modes, with the default limits, give exactly `expected`.
fn both_err(src: &[u8], expected: &ParseError) {
    both_err_with(src, 65, 65_536, expected);
}

fn row_count(expected: usize, found: usize) -> ParseErrorKind {
    ParseErrorKind::RowCount { expected, found }
}

fn bad_number(reason: NumberError) -> ParseErrorKind {
    ParseErrorKind::BadNumber { reason }
}

#[test]
fn huge_sizes() {
    for size in [1024_u64, 4_194_304] {
        let src = format!("LUT_3D_SIZE {size}\n");
        let expected = err(
            1,
            13,
            ParseErrorKind::SizeOutOfRange {
                size,
                min: 2,
                max: 256,
            },
        );
        both_err_with(src.as_bytes(), 65, 65_536, &expected);
        both_err_with(src.as_bytes(), 256, 65_536, &expected);
        check(src.as_bytes());
    }
    let src = b"LUT_1D_SIZE 4294967296\n";
    let expected = err(
        1,
        13,
        ParseErrorKind::SizeOutOfRange {
            size: 4_294_967_296,
            min: 2,
            max: 65_536,
        },
    );
    both_err_with(src, 65, 65_536, &expected);
    both_err_with(src, 256, 65_536, &expected);
    check(src);
    // A size token of two hundred digits (a line under the 250-byte limit) saturates;
    // nothing overflows.
    let src = format!("LUT_3D_SIZE {}\n", "9".repeat(200));
    let expected = err(
        1,
        13,
        ParseErrorKind::SizeOutOfRange {
            size: u64::MAX,
            min: 2,
            max: 256,
        },
    );
    both_err(src.as_bytes(), &expected);
    // In range for the format but above the caller's limit.
    both_err(
        b"LUT_3D_SIZE 66\n",
        &err(
            1,
            13,
            ParseErrorKind::TooLarge {
                size: 66,
                limit: 65,
            },
        ),
    );
    both_err_with(
        b"LUT_1D_SIZE 4097\n",
        65,
        4096,
        &err(
            1,
            13,
            ParseErrorKind::TooLarge {
                size: 4097,
                limit: 4096,
            },
        ),
    );
}

#[test]
fn overflowing_size_cubed() {
    // 256 cubed is 16 777 216 rows. One row is present, so the count is short, and nothing
    // near that size is allocated (the reserve is bounded by the input).
    both_err_with(
        b"LUT_3D_SIZE 256\n0 0 0\n",
        256,
        65_536,
        &err(1, 13, row_count(16_777_216, 1)),
    );
    // Both sizes at their maxima and no rows: 65 536 + 16 777 216, short in the shaper.
    both_err_with(
        b"LUT_1D_SIZE 65536\nLUT_3D_SIZE 256\n",
        256,
        65_536,
        &err(1, 13, row_count(16_842_752, 0)),
    );
    both_err_with(
        b"LUT_3D_SIZE 256\nLUT_1D_SIZE 65536\n",
        256,
        65_536,
        &err(2, 13, row_count(16_842_752, 0)),
    );
    check(b"LUT_3D_SIZE 256\n0 0 0\n");
    check(b"LUT_1D_SIZE 65536\nLUT_3D_SIZE 256\n");
}

#[test]
fn row_counts() {
    // 1D: fewer rows, then more rows.
    both_err(
        b"LUT_1D_SIZE 3\n0 0 0\n1 1 1\n",
        &err(1, 13, row_count(3, 2)),
    );
    both_err(
        b"LUT_1D_SIZE 2\n0 0 0\n1 1 1\n2 2 2\n",
        &err(4, 1, row_count(2, 3)),
    );
    // 3D.
    let seven = ROWS.lines().take(7).collect::<Vec<_>>().join("\n") + "\n";
    both_err(
        format!("LUT_3D_SIZE 2\n{seven}").as_bytes(),
        &err(1, 13, row_count(8, 7)),
    );
    both_err(
        format!("LUT_3D_SIZE 2\n{ROWS}9 9 9\n").as_bytes(),
        &err(10, 1, row_count(8, 9)),
    );
    // Shaped: 2 + 8 rows. One row is short of the shaper, nine is short of the table, eleven
    // is one too many.
    let header = "LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n";
    let ten = format!("0 0 0\n1 1 1\n{ROWS}");
    let rows = |n: usize| ten.lines().take(n).collect::<Vec<_>>().join("\n") + "\n";
    both_err(
        format!("{header}{}", rows(1)).as_bytes(),
        &err(1, 13, row_count(10, 1)),
    );
    both_err(
        format!("{header}{}", rows(9)).as_bytes(),
        &err(2, 13, row_count(10, 9)),
    );
    both_err(
        format!("{header}{ten}9 9 9\n").as_bytes(),
        &err(13, 1, row_count(10, 11)),
    );
    let ok = run(format!("{header}{ten}").as_bytes(), true).expect("ten rows parse");
    assert!(matches!(ok.cube.body, Body::Shaped { .. }));
}

#[test]
fn conflicting_and_repeated_sizes() {
    let table = format!("LUT_3D_SIZE 2\nLUT_3D_SIZE 2\n{ROWS}");
    both_err(
        table.as_bytes(),
        &err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
    let one_d = "LUT_1D_SIZE 2\nLUT_1D_SIZE 2\n0 0 0\n1 1 1\n";
    both_err(
        one_d.as_bytes(),
        &err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
    // A repeat with a different value is the same error, raised before the value is read.
    both_err(
        b"LUT_3D_SIZE 2\nLUT_3D_SIZE 99999\n",
        &err(2, 1, ParseErrorKind::RepeatedKeyword),
    );
    // Both sizes make a shaper, in both modes.
    let shaper = format!("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n0 0 0\n1 1 1\n{ROWS}");
    for strict in [false, true] {
        let parsed = run(shaper.as_bytes(), strict).expect("a shaper file parses");
        assert!(matches!(parsed.cube.body, Body::Shaped { .. }));
        assert_eq!(parsed.cube.dialect, Dialect::Resolve);
        assert_eq!(parsed.warnings, vec![]);
    }
    // Both sizes plus DOMAIN_* is a dialect mix: a warning, and in strict mode an error.
    let mixed = format!("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\nDOMAIN_MAX 1 1 1\n0 0 0\n1 1 1\n{ROWS}");
    let lenient = run(mixed.as_bytes(), false).expect("lenient accepts a mix");
    assert_eq!(lenient.warnings, vec![warn(3, 1, WarningKind::DialectMix)]);
    assert_eq!(lenient.cube.dialect, Dialect::Resolve);
    assert_eq!(
        run(mixed.as_bytes(), true),
        Err(err(3, 1, ParseErrorKind::Strict(WarningKind::DialectMix)))
    );
    check(mixed.as_bytes());
}

#[test]
fn nan_inf_and_out_of_range() {
    let cases: [(&str, u32, NumberError); 8] = [
        ("nan", 1, NumberError::BadCharacter),
        ("-nan", 2, NumberError::BadCharacter),
        ("inf", 1, NumberError::BadCharacter),
        ("-inf", 2, NumberError::BadCharacter),
        ("infinity", 1, NumberError::BadCharacter),
        ("1e38", 1, NumberError::TooLarge),
        ("-1e38", 1, NumberError::TooLarge),
        ("3.5e38", 1, NumberError::TooLarge),
    ];
    for (token, column, reason) in cases {
        let src = format!("LUT_3D_SIZE 2\n{token} 0 0\n{ROWS}");
        both_err(src.as_bytes(), &err(2, column, bad_number(reason)));
        // The same token in the second channel moves the column by two.
        let src = format!("LUT_3D_SIZE 2\n0 {token} 0\n{ROWS}");
        both_err(src.as_bytes(), &err(2, column + 2, bad_number(reason)));
        check(src.as_bytes());
    }
}

#[test]
fn index_feeding_values() {
    // Values far outside [0, 1] are kept bit for bit; clamping, if any, is the evaluator's.
    let src = format!("LUT_3D_SIZE 2\n-1e37 1e37 0\n{}", &ROWS[6..]);
    for strict in [false, true] {
        let parsed = run(src.as_bytes(), strict).expect("out-of-range values are accepted");
        let Body::D3(lut) = parsed.cube.body else {
            panic!("expected a 3D body");
        };
        let first = lut.table().first().copied().expect("a first entry");
        assert_eq!(
            first.map(f32::to_bits),
            [(-1e37_f32).to_bits(), 1e37_f32.to_bits(), 0]
        );
    }
}

#[test]
fn overlong_lines() {
    const MIB: usize = 1 << 20;
    let table = format!("LUT_3D_SIZE 2\n{ROWS}");

    // A 1 MiB comment line before the table.
    let mut comment = String::from("#");
    comment.push_str(&"c".repeat(MIB - 1));
    let src = format!("{comment}\n{table}");
    let lenient = run(src.as_bytes(), false).expect("lenient accepts a long comment");
    assert_eq!(
        lenient.warnings,
        vec![warn(1, 251, WarningKind::LineTooLong)]
    );
    assert_eq!(lenient.cube.comments, vec!["c".repeat(MIB - 1)]);
    assert_eq!(
        run(src.as_bytes(), true),
        Err(err(1, 251, ParseErrorKind::LineTooLong { len: MIB }))
    );
    check(src.as_bytes());

    // A 1 MiB data token of zeros: still the number 0.
    let long_row = format!("{} 0 0", "0".repeat(MIB - 4));
    let src = format!("LUT_3D_SIZE 2\n{long_row}\n{}", &ROWS[6..]);
    let lenient = run(src.as_bytes(), false).expect("lenient accepts a long token");
    assert_eq!(
        lenient.warnings,
        vec![warn(2, 251, WarningKind::LineTooLong)]
    );
    let Body::D3(lut) = lenient.cube.body else {
        panic!("expected a 3D body");
    };
    assert_eq!(lut.table().first().copied(), Some([0.0, 0.0, 0.0]));
    assert_eq!(
        run(src.as_bytes(), true),
        Err(err(2, 251, ParseErrorKind::LineTooLong { len: MIB }))
    );
    check(src.as_bytes());

    // A 1 MiB unknown-keyword line: kept whole in `extra`, with both warnings.
    let value = "v".repeat(MIB - 4);
    let src = format!("ABC {value}\n{table}");
    let lenient = run(src.as_bytes(), false).expect("lenient keeps an unknown keyword");
    assert_eq!(
        lenient.warnings,
        vec![
            warn(1, 251, WarningKind::LineTooLong),
            warn(1, 1, WarningKind::UnknownKeyword),
        ]
    );
    assert_eq!(lenient.cube.extra, vec![("ABC".to_string(), value)]);
    assert_eq!(
        run(src.as_bytes(), true),
        Err(err(1, 251, ParseErrorKind::LineTooLong { len: MIB }))
    );
    check(src.as_bytes());

    // A 1 MiB known-keyword line: spaces after the size are free padding.
    let src = format!("LUT_3D_SIZE 2{}\n{ROWS}", " ".repeat(MIB - 13));
    let lenient = run(src.as_bytes(), false).expect("lenient accepts the padded keyword");
    assert_eq!(
        lenient.warnings,
        vec![warn(1, 251, WarningKind::LineTooLong)]
    );
    assert_eq!(
        run(src.as_bytes(), true),
        Err(err(1, 251, ParseErrorKind::LineTooLong { len: MIB }))
    );
    check(src.as_bytes());
}

#[test]
fn non_ascii_bytes() {
    for byte in 0x80_u8..=0xFF {
        let mut src = b"LUT_3D_SIZE 2\n0 0 ".to_vec();
        src.push(byte);
        src.extend_from_slice(b"\n");
        src.extend_from_slice(&ROWS.as_bytes()[6..]);
        both_err(&src, &err(2, 5, ParseErrorKind::NonAscii));
        // At the start of a row, and after the table.
        let mut src = b"LUT_3D_SIZE 2\n".to_vec();
        src.push(byte);
        src.extend_from_slice(b" 0 0\n");
        both_err(&src, &err(2, 1, ParseErrorKind::NonAscii));
        check(&src);
    }
}

/// Every prefix of `bytes` passes the property check, and every prefix that ends after a
/// data row but short of the last one is a `RowCount` error with `found` rows.
fn truncations(bytes: &[u8], header_lines: usize, expected_rows: usize, shaper_rows: usize) {
    // Byte offsets just past each newline.
    let mut ends = Vec::new();
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'\n' {
            ends.push(i + 1);
        }
    }
    for end in 0..=bytes.len() {
        check(&bytes[..end]);
    }
    for (index, end) in ends.iter().copied().enumerate() {
        let lines = index + 1;
        if lines < header_lines {
            continue;
        }
        let found = lines - header_lines;
        let prefix = &bytes[..end];
        if found == expected_rows {
            for strict in [false, true] {
                assert!(run(prefix, strict).is_ok(), "the full file parses");
            }
            continue;
        }
        // Too few rows: the shaper's size token if its table is short, else the 3D one.
        let line = if shaper_rows > 0 && found >= shaper_rows {
            2
        } else {
            1
        };
        both_err(prefix, &err(line, 13, row_count(expected_rows, found)));
    }
    assert_eq!(bytes.len(), ends.last().copied().unwrap_or(0));
}

#[test]
fn truncated_files() {
    let shaper = &include_bytes!("corpus/tier1/shaper_ranges.cube")[..];
    truncations(shaper, 4, 10, 2);
    let identity = &include_bytes!("corpus/tier1/identity_2.cube")[..];
    truncations(identity, 1, 8, 0);
}
