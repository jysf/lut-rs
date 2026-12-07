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
  id: HANDOFF-040
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 9531704            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-012
  pr: 60
  completed_at: 2026-12-06         # YYYY-MM-DD
  notes: "tokens_total is a floor: this verify session's transcript (subagents/agent-ad67543330ea80d56.jsonl), each message.id once at its largest output_tokens, measured just before the final commit (58 messages: input 138, cache creation 211,471, cache read 9,268,252, output 51,843); cache-read dominated. estimated_usd is null: no list rates for claude-opus-5-5 are recorded in the repository. Verdict is a one-item, test-only punch list at 384bcf3."
  synced_at: 2026-12-06
---

# HANDOFF-040: Verify SPEC-012 (the encoding comment), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-012` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-012-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md`. Your checklist is "Behaviour", "Nearest wrong behaviour", "Failing Tests" and "Verify plan".
- **DEC-015** (proposed): `./decisions/DEC-015-encoding-comment-grammar-v1.md`, the grammar and tokens. **DEC-007** is narrowed by it.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-039-build-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md`. Read its handback, its 53 mutants (52 killed, one claimed equivalent) and its deviations.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-004, DEC-005, DEC-007, DEC-009, DEC-010, DEC-014, DEC-015.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- **SPEC-010 and SPEC-011** (`specs/done/`): P2, `same_cube_bits`, `explain_refusal`, `check_write` and the generators, which this spec amends.
- **PR https://github.com/jysf/lut-rs/pull/60:** the build under review, at head `384bcf3`. CI is 15 of 15 green.

### How to run this round

**1. Run every mutant family in this round,** as one family each:
- recognition;
- every grammar edge, including prefix tokens (`acescc`/`acescct`, `gamma2`), versions (`v2`, `v10`) and spacing;
- the departure column, including just past the end of the content;
- each reader row, in both modes;
- the writer's line 0, its place, and the `EncodingMarker` order;
- P2 as amended, in both directions;
- `same_cube_bits`, `same_shape` and `explain_refusal`;
- the generators' reach and their content.
Include every item in "Nearest wrong behaviour", and an order mutant for every "X before Y". Start from the builder's mutant list: re-run a sample of its kills (at least 10, across families) and add what it missed. Write your own mutants; do not reuse the builder's.

**2. Inject at least two real faults** in a copy of the code, different from the builder's `acescct` one. Suggestions:
- a departure column off by one only on indented comments;
- `from_token` accepting a trailing `/`;
- the writer emitting line 0 after a `TITLE`.
Check what finds each one: `tests/encoding.rs`, `tests/properties.rs`, or a 60-second `parse_write_parse` run.

**3. Apply the stop rule.** A survivor goes on the punch list only if it changes:
- the result or a warning for real input;
- the written bytes;
- a refusal for a `Cube` a caller can build.
Record the rest as accepted residue, with one line each.

**4. Also check:**
- **The builder's equivalent N6** (`GOOD_TEXTS` letting a marker comment into the clean menu). The signal `equivalence-needs-two-faults` applies: try your own two-fault inputs.
- **The builder's deviations.** Judge each:
  - `read_comment`, `Candidate` and `padding_len` are `pub` through `__test_support`;
  - the variant names;
  - `encoding::comment_text`;
  - `missing_comment_is_silent`, gated off on WASI;
  - the generator's `pick(9)`;
  - the six extra tests.
- **One owner.** `git grep` for the token strings: they must appear only in `src/encoding.rs` (and in tests, docs and DEC-015).
- **Never an error.** No path makes the encoding comment a `ParseError`, beyond the existing text and indentation rules.
- **The fixtures.** Read all seven by eye. Check the manifest's seven added lines (and that nothing else changed), the pinned positions, and `observe_ocio.sh` on the seven in native mode.
- **Docs:** `docs/api-contract.md` (the Model row, the `EncodingComment` warning row, `EncodingMarker`, line 0) and `docs/data-model.md`. `api_contract_lists_every_kind` must pass.
- **Gates, run yourself:**
  - `cargo test --locked` on the host and on MSRV 1.90, and the wasm strategy;
  - `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`;
  - `just gates`, `just validate`, and `just decisions-audit --changed main`;
  - `gh pr checks 60`.
- **Cost:** the builder's figure (41.89M, re-measured) is a floor; do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Changing DEC-015's vocabulary.
- Matching what OCIO accepts where the manifest records otherwise.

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

- **Branch / PR:** PR https://github.com/jysf/lut-rs/pull/60 at head `384bcf3`, reviewed on local branch `verify/spec-012` (not pushed).
- **Completed at:** 2026-12-06
- **All acceptance criteria met?** All but one gap in "Nearest wrong behaviour"/recognition: which bytes count as padding before the marker is unpinned (punch item 1). The code itself is correct on every input I probed.
- **For `verify`:** ⚠ PUNCH LIST (one item, test-only), at `384bcf3`.

### Verdict

**⚠ PUNCH LIST**

1. **Pin that only spaces and tabs are padding before `lut-rs v`, in the reader and in the writer's refusal.** Two mutants survive every test, and each changes a warning or a refusal for an input a caller can produce:
   - *Writer (V-X3).* The refusal tests `comment.trim_start().starts_with("lut-rs v")`, so any Unicode whitespace counts as padding. Input: a `Cube` with `comments = ["\u{a0}lut-rs v1"]` (or `"\x0blut-rs v1"`, or `"\x0clut-rs v"`). Today `write` writes `#\u{a0}lut-rs v1`, which is correct because the reader keeps it as an ordinary comment. Under the mutant it is refused with `EncodingMarker`, and no test fails: `explain_refusal` trims only `' '` and `'\t'`, but no generated `TEXTS` entry has another whitespace byte.
   - *Reader (V-R1).* `padding_len` also skips `\x0b`. Input: `#\x0blut-rs v1: input=unknown output=unknown` followed by a valid body. Today it is silent in both modes: the comment is kept, and `encoding` is UNKNOWN. Under the mutant it warns `EncodingComment` at 1:2, and no test fails.
   - **Fix (tests only):**
     - add `"\x0blut-rs v1"` and `"\u{a0}lut-rs v1"` to the `NotOurs` list in `read_comment_cases`;
     - add a "written as it is" case for `"\u{a0}lut-rs v1"` and `"\x0clut-rs v"` in `encoding_marker_refused`, or add such an entry to the cube generator's `TEXTS`/`GOOD_TEXTS`.
   - No code change is needed.

### Mutant families (each built, run with `cargo test --locked --no-fail-fast`, restored; harness checked every edit applied exactly once)

There were 70 runs: 50 of my own mutants, 13 re-runs of builder mutants, 5 two-fault combinations and 4 real faults.

| Family | Mutants | Killed | Survived |
|---|---|---|---|
| recognition | V-R1 `\x0b` counted as padding; V-R2 marker `lut-rs v1`; V-R3 at most one padding byte skipped; V-R4 marker anywhere in the text | 3 | V-R1 (punch 1) |
| grammar | V-G1 case-insensitive bytes; V-G2 tie rule `>=`; V-G3 trailing spaces tolerated; V-G4 forms tried in reverse order; V-G5 `from_token` with `<=`; V-G6 Display swaps primaries and transfer; V-G7 `gamma26` printed as `gamma2`; V-G8 HEAD without the space after `:` | 6 | V-G2, V-G4 (equivalent) |
| departure column | V-D1 furthest = last token's; V-D2 literal fails at its start; V-D3 space fails at the last form's offset; V-D4 truncation capped at len-1; V-D5 duplicate at padding-1; V-D6 malformed +1 | 6 | none |
| reader rows (both modes) | V-W1 malformed marks the encoding read; V-W2 first only if no prior comments; V-W3 strict flag forced false; V-W4 malformed after data warns; V-W5 encoding set only in lenient mode; V-W6 any `lut-rs` mention warns | 5 | V-W3 (equivalent) |
| writer | V-X1 line only when both sides known; V-X2 sides swapped; V-X3 Unicode-trim refusal; V-X4 line only in Adobe; V-X5 marker checked in a second loop (cross-comment order); V-X6 trailing space on line 0 | 5 | V-X3 (punch 1) |
| P2 amended | V-P1 lenient BlankLine allowed; V-P2, V-P3 one-direction subset; V-P4 cube comparison dropped; V-P5 strict UnknownKeyword allowed | 5 | none |
| same_cube_bits / same_shape / explain_refusal | V-C1 input side only (same_cube_bits); V-C2 output side only (same_shape); V-C3 explain trims spaces only; V-C4 explain marker `lut-rs v1` | 3 | V-C2 (residue) |
| generators | V-N1 two-spaces entry valid; V-N2 tab entry becomes space; V-N3 trailing-text entry valid; V-N4 mood 0 never draws encoding entries; V-N5 cube output = input; V-N6 after-data line `v2`; V-N7 duplicate never counted; V-N8 3/4 both-unknown; V-N9 `"\tlut-rs v"` text loses its `v` | 7 | V-N6, V-N9 (residue) |
| builder sample re-run | R1, R3, G3, G4, D2, W2, W5, X3, X6, C4, C6, N3, N6 | 12 | N6 (as claimed) |

Totals: 50 own mutants, 42 killed and 8 survived; 13 builder re-runs, 12 killed and 1 survived (N6).

Survivors:
- **Punch:** V-R1 and V-X3 (item 1).
- **Accepted residue:**
  - V-G2: no table holds the same token twice, so a tie cannot happen.
  - V-G4: the four forms start with different bytes (`u`, `d`, `l`, `s`), so their order cannot matter.
  - V-W3: `Rule::EncodingComment` gives `Warn` in both modes, so the strict flag does not matter.
  - V-C2: `same_shape` only serves the `Fixed` route. Line 0 does not depend on precision, and `same_cube_bits` (killed V-C1) checks both sides on the `RoundTrip` route.
  - V-N6: a comment after the first data row is dropped whatever its text. V-W4, which would make such a comment warn, is killed by `encoding_after_data_ignored`.
  - V-N9: the tab-led refusal is pinned by `encoding_marker_refused`, and V-C3 (tab not trimmed) is still killed by `explain_refusal_knows_the_encoding_marker`.
  - Builder N6: see below.

**"X before Y" order mutants:**
- text checks before recognition: by construction, as the builder says; my probes of the two-fault inputs agree;
- first well-formed before a later one: V-W2 and builder W2 killed, and a malformed comment followed by a valid one gives the encoding of the valid one, per my probe;
- `TooLong` before `EncodingMarker`: B-X6 killed;
- the marker across comments: V-X5 killed;
- line 0 before the comments: B-X3 killed;
- line 0 before `TITLE`: F-C killed.

### Real faults injected (in place, restored)

- **F-A, departure column +1 only on indented comments:** found by `tests/encoding.rs::indented_encoding_comment`. Fuzz cannot see it: P2 is vacuous because strict refuses the indentation.
- **F-B, `from_token` accepts a trailing `/`:** found by `tests/encoding.rs::from_token_refuses`. The reader and writer never call `from_token`, so the fuzz targets cannot reach it.
- **F-C, line 0 emitted after `TITLE`:** found by `write_encoding_line_pinned`, `write_unknown_side` and `generators_reach_the_encoding_paths`. The round trip still holds under this fault, so `parse_write_parse` cannot find it; only the pinned bytes do.
- **F-D, `hlg` written as `"hlg "`:** found by `tokens_are_pinned`.

I did not run a 60-second `parse_write_parse` on these: the tests found all four, and each fault is outside what the fuzz properties check. The builder's F1 run covers that route.

### N6 and the two-fault inputs

N6 is equivalent, as claimed. I re-ran it (it survives), then paired it with a second fault, and all three pairs were killed:
- with V-X2 (sides swapped in the writer);
- with V-C3 (oracle tab trim);
- with a writer refusal that skips comments containing `display`.

I also paired V-N5 with V-X2 and V-N4 with a count-only P2; both were killed.

### Deviations, judged

- **`read_comment`, `Candidate`, `padding_len` public through the doc-hidden `__test_support`:** accept. It is the existing pattern, and the `encoding` module stays private.
- **Variant names:** accept. They are consistent CamelCase of the tokens.
- **`encoding::comment_text`:** accept. It strengthens one ownership: `git grep` finds no token or framing string in library code outside `src/encoding.rs`, beyond doc comments in `lib.rs` and `model/cube.rs`. `fuzz/src/check.rs` restates `lut-rs v` as an independent oracle, which is intended.
- **`missing_comment_is_silent` gated off WASI:** accept. It reads the corpus, and `parse_matches_pinned_outcomes` still pins every warning.
- **Generator `pick(9)`:** accept. No generated byte is pinned, and every reach test passes.
- **Six extra tests:** accept. Each killed at least one of my mutants:
  - `cube_comparison_covers_the_encoding`: V-C1;
  - `explain_refusal_knows_the_encoding_marker`: V-C3, V-C4;
  - `generator_encoding_comments_are_what_they_claim`: V-N1 to N3;
  - `generators_reach_the_encoding_paths`: V-N4, V-N5, V-N8;
  - `check_write_red_encoding_round_trip`: V-X1, V-X2;
  - `encoding_marker_text_is_pinned`: pinned text.
- **Observation, not a punch:** the `WriteError` text reads `comment N comment would be read as ...`, with "comment" twice, because it is the spec's reason text after the field prefix. It is cosmetic; a later spec may reword it.

### Other checks

- **Never an error:** in strict mode the probes give only `Warn`. Indentation, `NonAsciiText`, `InvalidUtf8`, CRLF, lone CR, BOM and `LineTooLong` stay the existing errors (strict), and a well-formed comment still sets the encoding under CRLF, lone CR and BOM in lenient mode. A trailing space makes the comment malformed (1:59), as the grammar says.
- **Fixtures:**
  - I read all seven by eye: the bytes are as the spec's table says.
  - The manifest diff is exactly seven added rows.
  - The pinned positions are 2:32, 1:11 and 2:3.
  - `observe_ocio.sh` in native mode gives `accept` with no message for all seven.
- **Docs:** `api-contract.md` has the Model row, the `EncodingComment` row, `EncodingMarker` in comment order and line 0. `data-model.md` lists `encoding`. `api_contract_lists_every_kind` passes.
- **Gates, run locally:**
  - `just gates` (fmt, clippy, test, MSRV 1.90.0, nostd, wasm-build, wasm-test on wasmtime 51, deny, zero-deps): pass, nothing skipped;
  - `just validate`: pass;
  - `just decisions-audit --changed main`: advisory only, DEC-015 and others listed; consistent;
  - `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`: pass. `parse` 1,245,457, `parse_structured` 1,597,132 and `parse_write_parse` 771,169 runs in 61 s, with no crash, `memory_bound` within its ceilings and the lock unchanged.
- **CI:** `gh pr checks 60` shows 15 of 15 passing at `384bcf3`.

### Cost self-report

- **Tokens (total):** see `tokens_total` in the front matter. It is a floor, measured before the final commit.
- **Estimated USD:** null (no list rates recorded for claude-opus-5-5)
- **Duration (minutes):** about 75
- **Source of the number:** the session transcript, deduplicated per `docs/cost-tracking.md` "Measuring a cycle"

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier.
- **Follow-up work identified:** none beyond punch item 1. Optionally, reword the doubled "comment" in the `EncodingMarker` display text in a later spec.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The stop rule's "a `Cube` a caller can build" is broad. A Unicode-whitespace-led comment is buildable but unlikely, and I read the rule literally.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. DEC-015 says "spaces and tabs", and that sentence is what the gap is measured against.

3. **If you did this task again, what would you do differently?**
   — Write a mutant for every character class a recognition rule names, and for its complement, before writing the per-family mutants.

4. **Which kind of context problem was the worst one above?**
   — clarity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
