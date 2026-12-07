//! The structure-aware generator (SPEC-010).
//!
//! `generate` turns any byte slice into a `.cube`-shaped file. A small cursor takes one byte
//! per choice, and when the slice runs out every later choice is 0, so the empty slice gives
//! the empty file and a short slice gives a small, mostly plain one. The generator uses no
//! `arbitrary`: it is written by hand so that the same source runs in the main crate's tests
//! on stable, on the MSRV toolchain and under wasmtime (DEC-014).
//!
//! Choices, in order: a BOM, 0 to 8 header lines, the data rows (their count tied to the
//! sizes the header declares, plus or minus up to 2), one scattered event after the data, and
//! the line terminators. The generated file stays under about 4 KiB.
//!
//! This file is brought into the main crate's tests by `#[path]` and compiled by the fuzz
//! crate on the pinned nightly: stable std only, no crate attributes, no environment.

use lut_rs::{
    Body, Cube, Dialect, Domain, Encoding, LogCurve, Lut1d, Lut3d, Precision, Primaries, Space,
    Transfer, WriteOptions,
};
use std::collections::BTreeMap;
use std::fmt;

/// The nine known keywords and how many value tokens each takes.
const KEYWORDS: [(&str, usize); 9] = [
    ("LUT_1D_SIZE", 1),
    ("LUT_3D_SIZE", 1),
    ("DOMAIN_MIN", 3),
    ("DOMAIN_MAX", 3),
    ("TITLE", 1),
    ("LUT_1D_INPUT_RANGE", 2),
    ("LUT_3D_INPUT_RANGE", 2),
    ("LUT_IN_VIDEO_RANGE", 0),
    ("LUT_OUT_VIDEO_RANGE", 0),
];

/// One line for each shape of SPEC-008's `TITLE` table, and a few around it.
const TITLES: [&str; 9] = [
    "TITLE \"My look\"",
    "TITLE \"a\" b",
    "TITLE \"a\" # c",
    "TITLE \"\"",
    "TITLE \"abc",
    "TITLE My look",
    "TITLE",
    "TITLE\t\"tabbed\"",
    "TITLE \"caf\u{e9} # in\"",
];

const UNKNOWN: [&str; 3] = ["FOO", "X_Y", "A"];

/// The number edge cases of SPEC-010.
const EDGE: [&str; 14] = [
    "0", "1", "-0", "+1", "5.", ".5", "007", "1e37", "1.1e37", "1e-50", "nan", "inf", "0x1", "1e",
];

/// The size values of SPEC-010.
const SIZES: [&str; 9] = ["1", "2", "3", "17", "65", "66", "256", "257", "4294967296"];

/// Tokens that parse in both modes: what a "clean" file is made of.
const SAFE: [&str; 7] = ["0", "1", "-0", "0.5", "007", ".5", "-1"];

/// The comment menu. The first four are SPEC-010's; the rest are the encoding comment of
/// SPEC-012: a well-formed one, each malformation, and an indented one. A second well-formed
/// one in a file is also counted as `enc_duplicate` (`ENCODING_EXTRA`).
const COMMENTS: [&str; 15] = [
    "plain",
    "indented_space",
    "indented_tab",
    "non_ascii",
    "enc_valid",
    "enc_wrong_version",
    "enc_missing_part",
    "enc_unknown_token",
    "enc_token_prefix",
    "enc_token_extra_byte",
    "enc_tab_after_hash",
    "enc_no_space_after_hash",
    "enc_two_spaces",
    "enc_trailing_text",
    "enc_indented",
];
/// Menu entries counted but not drawn directly.
const ENCODING_EXTRA: [&str; 1] = ["enc_duplicate"];
/// The entries of `COMMENTS` a mood-0 file may draw: nothing strict mode refuses.
const MOOD_0_COMMENTS: [usize; 11] = [0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
const EVENTS: [&str; 6] = [
    "none",
    "keyword_after_data",
    "trailing_comment",
    "padded_line",
    "non_ascii_byte",
    "encoding_after_data",
];

/// The line for entry `which` (4 to 14) of `COMMENTS`, built from two space texts: the
/// well-formed comment (4), each malformation (5 to 13) and the indented comment (14).
pub fn encoding_comment_line(which: usize, input: &str, output: &str) -> String {
    match which {
        4 => format!("# lut-rs v1: input={input} output={output}"),
        5 => format!("# lut-rs v2: input={input} output={output}"),
        6 => format!("# lut-rs v1: input={input}"),
        7 => format!("# lut-rs v1: input={input} output=log/nonesuch"),
        8 => format!("# lut-rs v1: input={input} output=display/srgb/gamma2"),
        9 => format!("# lut-rs v1: input={input} output=display/srgb/srgbx"),
        10 => format!("#\tlut-rs v1: input={input} output={output}"),
        11 => format!("#lut-rs v1: input={input} output={output}"),
        12 => format!("# lut-rs v1: input={input}  output={output}"),
        13 => format!("# lut-rs v1: input={input} output={output} extra"),
        _ => format!("  # lut-rs v1: input={input} output={output}"),
    }
}

/// Every `Space` form: `unknown`, each primaries and transfer pair, each log curve and each
/// scene-linear primaries.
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
    spaces.extend(LogCurve::ALL.iter().map(|&curve| Space::Log(curve)));
    spaces.extend(
        Primaries::ALL
            .iter()
            .map(|&primaries| Space::SceneLinear { primaries }),
    );
    spaces
}
const ROWS_DELTA: [&str; 5] = ["0", "+1", "-1", "+2", "-2"];
const TERMINATORS: [&str; 4] = ["lf", "random", "crlf", "cr"];
const LINE_KINDS: [&str; 6] = ["keyword", "title", "unknown", "comment", "blank", "size"];

/// Every choice the generator can take, as the names `generate_counted` counts. The main
/// crate's test fails if any name is never counted over its seeds, so a branch nobody can
/// reach does not go unnoticed.
pub fn choice_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut add = |name: String| names.push(name);
    add("bom:present".to_string());
    add("bom:absent".to_string());
    for mood in 0..4 {
        add(format!("mood:{mood}"));
    }
    for n in 0..=8 {
        add(format!("header_lines:{n}"));
    }
    for kind in LINE_KINDS {
        add(format!("line:{kind}"));
    }
    for (keyword, _) in KEYWORDS {
        add(format!("keyword:{keyword}"));
    }
    for case in ["upper", "lower", "mixed"] {
        add(format!("case:{case}"));
    }
    for count in ["exact", "plus_one", "minus_one"] {
        add(format!("count:{count}"));
    }
    for title in TITLES {
        add(format!("title:{title}"));
    }
    for unknown in UNKNOWN {
        add(format!("unknown:{unknown}"));
    }
    for comment in COMMENTS.iter().chain(ENCODING_EXTRA.iter()) {
        add(format!("comment:{comment}"));
    }
    for space in all_spaces() {
        add(format!("encoding_space:{space}"));
    }
    for token in SAFE {
        add(format!("token:safe:{token}"));
    }
    for token in EDGE {
        add(format!("token:edge:{token}"));
    }
    for token in SIZES {
        add(format!("token:size:{token}"));
    }
    add("token:digits".to_string());
    for delta in ROWS_DELTA {
        add(format!("rows_delta:{delta}"));
    }
    for tokens in 2..=4 {
        add(format!("row_tokens:{tokens}"));
    }
    for event in EVENTS {
        add(format!("event:{event}"));
    }
    for which in ["domain_max", "lut_3d_size"] {
        add(format!("event_keyword:{which}"));
    }
    for terminator in TERMINATORS {
        add(format!("terminators:{terminator}"));
    }
    for terminator in ["lf", "crlf", "cr"] {
        add(format!("terminator:{terminator}"));
    }
    add("final_terminator:kept".to_string());
    add("final_terminator:dropped".to_string());
    names
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    /// The next byte, or 0 once the slice has run out.
    fn next(&mut self) -> u8 {
        let byte = self.bytes.get(self.pos).copied().unwrap_or(0);
        self.pos = self.pos.saturating_add(1);
        byte
    }

    /// A choice in `0..n`.
    fn pick(&mut self, n: usize) -> usize {
        usize::from(self.next()) % n
    }
}

struct Gen<'a, 'c> {
    cursor: Cursor<'a>,
    counts: Option<&'c mut BTreeMap<String, u64>>,
    /// 0: only tokens that parse in both modes and exact counts everywhere.
    mood: usize,
    /// The first `LUT_1D_SIZE` and `LUT_3D_SIZE` value the header gave, if it parsed.
    size_1d: Option<u64>,
    size_3d: Option<u64>,
    /// Which known keywords a header line has used, by index into `KEYWORDS`.
    used: [bool; 9],
    /// Whether a well-formed encoding comment has been drawn in this file.
    encoding_drawn: bool,
}

impl Gen<'_, '_> {
    /// Counts a choice. Nothing is formatted when nobody is counting.
    fn note(&mut self, name: fmt::Arguments<'_>) {
        if let Some(counts) = self.counts.as_deref_mut() {
            *counts.entry(name.to_string()).or_insert(0) += 1;
        }
    }

    /// A size token, mostly 2 or 3 so that the declared table fits in the file.
    fn size_token(&mut self) -> String {
        let token = if self.mood == 0 || self.cursor.pick(4) != 0 {
            ["2", "3"][self.cursor.pick(2)]
        } else {
            SIZES[self.cursor.pick(SIZES.len())]
        };
        self.note(format_args!("token:size:{token}"));
        token.to_string()
    }

    /// A number token: clean in mood 0, otherwise mostly clean with edge cases mixed in.
    fn number_token(&mut self) -> String {
        let choice = match self.mood {
            0 => 0,
            // Mood 1: valid numbers only, a few of them random digit strings.
            1 => [0, 0, 0, 0, 0, 0, 0, 9][self.cursor.pick(8)],
            _ => self.cursor.pick(10),
        };
        match choice {
            0..=5 => {
                let token = SAFE[self.cursor.pick(SAFE.len())];
                self.note(format_args!("token:safe:{token}"));
                token.to_string()
            }
            6 | 7 => {
                let token = EDGE[self.cursor.pick(EDGE.len())];
                self.note(format_args!("token:edge:{token}"));
                token.to_string()
            }
            8 => {
                let token = SIZES[self.cursor.pick(SIZES.len())];
                self.note(format_args!("token:size:{token}"));
                token.to_string()
            }
            _ => {
                self.note(format_args!("token:digits"));
                let len = 1 + self.cursor.pick(4);
                (0..len)
                    .map(|_| char::from(b'0' + u8::try_from(self.cursor.pick(10)).unwrap_or(0)))
                    .collect()
            }
        }
    }

    /// A keyword in upper, lower or mixed case.
    fn cased(&mut self, keyword: &str) -> String {
        let case = if self.mood == 0 {
            0
        } else {
            self.cursor.pick(3)
        };
        match case {
            0 => {
                self.note(format_args!("case:upper"));
                keyword.to_string()
            }
            1 => {
                self.note(format_args!("case:lower"));
                keyword.to_ascii_lowercase()
            }
            _ => {
                self.note(format_args!("case:mixed"));
                keyword
                    .chars()
                    .enumerate()
                    .map(|(i, c)| {
                        if i % 2 == 0 {
                            c.to_ascii_uppercase()
                        } else {
                            c.to_ascii_lowercase()
                        }
                    })
                    .collect()
            }
        }
    }

    /// How many value tokens a keyword line gets: usually the right number.
    fn token_count(&mut self, expected: usize) -> usize {
        let choice = if self.mood < 2 {
            0
        } else {
            self.cursor.pick(8)
        };
        match choice {
            0..=5 => {
                self.note(format_args!("count:exact"));
                expected
            }
            6 => {
                self.note(format_args!("count:plus_one"));
                expected + 1
            }
            _ => {
                self.note(format_args!("count:minus_one"));
                expected.saturating_sub(1)
            }
        }
    }

    /// A known-keyword line; `index` picks the keyword.
    fn keyword_line(&mut self, index: usize, well_formed_size: bool) -> String {
        let (name, expected) = KEYWORDS[index];
        self.note(format_args!("keyword:{name}"));
        let mut line = self.cased(name);
        let is_size = index < 2;
        let count = if well_formed_size {
            1
        } else {
            self.token_count(expected)
        };
        for i in 0..count {
            let token = if is_size {
                self.size_token()
            } else if self.mood < 1 && matches!(index, 2 | 3 | 5 | 6) {
                // A domain or range in a clean file is a valid one: the lower bound is at
                // most 0 and the upper bound above it, so it is not an inverted domain.
                let upper = index == 3 || (index >= 5 && i == 1);
                let menu = if upper {
                    ["1", "0.5", "007"]
                } else {
                    ["-1", "-0", "0"]
                };
                let token = menu[self.cursor.pick(menu.len())];
                self.note(format_args!("token:safe:{token}"));
                token.to_string()
            } else {
                self.number_token()
            };
            if is_size && i == 0 {
                let value = token.parse::<u64>().ok();
                let slot = if index == 0 {
                    &mut self.size_1d
                } else {
                    &mut self.size_3d
                };
                if slot.is_none() {
                    *slot = value;
                }
            }
            line.push(' ');
            line.push_str(&token);
        }
        line
    }

    /// A space text from the menu of every form and token, counted.
    fn space_text(&mut self) -> String {
        let spaces = all_spaces();
        let space = spaces[self.cursor.pick(spaces.len())];
        self.note(format_args!("encoding_space:{space}"));
        space.to_string()
    }

    fn comment_line(&mut self) -> Vec<u8> {
        self.note(format_args!("line:comment"));
        let which = self.cursor.pick(COMMENTS.len());
        // Mood 0 is a file strict mode accepts: no indented or non-ASCII comment.
        let which = if self.mood == 0 {
            MOOD_0_COMMENTS[which % MOOD_0_COMMENTS.len()]
        } else {
            which
        };
        self.note(format_args!("comment:{}", COMMENTS[which]));
        match which {
            0 => b"# a comment".to_vec(),
            1 => b"  # indented".to_vec(),
            2 => b"\t# indented".to_vec(),
            3 => "# caf\u{e9}".as_bytes().to_vec(),
            _ => self.encoding_comment(which),
        }
    }

    /// The encoding comment or one malformation of it, by index into `COMMENTS`.
    fn encoding_comment(&mut self, which: usize) -> Vec<u8> {
        let (input, output) = (self.space_text(), self.space_text());
        if which == 4 {
            if self.encoding_drawn {
                self.note(format_args!("comment:enc_duplicate"));
            }
            self.encoding_drawn = true;
        }
        encoding_comment_line(which, &input, &output).into_bytes()
    }

    fn header_line(&mut self) -> Vec<u8> {
        // Clean files (moods 0 and 1) lean towards size lines and never repeat a keyword, so
        // a good share of the generated files parse; dirty ones use the plain distribution.
        let clean = self.mood < 2;
        let kind = self.cursor.pick(16);
        let kind = if clean {
            match kind {
                0..=3 => 0,
                4 => 1,
                5 => 2,
                6 => 3,
                7 => 4,
                _ => 5,
            }
        } else {
            match kind {
                0..=7 => 0,
                8 | 9 => 1,
                10 => 2,
                11 | 12 => 3,
                13 => 4,
                _ => 5,
            }
        };
        match kind {
            0 | 5 => {
                let (index, well_formed) = if kind == 0 {
                    (self.cursor.pick(KEYWORDS.len()), false)
                } else {
                    // A size line that is well formed: the tied row count has a table to fill.
                    (self.cursor.pick(2), true)
                };
                // Mood 0 keeps to the keywords that never warn in strict mode: no
                // `DOMAIN_*` (a mix with a shaper), no input range (an unused one) and no
                // bare `TITLE value` (an unquoted title).
                let quiet = !matches!(index, 2..=6);
                if clean && (self.used[index] || (self.mood == 0 && !quiet)) {
                    return self.comment_line();
                }
                self.used[index] = true;
                self.note(format_args!(
                    "line:{}",
                    if well_formed { "size" } else { "keyword" }
                ));
                self.keyword_line(index, well_formed).into_bytes()
            }
            1 => {
                self.note(format_args!("line:title"));
                let index = 4;
                if clean && self.used[index] {
                    return self.comment_line();
                }
                self.used[index] = true;
                let which = self.cursor.pick(TITLES.len());
                // The quoted shapes only, in mood 0.
                let which = if self.mood == 0 {
                    [0, 3, 7][which % 3]
                } else {
                    which
                };
                let title = TITLES[which];
                self.note(format_args!("title:{title}"));
                title.as_bytes().to_vec()
            }
            2 if self.mood == 0 => self.comment_line(),
            2 => {
                self.note(format_args!("line:unknown"));
                let name = UNKNOWN[self.cursor.pick(UNKNOWN.len())];
                self.note(format_args!("unknown:{name}"));
                let mut line = name.to_string();
                for _ in 0..self.cursor.pick(4) {
                    line.push(' ');
                    line.push_str(&self.number_token());
                }
                line.into_bytes()
            }
            3 => self.comment_line(),
            _ => {
                self.note(format_args!("line:blank"));
                Vec::new()
            }
        }
    }

    /// The rows the header declares, as the generator will write them: a 3D table is capped
    /// at 27 rows and a 1D table at 8, so a file stays small. 0 if the header gave no size.
    fn declared_rows(&self) -> usize {
        let rows_1d = |n: u64| usize::try_from(n.min(8)).unwrap_or(0);
        let rows_3d = |n: u64| {
            if n <= 3 {
                usize::try_from(n * n * n).unwrap_or(0)
            } else {
                27
            }
        };
        match (self.size_1d, self.size_3d) {
            (Some(a), None) => rows_1d(a),
            (None, Some(b)) => rows_3d(b),
            (Some(a), Some(b)) => rows_1d(a) + rows_3d(b),
            (None, None) => 0,
        }
    }

    fn row(&mut self) -> Vec<u8> {
        let tokens = if self.mood < 2 {
            3
        } else {
            match self.cursor.pick(16) {
                0 => 2,
                1 => 4,
                _ => 3,
            }
        };
        self.note(format_args!("row_tokens:{tokens}"));
        let mut line = String::new();
        for i in 0..tokens {
            if i > 0 {
                line.push(' ');
            }
            line.push_str(&self.number_token());
        }
        line.into_bytes()
    }

    fn run(&mut self) -> Vec<u8> {
        let mut lines: Vec<Vec<u8>> = Vec::new();

        // 1. The BOM.
        // The mood comes first: mood 0 is a file strict mode accepts silently, so it has no
        // BOM, no indented or non-ASCII comment, no unknown keyword, no event and only LF.
        let mood = self.cursor.pick(4);
        self.mood = mood;
        self.note(format_args!("mood:{mood}"));
        let bom = self.cursor.pick(8) == 1 && mood != 0;
        self.note(format_args!(
            "bom:{}",
            if bom { "present" } else { "absent" }
        ));

        // 2. Header lines.
        let header_lines = self.cursor.pick(9);
        self.note(format_args!("header_lines:{header_lines}"));
        for _ in 0..header_lines {
            let line = self.header_line();
            lines.push(line);
        }

        // 3. Data rows, tied to the declared size.
        let declared = self.declared_rows();
        let delta = if self.mood < 2 {
            0
        } else {
            match self.cursor.pick(8) {
                0..=4 => 0,
                5 => 1,
                6 => -1,
                _ => {
                    if self.cursor.pick(2) == 0 {
                        2
                    } else {
                        -2
                    }
                }
            }
        };
        let delta_name = match delta {
            0 => "0",
            1 => "+1",
            -1 => "-1",
            2 => "+2",
            _ => "-2",
        };
        self.note(format_args!("rows_delta:{delta_name}"));
        let rows = (i64::try_from(declared).unwrap_or(0) + delta).max(0);
        let first_row = lines.len();
        for _ in 0..rows {
            let row = self.row();
            lines.push(row);
        }

        // 4. One scattered event.
        let event = match self.cursor.pick(9) {
            _ if mood == 0 => 0,
            0..=3 => 0,
            n => n - 3,
        };
        self.note(format_args!("event:{}", EVENTS[event]));
        let has_rows = lines.len() > first_row;
        match event {
            1 => {
                let which = self.cursor.pick(2);
                let (label, text) = if which == 0 {
                    ("domain_max", "DOMAIN_MAX 1 1 1")
                } else {
                    ("lut_3d_size", "LUT_3D_SIZE 2")
                };
                self.note(format_args!("event_keyword:{label}"));
                lines.push(text.as_bytes().to_vec());
            }
            2 => match lines.last_mut() {
                Some(last) if has_rows => last.extend_from_slice(b" # note"),
                _ => lines.push(b"0 0 0 # note".to_vec()),
            },
            3 => match lines.last_mut() {
                Some(last) if has_rows => last.extend(std::iter::repeat_n(b' ', 260)),
                _ => {
                    let mut line = b"#".to_vec();
                    line.extend(std::iter::repeat_n(b' ', 260));
                    lines.push(line);
                }
            },
            4 => {
                let byte = 0x80 + u8::try_from(self.cursor.pick(128)).unwrap_or(0);
                match lines.last_mut() {
                    Some(last) if has_rows => last.push(byte),
                    _ => lines.push(vec![b'0', b' ', byte]),
                }
            }
            5 => {
                // A well-formed encoding comment after the data: dropped, never read.
                let (input, output) = (self.space_text(), self.space_text());
                lines.push(format!("# lut-rs v1: input={input} output={output}").into_bytes());
            }
            _ => {}
        }

        // 5. Terminators.
        let mode = self.cursor.pick(5);
        let mode_name = match mode {
            _ if mood == 0 => 0,
            0 | 1 => 0,
            2 => 1,
            3 => 2,
            _ => 3,
        };
        self.note(format_args!("terminators:{}", TERMINATORS[mode_name]));
        let dropped = self.cursor.pick(4) == 1 && !lines.is_empty();
        self.note(format_args!(
            "final_terminator:{}",
            if dropped { "dropped" } else { "kept" }
        ));

        let mut out: Vec<u8> = Vec::new();
        if bom {
            out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
        }
        let count = lines.len();
        for (index, line) in lines.into_iter().enumerate() {
            out.extend_from_slice(&line);
            if dropped && index + 1 == count {
                break;
            }
            let terminator = match mode_name {
                0 => 0,
                1 => match self.cursor.pick(6) {
                    0..=3 => 0,
                    4 => 1,
                    _ => 2,
                },
                2 => 1,
                _ => 2,
            };
            match terminator {
                0 => {
                    self.note(format_args!("terminator:lf"));
                    out.push(b'\n');
                }
                1 => {
                    self.note(format_args!("terminator:crlf"));
                    out.extend_from_slice(b"\r\n");
                }
                _ => {
                    self.note(format_args!("terminator:cr"));
                    out.push(b'\r');
                }
            }
        }
        out
    }
}

/// A `.cube`-shaped file for `bytes`, counting each choice taken into `counts`.
pub fn generate_counted(bytes: &[u8], counts: &mut BTreeMap<String, u64>) -> Vec<u8> {
    Gen {
        cursor: Cursor { bytes, pos: 0 },
        counts: Some(counts),
        mood: 0,
        size_1d: None,
        size_3d: None,
        used: [false; 9],
        encoding_drawn: false,
    }
    .run()
}

/// A `.cube`-shaped file for `bytes`.
pub fn generate(bytes: &[u8]) -> Vec<u8> {
    Gen {
        cursor: Cursor { bytes, pos: 0 },
        counts: None,
        mood: 0,
        size_1d: None,
        size_3d: None,
        used: [false; 9],
        encoding_drawn: false,
    }
    .run()
}

// ── The cube generator (SPEC-011) ───────────────────────────────────────────────────────────

/// Texts for comments and the title: what the writer must take and what it must refuse.
const TEXTS: [&str; 22] = [
    "",
    "plain",
    " lead",
    "trail ",
    "tab\there",
    "quote\"x",
    "lf\nx",
    "cr\rx",
    "hash # x",
    "caf\u{e9}",
    "ctl\u{1}\u{7f}x",
    "t # x",
    "crlf\r\nx",
    "  ",
    // The encoding marker (SPEC-012): a well-formed comment, another version, a tab-led and a
    // bare one are refused; the last two only mention `lut-rs` and are written as they are.
    " lut-rs v1: input=display/srgb/srgb output=log/arri-logc4",
    " lut-rs v2: input=unknown output=unknown",
    "\tlut-rs v",
    "lut-rs v1",
    " lut-rs is the writer of this file",
    "x lut-rs v1",
    // Other whitespace before the marker is not padding: written as it is.
    "\x0clut-rs v1",
    "\u{a0}lut-rs v1",
];

/// Extra keys: valid ones, the reader's near misses, and the ones it reads as something else.
const EXTRA_KEYS: [&str; 31] = [
    "FOO",
    "foo",
    "X_Y",
    "F\"OO",
    "FOO\u{7f}",
    "FOO-BAR",
    "NANA",
    "INFO",
    "",
    "FO O",
    "FO#O",
    "TITLE",
    "Title",
    "lut_3d_size",
    "DOMAIN_MIN",
    "LUT_IN_VIDEO_RANGE",
    "nan",
    "Inf",
    "INFINITY",
    "2FOO",
    "_FOO",
    "FO\u{d6}",
    "-X",
    ".X",
    "+X",
    "\u{d6}",
    // A disqualifying character together with non-ASCII text: the reason must stay
    // `NotUnknownKeyword`.
    "F#\u{d6}",
    "F\u{d6}#",
    "F\u{d6}\n",
    "F\u{d6}\r",
    "_\u{d6}",
];

/// Extra rests.
const EXTRA_RESTS: [&str; 13] = [
    "", "a b", "a  b", "a\tb", "x", "\"x\"", "a\u{1}b", " a", "a\t", "a#b", "a\nb", "\u{e9}",
    "a\rb",
];

/// Lower and upper domain bounds. Pairs that are not ordered fall back to the unit domain.
const DOMAIN_LO: [f32; 6] = [0.0, -0.0, -0.5, -1.0, 1e-7, -2e37];
const DOMAIN_HI: [f32; 7] = [1.0, 2.0, 0.5, 1e37, 2e-7, 3e37, 0.0];

/// The entries of `TEXTS`, `EXTRA_KEYS` and `EXTRA_RESTS` that the writer takes, and how many
/// leading domain bounds are fine: what a "clean" cube draws from.
const GOOD_TEXTS: [usize; 14] = [0, 1, 2, 3, 4, 8, 9, 10, 11, 13, 18, 19, 20, 21];
const GOOD_KEYS: usize = 8;
const GOOD_RESTS: usize = 7;
const GOOD_LO: usize = 5;
const GOOD_HI: usize = 5;

/// The edge values a table can hold.
const EDGE_VALUES: [f32; 8] = [0.0, -0.0, 1.0, 0.5, 1e-45, f32::MIN_POSITIVE, 1e37, -1e37];

/// Every choice the cube generator can take, as the names `generate_cube_counted` counts.
pub fn cube_choice_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut add = |name: String| names.push(name);
    for body in ["d1", "d3", "shaped"] {
        add(format!("body:{body}"));
    }
    for n in 2..=9 {
        add(format!("size_3d:{n}"));
    }
    for n in ["2", "3", "17", "64"] {
        add(format!("size_1d:{n}"));
    }
    add("value:too_large".to_string());
    add("value:none_too_large".to_string());
    for kind in ["unit", "uniform", "per_channel", "unordered_fallback"] {
        add(format!("domain:{kind}"));
    }
    add("domain:negative_zero".to_string());
    add("domain:too_large".to_string());
    for n in 0..=3 {
        add(format!("comments:{n}"));
        add(format!("extras:{n}"));
    }
    for kind in ["none", "some"] {
        add(format!("title:{kind}"));
    }
    for kind in ["both_unknown", "known"] {
        add(format!("encoding:{kind}"));
    }
    for space in all_spaces() {
        add(format!("encoding_space:{space}"));
    }
    for (i, _) in TEXTS.iter().enumerate() {
        add(format!("text:{i}"));
    }
    for len in 245..=260 {
        add(format!("text_len:{len}"));
    }
    for chars in 120..=130 {
        add(format!("text_len_multibyte:{chars}"));
    }
    for (i, _) in EXTRA_KEYS.iter().enumerate() {
        add(format!("extra_key:{i}"));
    }
    for (i, _) in EXTRA_RESTS.iter().enumerate() {
        add(format!("extra_rest:{i}"));
    }
    add("extra_rest:long".to_string());
    for dialect in ["adobe", "resolve"] {
        add(format!("cube_dialect:{dialect}"));
        add(format!("write_dialect:{dialect}"));
    }
    for flag in ["none", "input", "output", "both"] {
        add(format!("video:{flag}"));
    }
    for n in 0..=10 {
        add(format!("precision:fixed{n}"));
    }
    add("precision:roundtrip".to_string());
    names
}

struct CubeGen<'a, 'c> {
    cursor: Cursor<'a>,
    counts: Option<&'c mut BTreeMap<String, u64>>,
    /// A clean cube draws only what the writer takes, so about half the cubes are written and
    /// the other half reach the refusals.
    clean: bool,
}

impl CubeGen<'_, '_> {
    fn note(&mut self, name: fmt::Arguments<'_>) {
        if let Some(counts) = self.counts.as_deref_mut() {
            *counts.entry(name.to_string()).or_insert(0) += 1;
        }
    }

    fn pick(&mut self, n: usize) -> usize {
        self.cursor.pick(n)
    }

    /// A text of a menu entry or, one time in four, a run of `a` of 245 to 260 bytes.
    fn text(&mut self) -> String {
        if self.clean {
            let i = GOOD_TEXTS[self.pick(GOOD_TEXTS.len())];
            self.note(format_args!("text:{i}"));
            return TEXTS[i].to_string();
        }
        if self.pick(4) == 0 {
            if self.pick(2) == 0 {
                let len = 245 + self.pick(16);
                self.note(format_args!("text_len:{len}"));
                "a".repeat(len)
            } else {
                // Two-byte characters: 240 to 260 bytes, so the length in bytes and in
                // characters give different answers around the 250-byte limit.
                let chars = 120 + self.pick(11);
                self.note(format_args!("text_len_multibyte:{chars}"));
                "\u{e9}".repeat(chars)
            }
        } else {
            let i = self.pick(TEXTS.len());
            self.note(format_args!("text:{i}"));
            TEXTS[i].to_string()
        }
    }

    fn domain(&mut self) -> Domain {
        let kind = if self.clean {
            self.pick(5)
        } else {
            self.pick(8)
        };
        let unit_name = |s: &mut Self, name: &str| s.note(format_args!("domain:{name}"));
        match kind {
            0..=2 => {
                unit_name(self, "unit");
                Domain::UNIT
            }
            3 | 4 => {
                let (nlo, nhi) = if self.clean {
                    (GOOD_LO, GOOD_HI)
                } else {
                    (DOMAIN_LO.len(), DOMAIN_HI.len())
                };
                let (lo, hi) = (self.pick(nlo), self.pick(nhi));
                unit_name(self, "uniform");
                self.finish_domain([DOMAIN_LO[lo]; 3], [DOMAIN_HI[hi]; 3])
            }
            _ => {
                unit_name(self, "per_channel");
                let mut lo = [0.0_f32; 3];
                let mut hi = [1.0_f32; 3];
                for c in 0..3 {
                    lo[c] = DOMAIN_LO[self.pick(DOMAIN_LO.len())];
                    hi[c] = DOMAIN_HI[self.pick(DOMAIN_HI.len())];
                }
                self.finish_domain(lo, hi)
            }
        }
    }

    fn finish_domain(&mut self, lo: [f32; 3], hi: [f32; 3]) -> Domain {
        match Domain::new(lo, hi) {
            Ok(domain) => {
                if lo.iter().any(|v| v.to_bits() == (-0.0_f32).to_bits()) {
                    self.note(format_args!("domain:negative_zero"));
                }
                if lo.iter().chain(hi.iter()).any(|v| v.abs() > 1e37) {
                    self.note(format_args!("domain:too_large"));
                }
                domain
            }
            Err(_) => {
                self.note(format_args!("domain:unordered_fallback"));
                Domain::UNIT
            }
        }
    }

    /// The values of one table: raw bits from a xorshift seeded by the input (an exponent that
    /// would pass 1e37 is cleared), a few edge values, and, one cube in 64, one value above
    /// the reader's limit.
    fn table(&mut self, entries: usize, spoil: Option<usize>) -> Box<[[f32; 3]]> {
        let mut x = u32::from_le_bytes([
            self.cursor.next(),
            self.cursor.next(),
            self.cursor.next(),
            self.cursor.next(),
        ]) | 1;
        let mut out = Vec::with_capacity(entries);
        for _ in 0..entries {
            let mut entry = [0.0_f32; 3];
            for slot in &mut entry {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                let mut v = f32::from_bits(x);
                if x.is_multiple_of(11) {
                    v = EDGE_VALUES[(x >> 8) as usize % EDGE_VALUES.len()];
                } else if !v.is_finite() || v.abs() > 1e37 {
                    v = f32::from_bits(x & 0x807F_FFFF);
                }
                *slot = v;
            }
            out.push(entry);
        }
        if let Some(at) = spoil {
            let spoiled = [1.0000001e37_f32, 1e38, f32::MAX, -1.1e37];
            let channel = at % 3;
            let index = (at / 3) % entries.max(1);
            if let Some(entry) = out.get_mut(index) {
                entry[channel] = spoiled[at % spoiled.len()];
            }
        }
        out.into_boxed_slice()
    }

    fn run(&mut self) -> (Cube, WriteOptions) {
        self.clean = self.pick(2) == 0;
        let body_kind = self.pick(3);
        let spoil = if !self.clean && self.pick(32) == 31 {
            self.note(format_args!("value:too_large"));
            Some(usize::from(self.cursor.next()) * 7 + usize::from(self.cursor.next()))
        } else {
            self.note(format_args!("value:none_too_large"));
            None
        };
        let lut1 = |g: &mut Self, spoil: Option<usize>| -> Lut1d {
            let size = [2_u32, 3, 17, 64][g.pick(4)];
            g.note(format_args!("size_1d:{size}"));
            let domain = g.domain();
            let table = g.table(size as usize, spoil);
            Lut1d::from_table(size, domain, table).expect("generated 1D table is valid")
        };
        let lut3 = |g: &mut Self, spoil: Option<usize>| -> Lut3d {
            let size = 2 + g.pick(8) as u16;
            g.note(format_args!("size_3d:{size}"));
            let domain = g.domain();
            let table = g.table(usize::from(size).pow(3), spoil);
            Lut3d::from_table(size, domain, table).expect("generated 3D table is valid")
        };
        let body = match body_kind {
            0 => {
                self.note(format_args!("body:d1"));
                Body::D1(lut1(self, spoil))
            }
            1 => {
                self.note(format_args!("body:d3"));
                Body::D3(lut3(self, spoil))
            }
            _ => {
                self.note(format_args!("body:shaped"));
                let shaper = lut1(self, None);
                Body::Shaped {
                    shaper,
                    lut: lut3(self, spoil),
                }
            }
        };
        let mut cube = Cube::new(body);

        let comments = self.pick(4);
        self.note(format_args!("comments:{comments}"));
        for _ in 0..comments {
            let text = self.text();
            cube.comments.push(text);
        }
        if self.pick(2) == 1 {
            self.note(format_args!("title:some"));
            cube.title = Some(self.text());
        } else {
            self.note(format_args!("title:none"));
        }
        let extras = self.pick(4);
        self.note(format_args!("extras:{extras}"));
        for _ in 0..extras {
            let k = self.pick(if self.clean {
                GOOD_KEYS
            } else {
                EXTRA_KEYS.len()
            });
            self.note(format_args!("extra_key:{k}"));
            let rest = if !self.clean && self.pick(8) == 0 {
                self.note(format_args!("extra_rest:long"));
                "b".repeat(235 + self.pick(25))
            } else {
                let r = self.pick(if self.clean {
                    GOOD_RESTS
                } else {
                    EXTRA_RESTS.len()
                });
                self.note(format_args!("extra_rest:{r}"));
                EXTRA_RESTS[r].to_string()
            };
            cube.extra.push((EXTRA_KEYS[k].to_string(), rest));
        }

        // One time in four neither side is known (no encoding line); otherwise each side is
        // drawn from every form and token, `unknown` included.
        if self.pick(4) == 0 {
            self.note(format_args!("encoding:both_unknown"));
        } else {
            self.note(format_args!("encoding:known"));
            let spaces = all_spaces();
            let input = spaces[self.pick(spaces.len())];
            let output = spaces[self.pick(spaces.len())];
            self.note(format_args!("encoding_space:{input}"));
            self.note(format_args!("encoding_space:{output}"));
            cube.encoding = Encoding { input, output };
        }

        let flags = match if self.clean { 7 } else { self.pick(8) } {
            0 => (true, false, "input"),
            1 => (false, true, "output"),
            2 => (true, true, "both"),
            _ => (false, false, "none"),
        };
        self.note(format_args!("video:{}", flags.2));
        cube.video_range.input = flags.0;
        cube.video_range.output = flags.1;

        let dialects = [Dialect::Adobe, Dialect::Resolve];
        let names = ["adobe", "resolve"];
        let (c, mut w) = (self.pick(2), self.pick(2));
        if self.clean && matches!(cube.body, Body::Shaped { .. }) {
            w = 1;
        }
        self.note(format_args!("cube_dialect:{}", names[c]));
        self.note(format_args!("write_dialect:{}", names[w]));
        cube.dialect = if self.clean && matches!(cube.body, Body::Shaped { .. }) {
            Dialect::Resolve
        } else {
            dialects[c]
        };

        // 4 in 15 `RoundTrip`; the rest `Fixed(0)` to `Fixed(10)`, one more than is allowed.
        let precision = match self.pick(15) {
            0..=3 => {
                self.note(format_args!("precision:roundtrip"));
                Precision::RoundTrip
            }
            n => {
                let decimals = u8::try_from(n - 4).unwrap_or(0);
                let decimals = if self.clean {
                    decimals.min(9)
                } else {
                    decimals
                };
                self.note(format_args!("precision:fixed{decimals}"));
                Precision::Fixed(decimals)
            }
        };
        (
            cube,
            WriteOptions {
                dialect: dialects[w],
                precision,
            },
        )
    }
}

/// A cube and write options for `bytes`, counting each choice taken into `counts`. A short
/// slice gives a small, plain cube: choices past the end are 0.
pub fn generate_cube_counted(
    bytes: &[u8],
    counts: &mut BTreeMap<String, u64>,
) -> (Cube, WriteOptions) {
    CubeGen {
        cursor: Cursor { bytes, pos: 0 },
        counts: Some(counts),
        clean: true,
    }
    .run()
}

/// A cube and write options for `bytes`.
pub fn generate_cube(bytes: &[u8]) -> (Cube, WriteOptions) {
    CubeGen {
        cursor: Cursor { bytes, pos: 0 },
        counts: None,
        clean: true,
    }
    .run()
}
