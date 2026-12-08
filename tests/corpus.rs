//! The test corpus (SPEC-005, DEC-009): tier 1 is generated here and compared byte for byte
//! with the committed files, and the manifest, the tier-2/3 attribution and the size budget
//! are checked. Standard library only. `write_cube` below is test code and not the crate's
//! writer (STAGE-002 adds a test that the real writer reproduces these bytes); the reader is
//! checked here against the manifest and against a pinned outcome per file (SPEC-008).
//!
//! Every check is a function over a corpus root, so each red case runs the same function on
//! a damaged copy and asserts the message names the rule, next to a control that passes.
//!
//! Regenerate the committed tier-1 files and the generated manifest columns with
//! `LUT_RS_CORPUS_BLESS=1 cargo test --test corpus tier1_files_match_generator`.
//!
//! The whole file reads from disk, which the wasmtime run (DEC-012) does not allow, so it is
//! gated off on WASI; the host and MSRV runs cover it.
#![cfg(not(target_os = "wasi"))]
// Test code: the corpus text is built with plain integer arithmetic and small casts.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "test code over small, fixed-size inputs"
)]

use lut_rs::{
    Body, Dialect, Domain, DomainError, Lut1d, Lut3d, NumberError, ParseError, ParseErrorKind,
    ParseOptions, Parsed, VideoRange, Warning, WarningKind, parse,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

// ---------------------------------------------------------------- the reader rows

/// The "Reader behaviour" table's first column, copied from
/// `docs/brief/lut-rs-technical-brief.md`; `brief_table_matches_row_list` keeps it honest.
const READER_ROWS: [&str; 21] = [
    "`DOMAIN_*` and `*_INPUT_RANGE`",
    "min ≥ max in a domain",
    "1D shaper + 3D",
    "Size outside the spec range or above `max_*_size`",
    "Whole-line comments, including between data rows",
    "Indented comment (leading space or tab before `#`)",
    "Trailing comment after data on the same line",
    "Blank lines",
    "Leading or trailing spaces/tabs on keyword and data lines",
    "Repeated keyword",
    "Unknown keywords",
    "Unquoted `TITLE`",
    "CRLF or lone CR",
    "Leading UTF-8 BOM",
    "Non-ASCII outside comments and `TITLE`",
    "Line longer than 250 bytes",
    "Row count ≠ N or N³",
    "Keyword after data",
    "No trailing newline",
    "Out-of-range table values (HDR, negative)",
    "Keyword case",
];

/// One cell pair of the brief's "Reader behaviour" table, copied by hand (never read from the
/// brief at run time), with the outcome pair each cell means. `brief_cells_match_outcomes`
/// compares the text with the brief and the outcomes with the manifest's primary rows, so a
/// reworded cell, or an outcome edited in the manifest and the generator together, fails until
/// this list is reviewed (signal `pinned-list-same-file`).
struct BriefCell {
    row: &'static str,
    lenient_text: &'static str,
    strict_text: &'static str,
    lenient: &'static str,
    strict: &'static str,
}

const BRIEF_CELLS: [BriefCell; 21] = [
    BriefCell {
        row: "`DOMAIN_*` and `*_INPUT_RANGE`",
        lenient_text: "Accept both with a warning; normalise to a per-channel domain",
        strict_text: "Error (DEC-005)",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "min ≥ max in a domain",
        lenient_text: "Error",
        strict_text: "Error",
        lenient: "error",
        strict: "error",
    },
    BriefCell {
        row: "1D shaper + 3D",
        lenient_text: "Accept as `shaper`",
        strict_text: "Accept as `shaper` (the Resolve dialect)",
        lenient: "accept",
        strict: "accept",
    },
    BriefCell {
        row: "Size outside the spec range or above `max_*_size`",
        lenient_text: "Error, before allocating",
        strict_text: "Error",
        lenient: "error",
        strict: "error",
    },
    BriefCell {
        row: "Whole-line comments, including between data rows",
        lenient_text: "Accept; keep header comments, drop data comments",
        strict_text: "Accept (the spec allows comment lines anywhere)",
        lenient: "accept",
        strict: "accept",
    },
    BriefCell {
        row: "Indented comment (leading space or tab before `#`)",
        lenient_text: "Accept, warn",
        strict_text: "Error (the spec says a comment line has no leading space)",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "Trailing comment after data on the same line",
        lenient_text: "Accept, strip, warn",
        strict_text: "Error (not a keyword, comment or data line)",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "Blank lines",
        lenient_text: "Accept",
        strict_text: "Accept, warn (the spec excludes them only by implication)",
        lenient: "accept",
        strict: "accept+warn",
    },
    BriefCell {
        row: "Leading or trailing spaces/tabs on keyword and data lines",
        lenient_text: "Accept",
        strict_text: "Accept (the spec allows them)",
        lenient: "accept",
        strict: "accept",
    },
    BriefCell {
        row: "Repeated keyword",
        lenient_text: "Error",
        strict_text: "Error",
        lenient: "error",
        strict: "error",
    },
    BriefCell {
        row: "Unknown keywords",
        lenient_text: "Keep as `(key, rest)`, warn, round-trip",
        strict_text: "Error",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "Unquoted `TITLE`",
        lenient_text: "Accept, warn",
        strict_text: "Error",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "CRLF or lone CR",
        lenient_text: "Accept, warn",
        strict_text: "Error (the spec is LF-only)",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "Leading UTF-8 BOM",
        lenient_text: "Strip, warn",
        strict_text: "Error",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "Non-ASCII outside comments and `TITLE`",
        lenient_text: "Error",
        strict_text: "Error",
        lenient: "error",
        strict: "error",
    },
    BriefCell {
        row: "Line longer than 250 bytes",
        lenient_text: "Accept, warn",
        strict_text: "Error",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "Row count ≠ N or N³",
        lenient_text: "Error with expected and found; no partial LUT",
        strict_text: "Error",
        lenient: "error",
        strict: "error",
    },
    BriefCell {
        row: "Keyword after data",
        lenient_text: "Warning",
        strict_text: "Error",
        lenient: "accept+warn",
        strict: "error",
    },
    BriefCell {
        row: "No trailing newline",
        lenient_text: "Accept",
        strict_text: "Accept",
        lenient: "accept",
        strict: "accept",
    },
    BriefCell {
        row: "Out-of-range table values (HDR, negative)",
        lenient_text: "Keep; never clamp table entries",
        strict_text: "Keep",
        lenient: "accept",
        strict: "accept",
    },
    BriefCell {
        row: "Keyword case",
        lenient_text: "Accept any case, warn (DEC-005)",
        strict_text: "Upper case only; otherwise error (DEC-005)",
        lenient: "accept+warn",
        strict: "error",
    },
];

/// Every `DEC-005 / ...` and `DEC-015 / ...` manifest row with its two outcomes, each with the
/// decision line it comes from. `brief_cells_match_outcomes` checks the manifest against this
/// list in both directions: a manifest row missing here fails, and so does a row here that the
/// manifest lacks.
const DEC_ROWS: [(&str, &str, &str); 20] = [
    // DEC-005 "Dialect detection": a video-range keyword means Resolve; nothing is mixed.
    ("DEC-005 / dialect: video-range flags", "accept", "accept"),
    // DEC-005 "Number grammar": "`5.` is a lenient warning and a strict error".
    (
        "DEC-005 / number grammar: trailing dot",
        "accept+warn",
        "error",
    ),
    // DEC-005 "Number grammar": "`+` in lenient mode only".
    ("DEC-005 / number grammar: leading plus", "accept", "error"),
    // DEC-005 "Number grammar": "NaN, infinity, hexadecimal and magnitudes above 1e37 are rejected".
    ("DEC-005 / number grammar: nan", "error", "error"),
    ("DEC-005 / number grammar: inf", "error", "error"),
    ("DEC-005 / number grammar: hexadecimal", "error", "error"),
    (
        "DEC-005 / number grammar: magnitude above 1e37",
        "error",
        "error",
    ),
    // The same line: only magnitudes *above* 1e37 are rejected, so 1e37 itself is read.
    (
        "DEC-005 / number grammar: magnitude exactly 1e37",
        "accept",
        "accept",
    ),
    // DEC-005 "Number grammar": "Leading zeros (`007`) are accepted".
    (
        "DEC-005 / number grammar: leading zeros",
        "accept",
        "accept",
    ),
    // DEC-005 "Number grammar": "`-0` keeps its sign".
    (
        "DEC-005 / number grammar: negative zero",
        "accept",
        "accept",
    ),
    // DEC-005 "Number grammar": digits with "a leading `.`".
    ("DEC-005 / number grammar: leading dot", "accept", "accept"),
    // DEC-005 "Text fields": valid non-ASCII is "a lenient warning and a strict error".
    (
        "DEC-005 / text fields: valid non-ASCII in a comment",
        "accept+warn",
        "error",
    ),
    // DEC-005 "Text fields": invalid UTF-8 "is an error in both modes".
    (
        "DEC-005 / text fields: invalid UTF-8 in a comment",
        "error",
        "error",
    ),
    // DEC-015 "Reading": a well-formed comment sets the encoding; no warning in either mode.
    (
        "DEC-015 / encoding comment: well-formed",
        "accept",
        "accept",
    ),
    // DEC-015 "The spaces": `unknown` is a valid space, so one unknown side is well-formed.
    (
        "DEC-015 / encoding comment: one side unknown",
        "accept",
        "accept",
    ),
    // DEC-015 "Reading": a malformed comment gives `EncodingComment` "in both modes", never an error.
    (
        "DEC-015 / encoding comment: malformed",
        "accept+warn",
        "accept+warn",
    ),
    // DEC-015 "Reading": malformed covers "another version".
    (
        "DEC-015 / encoding comment: another version",
        "accept+warn",
        "accept+warn",
    ),
    // DEC-015 "Reading": malformed covers "a second well-formed comment".
    (
        "DEC-015 / encoding comment: a second one",
        "accept+warn",
        "accept+warn",
    ),
    // DEC-015 "Reading": "A comment after the first data row is dropped, as every data comment is."
    (
        "DEC-015 / encoding comment: after the first data row",
        "accept",
        "accept",
    ),
    // DEC-015 "Reading": only a comment starting with `lut-rs v` is an encoding comment; others are ordinary.
    (
        "DEC-015 / encoding comment: an ordinary comment that names lut-rs",
        "accept",
        "accept",
    ),
];

const OUTCOMES: [&str; 3] = ["accept", "accept+warn", "error"];
const MANIFEST_HEADER: &str = "file\trow\tlenient\tstrict\tocio\tnote";
const BUDGET_BYTES: u64 = 4_194_304;

// ---------------------------------------------------------------- tier-1 generator

/// One generated tier-1 file and its manifest columns.
struct Case {
    file: &'static str,
    row: &'static str,
    lenient: &'static str,
    strict: &'static str,
    bytes: Vec<u8>,
}

fn case(
    file: &'static str,
    row: &'static str,
    lenient: &'static str,
    strict: &'static str,
    bytes: impl Into<Vec<u8>>,
) -> Case {
    Case {
        file,
        row,
        lenient,
        strict,
        bytes: bytes.into(),
    }
}

/// The only place float text is made: Rust's shortest round-trip `f32` formatting.
fn row_text(rgb: [f32; 3]) -> String {
    format!("{} {} {}", rgb[0], rgb[1], rgb[2])
}

/// A `.cube` file: header comments, the size keyword first after them, then one row per
/// line with `\n` line ends and a trailing newline.
fn write_cube(comments: &[&str], keyword: &str, size: u32, rows: &[[f32; 3]]) -> String {
    let mut text = String::new();
    for comment in comments {
        text.push_str(comment);
        text.push('\n');
    }
    text.push_str(&format!("{keyword} {size}\n"));
    for rgb in rows {
        text.push_str(&row_text(*rgb));
        text.push('\n');
    }
    text
}

fn identity_3d(size: u16) -> String {
    let lut = Lut3d::identity(size).expect("identity size is valid");
    write_cube(&[], "LUT_3D_SIZE", u32::from(size), lut.table())
}

fn identity_1d(size: u32) -> String {
    let lut = Lut1d::identity(size).expect("identity size is valid");
    write_cube(&[], "LUT_1D_SIZE", size, lut.table())
}

fn baked_17(comment: &str, f: impl FnMut([f32; 3]) -> [f32; 3]) -> String {
    let lut = Lut3d::bake(17, Domain::UNIT, f).expect("bake size is valid and values finite");
    write_cube(&[comment], "LUT_3D_SIZE", 17, lut.table())
}

/// Identities and analytic transforms. Only basic `f32` operations: no `powf`, `exp`, `ln`
/// or `mul_add`, whose results are not bit-stable across platforms.
fn synthetic_files() -> Vec<(&'static str, &'static str, String)> {
    vec![
        (
            "identity_2.cube",
            "Synthetic / identity 3D size 2",
            identity_3d(2),
        ),
        (
            "identity_17.cube",
            "Synthetic / identity 3D size 17",
            identity_3d(17),
        ),
        (
            "identity_33.cube",
            "Synthetic / identity 3D size 33",
            identity_3d(33),
        ),
        (
            "identity_1d_2.cube",
            "Synthetic / identity 1D size 2",
            identity_1d(2),
        ),
        (
            "identity_1d_17.cube",
            "Synthetic / identity 1D size 17",
            identity_1d(17),
        ),
        (
            "swap_rb_17.cube",
            "Synthetic / channel swap",
            baked_17("# swap the red and blue channels", |c| [c[2], c[1], c[0]]),
        ),
        (
            "invert_17.cube",
            "Synthetic / invert",
            baked_17("# invert each channel: 1 - x", |c| {
                [1.0 - c[0], 1.0 - c[1], 1.0 - c[2]]
            }),
        ),
        (
            "gamma2_17.cube",
            "Synthetic / gamma 2",
            baked_17("# gamma 2 written as x * x", |c| {
                [c[0] * c[0], c[1] * c[1], c[2] * c[2]]
            }),
        ),
        (
            "saturation_half_17.cube",
            "Synthetic / saturation matrix",
            baked_17(
                "# halve saturation about the Rec.709 luma (0.2126, 0.7152, 0.0722)",
                |c| {
                    let luma = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
                    [
                        luma + 0.5 * (c[0] - luma),
                        luma + 0.5 * (c[1] - luma),
                        luma + 0.5 * (c[2] - luma),
                    ]
                },
            ),
        ),
    ]
}

/// The encoding comment of the `encoding_valid` fixture (DEC-015).
const ENCODING_VALID: &str = "# lut-rs v1: input=display/srgb/srgb output=log/arri-logc4";

const NODES: [&str; 8] = [
    "0 0 0", "1 0 0", "0 1 0", "1 1 0", "0 0 1", "1 0 1", "0 1 1", "1 1 1",
];

/// Header lines then data lines, `\n` ends, trailing newline.
fn join(header: &[&str], rows: &[&str]) -> String {
    let mut text = String::new();
    for line in header.iter().chain(rows) {
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// The smallest valid file: a 2-point 3D table.
fn base() -> String {
    join(&["LUT_3D_SIZE 2"], &NODES)
}

/// `base()` with data row `index` (0 to 7) replaced.
fn base_with_row(index: usize, row: &str) -> String {
    let mut rows = NODES.to_vec();
    rows[index] = row;
    join(&["LUT_3D_SIZE 2"], &rows)
}

/// A header-less file whose first line is a comment of exactly `len` bytes.
fn with_long_comment(len: usize) -> String {
    let mut text = String::from("# ");
    text.push_str(&"x".repeat(len - 2));
    text.push('\n');
    text.push_str(&base());
    text
}

fn reader_cases() -> Vec<Case> {
    let mut out_of_range = NODES.to_vec();
    out_of_range[0] = "-0.25 0 0";
    out_of_range[1] = "1.75 0 0";
    out_of_range[4] = "0 0 12.5";
    out_of_range[7] = "1 1 -3";
    let mut rows_short = NODES.to_vec();
    rows_short.pop();
    let mut rows_extra = NODES.to_vec();
    rows_extra.push("0.5 0.5 0.5");
    let mut commented = NODES.to_vec();
    commented.insert(3, "# between data rows");
    let mut padded: Vec<String> = NODES.iter().map(|r| format!("\t{r} ")).collect();
    padded[1] = format!("  {}\t\t", NODES[1]);
    let padded: Vec<&str> = padded.iter().map(String::as_str).collect();
    let mut blank = NODES.to_vec();
    blank.insert(0, "");
    blank.insert(5, "");
    let mut trailing = NODES.to_vec();
    trailing[1] = "1 0 0 # note";
    let with_nodes = |header: &[&str]| join(header, &NODES);
    // A shaper's two rows, then the first `count` of the 3D table's eight.
    let shaper_then_nodes = |shaper: [&'static str; 2], count: usize| -> Vec<&'static str> {
        shaper
            .into_iter()
            .chain(NODES.into_iter().take(count))
            .collect()
    };
    let crlf = base().replace('\n', "\r\n");
    let lone_cr = base().replace('\n', "\r");
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend_from_slice(base().as_bytes());
    let mut invalid_utf8 = b"# ".to_vec();
    invalid_utf8.extend_from_slice(&[0xFF, 0xFE]);
    invalid_utf8.push(b'\n');
    invalid_utf8.extend_from_slice(base().as_bytes());
    let mut after_data = base();
    after_data.push_str("DOMAIN_MAX 1 1 1\n");
    let mut no_newline = base();
    no_newline.pop();
    // DEC-015: the encoding comment, in the seven forms SPEC-012 pins.
    let mut encoding_after_data = NODES.to_vec();
    encoding_after_data.insert(1, ENCODING_VALID);

    vec![
        // 1. DOMAIN_* and *_INPUT_RANGE (a mix; DEC-005 decides, the brief row differs).
        case(
            "domain_and_range.cube",
            "`DOMAIN_*` and `*_INPUT_RANGE`",
            "accept+warn",
            "error",
            with_nodes(&[
                "LUT_3D_SIZE 2",
                "DOMAIN_MIN 0 0 0",
                "DOMAIN_MAX 1 1 1",
                "LUT_3D_INPUT_RANGE 0 1",
            ]),
        ),
        case(
            "domain_only.cube",
            "`DOMAIN_*` and `*_INPUT_RANGE` / Adobe form alone",
            "accept",
            "accept",
            with_nodes(&[
                "LUT_3D_SIZE 2",
                "DOMAIN_MIN -0.5 -0.5 -0.5",
                "DOMAIN_MAX 1.5 1.5 1.5",
            ]),
        ),
        case(
            "input_range_only.cube",
            "`DOMAIN_*` and `*_INPUT_RANGE` / Resolve form alone",
            "accept",
            "accept",
            with_nodes(&["LUT_3D_SIZE 2", "LUT_3D_INPUT_RANGE -0.5 1.5"]),
        ),
        case(
            "input_range_1d.cube",
            "`DOMAIN_*` and `*_INPUT_RANGE` / Resolve 1D range alone",
            "accept",
            "accept",
            join(
                &["LUT_1D_SIZE 2", "LUT_1D_INPUT_RANGE -0.5 1.5"],
                &["0 0 0", "1 1 1"],
            ),
        ),
        case(
            "input_range_unused.cube",
            "`DOMAIN_*` and `*_INPUT_RANGE` / range for a table the file does not have",
            "accept+warn",
            "error",
            with_nodes(&["LUT_3D_SIZE 2", "LUT_1D_INPUT_RANGE -0.5 1.5"]),
        ),
        case(
            "video_range.cube",
            "DEC-005 / dialect: video-range flags",
            "accept",
            "accept",
            with_nodes(&["LUT_3D_SIZE 2", "LUT_IN_VIDEO_RANGE", "LUT_OUT_VIDEO_RANGE"]),
        ),
        // 2. min >= max in a domain.
        case(
            "domain_min_ge_max.cube",
            "min ≥ max in a domain",
            "error",
            "error",
            with_nodes(&["LUT_3D_SIZE 2", "DOMAIN_MIN 0 1 0", "DOMAIN_MAX 1 0 1"]),
        ),
        case(
            "domain_min_eq_max.cube",
            "min ≥ max in a domain / equal on one channel",
            "error",
            "error",
            with_nodes(&["LUT_3D_SIZE 2", "DOMAIN_MIN 0 0 0.5", "DOMAIN_MAX 1 1 0.5"]),
        ),
        case(
            "input_range_inverted.cube",
            "min ≥ max in a domain / inverted input range",
            "error",
            "error",
            with_nodes(&["LUT_3D_SIZE 2", "LUT_3D_INPUT_RANGE 1.5 -0.5"]),
        ),
        // 3. 1D shaper + 3D.
        case(
            "shaper_3d.cube",
            "1D shaper + 3D",
            "accept",
            "accept",
            join(
                &["LUT_1D_SIZE 2", "LUT_3D_SIZE 2", "0 0 0", "1 1 1"],
                &NODES,
            ),
        ),
        case(
            "shaper_3d_reversed.cube",
            "1D shaper + 3D / size keywords in the other order",
            "accept",
            "accept",
            join(
                &["LUT_3D_SIZE 2", "LUT_1D_SIZE 2"],
                &shaper_then_nodes(["0 0 0", "1 1 1"], 8),
            ),
        ),
        case(
            "shaper_ranges.cube",
            "1D shaper + 3D / with both input ranges",
            "accept",
            "accept",
            join(
                &[
                    "LUT_1D_SIZE 2",
                    "LUT_3D_SIZE 2",
                    "LUT_1D_INPUT_RANGE -0.5 1.5",
                    "LUT_3D_INPUT_RANGE 0 2",
                ],
                &shaper_then_nodes(["0 0 0", "2 2 2"], 8),
            ),
        ),
        case(
            "domain_and_shaper.cube",
            "`DOMAIN_*` and `*_INPUT_RANGE` / `DOMAIN_*` with a shaper",
            "accept+warn",
            "error",
            join(
                &[
                    "DOMAIN_MIN 0 0 0",
                    "DOMAIN_MAX 1 1 1",
                    "LUT_1D_SIZE 2",
                    "LUT_3D_SIZE 2",
                ],
                &shaper_then_nodes(["0 0 0", "1 1 1"], 8),
            ),
        ),
        // 4. Sizes: no rows follow, so the reader must refuse before it could allocate.
        case(
            "size_257.cube",
            "Size outside the spec range or above `max_*_size`",
            "error",
            "error",
            "LUT_3D_SIZE 257\n",
        ),
        case(
            "size_huge.cube",
            "Size outside the spec range or above `max_*_size` / huge within u32",
            "error",
            "error",
            "LUT_3D_SIZE 4000000000\n",
        ),
        case(
            "size_1.cube",
            "Size outside the spec range or above `max_*_size` / below the minimum",
            "error",
            "error",
            "LUT_3D_SIZE 1\n0.5 0.5 0.5\n",
        ),
        case(
            "size_1d_65537.cube",
            "Size outside the spec range or above `max_*_size` / 1D above 65536",
            "error",
            "error",
            "LUT_1D_SIZE 65537\n",
        ),
        // 5. Comments.
        case(
            "comments.cube",
            "Whole-line comments, including between data rows",
            "accept",
            "accept",
            join(&["# header comment", "LUT_3D_SIZE 2"], &commented),
        ),
        // 6. Indented comment.
        case(
            "comment_indented.cube",
            "Indented comment (leading space or tab before `#`)",
            "accept+warn",
            "error",
            join(&[" # indented comment", "LUT_3D_SIZE 2"], &NODES),
        ),
        case(
            "comment_indented_tab.cube",
            "Indented comment (leading space or tab before `#`) / tab",
            "accept+warn",
            "error",
            join(&["\t# indented comment", "LUT_3D_SIZE 2"], &NODES),
        ),
        // 7. Trailing comment.
        case(
            "comment_trailing.cube",
            "Trailing comment after data on the same line",
            "accept+warn",
            "error",
            join(&["LUT_3D_SIZE 2"], &trailing),
        ),
        // 8. Blank lines.
        case(
            "blank_lines.cube",
            "Blank lines",
            "accept",
            "accept+warn",
            join(&["LUT_3D_SIZE 2"], &blank),
        ),
        // 9. Padding.
        case(
            "whitespace_padding.cube",
            "Leading or trailing spaces/tabs on keyword and data lines",
            "accept",
            "accept",
            join(&["  LUT_3D_SIZE 2\t "], &padded),
        ),
        // 10. Repeated keyword.
        case(
            "keyword_repeated.cube",
            "Repeated keyword",
            "error",
            "error",
            join(&["LUT_3D_SIZE 2", "LUT_3D_SIZE 2"], &NODES),
        ),
        // 11. Unknown keywords.
        case(
            "keyword_unknown.cube",
            "Unknown keywords",
            "accept+warn",
            "error",
            join(&["LUT_3D_SIZE 2", "FOO_BAR 1 2 3"], &NODES),
        ),
        // 12. TITLE.
        case(
            "title_unquoted.cube",
            "Unquoted `TITLE`",
            "accept+warn",
            "error",
            join(&["TITLE My look", "LUT_3D_SIZE 2"], &NODES),
        ),
        case(
            "title_quoted.cube",
            "Unquoted `TITLE` / quoted control",
            "accept",
            "accept",
            join(&["TITLE \"My look\"", "LUT_3D_SIZE 2"], &NODES),
        ),
        // 13. Line ends.
        case("crlf.cube", "CRLF or lone CR", "accept+warn", "error", crlf),
        case(
            "lone_cr.cube",
            "CRLF or lone CR / lone CR",
            "accept+warn",
            "error",
            lone_cr,
        ),
        // 14. BOM.
        case("bom.cube", "Leading UTF-8 BOM", "accept+warn", "error", bom),
        // 15. Non-ASCII: a no-break space (C2 A0) used as a separator.
        case(
            "non_ascii.cube",
            "Non-ASCII outside comments and `TITLE`",
            "error",
            "error",
            base_with_row(1, "1\u{a0}0 0"),
        ),
        // 16. Long lines: 251 is the row, 250 is the at-the-bound control.
        case(
            "long_line.cube",
            "Line longer than 250 bytes",
            "accept+warn",
            "error",
            with_long_comment(251),
        ),
        case(
            "long_line_250.cube",
            "Line longer than 250 bytes / exactly 250, at the bound",
            "accept",
            "accept",
            with_long_comment(250),
        ),
        // 17. Row counts.
        case(
            "rows_short.cube",
            "Row count ≠ N or N³",
            "error",
            "error",
            join(&["LUT_3D_SIZE 2"], &rows_short),
        ),
        case(
            "rows_extra.cube",
            "Row count ≠ N or N³ / one row too many",
            "error",
            "error",
            join(&["LUT_3D_SIZE 2"], &rows_extra),
        ),
        case(
            "rows_1d_wrong.cube",
            "Row count ≠ N or N³ / 1D",
            "error",
            "error",
            join(&["LUT_1D_SIZE 2"], &["0 0 0", "0.5 0.5 0.5", "1 1 1"]),
        ),
        case(
            "rows_shaper_short.cube",
            "Row count ≠ N or N³ / shaper plus 3D, one row short",
            "error",
            "error",
            join(
                &["LUT_1D_SIZE 2", "LUT_3D_SIZE 2"],
                &shaper_then_nodes(["0 0 0", "1 1 1"], 7),
            ),
        ),
        // 18. Keyword after data.
        case(
            "keyword_after_data.cube",
            "Keyword after data",
            "accept+warn",
            "error",
            after_data,
        ),
        // 19. No trailing newline.
        case(
            "no_trailing_newline.cube",
            "No trailing newline",
            "accept",
            "accept",
            no_newline,
        ),
        // 20. Out-of-range values.
        case(
            "out_of_range.cube",
            "Out-of-range table values (HDR, negative)",
            "accept",
            "accept",
            join(&["LUT_3D_SIZE 2"], &out_of_range),
        ),
        // 21. Keyword case (open in the brief; DEC-005 decides).
        case(
            "keyword_case.cube",
            "Keyword case",
            "accept+warn",
            "error",
            join(&["lut_3d_size 2"], &NODES),
        ),
        // DEC-005 additions: number grammar and text fields.
        case(
            "number_trailing_dot.cube",
            "DEC-005 / number grammar: trailing dot",
            "accept+warn",
            "error",
            base_with_row(1, "1. 0 0"),
        ),
        case(
            "number_plus_sign.cube",
            "DEC-005 / number grammar: leading plus",
            "accept",
            "error",
            base_with_row(1, "+1 0 0"),
        ),
        case(
            "number_nan.cube",
            "DEC-005 / number grammar: nan",
            "error",
            "error",
            base_with_row(1, "nan 0 0"),
        ),
        case(
            "number_inf.cube",
            "DEC-005 / number grammar: inf",
            "error",
            "error",
            base_with_row(1, "inf 0 0"),
        ),
        case(
            "number_hex.cube",
            "DEC-005 / number grammar: hexadecimal",
            "error",
            "error",
            base_with_row(1, "0x1 0 0"),
        ),
        case(
            "number_too_large.cube",
            "DEC-005 / number grammar: magnitude above 1e37",
            "error",
            "error",
            base_with_row(1, "1e38 0 0"),
        ),
        case(
            "number_1e37.cube",
            "DEC-005 / number grammar: magnitude exactly 1e37",
            "accept",
            "accept",
            base_with_row(1, "1e37 0 0"),
        ),
        case(
            "number_leading_zeros.cube",
            "DEC-005 / number grammar: leading zeros",
            "accept",
            "accept",
            base_with_row(1, "007 0 0"),
        ),
        case(
            "number_negative_zero.cube",
            "DEC-005 / number grammar: negative zero",
            "accept",
            "accept",
            base_with_row(1, "-0 0 0"),
        ),
        case(
            "number_leading_dot.cube",
            "DEC-005 / number grammar: leading dot",
            "accept",
            "accept",
            base_with_row(1, ".5 0 0"),
        ),
        case(
            "comment_non_ascii.cube",
            "DEC-005 / text fields: valid non-ASCII in a comment",
            "accept+warn",
            "error",
            join(&["# caf\u{e9}", "LUT_3D_SIZE 2"], &NODES),
        ),
        case(
            "comment_invalid_utf8.cube",
            "DEC-005 / text fields: invalid UTF-8 in a comment",
            "error",
            "error",
            invalid_utf8,
        ),
        // DEC-015 additions: the encoding comment.
        case(
            "encoding_valid.cube",
            "DEC-015 / encoding comment: well-formed",
            "accept",
            "accept",
            with_nodes(&[ENCODING_VALID, "LUT_3D_SIZE 2"]),
        ),
        case(
            "encoding_unknown_side.cube",
            "DEC-015 / encoding comment: one side unknown",
            "accept",
            "accept",
            with_nodes(&[
                "# lut-rs v1: input=unknown output=scene-linear/aces-ap1",
                "LUT_3D_SIZE 2",
            ]),
        ),
        case(
            "encoding_malformed.cube",
            "DEC-015 / encoding comment: malformed",
            "accept+warn",
            "accept+warn",
            with_nodes(&[
                "# made by hand",
                "# lut-rs v1: input=display/srgb output=unknown",
                "LUT_3D_SIZE 2",
            ]),
        ),
        case(
            "encoding_version.cube",
            "DEC-015 / encoding comment: another version",
            "accept+warn",
            "accept+warn",
            with_nodes(&["# lut-rs v2: input=unknown output=unknown", "LUT_3D_SIZE 2"]),
        ),
        case(
            "encoding_duplicate.cube",
            "DEC-015 / encoding comment: a second one",
            "accept+warn",
            "accept+warn",
            with_nodes(&[
                ENCODING_VALID,
                "# lut-rs v1: input=unknown output=unknown",
                "LUT_3D_SIZE 2",
            ]),
        ),
        case(
            "encoding_after_data.cube",
            "DEC-015 / encoding comment: after the first data row",
            "accept",
            "accept",
            join(&["LUT_3D_SIZE 2"], &encoding_after_data),
        ),
        case(
            "comment_mentions_lut_rs.cube",
            "DEC-015 / encoding comment: an ordinary comment that names lut-rs",
            "accept",
            "accept",
            with_nodes(&["# lut-rs is the writer of this file", "LUT_3D_SIZE 2"]),
        ),
    ]
}

/// Every tier-1 file name with its bytes, manifest row and expected outcomes.
fn all_tier1() -> Vec<Case> {
    let mut all: Vec<Case> = synthetic_files()
        .into_iter()
        .map(|(file, row, text)| case(file, row, "accept", "accept", text))
        .collect();
    all.extend(reader_cases());
    all
}

// ---------------------------------------------------------------- byte-level predicates

fn lines_of(bytes: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = bytes.split(|&b| b == b'\n').collect();
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines
}

fn trim_cr(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\r").unwrap_or(line)
}

fn trim_start_ws(line: &[u8]) -> &[u8] {
    let skip = line
        .iter()
        .take_while(|b| **b == b' ' || **b == b'\t')
        .count();
    &line[skip..]
}

fn trim_ws(line: &[u8]) -> &[u8] {
    let mut end = line.len();
    while end > 0 && (line[end - 1] == b' ' || line[end - 1] == b'\t' || line[end - 1] == b'\r') {
        end -= 1;
    }
    trim_start_ws(&line[..end])
}

fn is_data_line(line: &[u8]) -> bool {
    trim_start_ws(trim_cr(line))
        .first()
        .is_some_and(|b| b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.'))
}

fn first_word(line: &[u8]) -> &[u8] {
    let line = trim_start_ws(line);
    let end = line
        .iter()
        .position(|b| *b == b' ' || *b == b'\t' || *b == b'\r')
        .unwrap_or(line.len());
    &line[..end]
}

fn data_rows(bytes: &[u8]) -> usize {
    lines_of(bytes)
        .into_iter()
        .filter(|l| is_data_line(l))
        .count()
}

fn has_line_starting(bytes: &[u8], prefix: &str) -> bool {
    lines_of(bytes)
        .iter()
        .any(|l| trim_start_ws(l).starts_with(prefix.as_bytes()))
}

fn count_lines_starting(bytes: &[u8], prefix: &str) -> usize {
    lines_of(bytes)
        .iter()
        .filter(|l| trim_start_ws(l).starts_with(prefix.as_bytes()))
        .count()
}

fn size_of(bytes: &[u8], keyword: &str) -> Option<u64> {
    lines_of(bytes).iter().find_map(|l| {
        let line = trim_ws(l);
        let rest = line.strip_prefix(keyword.as_bytes())?;
        std::str::from_utf8(rest).ok()?.trim().parse().ok()
    })
}

fn data_line_contains(bytes: &[u8], needle: &str) -> bool {
    // Any line that is neither a comment nor a keyword line (a bad token may not look
    // like a number, so `is_data_line` would skip it).
    lines_of(bytes).iter().any(|l| {
        !trim_start_ws(l).starts_with(b"#")
            && !first_word(l).first().is_some_and(u8::is_ascii_uppercase)
            && l.windows(needle.len()).any(|w| w == needle.as_bytes())
    })
}

fn ensure(ok: bool, why: impl FnOnce() -> String) -> Result<(), String> {
    if ok { Ok(()) } else { Err(why()) }
}

/// The property each reader-row file must have, so a file cannot drift away from the row
/// it names. The message starts with the file's key in backticks.
fn check_property(stem: &str, b: &[u8]) -> Result<(), String> {
    let result: Result<(), String> = match stem {
        "domain_and_range" => ensure(
            has_line_starting(b, "DOMAIN_MIN") && has_line_starting(b, "LUT_3D_INPUT_RANGE"),
            || "needs both a DOMAIN_MIN line and a LUT_3D_INPUT_RANGE line".into(),
        ),
        "domain_only" => ensure(
            has_line_starting(b, "DOMAIN_MIN")
                && has_line_starting(b, "DOMAIN_MAX")
                && !has_line_starting(b, "LUT_3D_INPUT_RANGE"),
            || "needs DOMAIN_MIN and DOMAIN_MAX and no LUT_3D_INPUT_RANGE".into(),
        ),
        "input_range_only" => ensure(
            has_line_starting(b, "LUT_3D_INPUT_RANGE") && !has_line_starting(b, "DOMAIN_"),
            || "needs LUT_3D_INPUT_RANGE and no DOMAIN_ line".into(),
        ),
        "shaper_3d_reversed" => {
            let lines = lines_of(b);
            let at = |key: &str| lines.iter().position(|l| first_word(l) == key.as_bytes());
            ensure(
                size_of(b, "LUT_1D_SIZE") == Some(2)
                    && size_of(b, "LUT_3D_SIZE") == Some(2)
                    && data_rows(b) == 2 + 8
                    && at("LUT_3D_SIZE") < at("LUT_1D_SIZE"),
                || "needs LUT_3D_SIZE 2 before LUT_1D_SIZE 2 and 2 + 8 data rows".into(),
            )
        }
        "shaper_ranges" => ensure(
            size_of(b, "LUT_1D_SIZE") == Some(2)
                && size_of(b, "LUT_3D_SIZE") == Some(2)
                && has_line_starting(b, "LUT_1D_INPUT_RANGE")
                && has_line_starting(b, "LUT_3D_INPUT_RANGE")
                && data_rows(b) == 2 + 8,
            || "needs both sizes, both input ranges and 2 + 8 data rows".into(),
        ),
        "input_range_1d" => ensure(
            size_of(b, "LUT_1D_SIZE") == Some(2)
                && has_line_starting(b, "LUT_1D_INPUT_RANGE")
                && !has_line_starting(b, "LUT_3D_")
                && !has_line_starting(b, "DOMAIN_")
                && data_rows(b) == 2,
            || {
                "needs LUT_1D_SIZE 2, a LUT_1D_INPUT_RANGE line and 2 rows, with no 3D keyword"
                    .into()
            },
        ),
        "input_range_inverted" => ensure(
            range_pair(b, "LUT_3D_INPUT_RANGE").is_some_and(|(lo, hi)| lo >= hi)
                && !has_line_starting(b, "DOMAIN_"),
            || "needs a LUT_3D_INPUT_RANGE line with min >= max".into(),
        ),
        "input_range_unused" => ensure(
            size_of(b, "LUT_3D_SIZE") == Some(2)
                && has_line_starting(b, "LUT_1D_INPUT_RANGE")
                && !has_line_starting(b, "LUT_1D_SIZE")
                && !has_line_starting(b, "LUT_3D_INPUT_RANGE"),
            || "needs a 3D file with a LUT_1D_INPUT_RANGE line and no 1D size".into(),
        ),
        "video_range" => ensure(
            has_line_starting(b, "LUT_IN_VIDEO_RANGE")
                && has_line_starting(b, "LUT_OUT_VIDEO_RANGE")
                && !has_line_starting(b, "DOMAIN_")
                && size_of(b, "LUT_3D_SIZE") == Some(2),
            || "needs both video-range flags, LUT_3D_SIZE 2 and no DOMAIN_ line".into(),
        ),
        "domain_and_shaper" => ensure(
            has_line_starting(b, "DOMAIN_MIN")
                && size_of(b, "LUT_1D_SIZE") == Some(2)
                && size_of(b, "LUT_3D_SIZE") == Some(2)
                && !has_line_starting(b, "LUT_1D_INPUT_RANGE")
                && !has_line_starting(b, "LUT_3D_INPUT_RANGE")
                && data_rows(b) == 2 + 8,
            || "needs DOMAIN_MIN, both sizes, no input range and 2 + 8 data rows".into(),
        ),
        "rows_shaper_short" => ensure(
            size_of(b, "LUT_1D_SIZE") == Some(2)
                && size_of(b, "LUT_3D_SIZE") == Some(2)
                && data_rows(b) == 2 + 7,
            || "needs both sizes 2 with 2 + 7 rows".into(),
        ),
        "domain_min_ge_max" | "domain_min_eq_max" => {
            let (lo, hi) = (
                domain_triplet(b, "DOMAIN_MIN"),
                domain_triplet(b, "DOMAIN_MAX"),
            );
            match (lo, hi) {
                (Some(lo), Some(hi)) => {
                    let greater = (0..3).any(|c| lo[c] > hi[c]);
                    let equal = (0..3).any(|c| lo[c] == hi[c]);
                    let less_only = (0..3).all(|c| lo[c] < hi[c]);
                    if stem == "domain_min_ge_max" {
                        ensure(greater && !less_only, || {
                            "needs a channel with min > max".into()
                        })
                    } else {
                        ensure(equal && !greater, || {
                            "needs a channel with min == max and none with min > max".into()
                        })
                    }
                }
                _ => Err("needs a DOMAIN_MIN and a DOMAIN_MAX line of three numbers".into()),
            }
        }
        "shaper_3d" => ensure(
            size_of(b, "LUT_1D_SIZE") == Some(2)
                && size_of(b, "LUT_3D_SIZE") == Some(2)
                && data_rows(b) == 2 + 8,
            || "needs LUT_1D_SIZE 2, LUT_3D_SIZE 2 and 2 + 8 data rows".into(),
        ),
        "size_257" => ensure(
            size_of(b, "LUT_3D_SIZE") == Some(257) && data_rows(b) == 0,
            || "needs LUT_3D_SIZE 257 and no rows".into(),
        ),
        "size_huge" => ensure(
            size_of(b, "LUT_3D_SIZE").is_some_and(|n| n > 65_536 && n <= u64::from(u32::MAX))
                && data_rows(b) == 0,
            || "needs a LUT_3D_SIZE above 65536 within u32 and no rows".into(),
        ),
        "size_1" => ensure(
            size_of(b, "LUT_3D_SIZE") == Some(1) && data_rows(b) == 1,
            || "needs LUT_3D_SIZE 1 with its one row".into(),
        ),
        "size_1d_65537" => ensure(
            size_of(b, "LUT_1D_SIZE") == Some(65_537) && data_rows(b) == 0,
            || "needs LUT_1D_SIZE 65537 and no rows".into(),
        ),
        "comments" => {
            let lines = lines_of(b);
            let first = lines.iter().position(|l| is_data_line(l));
            let last = lines.iter().rposition(|l| is_data_line(l));
            let between = match (first, last) {
                (Some(f), Some(l)) => lines[f..l].iter().any(|l| l.starts_with(b"#")),
                _ => false,
            };
            ensure(
                lines.first().is_some_and(|l| l.starts_with(b"#")) && between,
                || "needs a comment line first and one between data rows".into(),
            )
        }
        "comment_indented" => ensure(lines_of(b).iter().any(|l| l.starts_with(b" #")), || {
            "needs a comment indented by a space".into()
        }),
        "comment_indented_tab" => ensure(lines_of(b).iter().any(|l| l.starts_with(b"\t#")), || {
            "needs a comment indented by a tab".into()
        }),
        "comment_trailing" => ensure(
            lines_of(b)
                .iter()
                .any(|l| is_data_line(l) && l.contains(&b'#')),
            || "needs a data line with a trailing comment".into(),
        ),
        "blank_lines" => {
            let lines = lines_of(b);
            let blank = lines.iter().filter(|l| trim_ws(l).is_empty()).count();
            ensure(blank >= 2, || format!("needs blank lines, found {blank}"))
        }
        "whitespace_padding" => {
            let lines = lines_of(b);
            let pad = |l: &&[u8]| {
                matches!(l.first(), Some(b' ' | b'\t')) && matches!(l.last(), Some(b' ' | b'\t'))
            };
            ensure(
                lines
                    .iter()
                    .any(|l| first_word(l) == b"LUT_3D_SIZE" && pad(l))
                    && lines.iter().filter(|l| is_data_line(l) && pad(l)).count() >= 2
                    && lines.iter().any(|l| l.contains(&b'\t')),
                || "needs padded keyword and data lines using spaces and tabs".into(),
            )
        }
        "keyword_repeated" => ensure(count_lines_starting(b, "LUT_3D_SIZE") == 2, || {
            "needs LUT_3D_SIZE exactly twice".into()
        }),
        "keyword_unknown" => ensure(
            has_line_starting(b, "FOO_BAR") && count_lines_starting(b, "LUT_3D_SIZE") == 1,
            || "needs an unknown keyword line".into(),
        ),
        "title_unquoted" => ensure(
            lines_of(b)
                .iter()
                .any(|l| l.starts_with(b"TITLE ") && l.get(6) != Some(&b'"')),
            || "needs a TITLE line whose text is not quoted".into(),
        ),
        "title_quoted" => ensure(
            lines_of(b)
                .iter()
                .any(|l| l.starts_with(b"TITLE \"") && l.ends_with(b"\"")),
            || "needs a quoted TITLE line".into(),
        ),
        "crlf" => {
            let lf = b.iter().filter(|c| **c == b'\n').count();
            let crlf = b.windows(2).filter(|w| *w == b"\r\n").count();
            let cr = b.iter().filter(|c| **c == b'\r').count();
            ensure(lf > 1 && crlf == lf && cr == lf, || {
                format!(
                    "every line must end \\r\\n and nothing else; found {lf} LF, {crlf} CRLF, {cr} CR"
                )
            })
        }
        "lone_cr" => ensure(b.contains(&b'\r') && !b.contains(&b'\n'), || {
            "needs CR line ends and no LF".into()
        }),
        "bom" => ensure(b.starts_with(&[0xEF, 0xBB, 0xBF]), || {
            "must start with the bytes EF BB BF".into()
        }),
        "non_ascii" => {
            let in_data = lines_of(b).iter().any(|l| is_data_line(l) && !l.is_ascii());
            let elsewhere_ascii = lines_of(b)
                .iter()
                .filter(|l| !is_data_line(l))
                .all(|l| l.is_ascii());
            ensure(in_data && elsewhere_ascii, || {
                "needs a non-ASCII byte on a data line and nowhere else".into()
            })
        }
        "long_line" | "long_line_250" => {
            let want = if stem == "long_line" { 251 } else { 250 };
            let longest = lines_of(b).iter().map(|l| l.len()).max().unwrap_or(0);
            let at_want = lines_of(b).iter().filter(|l| l.len() == want).count();
            ensure(longest == want && at_want == 1, || {
                format!(
                    "longest line is {longest} bytes ({at_want} of {want}); it must be exactly {want}, once"
                )
            })
        }
        "rows_short" => ensure(
            size_of(b, "LUT_3D_SIZE") == Some(2) && data_rows(b) == 7,
            || "needs LUT_3D_SIZE 2 with 7 rows".into(),
        ),
        "rows_extra" => ensure(
            size_of(b, "LUT_3D_SIZE") == Some(2) && data_rows(b) == 9,
            || "needs LUT_3D_SIZE 2 with 9 rows".into(),
        ),
        "rows_1d_wrong" => ensure(
            size_of(b, "LUT_1D_SIZE") == Some(2) && data_rows(b) == 3,
            || "needs LUT_1D_SIZE 2 with 3 rows".into(),
        ),
        "keyword_after_data" => {
            let lines = lines_of(b);
            let first = lines.iter().position(|l| is_data_line(l));
            let late = first.is_some_and(|f| {
                lines[f..]
                    .iter()
                    .any(|l| first_word(l).first().is_some_and(u8::is_ascii_uppercase))
            });
            ensure(late, || {
                "needs a keyword line after the first data row".into()
            })
        }
        "no_trailing_newline" => ensure(
            !b.is_empty() && b.last() != Some(&b'\n') && data_rows(b) == 8,
            || "must be non-empty and not end with a newline".into(),
        ),
        "out_of_range" => {
            let values: Vec<f32> = lines_of(b)
                .iter()
                .filter(|l| is_data_line(l))
                .flat_map(|l| {
                    std::str::from_utf8(l)
                        .unwrap_or("")
                        .split_ascii_whitespace()
                        .filter_map(|w| w.parse::<f32>().ok())
                        .collect::<Vec<_>>()
                })
                .collect();
            ensure(
                values.iter().any(|v| *v < 0.0) && values.iter().any(|v| *v > 1.0),
                || "needs a negative value and a value above 1".into(),
            )
        }
        "keyword_case" => ensure(
            has_line_starting(b, "lut_3d_size") && !has_line_starting(b, "LUT_3D_SIZE"),
            || "needs a lower-case size keyword and no upper-case one".into(),
        ),
        "number_trailing_dot" => ensure(data_line_contains(b, "1. 0 0"), || {
            "needs the token `1.`".into()
        }),
        "number_plus_sign" => ensure(data_line_contains(b, "+1 0 0"), || {
            "needs the token `+1`".into()
        }),
        "number_nan" => ensure(data_line_contains(b, "nan"), || {
            "needs the token `nan`".into()
        }),
        "number_inf" => ensure(data_line_contains(b, "inf"), || {
            "needs the token `inf`".into()
        }),
        "number_hex" => ensure(data_line_contains(b, "0x1"), || {
            "needs the token `0x1`".into()
        }),
        "number_too_large" => ensure(data_line_contains(b, "1e38"), || {
            "needs the token `1e38`".into()
        }),
        "number_1e37" => ensure(data_line_contains(b, "1e37"), || {
            "needs the token `1e37`".into()
        }),
        "number_leading_zeros" => ensure(data_line_contains(b, "007"), || {
            "needs the token `007`".into()
        }),
        "number_negative_zero" => ensure(data_line_contains(b, "-0 "), || {
            "needs the token `-0`".into()
        }),
        "number_leading_dot" => ensure(data_line_contains(b, ".5 0 0"), || {
            "needs the token `.5`".into()
        }),
        "comment_non_ascii" => ensure(
            lines_of(b)
                .iter()
                .any(|l| l.starts_with(b"#") && !l.is_ascii())
                && std::str::from_utf8(b).is_ok(),
            || "needs valid UTF-8 non-ASCII text in a comment".into(),
        ),
        "comment_invalid_utf8" => ensure(
            lines_of(b).iter().any(|l| l.starts_with(b"#")) && std::str::from_utf8(b).is_err(),
            || "needs invalid UTF-8 in a comment".into(),
        ),
        "encoding_valid" => ensure(
            count_lines_starting(b, ENCODING_VALID) == 1
                && count_lines_starting(b, "# lut-rs") == 1,
            || "needs exactly one encoding comment, the valid one".into(),
        ),
        "encoding_unknown_side" => ensure(
            has_line_starting(b, "# lut-rs v1: input=unknown output=scene-linear/aces-ap1")
                && count_lines_starting(b, "# lut-rs") == 1,
            || "needs the one comment `input=unknown output=scene-linear/aces-ap1`".into(),
        ),
        "encoding_malformed" => ensure(
            has_line_starting(b, "# made by hand")
                && has_line_starting(b, "# lut-rs v1: input=display/srgb output=unknown")
                && count_lines_starting(b, "# lut-rs") == 1,
            || "needs a plain comment and a v1 comment with no transfer".into(),
        ),
        "encoding_version" => ensure(
            has_line_starting(b, "# lut-rs v2: input=unknown output=unknown")
                && count_lines_starting(b, "# lut-rs") == 1,
            || "needs the one comment `lut-rs v2`".into(),
        ),
        "encoding_duplicate" => {
            let lines = lines_of(b);
            ensure(
                lines
                    .first()
                    .is_some_and(|l| *l == ENCODING_VALID.as_bytes())
                    && lines
                        .get(1)
                        .is_some_and(|l| *l == b"# lut-rs v1: input=unknown output=unknown"),
                || "needs the valid comment on line 1 and a second v1 comment on line 2".into(),
            )
        }
        "encoding_after_data" => {
            let lines = lines_of(b);
            let at = lines.iter().position(|l| *l == ENCODING_VALID.as_bytes());
            let first_row = lines.iter().position(|l| is_data_line(l));
            ensure(
                count_lines_starting(b, "# lut-rs") == 1
                    && matches!((first_row, at), (Some(row), Some(at)) if at > row),
                || "needs the valid comment after the first data row and nowhere else".into(),
            )
        }
        "comment_mentions_lut_rs" => ensure(
            has_line_starting(b, "# lut-rs is the writer of this file")
                && !has_line_starting(b, "# lut-rs v"),
            || "needs a comment that names lut-rs without the `lut-rs v` marker".into(),
        ),
        other => Err(format!("no property is defined for file `{other}`")),
    };
    result.map_err(|why| format!("property `{stem}`: {why}"))
}

/// The two numbers of a `KEYWORD lo hi` line.
fn range_pair(bytes: &[u8], keyword: &str) -> Option<(f32, f32)> {
    let line = lines_of(bytes)
        .into_iter()
        .find(|l| first_word(l) == keyword.as_bytes())?;
    let text = std::str::from_utf8(line).ok()?;
    let mut words = text.split_ascii_whitespace().skip(1);
    Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?))
}

fn domain_triplet(bytes: &[u8], keyword: &str) -> Option<[f32; 3]> {
    let line = lines_of(bytes)
        .into_iter()
        .find(|l| first_word(l) == keyword.as_bytes())?;
    let text = std::str::from_utf8(line).ok()?;
    let mut words = text.split_ascii_whitespace().skip(1);
    Some([
        words.next()?.parse().ok()?,
        words.next()?.parse().ok()?,
        words.next()?.parse().ok()?,
    ])
}

// ---------------------------------------------------------------- SHA-256 (standard library only)

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for (slot, add) in h.iter_mut().zip(v) {
            *slot = slot.wrapping_add(add);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

// ---------------------------------------------------------------- corpus files

fn corpus_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus")
}

/// A scratch directory removed on drop, unique per process, test and call.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("lut-rs-corpus-{}-{tag}-{n}", std::process::id()));
        fs::create_dir_all(&dir).expect("scratch directory is creatable");
        Scratch(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("destination is creatable");
    for entry in fs::read_dir(from).expect("source is readable") {
        let entry = entry.expect("entry is readable");
        let name = entry.file_name();
        // The fetched-file cache is ignored by git and never part of the corpus.
        if name == "cache" {
            continue;
        }
        let target = to.join(&name);
        if entry.file_type().expect("file type is readable").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("file is copyable");
        }
    }
}

/// A scratch copy of the committed corpus to damage.
fn corpus_copy(tag: &str) -> Scratch {
    let scratch = Scratch::new(tag);
    copy_tree(&corpus_root(), scratch.path());
    scratch
}

fn edit(root: &Path, rel: &str, f: impl FnOnce(Vec<u8>) -> Vec<u8>) {
    let path = root.join(rel);
    let bytes = fs::read(&path).expect("file to edit exists");
    fs::write(&path, f(bytes)).expect("edited file is writable");
}

/// Relative paths (with `/`) of every file under `dir`, sorted, skipping the cache.
fn list_files(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if entry.file_name() == "cache" {
                continue;
            }
            if path.is_dir() {
                walk(base, &path, out);
            } else if let Ok(rel) = path.strip_prefix(base) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

fn read_text(root: &Path, rel: &str) -> Result<String, String> {
    fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: cannot read: {e}"))
}

// ---------------------------------------------------------------- checks

/// Tier-1 files against the generator: names the first differing byte offset or the length.
fn check_tier1_files(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    for case in all_tier1() {
        let rel = format!("tier1/{}", case.file);
        let Ok(committed) = fs::read(root.join(&rel)) else {
            errors.push(format!(
                "{rel}: missing; run with LUT_RS_CORPUS_BLESS=1 to write it"
            ));
            continue;
        };
        let common = committed.len().min(case.bytes.len());
        let offset = (0..common).find(|&i| committed[i] != case.bytes[i]);
        if let Some(offset) = offset {
            errors.push(format!(
                "{rel}: first differing byte offset {offset} (committed {:#04x}, generated {:#04x})",
                committed[offset], case.bytes[offset]
            ));
        } else if committed.len() != case.bytes.len() {
            errors.push(format!(
                "{rel}: length {} differs from the generated length {}",
                committed.len(),
                case.bytes.len()
            ));
        }
    }
    errors
}

/// A parsed manifest row.
struct Row {
    file: String,
    row: String,
    lenient: String,
    strict: String,
    ocio: String,
    note: String,
}

fn parse_manifest(text: &str) -> Result<Vec<Row>, Vec<String>> {
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    let mut header_seen = false;
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !header_seen {
            header_seen = true;
            if line != MANIFEST_HEADER {
                errors.push(format!(
                    "MANIFEST.tsv line {}: header must be `{MANIFEST_HEADER}`",
                    n + 1
                ));
            }
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() != 6 {
            errors.push(format!(
                "MANIFEST.tsv line {}: {} columns, expected 6",
                n + 1,
                cells.len()
            ));
            continue;
        }
        rows.push(Row {
            file: cells[0].into(),
            row: cells[1].into(),
            lenient: cells[2].into(),
            strict: cells[3].into(),
            ocio: cells[4].into(),
            note: cells[5].into(),
        });
    }
    if errors.is_empty() {
        Ok(rows)
    } else {
        Err(errors)
    }
}

fn row_name_allowed(row: &str) -> bool {
    READER_ROWS.contains(&row)
        || row.starts_with("DEC-005 / ")
        || row.starts_with("DEC-015 / ")
        || row.starts_with("Synthetic / ")
        || READER_ROWS.iter().any(|name| {
            row.strip_prefix(name)
                .is_some_and(|rest| rest.starts_with(" / "))
        })
}

fn check_manifest(root: &Path) -> Vec<String> {
    let text = match read_text(root, "tier1/MANIFEST.tsv") {
        Ok(text) => text,
        Err(e) => return vec![e],
    };
    let rows = match parse_manifest(&text) {
        Ok(rows) => rows,
        Err(errors) => return errors,
    };
    let mut errors = Vec::new();
    let generated: BTreeMap<&str, Case> = all_tier1().into_iter().map(|c| (c.file, c)).collect();
    let mut listed = BTreeSet::new();
    for row in &rows {
        if !listed.insert(row.file.clone()) {
            errors.push(format!("{}: listed twice in the manifest", row.file));
        }
        if !root.join("tier1").join(&row.file).is_file() {
            errors.push(format!(
                "manifest row for {} has no file in tier1/",
                row.file
            ));
        }
        for (column, value) in [("lenient", &row.lenient), ("strict", &row.strict)] {
            if !OUTCOMES.contains(&value.as_str()) {
                errors.push(format!(
                    "{}: {column} value `{value}` is not one of accept, accept+warn, error",
                    row.file
                ));
            }
        }
        if !row_name_allowed(&row.row) {
            errors.push(format!(
                "{}: row name `{}` is not a reader row of the brief",
                row.file, row.row
            ));
        }
        match generated.get(row.file.as_str()) {
            None => errors.push(format!("{}: manifest row has no generator case", row.file)),
            Some(g) => {
                if (g.row, g.lenient, g.strict)
                    != (row.row.as_str(), row.lenient.as_str(), row.strict.as_str())
                {
                    errors.push(format!(
                        "{}: row, lenient or strict differ from the generator (`{}`, {}, {})",
                        row.file, g.row, g.lenient, g.strict
                    ));
                }
            }
        }
        // The ocio column is observed (observe_ocio.sh), never typed to match.
        let observed = row.ocio.split_whitespace().next().unwrap_or("");
        if observed != "accept" && observed != "reject" {
            errors.push(format!(
                "{}: ocio column `{}` must start with accept or reject (run observe_ocio.sh --update)",
                row.file, row.ocio
            ));
        } else {
            let expects_accept = row.lenient != "error";
            if expects_accept != (observed == "accept") && row.note.trim().is_empty() {
                errors.push(format!(
                    "{}: OCIO {observed}ed but the lenient column says {}; the note must record the divergence",
                    row.file, row.lenient
                ));
            }
        }
    }
    for name in READER_ROWS {
        let count = rows.iter().filter(|r| r.row == name).count();
        if count != 1 {
            errors.push(format!(
                "reader row `{name}` appears {count} times in the manifest, expected once"
            ));
        }
    }
    for rel in list_files(&root.join("tier1")) {
        if rel.ends_with(".cube") && !listed.contains(&rel) {
            errors.push(format!("tier1/{rel} has no manifest row"));
        }
    }
    errors
}

// ---------------------------------------------------------------- the parser against the corpus

fn parse_with(bytes: &[u8], strict: bool) -> Result<Parsed, ParseError> {
    parse(
        bytes,
        &ParseOptions {
            strict,
            ..ParseOptions::default()
        },
    )
}

/// The manifest's vocabulary for a parse result.
fn class_of(result: &Result<Parsed, ParseError>) -> &'static str {
    match result {
        Ok(parsed) if parsed.warnings.is_empty() => "accept",
        Ok(_) => "accept+warn",
        Err(_) => "error",
    }
}

/// Parses every tier-1 file named in the manifest in both modes and reports a file whose class
/// differs from its column.
fn check_parse(root: &Path) -> Vec<String> {
    let text = match read_text(root, "tier1/MANIFEST.tsv") {
        Ok(text) => text,
        Err(e) => return vec![e],
    };
    let rows = match parse_manifest(&text) {
        Ok(rows) => rows,
        Err(errors) => return errors,
    };
    let mut errors = Vec::new();
    for row in &rows {
        let bytes = match fs::read(root.join("tier1").join(&row.file)) {
            Ok(bytes) => bytes,
            Err(e) => {
                errors.push(format!("{}: cannot read: {e}", row.file));
                continue;
            }
        };
        for (mode, strict, column) in [
            ("lenient", false, &row.lenient),
            ("strict", true, &row.strict),
        ] {
            let result = parse_with(&bytes, strict);
            if class_of(&result) != column {
                errors.push(format!(
                    "{}: {mode} parse gave {} but the manifest says {column}: {result:?}",
                    row.file,
                    class_of(&result)
                ));
            }
        }
    }
    errors
}

/// A pinned outcome of one parse.
#[derive(Debug, Clone, PartialEq)]
enum Pin {
    Ok(Vec<Warning>),
    Err(ParseError),
}

fn pin_ok() -> Pin {
    Pin::Ok(Vec::new())
}

fn pin_warn(line: u32, column: u32, kind: WarningKind) -> Pin {
    Pin::Ok(vec![Warning { line, column, kind }])
}

fn pin_err(line: u32, column: u32, kind: ParseErrorKind) -> Pin {
    Pin::Err(ParseError { line, column, kind })
}

fn pin_strict(line: u32, column: u32, kind: WarningKind) -> Pin {
    pin_err(line, column, ParseErrorKind::Strict(kind))
}

fn pin_class(pin: &Pin) -> &'static str {
    match pin {
        Pin::Ok(warnings) if warnings.is_empty() => "accept",
        Pin::Ok(_) => "accept+warn",
        Pin::Err(_) => "error",
    }
}

fn bad_char() -> ParseErrorKind {
    ParseErrorKind::BadNumber {
        reason: NumberError::BadCharacter,
    }
}

fn out_of_range(size: u64, max: u32) -> ParseErrorKind {
    ParseErrorKind::SizeOutOfRange { size, min: 2, max }
}

fn row_count(expected: usize, found: usize) -> ParseErrorKind {
    ParseErrorKind::RowCount { expected, found }
}

fn inverted(channel: u8) -> ParseErrorKind {
    ParseErrorKind::BadDomain {
        reason: DomainError::Inverted { channel },
    }
}

/// The pinned outcome of every tier-1 file: (file, lenient, strict). SPEC-008 "Pinned outcomes".
fn pinned_outcomes() -> Vec<(&'static str, Pin, Pin)> {
    let same = |file, pin: Pin| (file, pin.clone(), pin);
    let warns = |file, line, column, kind| {
        (
            file,
            pin_warn(line, column, kind),
            pin_strict(line, column, kind),
        )
    };
    let mut table = Vec::new();
    for file in [
        "identity_2.cube",
        "identity_17.cube",
        "identity_33.cube",
        "identity_1d_2.cube",
        "identity_1d_17.cube",
        "swap_rb_17.cube",
        "invert_17.cube",
        "gamma2_17.cube",
        "saturation_half_17.cube",
        "domain_only.cube",
        "comments.cube",
        "whitespace_padding.cube",
        "title_quoted.cube",
        "long_line_250.cube",
        "no_trailing_newline.cube",
        "out_of_range.cube",
        "number_1e37.cube",
        "number_leading_zeros.cube",
        "number_negative_zero.cube",
        "number_leading_dot.cube",
    ] {
        table.push(same(file, pin_ok()));
    }
    table.push((
        "blank_lines.cube",
        pin_ok(),
        pin_warn(2, 1, WarningKind::BlankLine),
    ));
    // SPEC-009: the Resolve dialect.
    for file in [
        "shaper_3d.cube",
        "shaper_3d_reversed.cube",
        "shaper_ranges.cube",
        "input_range_only.cube",
        "input_range_1d.cube",
        "video_range.cube",
    ] {
        table.push(same(file, pin_ok()));
    }
    table.push(warns(
        "domain_and_range.cube",
        4,
        1,
        WarningKind::DialectMix,
    ));
    table.push(warns(
        "domain_and_shaper.cube",
        4,
        1,
        WarningKind::DialectMix,
    ));
    table.push(same(
        "input_range_inverted.cube",
        pin_err(2, 24, inverted(0)),
    ));
    table.push(warns(
        "input_range_unused.cube",
        2,
        1,
        WarningKind::UnusedRange,
    ));
    table.push(same(
        "rows_shaper_short.cube",
        pin_err(2, 13, row_count(10, 9)),
    ));
    table.push(same("domain_min_ge_max.cube", pin_err(3, 14, inverted(1))));
    table.push(same("domain_min_eq_max.cube", pin_err(3, 16, inverted(2))));
    table.push(same(
        "size_257.cube",
        pin_err(1, 13, out_of_range(257, 256)),
    ));
    table.push(same(
        "size_huge.cube",
        pin_err(1, 13, out_of_range(4_000_000_000, 256)),
    ));
    table.push(same("size_1.cube", pin_err(1, 13, out_of_range(1, 256))));
    table.push(same(
        "size_1d_65537.cube",
        pin_err(1, 13, out_of_range(65_537, 65_536)),
    ));
    table.push(warns(
        "comment_indented.cube",
        1,
        1,
        WarningKind::IndentedComment,
    ));
    table.push(warns(
        "comment_indented_tab.cube",
        1,
        1,
        WarningKind::IndentedComment,
    ));
    table.push(warns(
        "comment_trailing.cube",
        3,
        7,
        WarningKind::TrailingComment,
    ));
    table.push(same(
        "keyword_repeated.cube",
        pin_err(2, 1, ParseErrorKind::RepeatedKeyword),
    ));
    table.push(warns(
        "keyword_unknown.cube",
        2,
        1,
        WarningKind::UnknownKeyword,
    ));
    table.push(warns(
        "title_unquoted.cube",
        1,
        7,
        WarningKind::UnquotedTitle,
    ));
    table.push(warns("crlf.cube", 1, 14, WarningKind::Crlf));
    table.push(warns("lone_cr.cube", 1, 14, WarningKind::LoneCr));
    table.push(warns("bom.cube", 1, 1, WarningKind::Bom));
    table.push(same(
        "non_ascii.cube",
        pin_err(3, 2, ParseErrorKind::NonAscii),
    ));
    table.push((
        "long_line.cube",
        pin_warn(1, 251, WarningKind::LineTooLong),
        pin_err(1, 251, ParseErrorKind::LineTooLong { len: 251 }),
    ));
    table.push(same("rows_short.cube", pin_err(1, 13, row_count(8, 7))));
    table.push(same("rows_extra.cube", pin_err(10, 1, row_count(8, 9))));
    table.push(same("rows_1d_wrong.cube", pin_err(4, 1, row_count(2, 3))));
    table.push(warns(
        "keyword_after_data.cube",
        10,
        1,
        WarningKind::KeywordAfterData,
    ));
    table.push(warns("keyword_case.cube", 1, 1, WarningKind::KeywordCase));
    table.push(warns(
        "number_trailing_dot.cube",
        3,
        2,
        WarningKind::NumberTrailingDot,
    ));
    table.push(("number_plus_sign.cube", pin_ok(), pin_err(3, 1, bad_char())));
    table.push(same("number_nan.cube", pin_err(3, 1, bad_char())));
    table.push(same("number_inf.cube", pin_err(3, 1, bad_char())));
    table.push(same("number_hex.cube", pin_err(3, 2, bad_char())));
    table.push(same(
        "number_too_large.cube",
        pin_err(
            3,
            1,
            ParseErrorKind::BadNumber {
                reason: NumberError::TooLarge,
            },
        ),
    ));
    table.push(warns(
        "comment_non_ascii.cube",
        1,
        6,
        WarningKind::NonAsciiText,
    ));
    table.push(same(
        "comment_invalid_utf8.cube",
        pin_err(1, 3, ParseErrorKind::InvalidUtf8),
    ));
    // SPEC-012 / DEC-015: the encoding comment. A warning here is the same in both modes and
    // is never an error.
    for file in [
        "encoding_valid.cube",
        "encoding_unknown_side.cube",
        "encoding_after_data.cube",
        "comment_mentions_lut_rs.cube",
    ] {
        table.push(same(file, pin_ok()));
    }
    for (file, line, column) in [
        ("encoding_malformed.cube", 2, 32),
        ("encoding_version.cube", 1, 11),
        ("encoding_duplicate.cube", 2, 3),
    ] {
        table.push(same(
            file,
            pin_warn(line, column, WarningKind::EncodingComment),
        ));
    }
    table
}

fn pin_of(result: Result<Parsed, ParseError>) -> Pin {
    match result {
        Ok(parsed) => Pin::Ok(parsed.warnings),
        Err(error) => Pin::Err(error),
    }
}

/// Each tier-1 file gives its pinned outcome in both modes, and every pinned entry agrees with
/// the manifest's columns.
fn check_pinned(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let pins = pinned_outcomes();
    for (file, lenient, strict) in &pins {
        let bytes = match fs::read(root.join("tier1").join(file)) {
            Ok(bytes) => bytes,
            Err(e) => {
                errors.push(format!("{file}: cannot read: {e}"));
                continue;
            }
        };
        for (mode, is_strict, want) in [("lenient", false, lenient), ("strict", true, strict)] {
            let got = pin_of(parse_with(&bytes, is_strict));
            if &got != want {
                errors.push(format!("{file}: {mode} pinned {want:?} but got {got:?}"));
            }
        }
    }
    let text = match read_text(root, "tier1/MANIFEST.tsv") {
        Ok(text) => text,
        Err(e) => return vec![e],
    };
    let rows = match parse_manifest(&text) {
        Ok(rows) => rows,
        Err(e) => return e,
    };
    for row in &rows {
        match pins.iter().find(|(file, _, _)| *file == row.file) {
            None => errors.push(format!("{}: no pinned outcome", row.file)),
            Some((file, lenient, strict)) => {
                if pin_class(lenient) != row.lenient || pin_class(strict) != row.strict {
                    errors.push(format!(
                        "{file}: pinned classes ({}, {}) differ from the manifest ({}, {})",
                        pin_class(lenient),
                        pin_class(strict),
                        row.lenient,
                        row.strict
                    ));
                }
            }
        }
    }
    for (file, _, _) in &pins {
        if !rows.iter().any(|row| row.file == *file) {
            errors.push(format!("{file}: pinned but not in the manifest"));
        }
    }
    errors
}

fn tier_path(rel: &str) -> PathBuf {
    corpus_root().join(rel)
}

fn parse_file(rel: &str, strict: bool) -> Parsed {
    let bytes = fs::read(tier_path(rel)).expect("corpus file is readable");
    parse_with(&bytes, strict).unwrap_or_else(|e| panic!("{rel}: {e:?}"))
}

fn table_of(parsed: &Parsed) -> &[[f32; 3]] {
    match &parsed.cube.body {
        Body::D1(lut) => lut.table(),
        Body::D3(lut) => lut.table(),
        Body::Shaped { .. } => panic!("a shaped body has two tables; use shaped_of"),
    }
}

/// The shaper and the 3D table of a `Shaped` body.
fn shaped_of(parsed: &Parsed) -> (&Lut1d, &Lut3d) {
    match &parsed.cube.body {
        Body::Shaped { shaper, lut } => (shaper, lut),
        other => panic!("expected a shaped body, got {other:?}"),
    }
}

fn domain_of(parsed: &Parsed) -> Domain {
    match &parsed.cube.body {
        Body::D1(lut) => lut.domain(),
        Body::D3(lut) => lut.domain(),
        Body::Shaped { .. } => panic!("a shaped body has two domains; use shaped_of"),
    }
}

/// The data lines of a file, one per entry: the generator's rendering of a table is compared
/// with these.
fn data_lines(rel: &str) -> Vec<String> {
    let bytes = fs::read(tier_path(rel)).expect("corpus file is readable");
    lines_of(&bytes)
        .into_iter()
        .filter(|l| is_data_line(l))
        .map(|l| String::from_utf8_lossy(trim_ws(l)).into_owned())
        .collect()
}

/// Reads the brief's reader-behaviour table: the first cell of each row.
fn brief_table_rows(brief: &str) -> Vec<String> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in brief.lines() {
        if line.starts_with("### Reader behaviour") {
            inside = true;
            continue;
        }
        if inside && line.starts_with('#') {
            break;
        }
        if inside && line.starts_with("| ") {
            let cell = line
                .trim_start_matches('|')
                .split('|')
                .next()
                .unwrap_or("")
                .trim();
            if cell != "Case" && !cell.starts_with("---") && !cell.is_empty() {
                rows.push(cell.to_string());
            }
        }
    }
    rows
}

/// The brief's "Reader behaviour" table as exact cell texts: `(case, lenient, strict)`. A cell
/// loses only the single space the table format puts after `|` and before the next `|`; nothing is
/// trimmed further or case-folded, so a changed space or letter is a difference.
fn brief_table_cells(brief: &str) -> Vec<(String, String, String)> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in brief.lines() {
        if line.starts_with("### Reader behaviour") {
            inside = true;
            continue;
        }
        if inside && line.starts_with('#') {
            break;
        }
        if inside && line.starts_with("| ") {
            let Some(inner) = line
                .strip_prefix("| ")
                .and_then(|rest| rest.strip_suffix(" |"))
            else {
                continue;
            };
            let cells: Vec<&str> = inner.split(" | ").collect();
            if cells.len() == 3 && cells[0] != "Case" && !cells[0].starts_with("---") {
                rows.push((cells[0].into(), cells[1].into(), cells[2].into()));
            }
        }
    }
    rows
}

/// The checks of `brief_cells_match_outcomes` as a pure function over the brief's text, the
/// manifest rows and the two literal lists, so a test can show each one red. Returns every
/// disagreement; empty means the sources agree.
///
/// Only primary rows (a row named exactly as a brief row) and the DEC rows are pinned here.
/// Variant rows (`<brief row> / <variant>`) and `Synthetic / ...` rows stay tied to the
/// generator alone (`check_manifest`): the brief says nothing about a variant.
fn check_brief_cells(
    brief: &str,
    manifest: &[Row],
    cells: &[BriefCell],
    dec_rows: &[(&str, &str, &str)],
) -> Vec<String> {
    let mut errors = Vec::new();
    // The brief's text against the literal cells.
    let from_brief = brief_table_cells(brief);
    for (i, cell) in cells.iter().enumerate() {
        match from_brief.iter().find(|(case, _, _)| case == cell.row) {
            None => errors.push(format!(
                "brief row `{}` is not in the brief's table",
                cell.row
            )),
            Some((_, lenient, strict)) => {
                if lenient != cell.lenient_text {
                    errors.push(format!(
                        "brief cell `{}` lenient: the brief says `{lenient}`, BRIEF_CELLS[{i}] says `{}`",
                        cell.row, cell.lenient_text
                    ));
                }
                if strict != cell.strict_text {
                    errors.push(format!(
                        "brief cell `{}` strict: the brief says `{strict}`, BRIEF_CELLS[{i}] says `{}`",
                        cell.row, cell.strict_text
                    ));
                }
            }
        }
    }
    for (case, _, _) in &from_brief {
        if !cells.iter().any(|c| c.row == case) {
            errors.push(format!("brief row `{case}` has no BRIEF_CELLS entry"));
        }
    }
    // The manifest's primary rows against the outcomes each cell means.
    for cell in cells {
        let primary: Vec<&Row> = manifest.iter().filter(|r| r.row == cell.row).collect();
        if primary.len() != 1 {
            errors.push(format!(
                "primary row `{}` appears {} times in the manifest",
                cell.row,
                primary.len()
            ));
            continue;
        }
        let row = primary[0];
        if row.lenient != cell.lenient || row.strict != cell.strict {
            errors.push(format!(
                "{}: row `{}` says lenient {} / strict {}, the brief's cells mean lenient {} / strict {}",
                row.file, cell.row, row.lenient, row.strict, cell.lenient, cell.strict
            ));
        }
    }
    // The DEC rows, in both directions.
    for row in manifest
        .iter()
        .filter(|r| r.row.starts_with("DEC-005 / ") || r.row.starts_with("DEC-015 / "))
    {
        match dec_rows.iter().find(|(name, _, _)| *name == row.row) {
            None => errors.push(format!(
                "{}: manifest row `{}` is not in DEC_ROWS",
                row.file, row.row
            )),
            Some((_, lenient, strict)) => {
                if row.lenient != *lenient || row.strict != *strict {
                    errors.push(format!(
                        "{}: row `{}` says lenient {} / strict {}, DEC_ROWS says lenient {lenient} / strict {strict}",
                        row.file, row.row, row.lenient, row.strict
                    ));
                }
            }
        }
    }
    for (name, _, _) in dec_rows {
        if !manifest.iter().any(|r| r.row == *name) {
            errors.push(format!("DEC_ROWS entry `{name}` is not in the manifest"));
        }
    }
    errors
}

fn check_properties(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let synthetic: BTreeSet<&str> = synthetic_files().iter().map(|(f, _, _)| *f).collect();
    for case in all_tier1() {
        if synthetic.contains(case.file) {
            continue;
        }
        let stem = case.file.trim_end_matches(".cube");
        match fs::read(root.join("tier1").join(case.file)) {
            Ok(bytes) => {
                if let Err(e) = check_property(stem, &bytes) {
                    errors.push(e);
                }
            }
            Err(e) => errors.push(format!("property `{stem}`: cannot read file: {e}")),
        }
    }
    errors
}

/// One `file:` line of `NOTICE`.
struct Entry {
    file: String,
    sha256: String,
    /// The names of the non-empty `key: value` fields after the file name.
    keys: Vec<String>,
}

/// What a tier-3 entry must record besides the checksum (the spec: source URL, commit, licence).
const TIER3_FIELDS: [&str; 3] = ["source", "commit", "licence"];

fn notice_entries(notice: &str) -> Vec<Entry> {
    notice
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("file: ")?;
            let mut file = None;
            let mut sha = None;
            let mut keys = Vec::new();
            for part in rest.split(" | ") {
                if file.is_none() {
                    file = Some(part.trim().to_string());
                } else if let Some(hex) = part.trim().strip_prefix("sha256: ") {
                    sha = Some(hex.trim().to_string());
                } else if let Some((key, value)) = part.split_once(": ")
                    && !value.trim().is_empty()
                {
                    keys.push(key.trim().to_string());
                }
            }
            Some(Entry {
                file: file?,
                sha256: sha.unwrap_or_default(),
                keys,
            })
        })
        .collect()
}

/// A sidecar value: the text after `key: ` on the line that starts with it.
fn sidecar_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix(": ")))
        .map(str::trim)
}

fn check_notice(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let notice = match read_text(root, "NOTICE") {
        Ok(text) => text,
        Err(e) => return vec![e],
    };
    let entries = notice_entries(&notice);
    let files = list_files(root);
    let tier3: Vec<&String> = files.iter().filter(|f| f.starts_with("tier3/")).collect();
    let tier2: Vec<&String> = files
        .iter()
        .filter(|f| f.starts_with("tier2/") && f.ends_with(".cube"))
        .collect();

    // Every tier-2 cube and tier-3 file has an entry whose checksum matches.
    for file in tier2.iter().chain(&tier3) {
        match entries.iter().find(|e| &e.file == *file) {
            None => errors.push(format!("{file}: no NOTICE entry")),
            Some(entry) => {
                let actual = fs::read(root.join(file))
                    .map(|b| sha256_hex(&b))
                    .unwrap_or_default();
                if entry.sha256 != actual {
                    errors.push(format!(
                        "{file}: NOTICE sha256 {} does not match the file's checksum {actual}",
                        entry.sha256
                    ));
                }
                if file.starts_with("tier3/") {
                    for field in TIER3_FIELDS {
                        if !entry.keys.iter().any(|k| k == field) {
                            errors.push(format!(
                                "{file}: NOTICE entry has no `{field}:` field (a tier-3 entry records source, commit and licence)"
                            ));
                        }
                    }
                }
            }
        }
    }
    for entry in &entries {
        if !root.join(&entry.file).is_file() {
            errors.push(format!("NOTICE entry {} has no file", entry.file));
        }
    }
    // Every tier-2 cube has a sidecar recording the same checksum, and the reverse.
    for cube in &tier2 {
        let sidecar = format!("{}.cmd", cube.trim_end_matches(".cube"));
        match read_text(root, &sidecar) {
            Err(_) => errors.push(format!("{cube}: no sidecar {sidecar}")),
            Ok(text) => {
                let actual = fs::read(root.join(cube))
                    .map(|b| sha256_hex(&b))
                    .unwrap_or_default();
                if sidecar_value(&text, "sha256") != Some(actual.as_str()) {
                    errors.push(format!("{sidecar}: sha256 does not match {cube}"));
                }
                for key in ["command", "environment", "ocio_version", "config"] {
                    if sidecar_value(&text, key).is_none_or(str::is_empty) {
                        errors.push(format!("{sidecar}: no `{key}:` line"));
                    }
                }
            }
        }
    }
    for rel in files
        .iter()
        .filter(|f| f.starts_with("tier2/") && f.ends_with(".cmd"))
    {
        let cube = format!("{}.cube", rel.trim_end_matches(".cmd"));
        if !root.join(&cube).is_file() {
            errors.push(format!("{rel}: sidecar has no file {cube}"));
        }
    }
    // An empty tier 3 says so, and a populated one does not.
    let says_none = notice.lines().any(|l| l.starts_with("tier3: none"));
    if tier3.is_empty() && !says_none {
        errors.push("NOTICE: tier 3 is empty, so NOTICE must say `tier3: none` and why".into());
    }
    if !tier3.is_empty() && says_none {
        errors.push("NOTICE says `tier3: none` but tier3/ has files".into());
    }
    errors
}

/// Total size against the budget; `sizes` is `(path, bytes)` for every committed file.
fn check_budget(sizes: &[(String, u64)]) -> Result<(), String> {
    let total: u64 = sizes.iter().map(|(_, n)| n).sum();
    if total > BUDGET_BYTES {
        Err(format!(
            "corpus size budget exceeded: {total} bytes against a budget of {BUDGET_BYTES} bytes (4 MiB)"
        ))
    } else {
        Ok(())
    }
}

/// Lines that would leak a home directory, a scratch path or a user name (DEC-011).
const PRIVATE_MARKERS: [&str; 6] = [
    "/Users/",
    "/home/",
    "C:\\",
    "\\Users\\",
    "/var/folders",
    "/private/tmp",
];

fn check_public_text(files: &[(String, String)]) -> Vec<String> {
    let mut errors = Vec::new();
    for (name, text) in files {
        for (n, line) in text.lines().enumerate() {
            for marker in PRIVATE_MARKERS {
                if line.contains(marker) {
                    errors.push(format!(
                        "{name} line {}: contains `{marker}`, a path or name that is not public-friendly",
                        n + 1
                    ));
                }
            }
        }
    }
    errors
}

/// The prose and sidecar files DEC-011 applies to.
fn public_text_files(root: &Path) -> Vec<(String, String)> {
    list_files(root)
        .into_iter()
        .filter(|f| {
            f == "NOTICE"
                || f.ends_with("README.md")
                || f.ends_with(".cmd")
                || f.ends_with("MANIFEST.tsv")
                || f.ends_with(".list")
                || f.ends_with(".sh")
        })
        .filter_map(|f| fs::read_to_string(root.join(&f)).ok().map(|t| (f, t)))
        .collect()
}

/// Cached tier-4 files; a missing cache directory is an empty list, not an error.
fn tier4_cached(dir: &Path) -> Vec<String> {
    match fs::read_dir(dir) {
        Ok(entries) => {
            let mut names: Vec<String> = entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        }
        Err(_) => Vec::new(),
    }
}

fn assert_clean(errors: &[String]) {
    assert!(
        errors.is_empty(),
        "unexpected failures:\n{}",
        errors.join("\n")
    );
}

fn assert_names(errors: &[String], needles: &[&str]) {
    assert!(
        errors.iter().any(|e| needles.iter().all(|n| e.contains(n))),
        "no failure names {needles:?}; got:\n{}",
        errors.join("\n")
    );
}

// ---------------------------------------------------------------- blessing

fn bless() {
    let root = corpus_root();
    let tier1 = root.join("tier1");
    fs::create_dir_all(&tier1).expect("tier1 is creatable");
    let manifest_path = tier1.join("MANIFEST.tsv");
    // The ocio and note columns are observed or written by hand: keep them.
    let kept: BTreeMap<String, (String, String)> = fs::read_to_string(&manifest_path)
        .ok()
        .and_then(|t| parse_manifest(&t).ok())
        .map(|rows| {
            rows.into_iter()
                .map(|r| (r.file, (r.ocio, r.note)))
                .collect()
        })
        .unwrap_or_default();
    let mut manifest = String::from(
        "# Expected reader outcomes (the brief's table and DEC-005); the ocio column is what OpenColorIO\n\
         # did (tests/corpus/observe_ocio.sh --update); notes record divergences and are never edited to match.\n\
         # identity_65 (3D size 65) is produced in memory by tests/corpus.rs and not committed: see\n\
         # guidance/questions.yaml, corpus-identity-65-not-committed.\n",
    );
    manifest.push_str(MANIFEST_HEADER);
    manifest.push('\n');
    for case in all_tier1() {
        fs::write(tier1.join(case.file), &case.bytes).expect("tier-1 file is writable");
        let (ocio, note) = kept.get(case.file).cloned().unwrap_or_default();
        manifest.push_str(&format!(
            "{}\t{}\t{}\t{}\t{ocio}\t{note}\n",
            case.file, case.row, case.lenient, case.strict
        ));
    }
    fs::write(&manifest_path, manifest).expect("manifest is writable");
}

// ---------------------------------------------------------------- tests

#[test]
fn sha256_known_answers() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // 56 bytes: the padding spills into a second block.
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn brief_table_matches_row_list() {
    let brief = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/brief/lut-rs-technical-brief.md"),
    )
    .expect("the brief is readable");
    let from_brief = brief_table_rows(&brief);
    let literal: Vec<String> = READER_ROWS.iter().map(|s| (*s).to_string()).collect();
    assert_eq!(
        from_brief, literal,
        "READER_ROWS has drifted from the brief's table"
    );
    // The control above would also pass on an empty table, so the red case is a renamed row.
    let renamed = brief.replace("| Blank lines |", "| Empty lines |");
    assert_ne!(brief_table_rows(&renamed), literal);
}

#[test]
fn brief_cells_match_outcomes() {
    let brief = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/brief/lut-rs-technical-brief.md"),
    )
    .expect("the brief is readable");
    let text = read_text(&corpus_root(), "tier1/MANIFEST.tsv").expect("the manifest is readable");
    let manifest = parse_manifest(&text).expect("the manifest parses");

    // Control: the real brief, manifest and literal lists agree. The checks would also pass on
    // empty inputs, so the control first shows that it looked at 21 brief rows and 20 DEC rows.
    assert_eq!(brief_table_cells(&brief).len(), 21);
    assert_eq!(
        manifest
            .iter()
            .filter(|r| r.row.starts_with("DEC-"))
            .count(),
        DEC_ROWS.len()
    );
    assert_eq!(
        check_brief_cells(&brief, &manifest, &BRIEF_CELLS, &DEC_ROWS),
        Vec::<String>::new()
    );

    // Mutants on the manifest text: each edits one cell and nothing else. Edited together with
    // the generator they would keep `check_manifest` quiet; this check does not read the generator.
    let edited = |from: &str, to: &str| {
        assert_eq!(text.matches(from).count(), 1, "mutation anchor `{from}`");
        parse_manifest(&text.replacen(from, to, 1)).expect("the edited manifest parses")
    };

    // R4b (HANDOFF-017): `blank_lines` strict changed from accept+warn to accept.
    let mutant = edited(
        "blank_lines.cube\tBlank lines\taccept\taccept+warn\t",
        "blank_lines.cube\tBlank lines\taccept\taccept\t",
    );
    assert_eq!(
        check_brief_cells(&brief, &mutant, &BRIEF_CELLS, &DEC_ROWS),
        vec![
            "blank_lines.cube: row `Blank lines` says lenient accept / strict accept, the brief's cells mean lenient accept / strict accept+warn"
                .to_string()
        ]
    );

    // R4c: a DEC row, `number_nan`, changed from lenient error to lenient accept.
    let mutant = edited(
        "number_nan.cube\tDEC-005 / number grammar: nan\terror\terror\t",
        "number_nan.cube\tDEC-005 / number grammar: nan\taccept\terror\t",
    );
    assert_eq!(
        check_brief_cells(&brief, &mutant, &BRIEF_CELLS, &DEC_ROWS),
        vec![
            "number_nan.cube: row `DEC-005 / number grammar: nan` says lenient accept / strict error, DEC_ROWS says lenient error / strict error"
                .to_string()
        ]
    );

    // A reworded brief cell: a case change, and an extra space. Neither is trimmed or
    // case-folded away.
    let reworded = brief.replace(
        "| Repeated keyword | Error | Error |",
        "| Repeated keyword | Error | error |",
    );
    assert_ne!(reworded, brief, "the rewording applied");
    assert_eq!(
        check_brief_cells(&reworded, &manifest, &BRIEF_CELLS, &DEC_ROWS),
        vec![
            "brief cell `Repeated keyword` strict: the brief says `error`, BRIEF_CELLS[9] says `Error`"
                .to_string()
        ]
    );
    let spaced = brief.replace("| Blank lines | Accept |", "| Blank lines | Accept  |");
    assert_ne!(spaced, brief, "the spacing edit applied");
    assert_eq!(
        check_brief_cells(&spaced, &manifest, &BRIEF_CELLS, &DEC_ROWS),
        vec![
            "brief cell `Blank lines` lenient: the brief says `Accept `, BRIEF_CELLS[7] says `Accept`"
                .to_string()
        ]
    );

    // A variant given its primary's name is not quietly taken as the primary: the primary row
    // then appears twice, and a variant's own outcomes are never compared with the brief.
    let mutant = edited(
        "long_line_250.cube\tLine longer than 250 bytes / exactly 250, at the bound\t",
        "long_line_250.cube\tLine longer than 250 bytes\t",
    );
    assert_eq!(
        check_brief_cells(&brief, &mutant, &BRIEF_CELLS, &DEC_ROWS),
        vec![
            "primary row `Line longer than 250 bytes` appears 2 times in the manifest".to_string()
        ]
    );

    // Each side of each comparison has its own red case (verify round 1): a DEC-015 row (the
    // DEC-005 mutants above never reach the second prefix of the filter), the strict side of a
    // DEC row (R4c is lenient-only), and the lenient side of a primary row (R4b is strict-only).
    let mutant = edited(
        "encoding_malformed.cube\tDEC-015 / encoding comment: malformed\taccept+warn\taccept+warn\t",
        "encoding_malformed.cube\tDEC-015 / encoding comment: malformed\taccept\taccept+warn\t",
    );
    assert_eq!(
        check_brief_cells(&brief, &mutant, &BRIEF_CELLS, &DEC_ROWS),
        vec![
            "encoding_malformed.cube: row `DEC-015 / encoding comment: malformed` says lenient accept / strict accept+warn, DEC_ROWS says lenient accept+warn / strict accept+warn"
                .to_string()
        ]
    );
    let mutant = edited(
        "number_trailing_dot.cube\tDEC-005 / number grammar: trailing dot\taccept+warn\terror\t",
        "number_trailing_dot.cube\tDEC-005 / number grammar: trailing dot\taccept+warn\taccept+warn\t",
    );
    assert_eq!(
        check_brief_cells(&brief, &mutant, &BRIEF_CELLS, &DEC_ROWS),
        vec![
            "number_trailing_dot.cube: row `DEC-005 / number grammar: trailing dot` says lenient accept+warn / strict accept+warn, DEC_ROWS says lenient accept+warn / strict error"
                .to_string()
        ]
    );
    let mutant = edited(
        "keyword_case.cube\tKeyword case\taccept+warn\terror\t",
        "keyword_case.cube\tKeyword case\taccept\terror\t",
    );
    assert_eq!(
        check_brief_cells(&brief, &mutant, &BRIEF_CELLS, &DEC_ROWS),
        vec![
            "keyword_case.cube: row `Keyword case` says lenient accept / strict error, the brief's cells mean lenient accept+warn / strict error"
                .to_string()
        ]
    );

    // A DEC row present in the manifest but missing from DEC_ROWS.
    assert_eq!(
        check_brief_cells(&brief, &manifest, &BRIEF_CELLS, &DEC_ROWS[1..]),
        vec![
            "video_range.cube: manifest row `DEC-005 / dialect: video-range flags` is not in DEC_ROWS"
                .to_string()
        ]
    );
    // The other direction: a DEC_ROWS entry the manifest does not have.
    let extra: Vec<(&str, &str, &str)> = DEC_ROWS
        .iter()
        .copied()
        .chain([("DEC-005 / number grammar: nothing", "error", "error")])
        .collect();
    assert_eq!(
        check_brief_cells(&brief, &manifest, &BRIEF_CELLS, &extra),
        vec![
            "DEC_ROWS entry `DEC-005 / number grammar: nothing` is not in the manifest".to_string()
        ]
    );
}

#[test]
fn identity_65_in_memory() {
    let text = identity_3d(65);
    assert!(text.starts_with("LUT_3D_SIZE 65\n0 0 0\n0.015625 0 0\n"));
    assert!(text.ends_with("\n1 1 1\n"));
    assert_eq!(text.lines().count(), 1 + 65 * 65 * 65);
    // The reason it is not committed (question corpus-identity-65-not-committed).
    assert!(text.len() as u64 > BUDGET_BYTES, "{} bytes", text.len());
}

#[test]
fn tier1_files_match_generator() {
    if std::env::var_os("LUT_RS_CORPUS_BLESS").is_some() {
        bless();
    }
    let root = corpus_root();
    assert_clean(&check_tier1_files(&root));

    // Red: one changed byte names the file and the offset.
    let bad = corpus_copy("t1-byte");
    edit(bad.path(), "tier1/identity_17.cube", |mut b| {
        b[40] = if b[40] == b'7' { b'8' } else { b'7' };
        b
    });
    let errors = check_tier1_files(bad.path());
    assert_names(&errors, &["identity_17.cube", "byte offset 40"]);
    assert!(
        errors.iter().all(|e| !e.contains("length")),
        "a changed byte must not read as a length problem: {errors:?}"
    );

    // Red: a removed trailing newline names the file and the length (and no offset).
    let bad = corpus_copy("t1-newline");
    edit(bad.path(), "tier1/identity_17.cube", |mut b| {
        b.pop();
        b
    });
    let errors = check_tier1_files(bad.path());
    assert_names(&errors, &["identity_17.cube", "length"]);
    assert!(
        errors.iter().all(|e| !e.contains("byte offset")),
        "{errors:?}"
    );
}

#[test]
fn tier1_manifest_complete() {
    let root = corpus_root();
    assert_clean(&check_manifest(&root));

    let rewrite = |tag: &str, f: &dyn Fn(String) -> String| {
        let copy = corpus_copy(tag);
        let path = copy.path().join("tier1/MANIFEST.tsv");
        let text = fs::read_to_string(&path).expect("manifest is readable");
        fs::write(&path, f(text)).expect("manifest is writable");
        copy
    };

    // Red: a manifest missing one reader row names that row (the other 20 stay).
    let missing = READER_ROWS[13];
    let copy = rewrite("man-missing", &|t| {
        t.lines()
            .filter(|l| l.split('\t').nth(1) != Some(missing))
            .map(|l| format!("{l}\n"))
            .collect()
    });
    assert_names(
        &check_manifest(copy.path()),
        &[&format!("`{missing}` appears 0 times")],
    );

    // Red: a primary row listed twice (a variant given the primary's name) names the row and the
    // count; the real manifest, where each appears once, is the control above.
    let twice = READER_ROWS[15];
    let copy = rewrite("man-twice", &|t| {
        t.replace(
            &format!("long_line_250.cube\t{twice} / exactly 250, at the bound"),
            &format!("long_line_250.cube\t{twice}"),
        )
    });
    assert_names(
        &check_manifest(copy.path()),
        &[&format!("`{twice}` appears 2 times")],
    );

    // Red: an extra unlisted cube names the file.
    let copy = corpus_copy("man-extra");
    fs::write(copy.path().join("tier1/stray.cube"), b"LUT_3D_SIZE 2\n").expect("writable");
    assert_names(
        &check_manifest(copy.path()),
        &["tier1/stray.cube", "no manifest row"],
    );

    // Red: a lenient value outside the three names the value; accept+warn is the control.
    let copy = rewrite("man-value", &|t| t.replacen("\taccept\t", "\tok\t", 1));
    assert_names(&check_manifest(copy.path()), &["lenient value `ok`"]);
    let copy = rewrite("man-value-ok", &|t| {
        t.replacen("\taccept\t", "\taccept+warn\t", 1)
    });
    let errors = check_manifest(copy.path());
    assert!(
        errors.iter().all(|e| !e.contains("value `")),
        "accept+warn is an allowed value: {errors:?}"
    );

    // Red: the generator's expected outcome is the single source; a hand edit is caught.
    let copy = rewrite("man-edit", &|t| {
        t.replacen(
            "bom.cube\tLeading UTF-8 BOM\taccept+warn",
            "bom.cube\tLeading UTF-8 BOM\taccept",
            1,
        )
    });
    assert_names(
        &check_manifest(copy.path()),
        &["bom.cube", "differ from the generator"],
    );

    // Red: an OCIO result that disagrees with the lenient column needs a note; with one it passes.
    let diverge = |note: &str| {
        let note = note.to_string();
        let copy = corpus_copy("man-ocio");
        let path = copy.path().join("tier1/MANIFEST.tsv");
        let text = fs::read_to_string(&path).expect("manifest is readable");
        let edited: String = text
            .lines()
            .map(|l| {
                if l.starts_with("rows_short.cube\t") {
                    let cells: Vec<&str> = l.split('\t').collect();
                    format!(
                        "{}\t{}\t{}\t{}\taccept\t{note}\n",
                        cells[0], cells[1], cells[2], cells[3]
                    )
                } else {
                    format!("{l}\n")
                }
            })
            .collect();
        fs::write(&path, edited).expect("manifest is writable");
        copy
    };
    assert_names(
        &check_manifest(diverge("").path()),
        &["rows_short.cube", "divergence"],
    );
    assert_clean(&check_manifest(diverge("OCIO accepts this").path()));
}

#[test]
fn tier1_property_checks() {
    let root = corpus_root();
    assert_clean(&check_properties(&root));

    let damaged = |tag: &str, rel: &str, f: &dyn Fn(Vec<u8>) -> Vec<u8>| {
        let copy = corpus_copy(tag);
        edit(copy.path(), rel, f);
        check_properties(copy.path())
    };

    // bom: first byte changed; at the bound, only the third byte wrong.
    let errors = damaged("p-bom", "tier1/bom.cube", &|mut b| {
        b[0] = b'#';
        b
    });
    assert_names(&errors, &["`bom`"]);
    let errors = damaged("p-bom-3", "tier1/bom.cube", &|mut b| {
        b[2] = 0xBE;
        b
    });
    assert_names(&errors, &["`bom`"]);

    // crlf: converted to LF; at the bound, a single LF among CRLFs.
    let errors = damaged("p-crlf", "tier1/crlf.cube", &|b| {
        String::from_utf8(b)
            .expect("ASCII")
            .replace("\r\n", "\n")
            .into_bytes()
    });
    assert_names(&errors, &["`crlf`"]);
    let errors = damaged("p-crlf-one", "tier1/crlf.cube", &|b| {
        String::from_utf8(b)
            .expect("ASCII")
            .replacen("\r\n", "\n", 1)
            .into_bytes()
    });
    assert_names(&errors, &["`crlf`"]);
    // At the bound the other way: every line CRLF but one extra lone CR still fails.
    let errors = damaged("p-crlf-extra-cr", "tier1/crlf.cube", &|b| {
        String::from_utf8(b)
            .expect("ASCII")
            .replacen("\r\n", "\r\r\n", 1)
            .into_bytes()
    });
    assert_names(&errors, &["`crlf`", "9 LF, 9 CRLF, 10 CR"]);
    // A lone-CR file must not count as the CRLF row, and the reverse.
    let errors = damaged("p-crlf-cr", "tier1/lone_cr.cube", &|b| {
        String::from_utf8(b)
            .expect("ASCII")
            .replace('\r', "\r\n")
            .into_bytes()
    });
    assert_names(&errors, &["`lone_cr`"]);

    // long_line: 251 is the row, 250 is the control for "accept" files, so each is the failing
    // boundary of the other's property.
    let errors = damaged("p-long-250", "tier1/long_line.cube", &|b| {
        let mut text = String::from_utf8(b).expect("ASCII");
        text.replace_range(2..3, "");
        text.into_bytes()
    });
    assert_names(&errors, &["`long_line`", "250 bytes"]);
    let errors = damaged("p-long-252", "tier1/long_line.cube", &|b| {
        let mut text = String::from_utf8(b).expect("ASCII");
        text.insert(2, 'x');
        text.into_bytes()
    });
    assert_names(&errors, &["`long_line`", "252 bytes"]);
    let errors = damaged("p-long-251-ctl", "tier1/long_line_250.cube", &|b| {
        let mut text = String::from_utf8(b).expect("ASCII");
        text.insert(2, 'x');
        text.into_bytes()
    });
    assert_names(&errors, &["`long_line_250`", "251 bytes"]);

    // The others: each file with its property removed fails naming itself.
    let errors = damaged("p-nonl", "tier1/no_trailing_newline.cube", &|mut b| {
        b.push(b'\n');
        b
    });
    assert_names(&errors, &["`no_trailing_newline`"]);
    let errors = damaged("p-rows", "tier1/rows_short.cube", &|b| {
        let mut text = String::from_utf8(b).expect("ASCII");
        text.push_str("1 1 1\n");
        text.into_bytes()
    });
    assert_names(&errors, &["`rows_short`", "7 rows"]);
    let errors = damaged("p-indent", "tier1/comment_indented.cube", &|b| {
        String::from_utf8(b)
            .expect("ASCII")
            .replacen(" #", "#", 1)
            .into_bytes()
    });
    assert_names(&errors, &["`comment_indented`"]);
    let errors = damaged("p-after", "tier1/keyword_after_data.cube", &|b| {
        String::from_utf8(b)
            .expect("ASCII")
            .replace("DOMAIN_MAX 1 1 1\n", "")
            .into_bytes()
    });
    assert_names(&errors, &["`keyword_after_data`"]);
    let errors = damaged("p-dup", "tier1/keyword_repeated.cube", &|b| {
        String::from_utf8(b)
            .expect("ASCII")
            .replacen("LUT_3D_SIZE 2\n", "", 1)
            .into_bytes()
    });
    assert_names(&errors, &["`keyword_repeated`"]);
    let errors = damaged("p-min", "tier1/domain_min_eq_max.cube", &|b| {
        String::from_utf8(b)
            .expect("ASCII")
            .replace("DOMAIN_MAX 1 1 0.5", "DOMAIN_MAX 1 1 0.75")
            .into_bytes()
    });
    assert_names(&errors, &["`domain_min_eq_max`"]);

    // A file with no property defined is an error, not a silent pass.
    assert!(check_property("not_a_row", b"").is_err());
}

/// The tier-2 files whose bytes the macOS host prints differently from the pinned container
/// (`tests/corpus/README.md`), and the two that it prints identically. The same facts are in each
/// sidecar's `host_differs:` line, which `regen_tier2.sh` reads; the list is held here as literals,
/// in a different file from the sidecars it checks, so a change to one side alone fails and a
/// consistent edit of both is a deliberate act.
const TIER2_HOST_DIFFERS: [(&str, &str); 5] = [
    ("iridas_acescg_to_srgb_17", "yes"),
    ("iridas_srgb_to_g22_17", "no"),
    ("resolve_1d_srgb_to_g22_17", "no"),
    ("resolve_3d_acescg_to_srgb_17", "yes"),
    ("resolve_shaper_3d_17", "yes"),
];

#[test]
fn tier2_host_differs_pinned() {
    let root = corpus_root();
    let mut found: Vec<(String, String)> = Vec::new();
    for rel in list_files(&root)
        .iter()
        .filter(|f| f.starts_with("tier2/") && f.ends_with(".cmd"))
    {
        let text = read_text(&root, rel).expect("the sidecar is readable");
        let name = rel
            .trim_start_matches("tier2/")
            .trim_end_matches(".cmd")
            .to_string();
        let value = sidecar_value(&text, "host_differs")
            .unwrap_or("<missing>")
            .to_string();
        found.push((name, value));
    }
    found.sort();
    let expected: Vec<(String, String)> = TIER2_HOST_DIFFERS
        .iter()
        .map(|(n, v)| (n.to_string(), v.to_string()))
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn notice_matches_files() {
    let root = corpus_root();
    assert_clean(&check_notice(&root));

    // A synthetic tier-3 file with a NOTICE entry (the real tier 3 may be empty).
    let with_tier3 = |tag: &str| {
        let copy = corpus_copy(tag);
        let bytes = base().into_bytes();
        fs::create_dir_all(copy.path().join("tier3")).expect("creatable");
        fs::write(copy.path().join("tier3/example.cube"), &bytes).expect("writable");
        let path = copy.path().join("NOTICE");
        let mut notice = fs::read_to_string(&path).expect("NOTICE is readable");
        notice = notice
            .lines()
            .filter(|l| !l.starts_with("tier3: none"))
            .map(|l| format!("{l}\n"))
            .collect();
        notice.push_str(&format!(
            "file: tier3/example.cube | sha256: {} | source: https://example.invalid/repo | commit: 0123456789abcdef | licence: CC0-1.0\n",
            sha256_hex(&bytes)
        ));
        fs::write(&path, notice).expect("writable");
        copy
    };
    assert_clean(&check_notice(with_tier3("n-ctl").path()));

    // Red: one changed byte fails on the checksum.
    let copy = with_tier3("n-byte");
    edit(copy.path(), "tier3/example.cube", |mut b| {
        b[0] = b'l';
        b
    });
    assert_names(
        &check_notice(copy.path()),
        &["tier3/example.cube", "does not match the file's checksum"],
    );

    // Red: a tier-3 entry missing its source, commit or licence names the field; an empty value
    // counts as missing.
    // The required set is pinned to the spec's three, apart from the constant the loop uses.
    assert_eq!(TIER3_FIELDS, ["source", "commit", "licence"]);
    for field in TIER3_FIELDS {
        let copy = with_tier3(&format!("n-field-{field}"));
        edit(copy.path(), "NOTICE", |b| {
            let text = String::from_utf8(b).expect("UTF-8");
            let kept: Vec<String> = text
                .lines()
                .map(|l| {
                    if l.starts_with("file: tier3/example.cube") {
                        l.split(" | ")
                            .filter(|part| !part.starts_with(&format!("{field}: ")))
                            .collect::<Vec<_>>()
                            .join(" | ")
                    } else {
                        l.to_string()
                    }
                })
                .collect();
            (kept.join("\n") + "\n").into_bytes()
        });
        assert_names(
            &check_notice(copy.path()),
            &["tier3/example.cube", &format!("no `{field}:` field")],
        );
        let copy = with_tier3(&format!("n-empty-{field}"));
        edit(copy.path(), "NOTICE", |b| {
            let text = String::from_utf8(b).expect("UTF-8");
            let marker = match field {
                "source" => "source: https://example.invalid/repo",
                "commit" => "commit: 0123456789abcdef",
                _ => "licence: CC0-1.0",
            };
            text.replace(marker, &format!("{field}: ")).into_bytes()
        });
        assert_names(
            &check_notice(copy.path()),
            &["tier3/example.cube", &format!("no `{field}:` field")],
        );
    }

    // Red: a file with no entry names the file.
    let copy = with_tier3("n-noentry");
    edit(copy.path(), "NOTICE", |b| {
        String::from_utf8(b)
            .expect("UTF-8")
            .lines()
            .filter(|l| !l.starts_with("file: tier3/example.cube"))
            .map(|l| format!("{l}\n"))
            .collect::<String>()
            .into_bytes()
    });
    assert_names(
        &check_notice(copy.path()),
        &["tier3/example.cube", "no NOTICE entry"],
    );

    // Red: an entry with no file names the entry.
    let copy = with_tier3("n-nofile");
    fs::remove_file(copy.path().join("tier3/example.cube")).expect("removable");
    assert_names(
        &check_notice(copy.path()),
        &["NOTICE entry tier3/example.cube", "has no file"],
    );

    // Red: a tier-2 cube whose bytes changed no longer matches its sidecar or NOTICE entry.
    let tier2: Vec<String> = list_files(&root)
        .into_iter()
        .filter(|f| f.starts_with("tier2/") && f.ends_with(".cube"))
        .collect();
    if let Some(first) = tier2.first() {
        let copy = corpus_copy("n-tier2");
        edit(copy.path(), first, |mut b| {
            b.push(b'\n');
            b
        });
        let errors = check_notice(copy.path());
        assert_names(
            &errors,
            &[first.as_str(), "does not match the file's checksum"],
        );
        assert_names(&errors, &[".cmd", "sha256 does not match"]);
        // A sidecar with no cube.
        let copy = corpus_copy("n-sidecar");
        fs::remove_file(copy.path().join(first)).expect("removable");
        assert_names(&check_notice(copy.path()), &["sidecar has no file"]);
    }

    // Red: an empty tier 3 that does not say so.
    let copy = corpus_copy("n-silent");
    if list_files(&root).iter().all(|f| !f.starts_with("tier3/")) {
        edit(copy.path(), "NOTICE", |b| {
            String::from_utf8(b)
                .expect("UTF-8")
                .lines()
                .filter(|l| !l.starts_with("tier3: none"))
                .map(|l| format!("{l}\n"))
                .collect::<String>()
                .into_bytes()
        });
        assert_names(&check_notice(copy.path()), &["tier3: none"]);
    }
}

#[test]
fn corpus_size_budget() {
    let real: Vec<(String, u64)> = list_files(&corpus_root())
        .into_iter()
        .map(|f| {
            let n = fs::metadata(corpus_root().join(&f))
                .map(|m| m.len())
                .unwrap_or(0);
            (f, n)
        })
        .collect();
    assert!(!real.is_empty());
    assert!(
        check_budget(&real).is_ok(),
        "the real corpus must fit: {} files",
        real.len()
    );

    // Red: a 5 MiB listing names the budget; the bound is exact at 4 MiB.
    let big = vec![("tier3/big.cube".to_string(), 5 * 1024 * 1024)];
    let err = check_budget(&big).expect_err("5 MiB is over budget");
    assert!(err.contains("budget") && err.contains("4 MiB"), "{err}");
    // The budget is the literal 4 MiB, pinned apart from the constant.
    assert_eq!(BUDGET_BYTES, 4_194_304);
    assert!(check_budget(&[("a".into(), 4_194_304)]).is_ok());
    let over =
        check_budget(&[("a".into(), 4_194_303), ("b".into(), 2)]).expect_err("one byte over");
    assert!(over.contains("4194305 bytes"), "{over}");
}

#[test]
fn tier4_absent_is_fine() {
    let parent = Scratch::new("t4");
    assert!(tier4_cached(&parent.path().join("no-such-cache")).is_empty());
    let empty = Scratch::new("t4-empty");
    assert!(tier4_cached(empty.path()).is_empty());
    fs::write(empty.path().join("fetched.cube"), b"x").expect("writable");
    assert_eq!(tier4_cached(empty.path()), ["fetched.cube"]);

    // The cache is ignored by git, and nothing committed lives in it.
    let ignore = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(".gitignore"))
        .expect(".gitignore is readable");
    assert!(ignore.lines().any(|l| l == "tests/corpus/cache/"));
}

#[test]
fn public_friendly_text() {
    let files = public_text_files(&corpus_root());
    assert!(
        files.len() >= 4,
        "expected NOTICE, README, sidecars and manifest, found {} files",
        files.len()
    );
    assert_clean(&check_public_text(&files));

    // The set is pinned here, so removing a marker from the list cannot go unnoticed. Home
    // directories are caught by their prefix; no account name is committed.
    assert_eq!(
        PRIVATE_MARKERS,
        [
            "/Users/",
            "/home/",
            "C:\\",
            "\\Users\\",
            "/var/folders",
            "/private/tmp"
        ]
    );
    // Red: each marker is caught and named; the lookalikes are the at-the-bound controls.
    for marker in PRIVATE_MARKERS {
        let line = format!("see {marker}example/file.cube");
        let errors = check_public_text(&[("NOTICE".into(), line)]);
        assert_names(&errors, &["NOTICE line 1", marker]);
    }
    for fine in [
        "tests/corpus/tier2/a.cube",
        "the /Users directory is not named here",
        "a /home-like word",
        "C: drive",
    ] {
        assert_clean(&check_public_text(&[("NOTICE".into(), fine.into())]));
    }
}

#[test]
fn parse_matches_manifest() {
    let root = corpus_root();
    assert_clean(&check_parse(&root));
}

#[test]
fn parse_matches_manifest_red() {
    // Red: a lenient cell flipped to accept names the file, and only that file.
    let copy = corpus_copy("parse-cell");
    let path = copy.path().join("tier1/MANIFEST.tsv");
    let text = fs::read_to_string(&path).expect("manifest is readable");
    let flipped = text.replacen(
        "keyword_repeated.cube\tRepeated keyword\terror\t",
        "keyword_repeated.cube\tRepeated keyword\taccept\t",
        1,
    );
    assert_ne!(flipped, text, "the row to flip exists");
    fs::write(&path, flipped).expect("manifest is writable");
    let errors = check_parse(copy.path());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_names(&errors, &["keyword_repeated.cube", "lenient"]);

    // Red: the missing eighth row appended makes a file the manifest calls an error parse,
    // in both modes.
    let copy = corpus_copy("parse-rows");
    edit(copy.path(), "tier1/rows_short.cube", |mut b| {
        b.extend_from_slice(b"1 1 1\n");
        b
    });
    let errors = check_parse(copy.path());
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert_names(&errors, &["rows_short.cube", "lenient"]);
    assert_names(&errors, &["rows_short.cube", "strict"]);

    // Red: a Resolve file's strict cell flipped to error is reported, and only that file in
    // that mode (the Resolve files are checked like every other file).
    let copy = corpus_copy("parse-resolve-cell");
    let path = copy.path().join("tier1/MANIFEST.tsv");
    let text = fs::read_to_string(&path).expect("manifest is readable");
    let flipped = text.replacen(
        "input_range_only.cube\t`DOMAIN_*` and `*_INPUT_RANGE` / Resolve form alone\taccept\taccept\t",
        "input_range_only.cube\t`DOMAIN_*` and `*_INPUT_RANGE` / Resolve form alone\taccept\terror\t",
        1,
    );
    assert_ne!(flipped, text, "the row to flip exists");
    fs::write(&path, flipped).expect("manifest is writable");
    let errors = check_parse(copy.path());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_names(&errors, &["input_range_only.cube", "strict"]);
}

#[test]
fn parse_matches_pinned_outcomes() {
    assert_clean(&check_pinned(&corpus_root()));

    // Red: a repaired copy of a file gives another outcome than the pinned one, and the check
    // names the file and the mode.
    let copy = corpus_copy("pinned-red");
    edit(copy.path(), "tier1/rows_extra.cube", |mut b| {
        b.extend_from_slice(b"0.5 0.5 0.5\n");
        b
    });
    let errors = check_pinned(copy.path());
    assert_names(&errors, &["rows_extra.cube", "lenient", "pinned"]);
    assert_names(&errors, &["rows_extra.cube", "strict", "pinned"]);
    assert_eq!(errors.len(), 2, "{errors:?}");
}

#[test]
fn parsed_tables_are_exact() {
    for (file, _, _) in synthetic_files() {
        let rel = format!("tier1/{file}");
        for strict in [false, true] {
            let parsed = parse_file(&rel, strict);
            assert_eq!(parsed.warnings, Vec::new(), "{rel}");
            let rendered: Vec<String> = table_of(&parsed).iter().map(|e| row_text(*e)).collect();
            assert_eq!(rendered, data_lines(&rel), "{rel}");
            assert_eq!(domain_of(&parsed), Domain::UNIT, "{rel}");
        }
    }
    for (file, size) in [
        ("identity_2", 2_u16),
        ("identity_17", 17),
        ("identity_33", 33),
    ] {
        let parsed = parse_file(&format!("tier1/{file}.cube"), false);
        assert_eq!(
            parsed.cube.body,
            Body::D3(Lut3d::identity(size).expect("size")),
            "{file}"
        );
    }
    for (file, size) in [("identity_1d_2", 2_u32), ("identity_1d_17", 17)] {
        let parsed = parse_file(&format!("tier1/{file}.cube"), false);
        assert_eq!(
            parsed.cube.body,
            Body::D1(Lut1d::identity(size).expect("size")),
            "{file}"
        );
    }

    // Exact bits of the number files, red of entry 1 (the row the generator replaces).
    let entry1_red = |file: &str, strict: bool| -> u32 {
        let parsed = parse_file(&format!("tier1/{file}.cube"), strict);
        table_of(&parsed)[1][0].to_bits()
    };
    for strict in [false, true] {
        assert_eq!(entry1_red("number_negative_zero", strict), 0x8000_0000);
        assert_eq!(
            entry1_red("number_leading_zeros", strict),
            7.0_f32.to_bits()
        );
        assert_eq!(entry1_red("number_leading_dot", strict), 0.5_f32.to_bits());
        assert_eq!(entry1_red("number_1e37", strict), 1e37_f32.to_bits());
    }
    for file in ["number_trailing_dot", "number_plus_sign"] {
        assert_eq!(entry1_red(file, false), 1.0_f32.to_bits(), "{file}");
    }

    let parsed = parse_file("tier1/out_of_range.cube", false);
    let table = table_of(&parsed);
    assert_eq!(table[0], [-0.25, 0.0, 0.0]);
    assert_eq!(table[1], [1.75, 0.0, 0.0]);
    assert_eq!(table[4], [0.0, 0.0, 12.5]);
    assert_eq!(table[7], [1.0, 1.0, -3.0]);

    for strict in [false, true] {
        let parsed = parse_file("tier1/domain_only.cube", strict);
        assert_eq!(
            domain_of(&parsed),
            Domain::new([-0.5; 3], [1.5; 3]).expect("valid")
        );
    }

    resolve_files_are_exact();

    // The ignored DOMAIN_MAX after the data changed nothing.
    let parsed = parse_file("tier1/keyword_after_data.cube", false);
    assert_eq!(domain_of(&parsed), Domain::UNIT);

    let parsed = parse_file("tier1/comments.cube", false);
    assert_eq!(parsed.cube.comments, [" header comment"]);
    let parsed = parse_file("tier1/long_line.cube", false);
    assert_eq!(parsed.cube.comments.len(), 1);
    assert_eq!(parsed.cube.comments[0].len(), 250);
    for file in ["comment_indented", "comment_indented_tab"] {
        let parsed = parse_file(&format!("tier1/{file}.cube"), false);
        assert_eq!(parsed.cube.comments, [" indented comment"], "{file}");
    }
    let parsed = parse_file("tier1/comment_non_ascii.cube", false);
    assert_eq!(parsed.cube.comments, [" caf\u{e9}"]);

    for strict in [false, true] {
        let parsed = parse_file("tier1/title_quoted.cube", strict);
        assert_eq!(parsed.cube.title.as_deref(), Some("My look"));
    }
    let parsed = parse_file("tier1/title_unquoted.cube", false);
    assert_eq!(parsed.cube.title.as_deref(), Some("My look"));
    let parsed = parse_file("tier1/keyword_unknown.cube", false);
    assert_eq!(
        parsed.cube.extra,
        vec![("FOO_BAR".to_string(), "1 2 3".to_string())]
    );
}

/// SPEC-009: what each Resolve fixture reads as, and that every other tier-1 file that parses
/// is Adobe with the default video range.
fn resolve_files_are_exact() {
    let range = |lo: f32, hi: f32| Domain::new([lo; 3], [hi; 3]).expect("valid range");
    let identity_2 = Lut3d::identity(2).expect("size");
    let shaper_01 = [[0.0_f32; 3], [1.0; 3]];
    let resolve = [
        "shaper_3d.cube",
        "shaper_3d_reversed.cube",
        "shaper_ranges.cube",
        "input_range_only.cube",
        "input_range_1d.cube",
        "input_range_unused.cube",
        "domain_and_range.cube",
        "domain_and_shaper.cube",
        "video_range.cube",
    ];

    for file in ["shaper_3d", "shaper_3d_reversed"] {
        for strict in [false, true] {
            let parsed = parse_file(&format!("tier1/{file}.cube"), strict);
            let (shaper, lut) = shaped_of(&parsed);
            assert_eq!(shaper.size(), 2, "{file}");
            assert_eq!(shaper.table(), shaper_01, "{file}");
            assert_eq!(shaper.domain(), Domain::UNIT, "{file}");
            assert_eq!(lut, &identity_2, "{file}");
            assert_eq!(parsed.cube.dialect, Dialect::Resolve, "{file}");
            assert_eq!(parsed.cube.video_range, VideoRange::default(), "{file}");
        }
    }
    for strict in [false, true] {
        let parsed = parse_file("tier1/shaper_ranges.cube", strict);
        let (shaper, lut) = shaped_of(&parsed);
        assert_eq!(shaper.table(), [[0.0_f32; 3], [2.0; 3]]);
        assert_eq!(shaper.domain(), range(-0.5, 1.5));
        assert_eq!(lut.table(), identity_2.table());
        assert_eq!(lut.domain(), range(0.0, 2.0));
        assert_eq!(parsed.cube.dialect, Dialect::Resolve);

        let parsed = parse_file("tier1/input_range_only.cube", strict);
        assert!(matches!(parsed.cube.body, Body::D3(_)));
        assert_eq!(table_of(&parsed), identity_2.table());
        assert_eq!(domain_of(&parsed), range(-0.5, 1.5));
        assert_eq!(parsed.cube.dialect, Dialect::Resolve);

        let parsed = parse_file("tier1/input_range_1d.cube", strict);
        assert!(matches!(parsed.cube.body, Body::D1(_)));
        assert_eq!(table_of(&parsed), shaper_01);
        assert_eq!(domain_of(&parsed), range(-0.5, 1.5));
        assert_eq!(parsed.cube.dialect, Dialect::Resolve);

        let parsed = parse_file("tier1/video_range.cube", strict);
        assert_eq!(
            parsed.cube.video_range,
            VideoRange {
                input: true,
                output: true
            }
        );
        assert_eq!(parsed.cube.dialect, Dialect::Resolve);
        assert_eq!(domain_of(&parsed), Domain::UNIT);
    }
    // The warned files, lenient: Resolve wins and the unused or ignored values change nothing.
    let parsed = parse_file("tier1/domain_and_range.cube", false);
    assert!(matches!(parsed.cube.body, Body::D3(_)));
    assert_eq!(domain_of(&parsed), Domain::UNIT);
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    let parsed = parse_file("tier1/domain_and_shaper.cube", false);
    let (shaper, lut) = shaped_of(&parsed);
    assert_eq!(shaper.domain(), Domain::UNIT);
    assert_eq!(lut.domain(), Domain::UNIT);
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);
    let parsed = parse_file("tier1/input_range_unused.cube", false);
    assert!(matches!(parsed.cube.body, Body::D3(_)));
    assert_eq!(domain_of(&parsed), Domain::UNIT);
    assert_eq!(parsed.cube.dialect, Dialect::Resolve);

    // Every other file that parses is Adobe, with both video-range flags false.
    for (file, lenient, strict) in pinned_outcomes() {
        if resolve.contains(&file) {
            continue;
        }
        for (strict_mode, pin) in [(false, lenient), (true, strict)] {
            if matches!(pin, Pin::Ok(_)) {
                let parsed = parse_file(&format!("tier1/{file}"), strict_mode);
                assert_eq!(parsed.cube.dialect, Dialect::Adobe, "{file}");
                assert_eq!(parsed.cube.video_range, VideoRange::default(), "{file}");
            }
        }
    }
}

#[test]
fn other_tiers_parse() {
    let first_and_last = |rel: &str, parsed: &Parsed| {
        let lines = data_lines(rel);
        let entry = |line: &String| -> [f32; 3] {
            let mut tokens = line
                .split_whitespace()
                .map(|t| t.parse::<f32>().expect("plain decimal"));
            [
                tokens.next().expect("three tokens"),
                tokens.next().expect("three tokens"),
                tokens.next().expect("three tokens"),
            ]
        };
        let table = table_of(parsed);
        assert_eq!(table.first(), lines.first().map(entry).as_ref(), "{rel}");
        assert_eq!(table.last(), lines.last().map(entry).as_ref(), "{rel}");
        assert_eq!(table.len(), lines.len(), "{rel}");
    };
    let blank_line_warning = |line: u32, strict: bool| {
        if strict {
            vec![Warning {
                line,
                column: 1,
                kind: WarningKind::BlankLine,
            }]
        } else {
            Vec::new()
        }
    };

    for strict in [false, true] {
        let rel = "tier3/green_to_white.cube";
        let parsed = parse_file(rel, strict);
        let Body::D3(lut) = &parsed.cube.body else {
            panic!("{rel}: expected a 3D body");
        };
        assert_eq!(lut.size(), 32);
        assert_eq!(parsed.cube.title.as_deref(), Some("greensacpe.jpg"));
        assert_eq!(
            parsed.cube.comments,
            [
                "Created by: Adobe Photoshop Export Color Lookup Plugin",
                "LUT size",
                "data domain",
                "LUT data points"
            ]
        );
        assert_eq!(parsed.warnings, blank_line_warning(3, strict), "{rel}");
        assert_eq!(parsed.cube.dialect, Dialect::Adobe, "{rel}");
        assert_eq!(parsed.cube.video_range, VideoRange::default(), "{rel}");
        first_and_last(rel, &parsed);

        let rel = "tier3/gyroflow_legal_to_full.cube";
        let parsed = parse_file(rel, strict);
        let Body::D1(lut) = &parsed.cube.body else {
            panic!("{rel}: expected a 1D body");
        };
        assert_eq!(lut.size(), 4096);
        assert_eq!(parsed.warnings, blank_line_warning(2, strict), "{rel}");
        assert_eq!(parsed.cube.dialect, Dialect::Adobe, "{rel}");
        assert_eq!(parsed.cube.video_range, VideoRange::default(), "{rel}");
        first_and_last(rel, &parsed);

        for (file, three_d) in [
            ("iridas_acescg_to_srgb_17", true),
            ("iridas_srgb_to_g22_17", true),
            ("resolve_3d_acescg_to_srgb_17", true),
            ("resolve_1d_srgb_to_g22_17", false),
        ] {
            let rel = format!("tier2/{file}.cube");
            let parsed = parse_file(&rel, strict);
            assert_eq!(parsed.warnings, Vec::new(), "{rel}");
            // No dialect keyword at all: DEC-005 reads these as Adobe.
            assert_eq!(parsed.cube.dialect, Dialect::Adobe, "{rel}");
            assert_eq!(parsed.cube.video_range, VideoRange::default(), "{rel}");
            match (&parsed.cube.body, three_d) {
                (Body::D3(lut), true) => assert_eq!(lut.size(), 17, "{rel}"),
                (Body::D1(lut), false) => assert_eq!(lut.size(), 17, "{rel}"),
                _ => panic!("{rel}: wrong body"),
            }
            first_and_last(&rel, &parsed);
        }

        let rel = "tier2/resolve_shaper_3d_17.cube";
        let parsed = parse_file(rel, strict);
        assert_eq!(parsed.warnings, Vec::new(), "{rel}");
        assert_eq!(parsed.cube.dialect, Dialect::Resolve, "{rel}");
        assert_eq!(parsed.cube.video_range, VideoRange::default(), "{rel}");
        let (shaper, lut) = shaped_of(&parsed);
        assert_eq!(shaper.size(), 1024, "{rel}");
        assert_eq!(
            shaper.domain(),
            Domain::new(
                [-0.006_917_f32; 3],
                ["222.860901".parse::<f32>().expect("plain decimal"); 3]
            )
            .expect("valid range"),
            "{rel}"
        );
        assert_eq!(lut.size(), 17, "{rel}");
        assert_eq!(lut.domain(), Domain::UNIT, "{rel}");
        // The shaper's rows come first in the file, then the lut's.
        let lines = data_lines(rel);
        let entry = |line: &String| -> [f32; 3] {
            let mut tokens = line
                .split_whitespace()
                .map(|t| t.parse::<f32>().expect("plain decimal"));
            [
                tokens.next().expect("three tokens"),
                tokens.next().expect("three tokens"),
                tokens.next().expect("three tokens"),
            ]
        };
        assert_eq!(lines.len(), 1024 + 17 * 17 * 17, "{rel}");
        assert_eq!(shaper.table().first(), lines.first().map(entry).as_ref());
        assert_eq!(shaper.table().last(), lines.get(1023).map(entry).as_ref());
        assert_eq!(lut.table().first(), lines.get(1024).map(entry).as_ref());
        assert_eq!(lut.table().last(), lines.last().map(entry).as_ref());
    }
}

#[test]
fn pinned_classes_match_manifest_red() {
    // Control: the committed manifest and the pinned table agree (no class failure).
    let errors = check_pinned(&corpus_root());
    assert!(
        errors
            .iter()
            .all(|e| !e.contains("differ from the manifest")),
        "{errors:?}"
    );

    // Red: one doctored manifest cell is reported, and only that file.
    let copy = corpus_copy("pinned-class");
    let path = copy.path().join("tier1/MANIFEST.tsv");
    let text = fs::read_to_string(&path).expect("manifest is readable");
    let doctored = text.replacen(
        "bom.cube\tLeading UTF-8 BOM\taccept+warn",
        "bom.cube\tLeading UTF-8 BOM\taccept",
        1,
    );
    assert_ne!(doctored, text, "the cell to doctor exists");
    fs::write(&path, doctored).expect("manifest is writable");
    let errors = check_pinned(copy.path());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_names(&errors, &["bom.cube", "differ from the manifest"]);

    // Red: a doctored strict cell is reported, and only that file (a Resolve file's, since
    // the strict column is where an unused range is refused).
    let copy = corpus_copy("pinned-class-strict");
    let path = copy.path().join("tier1/MANIFEST.tsv");
    let text = fs::read_to_string(&path).expect("manifest is readable");
    let doctored = text.replacen(
        "input_range_unused.cube\t`DOMAIN_*` and `*_INPUT_RANGE` / range for a table the file does not have\taccept+warn\terror",
        "input_range_unused.cube\t`DOMAIN_*` and `*_INPUT_RANGE` / range for a table the file does not have\taccept+warn\taccept",
        1,
    );
    assert_ne!(doctored, text, "the strict cell to doctor exists");
    fs::write(&path, doctored).expect("manifest is writable");
    let errors = check_pinned(copy.path());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_names(
        &errors,
        &["input_range_unused.cube", "differ from the manifest"],
    );

    // Red: a manifest row with no pinned entry is reported, and only that row.
    let copy = corpus_copy("pinned-no-entry");
    let path = copy.path().join("tier1/MANIFEST.tsv");
    let mut text = fs::read_to_string(&path).expect("manifest is readable");
    text.push_str("unpinned.cube\tSynthetic / unpinned\taccept\taccept\taccept\t\n");
    fs::write(&path, text).expect("manifest is writable");
    let errors = check_pinned(copy.path());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_names(&errors, &["unpinned.cube", "no pinned outcome"]);
}
