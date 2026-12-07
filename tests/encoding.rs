//! The `# lut-rs v1:` encoding comment (SPEC-012, DEC-015): the tokens, the one grammar
//! matcher, the reader's four rows, and the writer's line and refusal.
//!
//! No file is read here, so the whole file runs on the host, on the MSRV toolchain and under
//! wasmtime (DEC-012). The tier-1 fixtures that carry the comment are checked by
//! `tests/corpus.rs`; the missing-comment test at the end reads the corpus and is gated off
//! on WASI.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code over small, fixed inputs"
)]

use lut_rs::__test_support::{Candidate, padding_len, read_comment};
use lut_rs::{
    Body, Cube, Dialect, Encoding, LogCurve, Lut3d, ParseError, ParseErrorKind, ParseOptions,
    Parsed, Precision, Primaries, Space, TextError, TextField, Transfer, Warning, WarningKind,
    WriteError, WriteOptions, parse, write,
};

// ---------------------------------------------------------------- helpers

/// Every `Space` form: `unknown`, each primaries and transfer pair, each curve, each scene-linear.
fn all_spaces() -> Vec<Space> {
    let mut spaces = vec![Space::Unknown];
    for &primaries in Primaries::ALL {
        for &transfer in Transfer::ALL {
            spaces.push(Space::Display {
                primaries,
                transfer,
            });
        }
    }
    spaces.extend(LogCurve::ALL.iter().map(|&c| Space::Log(c)));
    spaces.extend(
        Primaries::ALL
            .iter()
            .map(|&p| Space::SceneLinear { primaries: p }),
    );
    spaces
}

fn srgb() -> Space {
    Space::Display {
        primaries: Primaries::Srgb,
        transfer: Transfer::Srgb,
    }
}

fn logc4() -> Space {
    Space::Log(LogCurve::ArriLogC4)
}

fn ap1() -> Space {
    Space::SceneLinear {
        primaries: Primaries::AcesAp1,
    }
}

/// The text of a well-formed comment (after the `#`).
fn text_of(input: &str, output: &str) -> String {
    format!(" lut-rs v1: input={input} output={output}")
}

const NODES: [&str; 8] = [
    "0 0 0", "1 0 0", "0 1 0", "1 1 0", "0 0 1", "1 0 1", "0 1 1", "1 1 1",
];

/// Header lines, `LUT_3D_SIZE 2` and the eight identity rows, LF only.
fn file(header: &[&str]) -> String {
    let mut out = String::new();
    for line in header {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("LUT_3D_SIZE 2\n");
    for node in NODES {
        out.push_str(node);
        out.push('\n');
    }
    out
}

fn read(src: &str, strict: bool) -> Result<Parsed, ParseError> {
    parse(
        src.as_bytes(),
        &ParseOptions {
            strict,
            ..ParseOptions::default()
        },
    )
}

fn warning(line: u32, column: u32, kind: WarningKind) -> Warning {
    Warning { line, column, kind }
}

fn identity() -> Cube {
    Cube::new(Body::D3(Lut3d::identity(2).expect("identity 2")))
}

fn with(encoding: Encoding, comments: &[&str]) -> Cube {
    let mut cube = identity();
    cube.encoding = encoding;
    cube.comments = comments.iter().map(ToString::to_string).collect();
    cube
}

fn opts(dialect: Dialect, precision: Precision) -> WriteOptions {
    WriteOptions { dialect, precision }
}

fn marker_error(index: usize) -> WriteError {
    WriteError::Text {
        field: TextField::Comment { index },
        reason: TextError::EncodingMarker,
    }
}

// ---------------------------------------------------------------- tokens

#[test]
fn every_token_round_trips() {
    let spaces = all_spaces();
    // 1 + 36 + 10 + 6 forms.
    assert_eq!(spaces.len(), 53);
    for space in spaces {
        let text = format!("{space}");
        assert_eq!(Space::from_token(&text), Some(space), "{text}");
    }
    for &p in Primaries::ALL {
        assert_eq!(
            Space::from_token(&format!("scene-linear/{}", p.token())),
            Some(Space::SceneLinear { primaries: p })
        );
    }
    for &c in LogCurve::ALL {
        assert_eq!(
            Space::from_token(&format!("log/{}", c.token())),
            Some(Space::Log(c))
        );
    }
}

#[test]
fn tokens_are_pinned() {
    let primaries: Vec<&str> = Primaries::ALL.iter().map(|p| p.token()).collect();
    assert_eq!(
        primaries,
        [
            "srgb", "rec2020", "p3-d65", "p3-dci", "aces-ap0", "aces-ap1"
        ]
    );
    let transfers: Vec<&str> = Transfer::ALL.iter().map(|t| t.token()).collect();
    assert_eq!(
        transfers,
        ["srgb", "bt1886", "gamma22", "gamma26", "pq", "hlg"]
    );
    let curves: Vec<&str> = LogCurve::ALL.iter().map(|c| c.token()).collect();
    assert_eq!(
        curves,
        [
            "acescc",
            "acescct",
            "arri-logc3",
            "arri-logc4",
            "sony-slog3",
            "red-log3g10",
            "panasonic-vlog",
            "canon-clog3",
            "davinci-intermediate",
            "fujifilm-flog2",
        ]
    );
    assert_eq!(format!("{}", Space::Unknown), "unknown");
    assert_eq!(format!("{}", srgb()), "display/srgb/srgb");
    assert_eq!(format!("{}", logc4()), "log/arri-logc4");
    assert_eq!(format!("{}", ap1()), "scene-linear/aces-ap1");
    assert_eq!(Encoding::UNKNOWN, Encoding::default());
    assert_eq!(Space::default(), Space::Unknown);
    assert_eq!(identity().encoding, Encoding::UNKNOWN);
}

#[test]
fn from_token_refuses() {
    for text in [
        "",
        "Unknown",
        "unknown ",
        "display/srgb",
        "display/srgb/srgb/",
        "log/",
        "log/acescc ",
        "scene-linear/srgb/srgb",
        "display/srgb/gamma2",
        "display/srgb/srgbx",
        "log/acesc",
        "log/gamma22",
        "Display/srgb/srgb",
    ] {
        assert_eq!(Space::from_token(text), None, "{text:?}");
    }
}

// ---------------------------------------------------------------- the grammar

#[test]
fn read_comment_cases() {
    // Not ours: no warning, kept as an ordinary comment.
    for text in [
        "",
        " hello",
        " lut-rs is x",
        " LUT-RS v1: input=unknown output=unknown",
        "lut-rsv1",
        " lut-rs  v1",
        "x lut-rs v1",
        " lut-r",
        // Only spaces and tabs are padding: other whitespace is not skipped.
        "\x0blut-rs v1",
        "\x0clut-rs v1",
        "\u{a0}lut-rs v1",
    ] {
        assert_eq!(
            read_comment(text.as_bytes()),
            Candidate::NotOurs,
            "{text:?}"
        );
    }

    // Well-formed: every form on each side.
    for space in all_spaces() {
        for (input, output) in [
            (space, Space::Unknown),
            (Space::Unknown, space),
            (space, space),
        ] {
            let text = text_of(&input.to_string(), &output.to_string());
            assert_eq!(
                read_comment(text.as_bytes()),
                Candidate::WellFormed(Encoding { input, output }),
                "{text}"
            );
        }
    }
    // `acescc` and `acescct` are both whole tokens as the last token, and as the first.
    for (token, curve) in [("acescc", LogCurve::AcesCc), ("acescct", LogCurve::AcesCct)] {
        let text = text_of("unknown", &format!("log/{token}"));
        assert_eq!(
            read_comment(text.as_bytes()),
            Candidate::WellFormed(Encoding {
                input: Space::Unknown,
                output: Space::Log(curve)
            }),
            "{text}"
        );
        let text = text_of(&format!("log/{token}"), "unknown");
        assert_eq!(
            read_comment(text.as_bytes()),
            Candidate::WellFormed(Encoding {
                input: Space::Log(curve),
                output: Space::Unknown
            }),
            "{text}"
        );
    }

    // Malformed, with the offset of the first byte no completion can match.
    let valid = text_of("unknown", "unknown");
    let cases: Vec<(String, usize)> = vec![
        // The padding: a tab where the one space belongs; no space; two spaces.
        (format!("\t{}", valid.trim_start()), 0),
        (valid.trim_start().to_string(), 0),
        (format!(" {valid}"), 1),
        // The version: another digit, and a longer number that starts with 1.
        (valid.replace("v1", "v2"), 9),
        (valid.replace("v1", "v10"), 10),
        // A doubled separator before the output, and before the input.
        (valid.replace("unknown output", "unknown  output"), 26),
        (valid.replace("v1: input", "v1:  input"), 12),
        (valid.replace("v1:", "v1"), 10),
        // A missing part: the output is missing, or the text stops after a complete input.
        (
            " lut-rs v1: input=display/srgb output=unknown".to_string(),
            30,
        ),
        // An unknown token, a token prefix, a token with an extra byte.
        (text_of("log/gamma2", "unknown"), 22),
        (
            text_of("unknown", "display/srgb/gamma2"),
            text_of("unknown", "display/srgb/gamma2").len(),
        ),
        (
            text_of("unknown", "display/srgb/srgbx"),
            text_of("unknown", "display/srgb/srgbx").len() - 1,
        ),
        // Trailing text, and a trailing space.
        (format!("{valid} "), valid.len()),
        (format!("{valid} # x"), valid.len()),
        (format!("{valid}x"), valid.len()),
        // Case.
        (text_of("UNKNOWN", "unknown"), 18),
        (text_of("unknown", "Log/acescc"), 33),
        // A proper prefix: the end of the text, whatever the cut.
        (" lut-rs v".to_string(), 9),
        (" lut-rs v1: input=".to_string(), 18),
        (" lut-rs v1: input=unknown output=".to_string(), 33),
        (" lut-rs v1: input=log/acesc".to_string(), 27),
        (" lut-rs v1: input=display/".to_string(), 26),
        // `acescc` followed by anything but a space or the end: the byte after it.
        (
            text_of("log/acescc", "unknown").replace("acescc ", "acesccx "),
            28,
        ),
        (
            text_of("log/acescct", "unknown").replace("acescct ", "acescctt "),
            29,
        ),
        // A leading tab is still a candidate; so is a run of padding.
        ("\t\tlut-rs v1".to_string(), 0),
        ("  \tlut-rs v".to_string(), 1),
    ];
    for (text, offset) in cases {
        assert_eq!(
            read_comment(text.as_bytes()),
            Candidate::Malformed { offset },
            "{text:?}"
        );
    }
    assert_eq!(padding_len(b" \t x"), 3);
    assert_eq!(padding_len(b"x "), 0);
}

// ---------------------------------------------------------------- reading

const VALID_LINE: &str = "# lut-rs v1: input=display/srgb/srgb output=log/arri-logc4";

fn valid_encoding() -> Encoding {
    Encoding {
        input: srgb(),
        output: logc4(),
    }
}

/// What both modes must give for `src`: the same cube fields and warnings.
fn both(src: &str) -> (Parsed, Parsed) {
    let lenient = read(src, false).expect("lenient accepts");
    let strict = read(src, true).expect("strict accepts");
    (lenient, strict)
}

#[test]
fn reader_table_rows() {
    // Row 1, `NotOurs`: encoding unchanged, text appended, no warning.
    let (l, s) = both(&file(&[
        "# made by hand",
        "# lut-rs is the writer of this file",
    ]));
    for p in [&l, &s] {
        assert_eq!(p.cube.encoding, Encoding::UNKNOWN);
        assert_eq!(
            p.cube.comments,
            [" made by hand", " lut-rs is the writer of this file"]
        );
        assert_eq!(p.warnings, vec![]);
    }

    // Row 2, the first well-formed comment: `encoding` set, the text not appended.
    let (l, s) = both(&file(&[VALID_LINE]));
    for p in [&l, &s] {
        assert_eq!(p.cube.encoding, valid_encoding());
        assert_eq!(p.cube.comments, Vec::<String>::new());
        assert_eq!(p.warnings, vec![]);
    }
    // Comments around it keep their order, and it is read from any header position.
    let (l, _) = both(&file(&["# before", VALID_LINE, "# after"]));
    assert_eq!(l.cube.encoding, valid_encoding());
    assert_eq!(l.cube.comments, [" before", " after"]);

    // Row 3, a later well-formed comment: encoding unchanged, text appended, a warning at `l`.
    let src = file(&[VALID_LINE, "# lut-rs v1: input=unknown output=unknown"]);
    let (l, s) = both(&src);
    for p in [&l, &s] {
        assert_eq!(p.cube.encoding, valid_encoding());
        assert_eq!(
            p.cube.comments,
            [" lut-rs v1: input=unknown output=unknown"]
        );
        assert_eq!(
            p.warnings,
            vec![warning(2, 3, WarningKind::EncodingComment)]
        );
    }
    // The first one wins even when it is `unknown/unknown`; the second does not override it.
    let src = file(&[
        "# lut-rs v1: input=unknown output=unknown",
        "# lut-rs v1: input=display/srgb/srgb output=unknown",
    ]);
    let (l, s) = both(&src);
    for p in [&l, &s] {
        assert_eq!(p.cube.encoding, Encoding::UNKNOWN);
        assert_eq!(
            p.cube.comments,
            [" lut-rs v1: input=display/srgb/srgb output=unknown"]
        );
        assert_eq!(
            p.warnings,
            vec![warning(2, 3, WarningKind::EncodingComment)]
        );
    }
    // A malformed comment does not count as the first: a well-formed one after it still sets
    // the encoding.
    let src = file(&["# lut-rs v2: input=unknown output=unknown", VALID_LINE]);
    let (l, s) = both(&src);
    for p in [&l, &s] {
        assert_eq!(p.cube.encoding, valid_encoding());
        assert_eq!(
            p.cube.comments,
            [" lut-rs v2: input=unknown output=unknown"]
        );
        assert_eq!(
            p.warnings,
            vec![warning(1, 11, WarningKind::EncodingComment)]
        );
    }

    // Row 4, malformed: encoding unchanged, text appended, a warning at the departure column.
    let src = file(&[
        "# made by hand",
        "# lut-rs v1: input=display/srgb output=unknown",
    ]);
    let (l, s) = both(&src);
    for p in [&l, &s] {
        assert_eq!(p.cube.encoding, Encoding::UNKNOWN);
        assert_eq!(
            p.cube.comments,
            [
                " made by hand",
                " lut-rs v1: input=display/srgb output=unknown"
            ]
        );
        assert_eq!(
            p.warnings,
            vec![warning(2, 32, WarningKind::EncodingComment)]
        );
    }
    // The truncated forms: the column is just past the end of the line's content.
    let (l, s) = both(&file(&["# lut-rs v1: input=unknown output="]));
    for p in [&l, &s] {
        assert_eq!(
            p.warnings,
            vec![warning(1, 35, WarningKind::EncodingComment)]
        );
    }
    let (l, _) = both(&file(&["# lut-rs v1: input=unknown output=unknown "]));
    assert_eq!(
        l.warnings,
        vec![warning(1, 42, WarningKind::EncodingComment)]
    );
    // An empty `#` and the bare marker.
    let (l, _) = both(&file(&["#lut-rs v1: input=unknown output=unknown"]));
    assert_eq!(
        l.warnings,
        vec![warning(1, 2, WarningKind::EncodingComment)]
    );
    let (l, _) = both(&file(&["#\tlut-rs v1: input=unknown output=unknown"]));
    assert_eq!(
        l.warnings,
        vec![warning(1, 2, WarningKind::EncodingComment)]
    );
    // Another version, and the warning kind is reported once, at its first occurrence.
    let (l, s) = both(&file(&[
        "# lut-rs v2: input=unknown output=unknown",
        "# lut-rs v3",
    ]));
    for p in [&l, &s] {
        assert_eq!(
            p.warnings,
            vec![warning(1, 11, WarningKind::EncodingComment)]
        );
        assert_eq!(p.cube.comments.len(), 2);
    }
}

#[test]
fn indented_encoding_comment() {
    let src = file(&["  # lut-rs v1: input=unknown output=scene-linear/aces-ap0"]);
    let lenient = read(&src, false).expect("lenient accepts");
    assert_eq!(
        lenient.cube.encoding,
        Encoding {
            input: Space::Unknown,
            output: Space::SceneLinear {
                primaries: Primaries::AcesAp0
            }
        }
    );
    assert_eq!(lenient.cube.comments, Vec::<String>::new());
    assert_eq!(
        lenient.warnings,
        vec![warning(1, 1, WarningKind::IndentedComment)]
    );
    assert_eq!(
        read(&src, true),
        Err(ParseError {
            line: 1,
            column: 1,
            kind: ParseErrorKind::Strict(WarningKind::IndentedComment)
        })
    );
    // An indented malformed comment: the column counts from the `#`, which is column 3.
    let src = file(&["  # lut-rs v2: input=unknown output=unknown"]);
    let lenient = read(&src, false).expect("lenient accepts");
    assert_eq!(
        lenient.warnings,
        vec![
            warning(1, 1, WarningKind::IndentedComment),
            warning(1, 13, WarningKind::EncodingComment),
        ]
    );
    assert_eq!(lenient.cube.encoding, Encoding::UNKNOWN);
    // An indented later duplicate is reported at its `l`: the `#` is at column 2, the text starts at 3, the `l` is at 4.
    let src = file(&[VALID_LINE, "\t# lut-rs v1: input=unknown output=unknown"]);
    let lenient = read(&src, false).expect("lenient accepts");
    assert_eq!(
        lenient.warnings,
        vec![
            warning(2, 1, WarningKind::IndentedComment),
            warning(2, 4, WarningKind::EncodingComment),
        ]
    );
}

#[test]
fn non_ascii_in_encoding_comment() {
    let src = file(&["# lut-rs v1: input=\u{e9} output=unknown"]);
    // The text check runs first; the departure byte is the same non-ASCII byte (column 20).
    let lenient = read(&src, false).expect("lenient accepts");
    assert_eq!(
        lenient.warnings,
        vec![
            warning(1, 20, WarningKind::NonAsciiText),
            warning(1, 20, WarningKind::EncodingComment),
        ]
    );
    assert_eq!(lenient.cube.encoding, Encoding::UNKNOWN);
    assert_eq!(lenient.cube.comments.len(), 1);
    assert_eq!(
        read(&src, true),
        Err(ParseError {
            line: 1,
            column: 20,
            kind: ParseErrorKind::Strict(WarningKind::NonAsciiText)
        })
    );
    // Ill-formed UTF-8 is still the error it was, and not the encoding warning.
    let mut bytes = b"# lut-rs v1: input=".to_vec();
    bytes.extend_from_slice(&[0xFF, 0xFE]);
    bytes.extend_from_slice(b"\nLUT_3D_SIZE 2\n");
    for node in NODES {
        bytes.extend_from_slice(node.as_bytes());
        bytes.push(b'\n');
    }
    for strict in [false, true] {
        let err = parse(
            &bytes,
            &ParseOptions {
                strict,
                ..ParseOptions::default()
            },
        )
        .expect_err("invalid UTF-8 is an error");
        assert_eq!(
            err,
            ParseError {
                line: 1,
                column: 20,
                kind: ParseErrorKind::InvalidUtf8
            }
        );
    }
}

#[test]
fn encoding_after_data_ignored() {
    // A comment after the first data row is dropped, and never read as the encoding.
    for tail in [VALID_LINE, "# lut-rs v2: input=unknown"] {
        let mut src = file(&[]);
        src.push_str(tail);
        src.push('\n');
        let (l, s) = both(&src);
        for p in [&l, &s] {
            assert_eq!(p.cube.encoding, Encoding::UNKNOWN);
            assert_eq!(p.cube.comments, Vec::<String>::new());
            assert_eq!(p.warnings, vec![]);
        }
    }
    // In the middle of the data too.
    let mut src = String::from("LUT_3D_SIZE 2\n0 0 0\n");
    src.push_str(VALID_LINE);
    src.push('\n');
    for node in &NODES[1..] {
        src.push_str(node);
        src.push('\n');
    }
    let (l, _) = both(&src);
    assert_eq!(l.cube.encoding, Encoding::UNKNOWN);
    assert_eq!(l.warnings, vec![]);
}

/// Every tier-1 file that does not carry the comment parses with the encoding unknown and no
/// `EncodingComment` warning, in both modes. The warnings themselves are pinned file by file in
/// `tests/corpus.rs` (`parse_matches_pinned_outcomes`), which is how "a missing comment is
/// silent" shows up as "unchanged from the pinned table".
#[cfg(not(target_os = "wasi"))]
#[test]
fn missing_comment_is_silent() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/tier1");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("tier1 is readable") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("cube") {
            continue;
        }
        let bytes = std::fs::read(&path).expect("file");
        if bytes.windows(6).any(|w| w == b"lut-rs") {
            continue;
        }
        for strict in [false, true] {
            let result = parse(
                &bytes,
                &ParseOptions {
                    strict,
                    ..ParseOptions::default()
                },
            );
            if let Ok(parsed) = result {
                assert_eq!(parsed.cube.encoding, Encoding::UNKNOWN, "{path:?}");
                assert!(
                    parsed
                        .warnings
                        .iter()
                        .all(|w| w.kind != WarningKind::EncodingComment),
                    "{path:?}: {:?}",
                    parsed.warnings
                );
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 62, "the 62 files that predate SPEC-012");
}

// ---------------------------------------------------------------- writing

#[test]
fn write_encoding_line_pinned() {
    let cube = with(valid_encoding(), &[" made"]);
    for dialect in [Dialect::Adobe, Dialect::Resolve] {
        let text = write(&cube, &opts(dialect, Precision::RoundTrip)).expect("writes");
        let mut lines = text.lines();
        assert_eq!(
            lines.next(),
            Some("# lut-rs v1: input=display/srgb/srgb output=log/arri-logc4")
        );
        assert_eq!(lines.next(), Some("# made"));
    }
    let text = write(&cube, &opts(Dialect::Adobe, Precision::RoundTrip)).expect("writes");
    assert!(
        text.starts_with(
            "# lut-rs v1: input=display/srgb/srgb output=log/arri-logc4\n# made\nLUT_3D_SIZE 2\n0 0 0\n"
        ),
        "{text}"
    );
    // With a title, the line is still first.
    let mut titled = with(valid_encoding(), &[]);
    titled.title = Some("t".to_string());
    let text = write(&titled, &opts(Dialect::Adobe, Precision::RoundTrip)).expect("writes");
    assert!(
        text.starts_with(
            "# lut-rs v1: input=display/srgb/srgb output=log/arri-logc4\nTITLE \"t\"\nLUT_3D_SIZE 2\n"
        ),
        "{text}"
    );
}

#[test]
fn write_unknown_side() {
    let o = opts(Dialect::Adobe, Precision::RoundTrip);
    let text = write(
        &with(
            Encoding {
                input: Space::Unknown,
                output: ap1(),
            },
            &[],
        ),
        &o,
    )
    .expect("writes");
    assert!(
        text.starts_with(
            "# lut-rs v1: input=unknown output=scene-linear/aces-ap1\nLUT_3D_SIZE 2\n"
        ),
        "{text}"
    );
    let text = write(
        &with(
            Encoding {
                input: srgb(),
                output: Space::Unknown,
            },
            &["x"],
        ),
        &o,
    )
    .expect("writes");
    assert!(
        text.starts_with("# lut-rs v1: input=display/srgb/srgb output=unknown\n#x\n"),
        "{text}"
    );
}

#[test]
fn write_no_line_when_unknown() {
    for dialect in [Dialect::Adobe, Dialect::Resolve] {
        let text = write(
            &with(Encoding::UNKNOWN, &[" made"]),
            &opts(dialect, Precision::RoundTrip),
        )
        .expect("writes");
        assert!(!text.contains("lut-rs"), "{text}");
        assert!(text.starts_with("# made\n"), "{text}");
    }
}

#[test]
fn encoding_round_trips_every_token() {
    for dialect in [Dialect::Adobe, Dialect::Resolve] {
        for space in all_spaces() {
            for encoding in [
                Encoding {
                    input: space,
                    output: Space::Unknown,
                },
                Encoding {
                    input: Space::Unknown,
                    output: space,
                },
                Encoding {
                    input: space,
                    output: space,
                },
            ] {
                let mut cube = with(encoding, &[" kept"]);
                cube.dialect = dialect;
                let text = write(&cube, &opts(dialect, Precision::RoundTrip)).expect("writes");
                for strict in [false, true] {
                    let back = read(&text, strict).expect("reads back");
                    assert_eq!(back.cube, cube, "{dialect:?} {encoding:?}");
                    assert_eq!(back.warnings, vec![], "{dialect:?} {encoding:?}");
                }
            }
        }
    }
}

#[test]
fn encoding_marker_refused() {
    let o = opts(Dialect::Adobe, Precision::RoundTrip);
    for comment in [
        // Well-formed.
        " lut-rs v1: input=unknown output=unknown",
        " lut-rs v1: input=display/srgb/srgb output=log/arri-logc4",
        // Malformed lookalikes.
        " lut-rs v2: input=unknown output=unknown",
        " lut-rs v1: input=display/srgb output=unknown",
        " lut-rs v",
        " lut-rs v1",
        // Tab-led, space-led, and unpadded.
        "\tlut-rs v1: input=unknown output=unknown",
        "  lut-rs v1: input=unknown output=unknown",
        "lut-rs v1: input=unknown output=unknown",
        " \t lut-rs v2",
    ] {
        for index in [0_usize, 1] {
            let mut comments = vec![" fine"; index];
            comments.push(comment);
            let cube = with(Encoding::UNKNOWN, &comments);
            assert_eq!(
                write(&cube, &o),
                Err(marker_error(index)),
                "{comment:?} at {index}"
            );
            // The same with an encoding to write: the comment is still refused.
            let cube = with(valid_encoding(), &comments);
            assert_eq!(write(&cube, &o), Err(marker_error(index)), "{comment:?}");
        }
    }
    // Not lookalikes: written as they are, and read back as ordinary comments.
    for comment in [
        " lut-rs is the writer of this file",
        "lut-rsv1",
        " LUT-RS v1: input=unknown output=unknown",
        " lut-rs  v1",
        " about lut-rs v1",
        "",
    ] {
        let cube = with(Encoding::UNKNOWN, &[comment]);
        let text = write(&cube, &o).unwrap_or_else(|e| panic!("{comment:?}: {e:?}"));
        let back = read(&text, false).expect("reads back");
        assert_eq!(back.cube.comments, [comment], "{comment:?}");
        assert_eq!(back.cube.encoding, Encoding::UNKNOWN);
        assert_eq!(back.warnings, vec![]);
    }
    // The refusal is a comment's: it comes before a later title refusal, and after nothing but
    // the earlier checks.
    let mut cube = with(Encoding::UNKNOWN, &[" lut-rs v2"]);
    cube.title = Some("a\"b".to_string());
    assert_eq!(write(&cube, &o), Err(marker_error(0)));
    let mut cube = with(Encoding::UNKNOWN, &[" fine", " lut-rs v2"]);
    cube.dialect = Dialect::Adobe;
    assert_eq!(
        write(&cube, &opts(Dialect::Adobe, Precision::Fixed(10))),
        Err(WriteError::Precision { decimals: 10 })
    );
}

/// Only spaces and tabs are padding before `lut-rs v`, in the reader and in the writer's refusal.
/// Other whitespace (VT, FF, no-break space) makes an ordinary comment: written as it is, read
/// back into `comments`, encoding unknown, no encoding warning.
#[test]
fn other_whitespace_is_not_padding() {
    let o = opts(Dialect::Adobe, Precision::RoundTrip);
    for (comment, written) in [
        ("\x0blut-rs v1", "#\x0blut-rs v1\n"),
        ("\x0clut-rs v", "#\x0clut-rs v\n"),
        ("\x0clut-rs v1", "#\x0clut-rs v1\n"),
        ("\u{a0}lut-rs v1", "#\u{a0}lut-rs v1\n"),
    ] {
        let text = write(&with(Encoding::UNKNOWN, &[comment]), &o)
            .unwrap_or_else(|e| panic!("{comment:?}: {e:?}"));
        assert!(text.starts_with(written), "{comment:?}: {text:?}");
        assert!(
            text[written.len()..].starts_with("LUT_3D_SIZE 2\n"),
            "{text:?}"
        );
        let back = read(&text, false).expect("reads back");
        assert_eq!(back.cube.comments, [comment], "{comment:?}");
        assert_eq!(back.cube.encoding, Encoding::UNKNOWN);
        let expected: Vec<Warning> = if comment.is_ascii() {
            vec![]
        } else {
            vec![warning(1, 2, WarningKind::NonAsciiText)]
        };
        assert_eq!(back.warnings, expected, "{comment:?}");
        // Strict mode too: VT and FF are ordinary ASCII, so the file is accepted with no
        // warning and the comment kept; the no-break space is non-ASCII text, which strict
        // mode refuses at the byte after the `#`.
        match read(&text, true) {
            Ok(strict) => {
                assert!(
                    comment.is_ascii(),
                    "{comment:?} was accepted in strict mode"
                );
                assert_eq!(strict.cube.comments, [comment], "{comment:?}");
                assert_eq!(strict.cube.encoding, Encoding::UNKNOWN);
                assert_eq!(strict.warnings, vec![], "{comment:?}");
            }
            Err(error) => {
                assert!(!comment.is_ascii(), "{comment:?}: {error:?}");
                assert_eq!(
                    error,
                    ParseError {
                        line: 1,
                        column: 2,
                        kind: ParseErrorKind::Strict(WarningKind::NonAsciiText),
                    },
                    "{comment:?}"
                );
            }
        }
    }
    // The reader, directly: a VT before the marker is silent in both modes and kept.
    let src = file(&["#\x0blut-rs v1: input=unknown output=unknown"]);
    for strict in [false, true] {
        let p = read(&src, strict).expect("accepts");
        assert_eq!(
            p.cube.comments,
            ["\x0blut-rs v1: input=unknown output=unknown"]
        );
        assert_eq!(p.cube.encoding, Encoding::UNKNOWN);
        assert_eq!(p.warnings, vec![]);
    }
}

#[test]
fn encoding_marker_after_too_long() {
    let o = opts(Dialect::Adobe, Precision::RoundTrip);
    // A 260-byte marker comment: `#` and 259 bytes of text.
    let mut long = String::from(" lut-rs v1: input=unknown output=unknown");
    long.push_str(&" ".repeat(259 - long.len()));
    assert_eq!(long.len(), 259);
    assert_eq!(
        write(&with(Encoding::UNKNOWN, &[&long]), &o),
        Err(WriteError::Text {
            field: TextField::Comment { index: 0 },
            reason: TextError::TooLong { len: 260 }
        })
    );
    // At the limit, the marker reason is the one that fires: 250 bytes of line.
    let mut limit = String::from(" lut-rs v2");
    limit.push_str(&"x".repeat(249 - limit.len()));
    assert_eq!(limit.len(), 249);
    assert_eq!(
        write(&with(Encoding::UNKNOWN, &[&limit]), &o),
        Err(marker_error(0))
    );
    // A line break comes first of all.
    assert_eq!(
        write(&with(Encoding::UNKNOWN, &[" lut-rs v2\nx"]), &o),
        Err(WriteError::Text {
            field: TextField::Comment { index: 0 },
            reason: TextError::LineBreak
        })
    );
}

#[test]
fn encoding_marker_text_is_pinned() {
    assert_eq!(
        TextError::EncodingMarker.to_string(),
        "would be read as the lut-rs encoding comment"
    );
    assert_eq!(
        marker_error(3).to_string(),
        "comment 3 would be read as the lut-rs encoding comment"
    );
}
