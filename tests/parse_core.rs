//! The reader core's public surface, and the guarantee that no byte sequence panics it.

use lut_rs::__test_support::{
    Sink, check_keyword, check_text, declared_1d_rows, declared_3d_rows, parse_number, scan_lines,
    tokens,
};
use lut_rs::{
    DomainError, NumberError, ParseError, ParseErrorKind, ParseOptions, Warning, WarningKind, parse,
};

#[test]
fn options_default() {
    assert_eq!(
        ParseOptions::default(),
        ParseOptions {
            strict: false,
            max_3d_size: 65,
            max_1d_size: 65_536,
        }
    );
    // Struct-update syntax works because the struct is not `#[non_exhaustive]`.
    let strict = ParseOptions {
        strict: true,
        ..ParseOptions::default()
    };
    assert!(strict.strict);
    assert_eq!(strict.max_3d_size, 65);
}

const WARNING_KINDS: [WarningKind; 17] = [
    WarningKind::Bom,
    WarningKind::Crlf,
    WarningKind::LoneCr,
    WarningKind::LineTooLong,
    WarningKind::IndentedComment,
    WarningKind::TrailingComment,
    WarningKind::BlankLine,
    WarningKind::KeywordCase,
    WarningKind::NumberTrailingDot,
    WarningKind::NonAsciiText,
    WarningKind::UnknownKeyword,
    WarningKind::UnquotedTitle,
    WarningKind::TitleTrailingText,
    WarningKind::KeywordAfterData,
    WarningKind::DialectMix,
    WarningKind::UnusedRange,
    WarningKind::EncodingComment,
];

#[test]
fn display_is_one_line() {
    let mut kinds = vec![
        ParseErrorKind::SizeOutOfRange {
            size: 257,
            min: 2,
            max: 256,
        },
        ParseErrorKind::TooLarge {
            size: 66,
            limit: 65,
        },
        ParseErrorKind::NonAscii,
        ParseErrorKind::InvalidUtf8,
        ParseErrorKind::LineTooLong { len: 251 },
        ParseErrorKind::RepeatedKeyword,
        ParseErrorKind::RowCount {
            expected: 8,
            found: 7,
        },
        ParseErrorKind::BadDomain {
            reason: DomainError::Inverted { channel: 1 },
        },
        ParseErrorKind::MissingSize,
        ParseErrorKind::ValueCount {
            expected: 3,
            found: 2,
        },
    ];
    for reason in [
        NumberError::Empty,
        NumberError::BadCharacter,
        NumberError::NoDigits,
        NumberError::BadExponent,
        NumberError::TooLarge,
    ] {
        kinds.push(ParseErrorKind::BadNumber { reason });
    }
    for kind in WARNING_KINDS {
        kinds.push(ParseErrorKind::Strict(kind));
    }
    for kind in kinds {
        let text = ParseError {
            line: 4242,
            column: 17,
            kind,
        }
        .to_string();
        assert!(!text.contains('\n'), "{text}");
        assert!(text.contains("line 4242"), "{text}");
        assert!(text.contains("column 17"), "{text}");
    }
    for kind in WARNING_KINDS {
        let text = Warning {
            line: 4242,
            column: 17,
            kind,
        }
        .to_string();
        assert!(!text.contains('\n'), "{text}");
        assert!(text.contains("line 4242"), "{text}");
        assert!(text.contains("column 17"), "{text}");
    }
}

#[test]
fn display_text_is_stable() {
    let error = ParseError {
        line: 3,
        column: 9,
        kind: ParseErrorKind::BadNumber {
            reason: NumberError::TooLarge,
        },
    };
    assert_eq!(
        error.to_string(),
        "line 3, column 9: invalid number: magnitude above 1e37"
    );
    let warning = Warning {
        line: 1,
        column: 1,
        kind: WarningKind::Bom,
    };
    assert_eq!(
        warning.to_string(),
        "line 1, column 1: warning: byte order mark at the start of the file"
    );
}

#[test]
fn errors_are_send_sync_error() {
    fn assert_traits<T: Send + Sync + core::error::Error + 'static>() {}
    assert_traits::<ParseError>();
    let boxed: Box<dyn core::error::Error + Send + Sync> = Box::new(ParseError {
        line: 1,
        column: 1,
        kind: ParseErrorKind::NonAscii,
    });
    assert_eq!(
        boxed.to_string(),
        "line 1, column 1: non-ASCII byte outside a comment or title"
    );
}

/// Runs every entry point on `input` in both modes. Any error must carry a real position.
fn exercise(input: &[u8]) {
    for strict in [false, true] {
        let opts = ParseOptions {
            strict,
            max_3d_size: 256,
            max_1d_size: 65_536,
        };
        let mut sink = Sink::new();
        match scan_lines(input, &opts, &mut sink) {
            Ok(lines) => {
                for line in &lines {
                    assert!(line.number >= 1 && line.column >= 1);
                    for token in tokens(line) {
                        assert!(token.column >= 1);
                        let mut inner = Sink::new();
                        let number =
                            parse_number(token.text, strict, line.number, token.column, &mut inner);
                        if let Err(error) = number {
                            assert!(error.line >= 1 && error.column >= 1, "{error:?}");
                        }
                        let _ = check_keyword(
                            token.text,
                            strict,
                            line.number,
                            token.column,
                            &mut inner,
                        );
                    }
                }
            }
            Err(error) => assert!(error.line >= 1 && error.column >= 1, "{error:?}"),
        }
        for warning in sink.warnings() {
            assert!(warning.line >= 1 && warning.column >= 1, "{warning:?}");
        }
        let mut sink = Sink::new();
        if let Err(error) = parse_number(input, strict, 1, 1, &mut sink) {
            assert!(error.line >= 1 && error.column >= 1, "{error:?}");
        }
        for result in [
            declared_3d_rows(input, &opts, 1, 1),
            declared_1d_rows(input, &opts, 1, 1),
        ] {
            if let Err(error) = result {
                assert!(error.line >= 1 && error.column >= 1, "{error:?}");
            }
        }
        let _ = check_text(input, 1, 1, strict, &mut sink);
        exercise_parse(input, &opts);
    }
}

/// `parse` never panics, and what it reports has a real position.
fn exercise_parse(input: &[u8], opts: &ParseOptions) {
    match parse(input, opts) {
        Ok(parsed) => {
            for warning in &parsed.warnings {
                assert!(warning.line >= 1 && warning.column >= 1, "{warning:?}");
            }
        }
        Err(error) => assert!(error.line >= 1 && error.column >= 1, "{error:?}"),
    }
}

/// `exercise` after a valid header, so the line-level rules reach the file-level parser.
fn exercise_after_header(input: &[u8]) {
    for header in [
        &b"LUT_3D_SIZE 2\n"[..],
        b"LUT_1D_SIZE 2\n",
        // A shaper header, so the bytes reach the shaper and 3D rows.
        b"LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n",
    ] {
        let mut full = header.to_vec();
        full.extend_from_slice(input);
        exercise(&full);
    }
}

#[test]
fn never_panics_on_any_single_byte() {
    for byte in 0..=u8::MAX {
        exercise(&[byte]);
        exercise_after_header(&[byte]);
    }
}

#[test]
fn never_panics_on_a_header_followed_by_each_byte_pair() {
    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            exercise_after_header(&[a, b]);
        }
    }
}

#[test]
fn never_panics_on_pairs_and_triples_of_significant_bytes() {
    let significant: [u8; 10] = [
        b'\r', b'\n', b'#', b' ', b'\t', b'-', b'.', b'e', 0x80, 0xEF,
    ];
    for a in significant {
        for b in significant {
            exercise(&[a, b]);
            exercise_after_header(&[a, b]);
            for c in significant {
                exercise(&[a, b, c]);
                exercise_after_header(&[a, b, c]);
            }
        }
    }
}

#[test]
fn never_panics_on_generated_lengths() {
    let significant: [u8; 12] = [
        b'\r', b'\n', b'#', b' ', b'\t', b'-', b'.', b'e', b'7', 0x80, 0xEF, b'A',
    ];
    // A fixed linear congruential generator keeps the inputs the same on every run and
    // every target.
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        state >> 33
    };
    for len in [0_usize, 1, 2, 3, 249, 250, 251, 252, 253, 1000, 4096] {
        for _ in 0..8 {
            let input: Vec<u8> = (0..len)
                .map(|_| {
                    let r = next();
                    match r % 3 {
                        0 => u8::try_from(r % 256).unwrap_or(0),
                        _ => significant[usize::try_from(r % 12).unwrap_or(0)],
                    }
                })
                .collect();
            exercise(&input);
            exercise_after_header(&input);
        }
        exercise(&vec![b'9'; len]);
        exercise(&vec![b'\r'; len]);
        exercise(&vec![0xEF; len]);
    }
}

/// The exact text of one value of every kind (SPEC-010). A later wording change has to edit
/// this table on purpose.
#[test]
fn display_text_is_pinned() {
    let number_errors = [
        (NumberError::Empty, "empty token"),
        (NumberError::BadCharacter, "unexpected character"),
        (NumberError::NoDigits, "no digits"),
        (NumberError::BadExponent, "exponent has no digits"),
        (NumberError::TooLarge, "magnitude above 1e37"),
    ];
    for (reason, text) in number_errors {
        assert_eq!(reason.to_string(), text);
        let error = ParseError {
            line: 2,
            column: 3,
            kind: ParseErrorKind::BadNumber { reason },
        };
        assert_eq!(
            error.to_string(),
            format!("line 2, column 3: invalid number: {text}")
        );
    }

    let warnings = [
        (WarningKind::Bom, "byte order mark at the start of the file"),
        (WarningKind::Crlf, "CRLF line terminator"),
        (WarningKind::LoneCr, "lone CR line terminator"),
        (WarningKind::LineTooLong, "line is longer than 250 bytes"),
        (WarningKind::IndentedComment, "comment line is indented"),
        (WarningKind::TrailingComment, "comment after data"),
        (WarningKind::BlankLine, "blank line"),
        (WarningKind::KeywordCase, "keyword is not in upper case"),
        (WarningKind::NumberTrailingDot, "number has a trailing dot"),
        (WarningKind::NonAsciiText, "non-ASCII text in a comment"),
        (WarningKind::UnknownKeyword, "unknown keyword"),
        (WarningKind::UnquotedTitle, "title is not a quoted string"),
        (
            WarningKind::TitleTrailingText,
            "text after the closing quote of the title",
        ),
        (
            WarningKind::KeywordAfterData,
            "keyword after the first data row",
        ),
        (
            WarningKind::DialectMix,
            "DOMAIN_* mixed with Resolve keywords or a shaper",
        ),
        (
            WarningKind::UnusedRange,
            "input range for a table the file does not have",
        ),
        (
            WarningKind::EncodingComment,
            "malformed lut-rs encoding comment (encoding left unknown)",
        ),
    ];
    assert_eq!(warnings.len(), WARNING_KINDS.len());
    for (kind, text) in warnings {
        assert_eq!(kind.to_string(), text);
        let warning = Warning {
            line: 2,
            column: 3,
            kind,
        };
        assert_eq!(
            warning.to_string(),
            format!("line 2, column 3: warning: {text}")
        );
        // Every `Strict(_)` names the condition it refuses.
        let strict = ParseError {
            line: 2,
            column: 3,
            kind: ParseErrorKind::Strict(kind),
        };
        assert_eq!(
            strict.to_string(),
            format!("line 2, column 3: {text} (not allowed in strict mode)")
        );
    }
    assert_eq!(
        ParseError {
            line: 2,
            column: 3,
            kind: ParseErrorKind::Strict(WarningKind::Bom),
        }
        .to_string(),
        "line 2, column 3: byte order mark at the start of the file (not allowed in strict mode)"
    );

    let errors = [
        (
            ParseErrorKind::SizeOutOfRange {
                size: 257,
                min: 2,
                max: 256,
            },
            "size 257 is outside the supported range 2 to 256",
        ),
        (
            ParseErrorKind::TooLarge {
                size: 66,
                limit: 65,
            },
            "size 66 is above the configured limit 65",
        ),
        (
            ParseErrorKind::NonAscii,
            "non-ASCII byte outside a comment or title",
        ),
        (ParseErrorKind::InvalidUtf8, "invalid UTF-8 in text"),
        (
            ParseErrorKind::LineTooLong { len: 251 },
            "line is 251 bytes, above the 250-byte limit",
        ),
        (ParseErrorKind::RepeatedKeyword, "keyword repeated"),
        (
            ParseErrorKind::RowCount {
                expected: 8,
                found: 7,
            },
            "expected 8 data rows but found 7",
        ),
        (
            ParseErrorKind::BadDomain {
                reason: DomainError::Inverted { channel: 1 },
            },
            "invalid domain: domain for channel 1 needs a lower bound below the upper bound",
        ),
        (ParseErrorKind::MissingSize, "no table size before the data"),
        (
            ParseErrorKind::ValueCount {
                expected: 3,
                found: 2,
            },
            "expected 3 values but found 2",
        ),
    ];
    for (kind, text) in errors {
        let error = ParseError {
            line: 2,
            column: 3,
            kind,
        };
        assert_eq!(error.to_string(), format!("line 2, column 3: {text}"));
    }
}

/// The table in `docs/api-contract.md` has one row per kind and no row for a kind that does
/// not exist (SPEC-010). Reads a file, so the host and MSRV runs cover it, not wasmtime.
#[cfg(not(target_os = "wasi"))]
#[test]
fn api_contract_lists_every_kind() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/api-contract.md");
    let doc = std::fs::read_to_string(path).expect("docs/api-contract.md is readable");
    // The rows of the table under `### <heading>`: the first cell of each, without backticks.
    let rows = |heading: &str| -> Vec<String> {
        let start = format!("### {heading}");
        let mut in_section = false;
        let mut names = Vec::new();
        for line in doc.lines() {
            if line.starts_with("### ") || line.starts_with("## ") {
                in_section = line == start;
                continue;
            }
            if in_section && line.starts_with("| `") {
                let cell = line.trim_start_matches("| `");
                // The kind's name: the identifier at the start of the cell, before any
                // fields (`RowCount { expected, found }`) or payload (`Strict(kind)`).
                let name: String = cell
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                names.push(name);
            }
        }
        names
    };
    let expect = |heading: &str, expected: &[&str]| {
        let mut found = rows(heading);
        found.sort();
        let mut want: Vec<String> = expected.iter().map(ToString::to_string).collect();
        want.sort();
        assert_eq!(found, want, "table under `### {heading}`");
    };
    expect(
        "Error kinds",
        &[
            "BadNumber",
            "SizeOutOfRange",
            "TooLarge",
            "NonAscii",
            "InvalidUtf8",
            "LineTooLong",
            "Strict",
            "RepeatedKeyword",
            "RowCount",
            "BadDomain",
            "MissingSize",
            "ValueCount",
        ],
    );
    expect(
        "Warning kinds",
        &[
            "Bom",
            "Crlf",
            "LoneCr",
            "LineTooLong",
            "IndentedComment",
            "TrailingComment",
            "BlankLine",
            "KeywordCase",
            "NumberTrailingDot",
            "NonAsciiText",
            "UnknownKeyword",
            "UnquotedTitle",
            "TitleTrailingText",
            "KeywordAfterData",
            "DialectMix",
            "UnusedRange",
            "EncodingComment",
        ],
    );
    expect(
        "Number error reasons",
        &[
            "Empty",
            "BadCharacter",
            "NoDigits",
            "BadExponent",
            "TooLarge",
        ],
    );
}
