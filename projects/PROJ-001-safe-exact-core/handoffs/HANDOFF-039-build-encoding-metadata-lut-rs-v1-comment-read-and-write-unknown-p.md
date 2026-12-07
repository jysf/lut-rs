---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-039
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-06
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-012

project:
  id: PROJ-001
  stage: STAGE-002
repo:
  id: lut-rs

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 35600000               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 150
  branch: feat/spec-012-encoding
  pr: 60
  completed_at: 2026-12-06         # YYYY-MM-DD
  notes: "tokens_total is the deduplicated transcript of this build session (floor): input, cache creation, cache read and output, each message.id once, output at its maximum. It is cache-read dominated, a spend indicator and not a measure of effort. estimated_usd is null because no list rates for claude-sonnet-5-5 are recorded in the repository."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-039: Encoding metadata: `# lut-rs v1:` comment read and write

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-012` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-012-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md`. Read "Behaviour", "Nearest wrong behaviour" and "Failing Tests" twice. The probe facts and the fixture positions are measured or worked out byte by byte. STOP if you observe something different.
- **DEC-015** (proposed with this design): `./decisions/DEC-015-encoding-comment-grammar-v1.md`. It holds the exact grammar, the v1 tokens, and the rule that a missing comment is silent.
- **DEC-007:** `./decisions/DEC-007-writer-and-encoding-metadata.md`.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-012-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-015`: the grammar, tokens, reading and writing rules.
- `DEC-007`: the comment and its version, narrowed by DEC-015 on the missing comment.
- `DEC-005`: every reader rule is one row of `outcome` and mirrors the manifest.
- `DEC-004`: `Cube` is `#[non_exhaustive]`, so a new field does not break callers.
- `DEC-009`: fixtures, the manifest and the OCIO column.
- `DEC-010` and `DEC-014`: the fuzz targets. No new target and no new dependency.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- SPEC-010 and SPEC-011 (`specs/done/`): `check_modes` (P2), `same_cube_bits`, `explain_refusal`, `check_write`, both generators and their reach tests.
- The verify rounds of SPEC-011 found checks that could not fail. Write each check's red case with it (`harness-red-end-to-end`).

## Expected Deliverables

- Code implementing SPEC-012's Acceptance Criteria, with all of its Failing Tests passing.
- The seven fixtures, their manifest rows, their OCIO column from `observe_ocio.sh` in native mode, and their pinned outcomes.
- The fuzz gate run locally with `FUZZ_SECONDS=60`.
- The "Nearest wrong behaviour" mutants, each listed in the handback with the test that killed it, or a reason it is equivalent. An equivalence claim names the two-fault inputs tried.
- A PR against `main` from branch `feat/spec-012-encoding`, with the description from `just pr-body SPEC-012 build`.

## Out of Scope

- Any meaning of a token beyond its name.
- Tokens beyond DEC-015's list.
- A v2 grammar.
- New fuzz targets, `ParseOptions` fields or dependencies.
- Editing DEC-007 or DEC-015. A contradiction goes to `guidance/questions.yaml` and the handback.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-012-encoding`, PR #60
- **Completed at:** 2026-12-06
- **All acceptance criteria met?** yes. API, reading (four rows, both modes, exact positions), writing (line 0, refusal and its order), properties (P2 amended, W1 to W4 on 2,000 generated files and cubes, every new choice reached), docs, and hygiene (`cargo test --locked` on the host, MSRV 1.90 and wasmtime; `just gates`, `just validate`, `just decisions-index --check`). The seven fixtures read as the spec says, and OCIO accepts all seven.
- **For `verify`:** not applicable (build handoff).

### Cost self-report

- **Tokens (total):** 35600000 (floor)
- **Estimated USD:** null (no list rates for the model are recorded in the repository)
- **Duration (minutes):** about 150
- **Source of the number:** the session transcript, measured as `docs/cost-tracking.md` "Measuring a cycle" says (each `message.id` once, largest `output_tokens`, this build session only, the orchestrator excluded).

### Drift and new artifacts

- **New decisions emitted:** none. DEC-007 and DEC-015 are unedited.
- **Deviations from spec:**
  - `read_comment`, `Candidate` and `padding_len` are `pub` in the private `encoding` module and re-exported through the doc-hidden `__test_support`, not `pub(crate)`: `tests/encoding.rs` is an integration test and the spec's `read_comment_cases` table needs them. This is the same pattern the reader's other test hooks use. Nothing is added to the documented surface.
  - The spec fixed the token texts but not every variant name. Chosen: `Primaries::{Srgb, Rec2020, P3D65, P3Dci, AcesAp0, AcesAp1}`, `Transfer::{Srgb, Bt1886, Gamma22, Gamma26, Pq, Hlg}`, `LogCurve::{AcesCc, AcesCct, ArriLogC3, ArriLogC4, SonySLog3, RedLog3G10, PanasonicVLog, CanonCLog3, DaVinciIntermediate, FujifilmFLog2}`.
  - The writer's line is built by `encoding::comment_text`, a `pub(crate)` helper, so the framing (`# lut-rs v1: input=... output=...`) has one owner with the matcher; the writer has no copy of it.
  - `missing_comment_is_silent` asserts, for the 62 old tier-1 files, that the encoding is `UNKNOWN` and no `EncodingComment` is warned, in both modes. The exact warnings stay pinned file by file by `parse_matches_pinned_outcomes`, which the spec names as the table to stay unchanged against. It reads the corpus, so it is gated off on WASI.
  - The `WriteError` text for the marker reads "comment 3 comment would be read as the lut-rs encoding comment", because the reason text is the spec's and `Display` prefixes the field.
  - The text-file generator's event draw changed from `pick(8)` to `pick(9)` to add the "encoding comment after the data" event; every generated file for a given seed therefore changed. Nothing pins a generated byte.
  - Tests added beyond the spec's list, each with its own red case: `generator_encoding_comments_are_what_they_claim`, `generators_reach_the_encoding_paths`, `cube_comparison_covers_the_encoding`, `explain_refusal_knows_the_encoding_marker`, `check_write_red_encoding_round_trip`, `encoding_marker_text_is_pinned`.
- **Follow-up work identified:** none required. A reader that learns a token a writer does not (a v1 extension) warns, as DEC-015 says.

### The mutant list (each built, run against `cargo test --locked`, then restored)

A killed mutant names the first test that failed; more than one failed for most.

| Family | Mutant | Result |
|---|---|---|
| recognition | R1 marker matched case-insensitively | killed: `encoding_marker_refused`, `read_comment_cases` |
| | R2 no skipping of leading padding | killed: `read_comment_cases`, corpus pinned outcomes |
| | R3 matched on `lut-rs` alone | killed: `read_comment_cases`, `reader_table_rows`, corpus pinned outcomes (`comment_mentions_lut_rs`) |
| | R4 padding skips spaces only | killed: `reader_table_rows`, `encoding_marker_refused` |
| grammar | G1 doubled space before `output` tolerated | killed: `read_comment_cases` and `generator_encoding_comments_are_what_they_claim` (it survived the spec's own list of cases until the case `unknown  output` was added) |
| | G2 trailing text tolerated | killed: `reader_table_rows`, `read_comment_cases` |
| | G3 `acescc` accepted only as a prefix of `acescct` (first match wins) | killed: `every_token_round_trips`, `read_comment_cases` |
| | G4 `acescc` missing from the table | killed: `every_token_round_trips`, `tokens_are_pinned` |
| | G5 `gamma2` accepted | killed: `from_token_refuses`, `tokens_are_pinned` |
| | G6 version compared as a `v1` prefix (`v10` accepted) | killed: `read_comment_cases` |
| | G7 leading padding tolerated | killed: `read_comment_cases` |
| | G8 `unknown` matched case-insensitively | killed: `from_token_refuses`, `read_comment_cases` |
| departure column | D1 reported at the token's start | killed: `read_comment_cases` |
| | D2 off by one for the `#` | killed: corpus pinned outcomes, `reader_table_rows`, `non_ascii_in_encoding_comment` |
| | D3 truncated after a token reported at the last byte | killed: `read_comment_cases` |
| | D4 truncated after a literal reported at the last byte | killed: `read_comment_cases` |
| | D5, D6 duplicate reported at the `#` or at the text start, not the `l` | killed: corpus pinned outcomes, `reader_table_rows`, `indented_encoding_comment` |
| reading | W1 well-formed also kept in `comments` | killed: `reader_table_rows`, `indented_encoding_comment` |
| | W2 second well-formed overrides the first | killed: `reader_table_rows` |
| | W3, W3b malformed or duplicate dropped from `comments` | killed: `reader_table_rows`, `non_ascii_in_encoding_comment` |
| | W4 `Strict(_)` in strict mode; W4b silent in lenient; W4c silent in strict | killed: `rule_table_new_rows` (unit), corpus pinned outcomes |
| | W5 comment after the data read as the encoding | killed: `encoding_after_data_ignored`, `parsed_tables_are_exact` |
| | W6 missing comment warned | killed: corpus pinned outcomes, `other_tiers_parse` |
| | W7 "first" decided by `encoding != UNKNOWN` | killed: `reader_table_rows` (a first `unknown/unknown` followed by a known one) |
| | W8 encoding never stored | killed: `reader_table_rows`, the round trips |
| writing | X1 line written when both unknown | killed: `write_no_line_when_unknown`, the Adobe and Resolve golden tests |
| | X2 line written only when the input is known | killed: `write_unknown_side`, `encoding_round_trips_every_token` |
| | X3 line after the other comments | killed: `write_encoding_line_pinned`, `write_unknown_side` |
| | X4, X5 `EncodingMarker` only for well-formed, or only for malformed, lookalikes | killed: `encoding_marker_refused`, the W2 property tests |
| | X6 marker checked before `TooLong` | killed: `encoding_marker_after_too_long` |
| | X7 marker checked before `LineBreak` | killed: `encoding_marker_after_too_long` |
| | X8 refusal without leading-padding skip | killed: `encoding_marker_refused` |
| | X9 refusal missing | killed: `encoding_marker_refused`, W2 properties |
| | X10 two spaces after the `#` | killed: `write_encoding_line_pinned` |
| checker | C1 P2 forbids `EncodingComment` in strict warnings | killed: `p2_allows_encoding_warnings_only`, `corpus_satisfies_properties` |
| | C2 P2 forbids it in lenient warnings | killed: `p2_allows_encoding_warnings_only`, `generated_files_satisfy_properties` |
| | C3, C3b P2 compares kinds only / counts only, not positions | killed: `p2_allows_encoding_warnings_only` |
| | C4 `same_cube_bits` skips `encoding` | killed: `cube_comparison_covers_the_encoding`, `p2_allows_encoding_warnings_only` |
| | C5 `same_shape` skips `encoding` | killed: `check_write_red_encoding_round_trip` (Fixed route, W3) |
| | C6 `explain_refusal` lacks `EncodingMarker` | killed: `explain_refusal_knows_the_encoding_marker`, W2 properties |
| | C7 `explain_refusal` marker before `TooLong` | killed: `explain_refusal_knows_the_encoding_marker`, W2 properties |
| generators | N1 token-prefix entry builds a valid comment | killed: `generator_encoding_comments_are_what_they_claim` |
| | N2 wrong-version entry is v1 | killed: `generator_encoding_comments_are_what_they_claim` |
| | N3 after-data event writes another line | killed: `generators_reach_the_encoding_paths` (survived the name-only reach test until the test read the generated bytes) |
| | N4 cube generator never draws an encoding | killed: `generators_reach_the_encoding_paths` |
| | N5 clean cubes always draw an unknown input | killed: `generators_reach_the_encoding_paths` (survived until the test required all 53 forms on each side among written cubes) |
| | N6 `GOOD_TEXTS` lets a marker comment into the "clean" menu | survived, equivalent: see below |
| order | O1 `IndentedComment` decided before the text check | killed: `parse::lines::tests::columns_count_leading_padding` (existing) |
| real fault | F1 `acescct` matched by `starts_with("acescc")`, in a copy | killed by `every_token_round_trips`, `read_comment_cases`, `from_token_refuses`, `encoding_round_trips_every_token`, `check_write_red_encoding_round_trip`, `write_properties_on_generated_cubes`; a 60-second `parse_write_parse` run on the faulted copy crashed inside the minute with `W1: comments differ` |

**"X before Y".** The text checks run before recognition by construction: the line scanner checks a comment's text (and, for an indented one, `IndentedComment`) before the reader sees the line, so no reader mutant can swap them. The two-fault inputs tried, all pinned in `tests/encoding.rs`: ill-formed UTF-8 inside a marker comment (`InvalidUtf8` at 1:20 in both modes, no `EncodingComment`); a non-ASCII byte at the departure byte (lenient: `NonAsciiText` then `EncodingComment`, both at 1:20; strict: `Strict(NonAsciiText)` at 1:20); an indented malformed comment (lenient: `IndentedComment` 1:1 then `EncodingComment` at 1:13; strict: `Strict(IndentedComment)`). The other orders have a mutant: first before later well-formed (W2, W7), `TooLong` before `EncodingMarker` and `LineBreak` before it (X6, X7; the writer-side oracle C7), encoding line before the comments (X3).

**The one equivalence claim, N6.** The `GOOD_TEXTS` entries only steer how many generated cubes the writer takes. With a marker comment in the "clean" menu, `write` still refuses with `EncodingMarker` and `explain_refusal` still predicts it, so the result, the written bytes and the refusal for a buildable `Cube` are unchanged; only the accepted-to-refused mix moves, and `write_properties_on_generated_cubes` still sees more than 300 of each. Two-fault inputs tried: a marker comment together with a title containing `"` (comment phase first: `EncodingMarker`, same with or without the mutant) and together with `Fixed(10)` (precision first: `Precision`, same). No other survivor remains.

### The OCIO column (native mode, `tests/corpus/observe_ocio.sh --update` on the seven new files only)

```
encoding_valid.cube	accept
encoding_unknown_side.cube	accept
encoding_malformed.cube	accept
encoding_version.cube	accept
encoding_duplicate.cube	accept
encoding_after_data.cube	accept
comment_mentions_lut_rs.cube	accept
```

All seven are `accept`, with no message. The existing manifest rows are unchanged (the diff is seven added lines).

### Local fuzz (`FUZZ_SECONDS=60 ./ci/gates.sh fuzz`, nightly-2026-07-11, cargo-fuzz 0.13.2; ran while the mutant runs shared the machine, so the rates are lower than a quiet run)

| Target | Runs in 61 s | Execs per second |
|---|---|---|
| `parse` | 1,235,968 | 20,261 |
| `parse_structured` | 1,584,759 | 25,979 |
| `parse_write_parse` | 632,860 | 10,374 |

No crash, no new artifact; `memory_bound` printed its ceilings (every largest allocation under the 2,097,152-byte ceiling); `fuzz/Cargo.lock` and `tests/corpus/tier1` were unchanged by the gate.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. Two spots: the spec asks for `read_comment` as `pub(crate)` but also for an integration test over its table (resolved through `__test_support`), and "unchanged from the pinned table" for the missing-comment test could be read as re-pinning every warning in a second place.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No decision. The hidden coupling worth listing: three files hold a copy of the tier-1 file list (`tests/properties.rs`, `tests/write.rs`, `tests/corpus.rs` generators) plus a count of 62.

3. **If you did this task again, what would you do differently?**
   — Write the name-only reach tests together with a test that reads the generated bytes behind each name: two generator mutants (N3, N5) survived the reach tests as the spec specified them, and a doubled space before `output` was missing from the grammar table until a mutant showed it.

4. **Which kind of context problem was the worst one above?**
   — none

### Rework 1 (verify round 1 punch list, 1 item)

Tests only; no library logic changed.

- **Item 1, only spaces and tabs are padding.** Added `"\x0blut-rs v1"`, `"\x0clut-rs v1"` and `"\u{a0}lut-rs v1"` to the `NotOurs` list of `read_comment_cases`. Added `other_whitespace_is_not_padding`: the writer writes `#\x0blut-rs v1`, `#\x0clut-rs v`, `#\x0clut-rs v1` and `#\u{a0}lut-rs v1` as they are (exact bytes pinned), they read back into `comments` with the encoding unknown and no `EncodingComment` warning (the no-break space also gives the usual `NonAsciiText`), and a reader-side file `#\x0blut-rs v1: input=unknown output=unknown` is silent in both modes and kept in `comments`. The cube generator's text menu gained `"\x0clut-rs v1"` and `"\u{a0}lut-rs v1"` (both in the clean menu), so W1 and W2 meet them.
- **Cosmetic.** `TextError::EncodingMarker` now displays "would be read as the lut-rs encoding comment", so a `WriteError` reads "comment 3 would be read as the lut-rs encoding comment". `write_error_display_is_pinned` and `encoding_marker_text_is_pinned` hold the exact text.
- **Mutants re-run against the new tests.**
  - V-X3, the writer refusal on `comment.trim_start()`: killed by `other_whitespace_is_not_padding` and `write_properties_on_generated_cubes`.
  - V-R1, `padding_len` also skipping VT: killed by `other_whitespace_is_not_padding` and `read_comment_cases`.
  - V-R1b, `padding_len` also skipping FF: killed by `other_whitespace_is_not_padding`, `read_comment_cases` and `write_properties_on_generated_cubes`.
- **Checks.** `cargo test --locked` on the host and MSRV 1.90, `just gates` (including wasmtime), `just validate` and `just cost-audit` pass. `tokens_total` and `cost.sessions` are untouched.
