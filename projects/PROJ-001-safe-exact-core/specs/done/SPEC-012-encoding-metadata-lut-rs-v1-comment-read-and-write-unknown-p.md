---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-012
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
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
  decisions: [DEC-004, DEC-005, DEC-007, DEC-009, DEC-010, DEC-014, DEC-015]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, oracles-shown-red, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-010, SPEC-011]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-011]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-002's <capability>". Optional; null is acceptable.
value_link: "a Cube records which colour encoding it expects and produces, read from and written to one versioned header comment that other tools ignore, so the encoding survives a round trip"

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
  tokens_estimate: 50000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-05
      notes: "orchestrator session (design, DEC-015 proposed, design probe, handoff, build prompt), main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-039
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 42299116
      estimated_usd: 6.73
      duration_minutes: 71
      recorded_at: 2026-12-05
      notes: "First build turn, re-summed by the orchestrator from the complete build subagent transcript (144 messages, each message.id counted once at its largest output), replacing the 35,600,000 floor. Rework 1 is the next session. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a7d8ee2f84eb1e1b9 (each message.id once): input 288, output 155,060, cache write 5m 401,827 / 1h 0, cache read 41,741,941."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 10874159
      estimated_usd: 2.25
      duration_minutes: 73
      recorded_at: 2026-12-05
      notes: "Rework 1 after verify round 1 (26 messages in this turn, split at the SendMessage resume, from the complete builder transcript), replacing the 9.58M floor the builder reported. Tests, one generator line and one Display line. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a7d8ee2f84eb1e1b9 (each message.id once): input 56, output 14,510, cache write 5m 426,383 / 1h 0, cache read 10,433,210."
    - cycle: verify
      handoff: HANDOFF-040
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 10641739
      estimated_usd: 4.36
      duration_minutes: 36
      recorded_at: 2026-12-05
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (63 messages, each message.id counted once at its largest output), replacing the 9,531,704 floor. Verdict punch list at 384bcf3: padding before the marker unpinned; 50 mutants, 42 killed, 7 residue. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-ad67543330ea80d56 (each message.id once): input 152, output 58,700, cache write 5m 223,526 / 1h 0, cache read 10,359,361."
    - cycle: verify
      handoff: HANDOFF-041
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3479810
      estimated_usd: 1.75
      duration_minutes: 9
      recorded_at: 2026-12-05
      notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (35 messages, each message.id counted once at its largest output), replacing the 2,521,516 floor. Verdict approved at 497b752. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-ab65baed8578402f5 (each message.id once): input 70, output 23,435, cache write 5m 123,209 / 1h 0, cache read 3,333,096."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-06
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 67294824
    estimated_usd: 15.09
    session_count: 6
shipped_at: 2026-12-06
---

# SPEC-012: Encoding metadata: `# lut-rs v1:` comment read and write, `Unknown` plus warning on a missing or malformed comment

## Context

`.cube` has no field for the colour encoding a LUT expects and produces. DEC-007 records it as one versioned header comment, `# lut-rs v1: input=<space> output=<space>`, which other tools ignore. The brief maps it to `Encoding { input: Space, output: Space }`, with `Space` being `Unknown`, `Display { primaries, transfer }`, `Log(curve)` or `SceneLinear { primaries }`. The crate never converts between encodings.

SPEC-008 to SPEC-011 shipped the reader and the writer. `Cube` has no `encoding` field yet, and the reader keeps every header comment verbatim in `Cube::comments`. Two things were left open: the exact grammar and the vocabulary. **DEC-015 (proposed with this design)** settles both. It also narrows DEC-007 on one point: a missing comment is silent, and only a malformed one warns.

## Goal

Add `Cube::encoding` and its types. The reader turns a well-formed comment into `encoding` and warns `EncodingComment` (in both modes, never an error) on a malformed one. The writer emits the comment when either side is known. The round trip `parse(write(c)) == c` now covers the encoding.

## Verified at design time (AGENTS.md section 12 probe)

Probed on 2026-12-05 on the host (macOS arm64) against `main` at `52db591`. Nothing from the probe is committed.

- **The corpus.** None of the 62 tier-1 `.cube` files contains `lut-rs` (`grep -l`). A warning on a missing comment would therefore change all 26 `accept | accept` manifest rows, and break SPEC-010's P2 for every input. DEC-015 records why a missing comment is silent.
- **Where the comment text comes from.** `Reader::comment` (`src/parse/reader.rs`) keeps a header comment's text after `#`, with spaces, tabs and control bytes kept exactly. It drops comments after the first data row.
  - The text check (`NonAsciiText`, `InvalidUtf8`) runs first.
  - An indented comment has already warned `IndentedComment` (strict: error) before its text is read.
- **The rule table.** `outcome` in `src/parse/diag.rs` maps each `Rule` to an `Outcome` per mode. `BlankLine` is the precedent for a row that does not turn into `Strict(_)`: lenient is silent and strict warns. `EncodingComment` is the first row that warns in both modes.
- **The tools.** OCIO 2.6.0 and ffmpeg 9.0.2 load an Adobe 3D, an Adobe 1D and a Resolve 3D file whose first line is `# lut-rs v1: input=display/srgb/srgb output=log/arri-logc4` (or similar) exactly as they load the same file without it. ffmpeg's `lut3d` still rejects the Resolve file for its input range, as in SPEC-011's table.

## Inputs

- **Decisions:**
  - DEC-015 (proposed with this design; read in full);
  - DEC-007;
  - DEC-005 (the rule table and its manifest);
  - DEC-004 (`Cube`);
  - DEC-009 (fixtures and the OCIO column);
  - DEC-010 and DEC-014 (fuzzing).
- **Brief:** "Colour-encoding metadata" and the API sketch.
- **Code:**
  - `src/parse/reader.rs` (`comment`), `src/parse/diag.rs` (`Rule`, `outcome`, `WarningKind`, `Display`);
  - `src/model/` (`Cube`);
  - `src/write.rs`;
  - `fuzz/src/check.rs` (`check_modes` P2, `same_cube_bits`, `explain_refusal`, `check_write`), `fuzz/src/generate.rs`;
  - `tests/corpus.rs` (`pinned_outcomes`), `tests/corpus/tier1/MANIFEST.tsv`, `tests/corpus/observe_ocio.sh`;
  - `tests/write.rs`, `tests/properties.rs`, `tests/parse_core.rs` (`display_text_is_pinned`, `api_contract_lists_every_kind`).

## Outputs

- **Files created:**
  - `src/encoding.rs`: the types, the token table and the one grammar matcher.
  - `tests/encoding.rs`.
  - Seven tier-1 fixtures (below).
- **Files modified:**
  - `src/lib.rs`;
  - `src/model/` (`Cube::encoding`, `Cube::new`);
  - `src/parse/reader.rs` and `src/parse/diag.rs` (the new kind and rule);
  - `src/write.rs`;
  - `fuzz/src/check.rs`, `fuzz/src/generate.rs`;
  - `tests/corpus/tier1/MANIFEST.tsv`, `tests/corpus.rs`;
  - `tests/write.rs`, `tests/properties.rs`, `tests/parse_core.rs`;
  - `docs/api-contract.md`, `docs/data-model.md`.
- **New public items** (all `Clone, Copy, Debug, PartialEq, Eq, Hash`, `Send + Sync`):
  - `pub struct Encoding { pub input: Space, pub output: Space }`. It is not `#[non_exhaustive]`, so a struct literal works. It has `pub const UNKNOWN: Encoding`, and its `Default` is `UNKNOWN`.
  - `#[non_exhaustive] pub enum Space { Unknown, Display { primaries: Primaries, transfer: Transfer }, Log(LogCurve), SceneLinear { primaries: Primaries } }`, with `Default` = `Unknown`.
  - `#[non_exhaustive] pub enum Primaries`, `Transfer` and `LogCurve`, one variant per DEC-015 token, in table order. Each has:
    - `pub const ALL: &'static [Self]`;
    - `pub const fn token(self) -> &'static str`.
  - `Space` has:
    - `impl core::fmt::Display`, which prints the token text (`display/srgb/srgb`, `unknown`);
    - `pub fn from_token(text: &str) -> Option<Space>`, the exact inverse.
  - `Cube::encoding: Encoding`. `Cube::new` sets `UNKNOWN`.
  - `WarningKind::EncodingComment`, with the `Display` text `malformed lut-rs encoding comment (encoding left unknown)`.
  - `TextError::EncodingMarker`, with the `Display` text `comment would be read as the lut-rs encoding comment`.

## Behaviour

### The grammar (one owner: `src/encoding.rs`)

A comment's **text** is what the reader keeps after `#`.

- **Recognition.** The text is an encoding candidate when, after any leading spaces and tabs, it starts with `lut-rs v`. Any other text is an ordinary comment, with no warning.
- **Well-formed:** the text is exactly ` lut-rs v1: input=` + space + ` output=` + space. That is one leading space, single spaces, nothing after, and each space from DEC-015's forms and tokens.
- **The departure column.** For a candidate that is not well-formed, the warning's column is the column of the first byte of the text at which no completion to a well-formed text exists. If the text is a proper prefix of a well-formed text, it is the column just past the end of the line's content. Columns count from the `#`, which is 1 on an unindented line.

The matcher is one function in `src/encoding.rs`:

`pub(crate) fn read_comment(text: &[u8]) -> Candidate`

with `Candidate::{NotOurs, WellFormed(Encoding), Malformed { offset }}`. Here `offset` is a byte offset into `text`, so the column is the column of the `#`'s first byte after it, plus the offset. The reader and the writer's refusal both use it. The writer formats with `Space`'s `Display`. No other code knows a token.

### Reading (`src/parse/reader.rs`)

For a header comment, after the existing text checks:

| Candidate | `encoding` | `comments` | Warning |
|---|---|---|---|
| `NotOurs` | unchanged | text appended | none |
| `WellFormed(e)`, first one | set to `e` | not appended | none |
| `WellFormed(_)`, a later one | unchanged | text appended | `EncodingComment` at the `l` of `lut-rs` |
| `Malformed { offset }` | unchanged | text appended | `EncodingComment` at the departure column |

- A comment after the first data row is dropped, as now, and is never read as an encoding.
- `Rule::EncodingComment` gives `Warn(EncodingComment)` in both modes.
- Each warning kind is still reported once per input (`Sink`), at its first occurrence.
- An indented, well-formed comment sets `encoding` in lenient mode. Strict mode has already refused the indentation.

### Writing (`src/write.rs`)

- **Line 0, before the comments:** `# lut-rs v1: input=<input> output=<output>`, when `encoding != Encoding::UNKNOWN`. Each side is written with `Space`'s `Display`, so an unknown side is written `unknown`. It is written in both dialects.
- **A refusal.** A comment whose text `read_comment` does not classify as `NotOurs` gives `Text { field: Comment { index }, reason: EncodingMarker }`. This covers both well-formed and malformed lookalikes. Within one comment, the reasons are checked in this order: `LineBreak`, `TooLong`, then `EncodingMarker`.
- SPEC-011's output order and error order are otherwise unchanged. The encoding line needs no checks: it is at most 80 bytes, ASCII, with no `"` or `#` after the first byte.

### The fixtures (tier 1)

Each fixture is the header lines below, then `LUT_3D_SIZE 2` and the 8 identity rows (`0 0 0` and so on, red fastest), LF only.

| File | Header lines | lenient | strict | Result |
|---|---|---|---|---|
| `encoding_valid.cube` | `# lut-rs v1: input=display/srgb/srgb output=log/arri-logc4` | accept | accept | `encoding` = (Display Srgb Srgb, Log ArriLogC4), `comments` = `[]` |
| `encoding_unknown_side.cube` | `# lut-rs v1: input=unknown output=scene-linear/aces-ap1` | accept | accept | (Unknown, SceneLinear AcesAp1) |
| `encoding_malformed.cube` | `# made by hand`, then `# lut-rs v1: input=display/srgb output=unknown` | accept+warn | accept+warn | `EncodingComment` at 2:32; `encoding` UNKNOWN; both comments kept |
| `encoding_version.cube` | `# lut-rs v2: input=unknown output=unknown` | accept+warn | accept+warn | at 1:11 |
| `encoding_duplicate.cube` | the `encoding_valid` line, then `# lut-rs v1: input=unknown output=unknown` | accept+warn | accept+warn | at 2:3; `encoding` from line 1; `comments` = the second text |
| `encoding_after_data.cube` | none, and the `encoding_valid` line after the first data row | accept | accept | UNKNOWN, no warning |
| `comment_mentions_lut_rs.cube` | `# lut-rs is the writer of this file` | accept | accept | `comments` kept, UNKNOWN |

- **The manifest.** Add the rows with the `row` text `DEC-015 / ...`. Do not reword existing rows (`brief_table_matches_row_list`).
- **The OCIO column.** Fill it from `tests/corpus/observe_ocio.sh` in native mode. All seven are expected to be `accept`; if one is not, STOP and report it.
- **`pinned_outcomes`.** Add the exact positions above.

### The property check and generators (`fuzz/src/`)

- **P2** in `check_modes`. If strict accepts:
  - lenient must accept;
  - the lenient warnings must all be `EncodingComment`;
  - the strict warnings must be `BlankLine` or `EncodingComment`;
  - the `EncodingComment` warnings must be equal in both modes, including positions;
  - the cubes must be equal.
  P3 to P6 are unchanged.
- `same_cube_bits` compares `encoding`.
- `explain_refusal` gains the `EncodingMarker` row, in its place among a comment's reasons.
- **`generate`** (text files). Header comments are drawn from a menu holding:
  - a well-formed comment of every form and token;
  - each malformation: a wrong version, a missing part, an unknown token, a prefix of a token (`gamma2`), a token with an extra byte (`srgbx`), a tab after `#`, no space after `#`, two spaces, and trailing text;
  - a duplicate;
  - an indented comment;
  - one placed after the data.
- **`generate_cube`** draws an `encoding` from every `Space` form and token, and comments with the marker.
- Each new choice is counted and must be reached (`generator_reaches_every_choice`, `cube_generator_reaches_every_choice`).

## Nearest wrong behaviour, per item

- **Recognition:**
  - the marker matched case-insensitively;
  - matched without skipping leading padding (`#\tlut-rs v1:` must be a candidate, malformed at column 2);
  - matched on `lut-rs` alone, so `# lut-rs is ...` warns.
- **Grammar:**
  - extra spaces tolerated;
  - trailing text tolerated;
  - `acescc` accepted only as a prefix of `acescct`, or the reverse;
  - `gamma2` accepted;
  - the version compared as `v1` prefix, so `v10` is accepted. `v10` is malformed, at the `0`.
- **Departure column:**
  - reported at the token's start instead of the first impossible byte;
  - off by one for the `#`;
  - a truncated text reported at the last byte instead of just past the end.
- **Reading:**
  - a well-formed comment also kept in `comments`;
  - the second well-formed one overriding the first;
  - a malformed one dropped from `comments`;
  - the warning turned into `Strict(_)` in strict mode;
  - a comment after the data read as the encoding;
  - a missing comment warned.
- **Writing:**
  - the line written when both sides are unknown;
  - the line written after the other comments;
  - `EncodingMarker` checked only on well-formed lookalikes;
  - `EncodingMarker` checked before `TooLong`.
- **Checker:**
  - P2 allowing `EncodingComment` in lenient mode only, or comparing kinds without positions;
  - `same_cube_bits` skipping `encoding`.

## Acceptance Criteria

- [ ] **API.** `Encoding`, `Space`, `Primaries`, `Transfer` and `LogCurve` exist as specified and are exported. `token` and `from_token` invert each other for every token (`ALL`), and `Display` matches. `Cube::new` gives `UNKNOWN`.
- [ ] **Reading.** The four candidate rows behave as the table says, in both modes, with exact positions. The seven fixtures match the manifest and `pinned_outcomes`, and the OCIO column is filled.
- [ ] **Writing.** The encoding line is pinned byte for byte. Round trips cover every token on each side. `EncodingMarker` is refused for both well-formed and malformed lookalikes, in its order.
- [ ] **Properties.** P2 as amended holds on the corpus and on 2,000 generated files. W1 to W4 hold on 2,000 generated cubes. Every new generator choice is reached.
- [ ] **Fuzz.** The `fuzz` CI job stays green with the richer generators, and nothing is added to the gate.
- [ ] **Docs.**
  - `docs/api-contract.md` has the Model row, the `EncodingComment` warning row ("Lenient warns; strict warns"), the `EncodingMarker` reason and the format line 0.
  - `docs/data-model.md` lists `encoding`.
  - `api_contract_lists_every_kind` passes.
- [ ] **Nearest wrong behaviour.** Each item fails a test, or is recorded as equivalent.
- [ ] **Hygiene.** No dependency and no `unsafe`. `cargo test --locked` passes on the host, MSRV 1.90 and wasmtime. `just gates`, `just validate` and `just decisions-index --check` pass.

## Failing Tests

Written before build and watched failing first.

### `tests/encoding.rs` (host, MSRV, wasmtime)

- **Tokens:**
  - `every_token_round_trips`: for every `ALL` member and every `Space` form, `from_token(format!("{space}")) == Some(space)`;
  - `tokens_are_pinned`: the exact token list, equal to DEC-015's table in order;
  - `from_token_refuses`: `""`, `Unknown`, `display/srgb`, `display/srgb/srgb/`, `log/`, `log/acescc ` and `scene-linear/srgb/srgb`.
- **Grammar:** `read_comment_cases`, a table of text, expected `Candidate` and offset:
  - `NotOurs`: ` hello`, ` lut-rs is x`, ` LUT-RS v1: ...`, `lut-rsv1`;
  - `WellFormed`: each `Space` form on each side;
  - `Malformed`:
    - `\tlut-rs v1: ...` at offset 0;
    - `lut-rs v1: ...` at offset 0;
    - `  lut-rs v1: ...` at offset 1;
    - ` lut-rs v2: ...` at offset 9;
    - ` lut-rs v10: ...` at offset 10;
    - ` lut-rs v1:  input=...` at offset 12;
    - ` lut-rs v1: input=display/srgb output=unknown` at offset 30;
    - `input=log/gamma2` at the `g`;
    - `output=display/srgb/gamma2` at offset len (just past the end);
    - `output=display/srgb/srgbx` at the `x`;
    - ` ... output=unknown ` at the trailing space;
    - `acescc` and `acescct` both well-formed as the last token.
- **Reading:**
  - `reader_table_rows`: the four rows, in both modes, with exact `encoding`, `comments` and warnings;
  - `indented_encoding_comment`: lenient sets the encoding and warns `IndentedComment`, and strict errors `Strict(IndentedComment)`;
  - `non_ascii_in_encoding_comment`: lenient warns `NonAsciiText` then `EncodingComment` at the same byte, and strict errors `Strict(NonAsciiText)`;
  - `encoding_after_data_ignored`;
  - `missing_comment_is_silent`, over every tier-1 file without the comment: lenient warnings are unchanged from the pinned table.
- **Writing:**
  - `write_encoding_line_pinned`: `(Display Srgb Srgb, Log ArriLogC4)` writes `# lut-rs v1: input=display/srgb/srgb output=log/arri-logc4\n` as line 1, before `# made`;
  - `write_unknown_side`;
  - `write_no_line_when_unknown`;
  - `encoding_round_trips_every_token`, in both dialects, with `RoundTrip`;
  - `encoding_marker_refused`, covering well-formed, malformed, tab-led, and `lut-rs v2`;
  - `encoding_marker_after_too_long`: a 260-byte marker comment gives `TooLong`.

### Elsewhere

- **`tests/parse_core.rs`:** `display_text_is_pinned` gains `EncodingComment`.
- **`tests/write.rs`:** `write_error_display_is_pinned` gains `EncodingMarker`.
- **`tests/corpus.rs`:** the seven fixtures through the manifest, the pinned table and the existing red cases.
- **`tests/properties.rs`:**
  - `p2_allows_encoding_warnings_only`: synthetic results, in both directions;
  - the reach tests for the new choices.

### Shown red

- **The amended P2:** `p2_allows_encoding_warnings_only` feeds `check_modes`:
  - a lenient `EncodingComment` that strict lacks;
  - an `EncodingComment` at different positions in the two modes;
  - a lenient `UnknownKeyword` alongside an `EncodingComment`.
  Each must be rejected.
- **The builder's own mutants:** each "Nearest wrong behaviour" item, with the test that killed it, listed in the handback.

## Verify plan (for the first verify round)

Run every family as one mutant family in round 1:
- recognition;
- every grammar edge;
- the departure column, including the end-of-content case;
- each reader row in both modes;
- the writer's line, its place and its refusal order;
- P2 as amended, in both directions;
- the generators' reach.

Build an order mutant for each "X before Y": the text checks before recognition, the first well-formed comment before a later one, `TooLong` before `EncodingMarker`, and the encoding line before the comments.

Also check:
- **A real fault.** Inject one in a copy, for example `acescct` matched by a `starts_with("acescc")`. Check that `tests/encoding.rs` or `tests/properties.rs` finds it, and that a 60-second `parse_write_parse` run finds it.
- **Two-fault inputs** (`equivalence-needs-two-faults`). For any pre-check the builder calls equivalent, try an input that also carries a later fault.
- **The OCIO column.** Run `observe_ocio.sh` on the seven fixtures in native mode.

Stop rule as before: a survivor is punch-listed only if it changes:
- the result or a warning for real input;
- the written bytes;
- a refusal for a `Cube` a caller can build.

## Non-Goals

- Any conversion, evaluation or validation of what a token means.
- Tokens beyond DEC-015's list.
- A v2 grammar.
- Reading an encoding from `TITLE`, unknown keywords or another tool's comments.
- Changing SPEC-011's other output lines.
- New `ParseOptions` fields.

## Notes for the Implementer

- **One owner for the grammar.** `src/encoding.rs` holds the token table and `read_comment`. The reader, the writer's refusal, and `Display`/`from_token` all go through it. A second copy of the token list anywhere fails review.
- **The departure column.** Build a well-formed text one byte at a time against the set of possible completions, and stop where the set is empty. With the tokens listed in a table, this is a short loop with no backtracking.
- **`Rule::EncodingComment`** is a new row in `outcome`, and a new row in the rule-table unit test, which mirrors the manifest's columns.
- **Constraints to tick in the PR:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-039 and its "Rework 1" section) and the two verify rounds (HANDOFF-040, HANDOFF-041); edit if you disagree.*

1. **What would I do differently next time?**
   — When the spec names a character class, list its complement in "Nearest wrong behaviour". The spec said "spaces and tabs" for the padding before `lut-rs v`, but listed no input with a vertical tab, form feed or no-break space. Both round-1 survivors widened exactly that class, one in the reader and one in the writer.
   The design probe again paid for itself. Reading DEC-007 against the corpus showed that a warning on a *missing* comment would touch every file. DEC-015 settled that before any code was written.
   The estimate was closer this time: 50M against 67.29M.

2. **Does any template, constraint, or decision need updating?**
   — **DEC-015 is accepted,** with you as decider. It narrows DEC-007 on the missing comment; DEC-007 itself is unchanged.
   **Signals** (`guidance/signals.yaml`):
   - `harness-red-end-to-end` is now at N=3: the generator reach tests counted names, not bytes, until the builder fixed them.
   - `design-probe-corpus` is now at N=4.
   - New: `char-class-complement` (N=1).
   - `equivalence-needs-two-faults` was applied by both agents and worked.
   - `estimate-low-by-half` gains SPEC-012's closer figure.
   Template edits remain yours to approve at stage close.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. One optional item for SPEC-013: `other_whitespace_is_not_padding` reads the writer's output back in lenient mode only. A strict read-back is cheap hardening; no mutant hides there, since `padding_len` takes no mode.
   SPEC-013 is the last STAGE-002 spec. It is the corpus and oracle hardening patch, carrying the follow-ups from SPEC-010 and SPEC-011.

4. **Where was the worst defect caught?** — verify. There was no code defect: round 1 found one unpinned character class.

5. **What can a user do now that they couldn't before?**
   — Before, a `.cube` file carried no record of the colour encoding it expects or produces. Now:
   - a `Cube` has `encoding: Encoding { input, output }`;
   - it is read from and written to one `# lut-rs v1:` comment that OCIO and ffmpeg ignore;
   - DEC-015 defines 22 tokens;
   - the encoding survives `parse(write(c))`;
   - a malformed comment warns without ever failing a read, and a file without one reads exactly as before.
