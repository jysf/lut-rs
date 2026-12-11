---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-008
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-002
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-003, DEC-004, DEC-005, DEC-009, DEC-010, DEC-011, DEC-012]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, oracles-shown-red, public-friendly-content]
  related_specs: [SPEC-005, SPEC-007, SPEC-009, SPEC-010, SPEC-011, SPEC-012]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-007]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-002's <capability>". Optional; null is acceptable.
value_link: "the public `parse` and `Cube`: Adobe .cube files in both modes become validated tables, with every Adobe row of the reader table checked against the corpus manifest"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 40000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "orchestrator session (design, handoff, build prompt), main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-028
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 30304851
      estimated_usd: 6.54
      duration_minutes: 49
      recorded_at: 2026-12-04
      notes: "First build turn, re-summed by the orchestrator from the complete build subagent transcript (106 messages, each message.id counted once at its largest output), replacing the 24,571,092 floor. Rework 1 is the next session. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-acb82c0b86253680b (each message.id once): input 216, output 166,543, cache write 5m 775,119 / 1h 0, cache read 29,362,973."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 5635748
      estimated_usd: 0.76
      duration_minutes: 3
      recorded_at: 2026-12-04
      notes: "Rework 1 after verify round 1 (14 messages in this turn, split at the SendMessage resume, from the complete builder transcript), replacing the 2,388,774 floor the builder reported. Tests only. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-acb82c0b86253680b (each message.id once): input 32, output 14,853, cache write 5m 21,334 / 1h 0, cache read 5,599,529."
    - cycle: verify
      handoff: HANDOFF-029
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 12681206
      estimated_usd: 6.32
      duration_minutes: 18
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (67 messages, each message.id counted once at its largest output), replacing the 10,997,622 floor. Verdict punch list at 2dc83ec: 4 missing tests; 156 mutants, 139 killed, 4 punch-listed, 13 accepted residue. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-ad8948b9715fa9a46 (each message.id once): input 176, output 72,473, cache write 5m 483,527 / 1h 0, cache read 12,125,030."
    - cycle: verify
      handoff: HANDOFF-030
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 2657901
      estimated_usd: 1.42
      duration_minutes: 5
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (26 messages, each message.id counted once at its largest output), replacing the 2,278,670 floor. Verdict approved at f598611; X3c and X4 (test-side only) accepted residue. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a76c5daf8ba0d399b (each message.id once): input 52, output 23,496, cache write 5m 88,588 / 1h 0, cache read 2,545,765."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 51279706
    estimated_usd: 15.04
    session_count: 6
shipped_at: 2026-12-04
---


# SPEC-008: Adobe parser: 1D and 3D bodies, keywords, strict and lenient rows, `Cube` construction, corpus manifest check (needs the reader core)

## Context

SPEC-007 shipped the reader core in `src/parse/`: the line scanner, the number grammar, the keyword set and case rule, the size limits, and the rule table in `diag.rs` that is the only place that knows lenient from strict. Nothing yet turns a file into a table. This spec adds the public `parse`, the `Cube` and `Body` types, and the file-level rules of the Adobe dialect: keywords and their values, `TITLE` quoting, comments, unknown keywords, repeated keywords, keywords after data, the domain, and the row count. It ends by running every tier-1 corpus file through `parse` in both modes and comparing the result with the manifest's lenient and strict columns.

STAGE-002 splits the brief's LUT-001 into SPEC-007 (reader core) and this spec. SPEC-009 adds the Resolve dialect on top: dialect detection, `*_INPUT_RANGE`, the shaper, the video-range flags and the `dialect` field. Until it lands, this parser refuses a Resolve keyword or a file with both size keywords with a dedicated error (`Unsupported`, below) instead of guessing.

Decided 2026-12-04 (`guidance/questions.yaml`, `corpus-brief-vs-dec005-rows`): DEC-005 wins over the brief on keyword case and on a `DOMAIN_*`/`*_INPUT_RANGE` mix, and the 250-byte line limit does not count the terminator. The brief's table follows. This spec drops the `OPEN:` prefix from the two manifest notes that recorded the question.

**Unverified sources.** The Adobe facts this spec relies on (keywords on their own lines before the data, `TITLE` as quoted text, the `DOMAIN_*` defaults and order, the size ranges, red-fastest order) come from the brief's "Facts from the specification", which rests on provenance row P-01 (the Adobe *Cube LUT Specification* 1.0). That row is still unverified (`provenance-adobe-cube-spec-unread`). The behaviour below is what DEC-005 and the brief decide; if a reading of the Adobe text later contradicts a fact, the fix is a decision change, not a silent parser change.

## Goal

`parse(src, &opts)` turns the bytes of an Adobe `.cube` file into a `Parsed { cube, warnings }` whose `Cube` holds the title, header comments, unknown keywords and a validated `Body` (`D1` or `D3`), or returns the first error with its line and column. Every Adobe row of the brief's reader table, every DEC-005 extra and every tier-1 corpus file gives the manifest's lenient and strict outcome, with the exact error or warning pinned per file.

## Verified at design time (AGENTS.md section 12 probe)

Probed on 2026-12-04 against `origin/main` at `db19727` by running the existing scanner, `check_keyword` and `parse_number` over every tier-1 file in both modes (a throwaway test, not committed):

- The line-level outcomes in the pinned table below (`bom`, `crlf`, `lone_cr`, `non_ascii`, `comment_*`, `blank_lines`, `long_line`, `keyword_case`, `number_trailing_dot`, `number_plus_sign`, `number_hex`, `number_too_large`) are what the current scanner and grammar produce, line and column included.
- **`number_nan.cube` and `number_inf.cube` produce no error from the reader core.** Their row starts with a letter, so the scanner classes the line `Keyword`, and nothing in SPEC-007 parses it as a number. A file-level parser that treats every letter-first line as a keyword would report these files for the wrong reason (lenient: an ignored keyword after data and then a short row count; strict: `Strict(KeywordAfterData)`), and the manifest's coarse `error`/`error` columns would still pass. The "data rows spelled as words" rule below exists for this; the pinned table fixes the right error.

## Inputs

- **Files to read:** `decisions/DEC-004-public-data-model.md` (`Cube`, `Body`, private-field tables), `decisions/DEC-005-reader-dialects-grammar-limits.md` (every reader rule), `decisions/DEC-003-safety-and-lint-policy.md`, `decisions/DEC-009-oracles-provenance-corpus.md`, `decisions/DEC-012-ci-gates-and-wasm-test-strategy.md`, `docs/brief/lut-rs-technical-brief.md` ("Facts from the specification", "Reader behaviour", "API sketch"), `docs/api-contract.md`, `docs/data-model.md`, `src/parse/*` (all of it: this spec builds on every file), `src/model/*` and `src/error.rs`, `tests/corpus/README.md`, `tests/corpus/tier1/MANIFEST.tsv`, `tests/corpus.rs` (the generator, `parse_manifest`, the check-function pattern and the red cases), `tests/parse_core.rs`.
- **Related code paths:** `src/lib.rs`, `src/parse/`, `src/model/`.

## Outputs

- **Files created:**
  - `src/model/cube.rs`: `Cube`, `Body` (DEC-004's affected scope already names this file).
  - `src/parse/reader.rs`: the file-level parser and `Parsed`.
  - `tests/parse.rs`: behaviour tests over small literal inputs (runs on the host, MSRV and wasmtime; no file reads).
- **Files modified:**
  - `src/parse/lines.rs`: a streaming scanner (`LineScanner`, below); `scan_lines` becomes a thin collector over it so SPEC-007's line tests keep running unchanged.
  - `src/parse/diag.rs`: new rule-table rows, warning kinds and error kinds (below).
  - `src/parse/limits.rs`: the size functions also return the size; the 10-digit token cap is removed (carried item).
  - `src/parse/mod.rs`, `src/model/mod.rs`, `src/lib.rs`: wiring, re-exports, the crate-level status paragraph.
  - `tests/corpus.rs`: the manifest comparison, the pinned outcomes, the value checks, their red cases.
  - `tests/parse_core.rs`: the never-panic loop also drives `parse`; `WARNING_KINDS` and the `Display` test cover the new kinds.
  - `tests/corpus/tier1/MANIFEST.tsv`: the two `OPEN:` notes (exact text below). Nothing else in the manifest changes.
  - `tests/corpus/README.md`: "Nothing here is read by the crate yet" and the `OPEN:` sentence.
  - `docs/api-contract.md`, `docs/data-model.md`.
- **Public surface (new):**
  - `pub fn parse(src: &[u8], opts: &ParseOptions) -> Result<Parsed, ParseError>`.
  - `Parsed { pub cube: Cube, pub warnings: Vec<Warning> }`, `#[non_exhaustive]`, `Clone, Debug, PartialEq`. Warnings are in the order first seen, one per kind (the existing `Sink`).
  - `Cube { pub title: Option<String>, pub comments: Vec<String>, pub body: Body, pub extra: Vec<(String, String)> }`, `#[non_exhaustive]`, `Clone, Debug, PartialEq`, plus `Cube::new(body: Body) -> Cube` (no title, no comments, no extra). Fields are public because no invariant crosses them (DEC-004: metadata); `#[non_exhaustive]` lets SPEC-009 (`dialect`, `video_range`) and SPEC-012 (`encoding`) add fields without a breaking change, and `Cube::new` is how a caller outside the crate builds one (for the writer, SPEC-011).
  - `Body { D1(Lut1d), D3(Lut3d) }`, `Clone, Debug, PartialEq`. **Not** `#[non_exhaustive]`: DEC-004 makes the body an exhaustive fact of the format so that a downstream `match` is checked by the compiler. SPEC-009 adds `Shaped { shaper: Lut1d, lut: Lut3d }` in the same change as the parser that produces it (AGENTS.md "ship the reader with the field"); the crate is unreleased (`0.0.0`), so the added variant breaks nobody.
  - `Cube`, `Body` and `Parsed` are `Send + Sync` (compile-time assertion).
  - `WarningKind` gains `UnknownKeyword`, `UnquotedTitle`, `TitleTrailingText`, `KeywordAfterData`.
  - `ParseErrorKind` gains `RepeatedKeyword`, `RowCount { expected: usize, found: usize }`, `BadDomain { reason: DomainError }`, `MissingSize`, `ValueCount { expected: usize, found: usize }`, `Unsupported`. `Unsupported` exists only until SPEC-009 reads the Resolve keywords; SPEC-009 removes it. Display text for each is one plain line (SPEC-010 owns the final wording).
- **Crate-internal (new):** `LineScanner` and its `next_line` and `end` methods; the `Rule` rows below; the reader's private state.
- **Options:** none new. `ParseOptions` is unchanged (`strict` default `false`, `max_3d_size` default 65, `max_1d_size` default 65 536).
- **No new dependencies, no `unsafe`, no panics.**

## Behaviour

### Where each token ends, and which layer owns each rule

Every rule below names the layer that decides it. A rule decided in two places fails the verifier's mutation check, so a layer that is not the owner never re-checks it.

| Unit | Starts | Ends | Owner |
|---|---|---|---|
| line | after the previous terminator (after a BOM on line 1) | before LF, CRLF or a lone CR, or at the end of input | `lines.rs` |
| line class | first byte after leading spaces and tabs | (one byte) | `lines.rs` |
| keyword token | first byte of a `Keyword` line's content | before the first space or tab, or at the end of the content | `lines.rs` (`Tokens`); its meaning: `keyword.rs` |
| value token (size, domain, row) | after spaces and tabs | before the next space or tab, or at the end of the content; a trailing comment is already gone | `lines.rs` (`Tokens`); its meaning: `number.rs`, `limits.rs` |
| `TITLE` rest | first byte after the spaces and tabs that follow the `TITLE` token | end of the content (the scanner trims trailing spaces and tabs and strips no `#` on a `TITLE` line) | `lines.rs` hands it over; `reader.rs` decides quoting |
| quoted title | the rest's first byte, which is `"` (0x22) | the next `"` byte; there are no escapes | `reader.rs` |
| text after the closing quote | first byte after the closing quote that is not a space or tab | end of the content | `reader.rs` |
| comment text | the byte after the `#` | end of the line, terminator excluded; trailing spaces and tabs are kept | `lines.rs` (shape and text checks); `reader.rs` (keep or drop) |
| unknown keyword | key: the keyword token, as spelled | rest: the content after the key with leading spaces and tabs removed (inner spacing kept) | `reader.rs` |
| header | line 1 | before the first data row | `reader.rs` |
| data row | a `Data` line, or a `Keyword` line whose first token is a number spelled as a word (below) | end of the content | `reader.rs`; numbers: `number.rs` |
| every lenient-versus-strict outcome | | | `diag.rs` (`outcome`), only |

### The streaming scanner

`scan_lines` collects every line into a `Vec<Line>` (about 40 bytes per line on a 64-bit target) before anything else runs. Behind a public `parse`, a file of 100 million newline bytes would need about 4 GB for the vector alone, so the parser must not use it. `lines.rs` gains `LineScanner<'a>` with `fn new(src: &'a [u8], strict: bool) -> Self`, `fn next_line(&mut self, sink: &mut Sink) -> Option<Result<Line<'a>, ParseError>>` and `fn end(&self) -> (u32, u32)`. It applies exactly the SPEC-007 rules, one line per call: the BOM rule on the first call, then `scan_line` per line. After it yields an error it yields `None`. `end()` is the position just past the last byte of the input (below). `scan_lines` stays, rewritten as a loop over `LineScanner`, and SPEC-007's tests in `lines.rs` and `tests/parse_core.rs` pass unchanged: that is the regression check for the refactor. `next_line` is not an `Iterator` because the parser also records warnings into the same `Sink` while it walks the lines.

**End-of-input position.** If the input is empty, is only a BOM, or ends with a terminator: line = number of lines + 1, column 1. Otherwise: the last line's number, column = its length (terminator excluded, after a BOM on line 1) + 1. Examples: empty input `(1, 1)`; `"TITLE \"x\"\n"` `(2, 1)`; `"TITLE \"x\""` `(1, 10)`.

### Order of errors

The parser walks the input once, line by line. For each line the scanner's rules run first (SPEC-007), then this spec's rules for that line, left to right along the line. The first error found ends the parse. So the error reported is the first in file order, with two exceptions that can only be decided later:

1. **The domain** is checked when the header ends: at the first data row, or at the end of input if there is none. Its position is still the offending token on the `DOMAIN_*` line (below).
2. **The row count** is checked at the end of input. Any other error anywhere in the file is reported instead.

At the end of the header the checks run in this order: a size keyword was seen (else `MissingSize`), then the domain. At the end of input: the header-end checks if the header never ended, then the row count.

### Line by line

**Comment lines.** Before the first data row a comment line's text (the bytes after the `#`, verbatim, trailing spaces kept) is appended to `cube.comments`, converted with `core::str::from_utf8` (the scanner has already refused invalid UTF-8). After the first data row it is dropped. A trailing comment stripped by the scanner is never stored. An indented comment's text starts after its `#` like any other.

**Blank lines.** Nothing beyond the scanner's rule.

**Data rows spelled as words.** A `Keyword` line whose first token is `nan`, `inf` or `infinity` in any ASCII case is a data row: the token goes to `parse_number`, which rejects it with `BadNumber { BadCharacter }` at its first byte. These are the non-numeric spellings that `str::parse::<f32>` accepts (SPEC-007's probe), and OCIO reads them as numbers, so a real file that holds one means a broken row, not a keyword. Any other letter-first token is a keyword.

**Keyword lines in the header.** In this order:

1. `check_keyword` (the case rule: lenient `KeywordCase`, strict `Strict(KeywordCase)`, at the keyword token).
2. Unknown keyword (`check_keyword` returned `None`): `Rule::UnknownKeyword` at the key's column. Lenient: warn `UnknownKeyword` and push `(key, rest)` onto `cube.extra` in file order; every unknown keyword is kept, repeats included, but the warning is reported once per input. Strict: `Strict(UnknownKeyword)`. The repeat rule does not apply to unknown keywords. Key and rest are ASCII (the scanner refuses other bytes on a keyword line), so `from_utf8` cannot fail; map an impossible failure to `NonAscii` at the key, never `unwrap`.
3. Resolve keyword (`LUT_1D_INPUT_RANGE`, `LUT_3D_INPUT_RANGE`, `LUT_IN_VIDEO_RANGE`, `LUT_OUT_VIDEO_RANGE`): `Unsupported` at the keyword token, both modes.
4. Repeat: a known keyword seen before in the header, in any case (`LUT_3D_SIZE` then `lut_3d_size` is a repeat), is `Rule::RepeatedKeyword` at the second keyword token: an error in both modes. Same value or not makes no difference.
5. Second size keyword: `LUT_1D_SIZE` when `LUT_3D_SIZE` was seen, or the reverse, is `Unsupported` at the keyword token (by DEC-005's detection rule it is a Resolve file with a shaper; SPEC-009 reads it).
6. Values, left to right, then the count (below).

**Values and value counts.** `LUT_3D_SIZE` and `LUT_1D_SIZE` take one value, `DOMAIN_MIN` and `DOMAIN_MAX` three, a data row three. Tokens up to the expected count are converted left to right, and the first bad one is the error. Then, if more tokens follow, `ValueCount { expected, found }` at the first token past the expected count, where `found` is the number of value tokens on the line. If fewer, `ValueCount { expected, found }` at the column just past the end of the content (`line.column + content.len()`). So `0 nan` reports the `nan`, `0 0 0 nan` reports `ValueCount { 3, 4 }` at the fourth token, `0 0` reports `ValueCount { 3, 2 }` at column 4, and a bare `LUT_3D_SIZE` reports `ValueCount { 1, 0 }` at column 12.

- Size values go to `declared_3d_rows` / `declared_1d_rows` (plain digits; `2.0` and `+2` are `BadNumber`).
- Domain and row values go to `parse_number` (the `+` and trailing-dot rules apply).

**`TITLE`.** The rest is defined in the table above. Cases, in order:

| Rest | `cube.title` | Rule (column) |
|---|---|---|
| `"text"` | `text` (verbatim between the quotes; spaces, tabs and `#` kept) | none |
| `"text"` then more (`"a" b`, `"a" # c`) | `text` | `Rule::TitleTrailingText` at the first non-space, non-tab byte after the closing quote; lenient warns `TitleTrailingText` and drops the extra text, strict `Strict(TitleTrailingText)` |
| `""` | `""` | none |
| `"text` (no closing quote) | `text` (everything after the opening quote) | `Rule::UnquotedTitle` at the opening quote |
| `My look` (does not start with `"`) | `My look` (the rest verbatim, inner quotes included) | `Rule::UnquotedTitle` at the rest's first byte |
| empty (a bare `TITLE`) | `""` | `Rule::UnquotedTitle` just past the end of the content |

`UnquotedTitle`: lenient warns `UnquotedTitle`, strict `Strict(UnquotedTitle)`. Only the ASCII `"` is a quote; `'` and curly quotes are ordinary text (a curly quote is valid non-ASCII, already warned by the scanner, and the title is then unquoted). The title text was checked by the scanner; slicing at ASCII quote bytes keeps it valid UTF-8, so `from_utf8` cannot fail (map an impossible failure to `InvalidUtf8` at the rest, never `unwrap`). `TITLE"x"` is not a `TITLE` line at all: its first token is `TITLE"x"`, an unknown keyword (SPEC-007's whole-token rule).

**Data rows.** The first data row ends the header. Before it is converted: a size keyword must have been seen (else `MissingSize` at the row's first token, both modes), and the domain is checked. Then the row's three values are converted. Rows up to the declared count are stored; rows past it are converted (so a bad number in an extra row is still that `BadNumber`) but not stored, only counted. Do not reserve the declared count up front: reserve `min(declared rows, remaining input bytes / 6 + 1)` (a row takes at least 6 bytes with its terminator, 5 without), so a 20-byte file that declares 65 cannot make the parser allocate 3.3 MB, and a real file still gets exactly one allocation.

**Keyword lines after the first data row.** `Rule::KeywordAfterData` at the keyword token, for any keyword: known, unknown, Resolve or `TITLE`. Lenient warns `KeywordAfterData` and ignores the whole line: no case rule, no repeat rule, no value conversion, nothing stored, nothing applied (a `DOMAIN_MAX` after data does not change the domain). Strict: `Strict(KeywordAfterData)`. A number spelled as a word is a data row here too.

### The domain

`DOMAIN_MIN` defaults to `0 0 0` and `DOMAIN_MAX` to `1 1 1`, each per channel, for 1D and 3D bodies alike. When the header ends the parser calls `Domain::new(min, max)`. An `Inverted { channel }` error (equal bounds included) becomes `Rule::DomainInverted { channel }`, an error in both modes with kind `BadDomain { reason: DomainError::Inverted { channel } }`, positioned at that channel's value token on whichever of the `DOMAIN_MIN` and `DOMAIN_MAX` lines came later in the file (the only one, if one was given). `NonFinite` and `SpanNotFinite` cannot happen (the grammar caps every magnitude at 1e37, so every bound and every span is finite); map them to `BadDomain` with their own reason at the same position, without a test (accepted residue). A domain is never checked line by line, because `DOMAIN_MIN 2 2 2` followed by `DOMAIN_MAX 3 3 3` is valid although the first line alone is inverted against the default.

### The row count and the table

At the end of input, after the header-end checks if they have not run: if the number of data rows differs from the declared count (`size` for 1D, `size^3` for 3D), `Rule::RowCount { expected, found }`, an error in both modes. `found` is every data row in the file. Position: too many, the first token of the first extra row; too few (including none), the size keyword's value token. No partial table is returned.

Then `Lut1d::from_table` or `Lut3d::from_table` with the size, the domain and the rows. Every condition those constructors check has been checked already (range, length, finite values), so their errors cannot happen; map `TableError::Size` to `SizeOutOfRange`, `Length` to `RowCount`, `NonFinite` to `BadNumber { TooLarge }`, all at the size value token, without a test (accepted residue).

### Carried from SPEC-007

- **`TITLE`:** quoting, text after the closing quote and the unquoted case, as above.
- **Size tokens longer than 10 digits:** relaxed. `checked_size` drops the `MAX_SIZE_DIGITS` cap: the value decides, as for every other number (`007` is accepted by the grammar, so `00000000017` is 17). The saturating fold already keeps any length from overflowing, so a 40-digit token is still `SizeOutOfRange` with the saturated value, and 40 zeros is still `SizeOutOfRange { size: 0 }`. `refusals_3d` in `limits.rs` changes accordingly (`00000000017` now gives `Ok(4913)`).
- **The `TooLarge` row-count and byte-cost branch** stays unreachable for sizes up to 256 and untested (accepted residue S07).
- **A `TITLE` line over 250 bytes** gets a test (T32): lenient warns `LineTooLong` and keeps the whole title; strict `LineTooLong { len }`.
- **`limits.rs` returns the size too:** `declared_3d_rows` and `declared_1d_rows` return `(u32, usize)` (size, rows), so the parser does not parse the token twice.

### Rule table (additions to `diag.rs`)

| Rule | Lenient | Strict |
|---|---|---|
| `UnknownKeyword` | warn `UnknownKeyword` (kept in `extra`) | `Strict(UnknownKeyword)` |
| `UnquotedTitle` | warn `UnquotedTitle` | `Strict(UnquotedTitle)` |
| `TitleTrailingText` | warn `TitleTrailingText` (text dropped) | `Strict(TitleTrailingText)` |
| `KeywordAfterData` | warn `KeywordAfterData` (line ignored) | `Strict(KeywordAfterData)` |
| `RepeatedKeyword` | `RepeatedKeyword` | `RepeatedKeyword` |
| `RowCount { expected, found }` | `RowCount { expected, found }` | `RowCount { expected, found }` |
| `DomainInverted { channel }` | `BadDomain { Inverted { channel } }` | same |

`MissingSize`, `ValueCount`, `Unsupported` and `BadNumber` are structural errors with no row in the brief's table and no mode difference; they are returned directly, like SPEC-007's scanner `BadNumber` for an unclassifiable line.

### Nearest wrong behaviour, per rule

For each rule, the wrong implementations a test must tell apart from the right one. Each is a mutant the builder runs before opening the PR and the verifier lists in round 1.

- **Data rows spelled as words:** every letter-first line treated as a keyword (`number_nan` then fails for the wrong reason); the match made case-sensitive (`NaN`, `INF`); prefix match (`info 1 2 3` becomes a data row); only after data, not in the header.
- **Unknown keyword:** key upper-cased; rest keeps its leading spaces; inner spacing collapsed; a second unknown keyword dropped; the warning reported once per keyword instead of once per input; the repeat rule applied to unknown keywords; strict accepts.
- **Resolve keywords and the second size keyword:** kept as unknown keywords in lenient mode; the second size keyword reported as `RepeatedKeyword`; a Resolve keyword after data reported as `Unsupported` instead of `KeywordAfterData`.
- **Repeated keyword:** compared case-sensitively; reported at the first occurrence; a repeat with the same value allowed; `TITLE` exempt.
- **Order on a keyword line:** repeat checked before case; values converted before the repeat check (a repeated `LUT_3D_SIZE 999` reporting `SizeOutOfRange`).
- **`TITLE`:** closing quote taken as the last `"` instead of the next; interior trimmed; `TITLE ""` giving `None`; bare `TITLE` giving `None` or an error; the trailing-text column at the closing quote; trailing text kept in the title; an unterminated title keeping its opening quote; `'` accepted as a quote; the rest starting at a fixed offset instead of after the spaces and tabs (a tab between `TITLE` and the value).
- **Comments:** the header/data boundary off by one (the comment just before the first row dropped, or the one just after kept); the `#` kept in the text; the leading space stripped; trailing spaces stripped; a trailing comment stored; an indented comment's text including the indentation.
- **Value counts:** the error at the keyword or the line start; `found` capped at `expected + 1`; the count checked before the values (so `0 nan 0 0` reports `ValueCount` instead of the `nan`); a size token parsed by the number grammar (`2.0` accepted).
- **Domain:** checked as each line arrives (rejecting `DOMAIN_MIN 2 2 2` then `DOMAIN_MAX 3 3 3`); always positioned on the `DOMAIN_MAX` line, or always on `DOMAIN_MIN`; channel off by one; wrong defaults; a `DOMAIN_*` line after data applied; the domain ignored for a 1D body; equal bounds accepted.
- **Missing size:** a data row before the size keyword treated as a keyword-after-data case or accepted; the end-of-input position off by one (a file that ends with a terminator versus one that does not).
- **Row count:** expected taken as `size` for a 3D body; too-many reported at the end of input or at the last row instead of the first extra row; too-few reported at the end of input instead of the size token; `found` counting only stored rows; a row-count error reported ahead of a later `BadNumber` in an extra row; extra rows stored; the declared count reserved up front (code review: the `reserve` call).
- **Keyword after data:** applied (the domain changes); the case rule still checked on the ignored line; only known keywords covered; reported per line instead of once.
- **Streaming:** the whole input scanned before any file-level rule (a strict CRLF on line 9 reported ahead of a repeated keyword on line 2); the scanner continuing after an error.
- **Size tokens:** the 10-digit cap kept; leading zeros counted against the value.

## Acceptance Criteria

- [ ] `parse` exists with the signature above; `Parsed`, `Cube`, `Body` have the derives, attributes and `Send + Sync` assertion above; `Cube::new(body)` gives no title, no comments, no extra.
- [ ] Every tier-1 file gives its pinned outcome (below) in both modes, exact kind, line and column for an error and exact warnings (kind, line, column, in order) for a success; every pinned outcome agrees with the manifest's `lenient` and `strict` columns; the three Resolve files are refused with `Unsupported` at the pinned position and listed by name as SPEC-009's.
- [ ] Parsed tables are exact: the synthetic files re-render byte for byte through the generator's `row_text`; the number files hold the pinned bits; tier-2 and tier-3 files parse with the pinned size, title, comments and first and last entries.
- [ ] Every rule in "Line by line", "The domain" and "The row count" has a literal test in `tests/parse.rs` in both modes with exact kind, line and column; every item in "Nearest wrong behaviour" is killed by at least one test, except the one marked "code review", which the verifier checks by reading the code.
- [ ] Each new rule-table row is mutated once and seen to fail its tests; the manifest comparison is shown red.
- [ ] The parser holds no vector of lines; `scan_lines` is a collector over `LineScanner` and SPEC-007's tests pass unchanged.
- [ ] No input makes `parse` panic (the SPEC-007 byte loop, through `parse`, in both modes).
- [ ] The two manifest notes read exactly as below; `tests/corpus.rs` and every other manifest cell are unchanged by that edit; `cargo test --test corpus` passes.
- [ ] `cargo test --locked` passes on the host, on MSRV 1.90 and under wasmtime (`tests/parse.rs` runs there; `tests/corpus.rs` stays host-only); `just gates` and `just validate` pass; `docs/api-contract.md` and `docs/data-model.md` describe what landed.

## Failing Tests

Written before build and watched failing first. Test names are the contract.

### `tests/corpus.rs` (host and MSRV; reads files)

- **`parse_matches_manifest`**: a check function `check_parse(root) -> Vec<String>` (same pattern as the other checks) parses every tier-1 file named in the manifest in both modes and reports a file whose class differs from its column. Class: `accept` is `Ok` with no warnings, `accept+warn` is `Ok` with at least one warning, `error` is `Err`. Files in `PENDING_SPEC_009` (`shaper_3d.cube`, `input_range_only.cube`, `domain_and_range.cube`) must instead give `Err` with kind `Unsupported` in both modes; the list must name exactly those three and each must be in the manifest. Control: the committed corpus is clean.
- **`parse_matches_manifest_red`**: on a corpus copy, (a) `keyword_repeated.cube`'s lenient cell flipped to `accept` and (b) the missing eighth row appended to `rows_short.cube` each produce exactly one failure naming that file.
- **`parse_matches_pinned_outcomes`**: the table below, asserted exactly. A second assertion checks that every tier-1 manifest file has a pinned entry and that each pinned entry's class equals the manifest's column, so the pinned table cannot drift from the manifest.
- **`parsed_tables_are_exact`**: for the nine synthetic files, the parsed table, rendered one entry per line with the generator's `row_text`, equals the file's data lines; `identity_2`, `identity_17`, `identity_33` equal `Lut3d::identity(n)` and the two 1D identities `Lut1d::identity(n)`; the entries in the next list hold the exact bits (`to_bits`).
  - `number_negative_zero` entry 1 red `0x8000_0000`; `number_leading_zeros` entry 1 red `7.0`; `number_leading_dot` entry 1 red `0.5`; `number_1e37` entry 1 red `1e37_f32`; lenient `number_trailing_dot` and `number_plus_sign` entry 1 red `1.0`.
  - `out_of_range`: entries 0, 1, 4, 7 are `[-0.25, 0, 0]`, `[1.75, 0, 0]`, `[0, 0, 12.5]`, `[1, 1, -3]`.
  - `domain_only`: domain `lo [-0.5; 3]`, `hi [1.5; 3]`; every other accepted file: `Domain::UNIT`.
  - `keyword_after_data` (lenient): domain `Domain::UNIT` (the ignored `DOMAIN_MAX` changed nothing).
  - `comments`: `comments == [" header comment"]`; `long_line`: one comment of 250 bytes (the 251-byte line minus its `#`); `comment_indented` and `comment_indented_tab` (lenient): `[" indented comment"]`; `comment_non_ascii` (lenient): `[" café"]`.
  - `title_quoted`: `title == Some("My look")`; `title_unquoted` (lenient): `Some("My look")`; `keyword_unknown` (lenient): `extra == [("FOO_BAR", "1 2 3")]`.
- **`other_tiers_parse`**: in both modes, `tier3/green_to_white.cube` is `D3` size 32 with title `greensacpe.jpg` and comments `["Created by: Adobe Photoshop Export Color Lookup Plugin", "LUT size", "data domain", "LUT data points"]`, lenient no warnings, strict exactly `[BlankLine at (3, 1)]`; `tier3/gyroflow_legal_to_full.cube` is `D1` size 4096, lenient no warnings, strict `[BlankLine at (2, 1)]`; the four tier-2 files other than `resolve_shaper_3d_17.cube` parse with no warnings in both modes (`iridas_*` and `resolve_3d_*` as `D3` size 17, `resolve_1d_*` as `D1` size 17); `resolve_shaper_3d_17.cube` is `Unsupported` at `(2, 1)` (SPEC-009's). For each parsed file the first and last entries equal the first and last data lines' tokens converted with `str::parse::<f32>` (plain decimals, where the standard parser and the grammar agree).

**Pinned outcomes** (L = lenient, S = strict; `ok` = `Ok` with no warnings; `ok [kind (line, column)]` = `Ok` with exactly those warnings; otherwise the error kind at (line, column)):

| File | L | S |
|---|---|---|
| the nine synthetic files, `domain_only`, `comments`, `whitespace_padding`, `title_quoted`, `long_line_250`, `no_trailing_newline`, `out_of_range`, `number_1e37`, `number_leading_zeros`, `number_negative_zero`, `number_leading_dot` | ok | ok |
| `blank_lines` | ok | ok [BlankLine (2, 1)] |
| `domain_and_range` | Unsupported (4, 1) | Unsupported (4, 1) |
| `input_range_only` | Unsupported (2, 1) | Unsupported (2, 1) |
| `shaper_3d` | Unsupported (2, 1) | Unsupported (2, 1) |
| `domain_min_ge_max` | BadDomain Inverted ch 1 (3, 14) | same |
| `domain_min_eq_max` | BadDomain Inverted ch 2 (3, 16) | same |
| `size_257` | SizeOutOfRange {257, 2, 256} (1, 13) | same |
| `size_huge` | SizeOutOfRange {4000000000, 2, 256} (1, 13) | same |
| `size_1` | SizeOutOfRange {1, 2, 256} (1, 13) | same |
| `size_1d_65537` | SizeOutOfRange {65537, 2, 65536} (1, 13) | same |
| `comment_indented`, `comment_indented_tab` | ok [IndentedComment (1, 1)] | Strict(IndentedComment) (1, 1) |
| `comment_trailing` | ok [TrailingComment (3, 7)] | Strict(TrailingComment) (3, 7) |
| `keyword_repeated` | RepeatedKeyword (2, 1) | same |
| `keyword_unknown` | ok [UnknownKeyword (2, 1)] | Strict(UnknownKeyword) (2, 1) |
| `title_unquoted` | ok [UnquotedTitle (1, 7)] | Strict(UnquotedTitle) (1, 7) |
| `crlf` | ok [Crlf (1, 14)] | Strict(Crlf) (1, 14) |
| `lone_cr` | ok [LoneCr (1, 14)] | Strict(LoneCr) (1, 14) |
| `bom` | ok [Bom (1, 1)] | Strict(Bom) (1, 1) |
| `non_ascii` | NonAscii (3, 2) | same |
| `long_line` | ok [LineTooLong (1, 251)] | LineTooLong {251} (1, 251) |
| `rows_short` | RowCount {8, 7} (1, 13) | same |
| `rows_extra` | RowCount {8, 9} (10, 1) | same |
| `rows_1d_wrong` | RowCount {2, 3} (4, 1) | same |
| `keyword_after_data` | ok [KeywordAfterData (10, 1)] | Strict(KeywordAfterData) (10, 1) |
| `keyword_case` | ok [KeywordCase (1, 1)] | Strict(KeywordCase) (1, 1) |
| `number_trailing_dot` | ok [NumberTrailingDot (3, 2)] | Strict(NumberTrailingDot) (3, 2) |
| `number_plus_sign` | ok | BadNumber BadCharacter (3, 1) |
| `number_nan`, `number_inf` | BadNumber BadCharacter (3, 1) | same |
| `number_hex` | BadNumber BadCharacter (3, 2) | same |
| `number_too_large` | BadNumber TooLarge (3, 1) | same |
| `comment_non_ascii` | ok [NonAsciiText (1, 6)] | Strict(NonAsciiText) (1, 6) |
| `comment_invalid_utf8` | InvalidUtf8 (1, 3) | same |

The scanner-level rows were probed at design (above); the others follow from the rules in this spec and the committed bytes. If the builder's result differs from a row, stop and ask: either the row or the rule is wrong, and that is the architect's call.

### `tests/parse.rs` (host, MSRV, wasmtime; literal inputs only)

Each test runs both modes unless the name says otherwise, and asserts exact values.

- Surface: `parse_signature_and_defaults` (a minimal 2-point file gives `D3`, `Domain::UNIT`, no title, no comments, no extra, no warnings); `cube_new`; `types_are_send_sync`.
- Bodies: `body_1d` (`LUT_1D_SIZE 3` and three rows give `D1` with that table); `body_3d_red_fastest` (a 2-point file whose rows are distinct: entry `i` is row `i`); `size_limits_apply` (`LUT_3D_SIZE 66` is `TooLarge { 66, 65 }` by default and parses with `max_3d_size: 66`); `size_token_leading_zeros` (`LUT_3D_SIZE 00000000002`).
- Words as numbers: `nan_row_in_header_and_after_data`, `number_words_any_case` (`NaN`, `INF`, `Infinity`), `number_word_must_be_whole_token` (`info 1 2 3` in the header is an unknown keyword).
- Unknown keywords: `unknown_keyword_key_and_rest` (`Foo_Bar   1  2\t3` gives `("Foo_Bar", "1  2\t3")`), `unknown_keyword_without_rest` (`("FOO", "")`), `unknown_keywords_all_kept_one_warning` (two different and one repeated, in order, one warning at the first), `unknown_keyword_with_trailing_comment` (the comment is not in the rest).
- Resolve: `resolve_keywords_unsupported` (each of the four in the header), `second_size_keyword_unsupported` (both orders), `resolve_keyword_after_data_is_keyword_after_data`.
- Repeat: `repeat_any_case`, `repeat_same_value`, `repeat_title`, `repeat_reported_at_second`, `case_rule_before_repeat` (strict `LUT_3D_SIZE 2` then `lut_3d_size 2` is `Strict(KeywordCase)`; lenient warns and then errors `RepeatedKeyword`), `repeat_before_value` (`LUT_3D_SIZE 2` then `LUT_3D_SIZE 999`).
- Values: `value_count_size` (bare, and two tokens), `value_count_domain` (two and four), `value_count_row` (two and four), `value_left_to_right` (`0 nan 0 0`), `size_token_is_digits_only` (`2.0`, `+2`).
- `TITLE`: one test per row of the `TITLE` table (`title_quoted_keeps_inner_text` with spaces, a tab and `#` inside; `title_trailing_text`; `title_trailing_hash_text`; `title_empty_quotes`; `title_unterminated`; `title_unquoted_verbatim` with an inner quote; `title_bare`), plus `title_after_tab`, `title_single_quote_is_text`, `title_long_line` (T32), `title_after_data`.
- Comments: `header_comments_kept_in_order` (interleaved with keywords and blank lines), `comment_text_verbatim` (`#`, `#  two spaces`, `#trailing  ` with its spaces), `comment_boundary` (a comment right before the first row is kept, right after is dropped, after the last row is dropped), `trailing_comment_not_stored`, `indented_comment_text`.
- Domain: `domain_defaults`, `domain_one_sided` (`DOMAIN_MIN -1 -1 -1` alone), `domain_min_then_max_valid` (`2 2 2` then `3 3 3`), `domain_max_then_min` (position on the later line), `domain_inverted_each_channel`, `domain_equal_bounds`, `domain_on_1d`, `domain_after_data_ignored`, `domain_checked_before_row_count` (size, an inverted `DOMAIN_MIN`, no rows: `BadDomain`, not `RowCount`).
- Missing size: `data_before_size` (at the row; also when the size keyword follows the data), `empty_input` `(1, 1)`, `comments_only` (end-of-input position with and without a final terminator), `bom_only`.
- Row count: `rows_short_at_size_token`, `rows_none`, `rows_extra_at_first_extra`, `rows_extra_counts_all` (`found` is every row), `bad_number_in_extra_row_wins`, `later_strict_error_wins_over_row_count` (a strict trailing comment after the extra rows), `row_count_3d_is_cubed`.
- Keyword after data: `keyword_after_data_ignored` (lenient: domain unchanged, nothing in `extra`, one warning), `keyword_after_data_skips_case_rule` (`lut_3d_size 2` after data: only `KeywordAfterData`), `unknown_keyword_after_data`, `keyword_after_data_once`.
- Order: `errors_in_file_order` (a repeated keyword on line 2 and a strict CRLF only on line 9: `RepeatedKeyword` at `(2, 1)`).
- Rule table: `rule_table_new_rows` pins the seven new rows in both modes (as SPEC-007's `rule_table_rows` does, extended in `diag.rs` itself).

### Other test changes

- `tests/parse_core.rs`: `WARNING_KINDS` lists 14 kinds; `display_is_one_line` covers each new error kind; the never-panic loop also calls `parse` in both modes on every input it builds, plus a size-2 header followed by each byte pair.
- `src/parse/lines.rs`: `scanner_streams` (a `LineScanner` yields the same lines as `scan_lines` for every SPEC-007 test input it reuses, and `None` after an error); `end_position` (the examples above).
- `src/parse/limits.rs`: `refusals_3d` updated as in "Carried from SPEC-007"; the size is returned with the rows.

### Shown red

- Each new rule-table row: swap its outcome (or, for the both-mode errors, change it to a warning), see `rule_table_new_rows` and that rule's behaviour tests fail, restore.
- `parse_matches_manifest_red` above.
- The builder runs the "Nearest wrong behaviour" mutants and lists each with the test that killed it (or why it is equivalent) in the handback.

## Manifest notes (exact text)

Only the `note` cell of these two rows changes:

- `domain_and_range.cube`: `Decided 2026-12-04 (DEC-005): a mix is a lenient warning and a strict error; the brief's row said accept in both modes until it was updated. OCIO rejects the mix.`
- `keyword_case.cube`: `Decided 2026-12-04 (DEC-005): lenient accepts any case with a warning, strict requires upper case. OCIO accepts lower case.`

Edit with a script that splits on tabs and rewrites only column 6 of those two rows; check afterwards that `git diff` shows exactly two changed lines and that `cargo test --test corpus` passes (the bless path keeps hand-written notes, and no checksum covers the manifest). The README sentence about `OPEN:` becomes a sentence saying the two rows were decided for DEC-005 on 2026-12-04.

## Verify plan (for the first verify round)

The verify prompt for round 1 asks for every family below as one mutant family each (start, end delimiter, spelling, position on the line, both modes), the items in "Nearest wrong behaviour" included, and applies the stop rule: a survivor goes on the punch list only if it changes the output for input a real file could contain; equivalent and exotic survivors are recorded as accepted residue. Families: words as numbers, unknown keywords, Resolve keywords, repeat, keyword-line order, `TITLE` (every row of its table), comments, value counts, domain, missing size and the end-of-input position, row count, keyword after data, streaming and error order, size tokens, the manifest comparison and its pinned table.

## Non-Goals

- The Resolve dialect: detection, `*_INPUT_RANGE`, `Body::Shaped`, video-range flags, the `dialect` field (SPEC-009).
- The final error taxonomy and wording, security fixtures, the fuzz target, and any cap on the number of header comments or unknown keywords (each costs a few dozen bytes per input line; SPEC-010 decides whether that needs a limit).
- The writer and `encoding` (SPEC-011, SPEC-012).
- Comparing accept/reject decisions with OCIO beyond the recorded `ocio` column (`corpus-ocio-accept-reject` is open for the architect).
- Removing `__test_support` (it stays; its items still serve the reader-core tests).
- Any change to DEC-004 or DEC-005.

## Notes for the Implementer

- The pinned table is the contract. Write `parse_matches_pinned_outcomes` first and watch it fail for every row.
- Keep every `strict` branch in `diag.rs`. The reader names a `Rule` and calls `decide`.
- The two `number_*` word rows are the trap the design probe found; read "Data rows spelled as words" before writing the line dispatch.
- Do not collect lines. The scanner refactor is mechanical: move the loop state of `scan_lines` into `LineScanner` and leave `scan_line` alone.
- Positions use the existing `column_at` and `advance` helpers; a column is 1-based and counts bytes after any BOM.
- Constraints to tick in the PR: `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-028 and its rework 1 note) and the two verify rounds (HANDOFF-029, HANDOFF-030); edit if you disagree.*

1. **What would I do differently next time?**
   — Write an order mutant for every "X before Y" and "checked at A, not at B" the spec states, with a test that puts the two events on adjacent lines. All four round 1 survivors were of that kind: `TITLE` quoting before the repeat check, the domain at end of input instead of the first data row, the value of an ignored keyword converted, and line N+1 scanned before line N was handled. The spec stated each order; its "Nearest wrong behaviour" list gave only the whole-file variant of the last one, so the builder never built the per-line mutant. The parser was right on all four; only the tests were missing.

2. **Does any template, constraint, or decision need updating?**
   — Not edited here; recorded in `guidance/signals.yaml`. The four SPEC-007 signals (`mutant-family-first-round`, `verify-stop-rule`, `spec-token-end-delimiter`, `orchestrator-tier`) were applied as a trial and now have N=2, with two rounds instead of five. New: `order-mutants-first-round`, `red-case-both-sides`, `design-probe-corpus` (the design probe found that `number_nan` and `number_inf` would have failed for the wrong reason), and `verifier-own-worktree` (process debt: a hook blocked a write to the shared verify worktree). The edits to the verify prompt, build prompt and spec template are the user's to approve.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Carried to SPEC-013 (corpus and oracle hardening): close X3c and X4 in `tests/corpus.rs` (a red case that doctors a strict-column cell, and a manifest row with no pinned outcome). SPEC-009 removes `ParseErrorKind::Unsupported`, adds `Body::Shaped`, `dialect` and `video_range`, and empties `PENDING_SPEC_009`. SPEC-010 decides whether header comments and unknown keywords need a count limit. W9 (a number word matched as a suffix) stays accepted residue.

4. **Where was the worst defect caught?** — design (the `nan`/`inf` rows classed as keywords, found by the design probe; verify found only missing tests).

5. **What can a user do now that they couldn't before?**
   — Before, the crate could build tables but not read a file; now `parse` reads Adobe `.cube` files (1D and 3D) in lenient and strict modes into a validated `Cube`, with a line and column on every error, and 51 of the 54 tier-1 corpus files give the manifest's outcome in both modes (the other three are Resolve files, refused until SPEC-009).
