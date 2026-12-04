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
  id: HANDOFF-029
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-008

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
  agent: claude-opus-5-5           # message.model in the transcript
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript
  tokens_total: 10997622           # input 158 + cache creation 232504 + cache read 10704086 + output 60874 over 60 messages, a floor
  estimated_usd: null              # no list rates for claude-opus-5-5 in the repo; not invented
  duration_minutes: 75
  branch: verify/spec-008
  pr: 44
  completed_at: 2026-12-04
  notes: "Round 1 punch list: 4 items, all missing tests (the code is right on each). 156 mutants, 139 killed, 17 survivors: 4 punch-listed, 13 accepted residue."
  synced_at: 2026-12-04
---

# HANDOFF-029: Verify SPEC-008 (Adobe parser), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-008` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-008-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md` (the token-end and rule-owner table, the pinned outcomes, "Nearest wrong behaviour" and "Verify plan" are your checklist)
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-028-build-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md` (read its handback and the builder's mutant list)
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-005` (every reader rule), `DEC-004` (`Cube`, `Body`, validated tables), `DEC-003` (deny-level panic lints), `DEC-009` (manifest as oracle, shown red), `DEC-010`, `DEC-011`, `DEC-012` (MSRV and wasmtime).

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- SPEC-007 and HANDOFF-023 to HANDOFF-027 (`specs/done/`, `handoffs/`): five verify rounds, almost all on one rule's edges found one at a time. This round is designed to avoid that.
- PR https://github.com/jysf/lut-rs/pull/44 (build).

### How to run this round (new process rules from SPEC-007)

**1. Mutant families, all in this round.** For every rule in the spec, list every edge as ONE mutant family and run the whole family now, not one edge per round. For each rule the family covers: where the token starts, where it ends (the end delimiter: space, tab, quote, `#`, end of content, terminator), its spelling and case, its position on the line and in the file (header, first data row, after data, last line, with and without a final terminator), and both modes. The families to cover are the spec's "Verify plan" list: words as numbers, unknown keywords, Resolve keywords and the second size keyword, repeat, keyword-line order, `TITLE` (every row of its table), comments (header/data boundary included), value counts, domain, missing size and the end-of-input position, row count, keyword after data, streaming and error order, size tokens, the manifest comparison and the pinned table. Include every item of "Nearest wrong behaviour". Start from the builder's mutant list in HANDOFF-028; re-run a sample of its kills to check them, and add what it missed.

**2. Stop rule.** A surviving mutant goes on the punch list only if it changes the output (result, error kind, line, column, warnings, or any `Cube` field) for input a real `.cube` file could contain. An equivalent mutant, or one that only differs on input no real file would hold, is recorded in the handback as accepted residue, with one line saying why. Do not punch-list residue.

**3. Also check:**
- The pinned table against the committed bytes and the manifest: read at least the rows the scanner does not decide (domain, rows, title, unknown, repeat, after data, Resolve) and confirm each position by hand.
- The builder's four survivors (`T13`, `D3b`, `Rc6`, `Rc7`): agree or disagree that each is equivalent; `Rc7` (reserve up front) is checked by reading the code.
- Memory: the parser holds no vector of lines; `reserve` uses `min(declared, remaining / 6 + 1)`; `scan_lines` is only a collector over `LineScanner`.
- No `if strict` outside `diag.rs` (`git grep`).
- Never-panic: re-run the byte loops through `parse` with inputs the builder did not try (a size header followed by long runs of one byte, a lone `"` after `TITLE`, `TITLE` alone at end of input without a terminator, 300 KB of digits, many unknown keywords).
- Scope and hygiene: no dependency, `Cargo.lock` unchanged, no home path or user name, DEC-004 and DEC-005 untouched, exactly two manifest lines changed, `cargo test --locked` on host and MSRV 1.90, the wasm strategy, `just gates`, `just validate`, `just decisions-audit --changed main`, `docs/api-contract.md` and `docs/data-model.md` accurate.
- Deviations: `is_padding` in `lines.rs` made `pub` for the reader; `Rule::DomainInverted` through `decide`. Judge them.
- The builder's cost (24.57M) is a floor; do not re-sum it.

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered honestly?
- Decision drift — run `just decisions-audit --changed main`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code: report, do not fix.
- The Resolve dialect (SPEC-009), the error taxonomy and fuzzing (SPEC-010), the writer (SPEC-011).
- Matching OpenColorIO where it disagrees (`corpus-ocio-accept-reject`).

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

- **Branch / PR:** PR #44 reviewed at head `2dc83ec` on local branch `verify/spec-008` (not pushed).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** no: four rules from "Order of errors", "Repeat" and "Keyword after data" have no test that tells the right behaviour from a wrong one (punch list below). The parser gives the spec's answer on every one of them; only the tests are missing.
- **For `verify`:** ⚠ PUNCH LIST

**Punch list (each input passes on `2dc83ec` and fails under the named mutant; checked by running both):**

1. **TITLE: repeat checked before the value.** Strict `TITLE "a"\nTITLE b\nLUT_3D_SIZE 2\n` must be `RepeatedKeyword` at (2, 1). Mutant O4 (TITLE quoting decided before the repeat check) gives `Strict(UnquotedTitle)` at (2, 7) and no test fails. `repeat_before_value` covers only `LUT_3D_SIZE`; add the TITLE case (strict, second title unquoted or with trailing text).
2. **The domain is checked at the first data row, ahead of later errors in the data.** `LUT_3D_SIZE 2\nDOMAIN_MIN 0 1 0\nDOMAIN_MAX 1 0 1\nnan 0 0\n` must be `BadDomain { Inverted { channel: 1 } }` at (3, 14) in both modes. Mutant D12 (domain checked only at the end of input, before the row count) gives `BadNumber { BadCharacter }` at (4, 1) and no test fails: every domain test has no later error in the data.
3. **A keyword after data has no value conversion.** Lenient `LUT_3D_SIZE 2` + the eight rows + `LUT_3D_SIZE 999` must be `Ok` with exactly `[KeywordAfterData (10, 1)]`. Mutant K8 (the value of an ignored `LUT_3D_SIZE` converted) gives `SizeOutOfRange` and no test fails: `keyword_after_data_ignored` uses a valid value (`LUT_3D_SIZE 3`). Add a bad value (`999`, or `DOMAIN_MAX 1 1` for the count).
4. **Per line, the scanner rules then the reader rules, before the next line is scanned.** Lenient `LUT_3D_SIZE 2\nFOO 1\n# café\n` + the eight rows must warn `[UnknownKeyword (2, 1), NonAsciiText (3, 6)]` in that order. Mutant S3 (the scanner reads line N+1 before the reader handles line N) reverses them, and also turns `LUT_3D_SIZE 2\nLUT_3D_SIZE 2\n0 0 é\n` from `RepeatedKeyword` (2, 1) into `NonAscii` on line 3; no test fails because `errors_in_file_order` puts its second error seven lines away. Add an adjacent-line case.

### Mutant families run (156 mutants, 139 killed, 17 survived; every mutation restored, `git diff -- src tests` clean)

Families and counts (killed/total): words as numbers W 8/9; unknown keywords U 12/12 (U5 is the sink's once-per-kind dedupe, since the reader cannot bypass it); Resolve and second size R 7/9; repeat P 10/10; keyword-line order O 4/7; TITLE T 25/26; comments C 8/8; value counts V 11/11; domain D 14/16; missing size and end of input M 9/9; row count Rc 9/13; keyword after data K 6/7 (K1 is D6); streaming and order S 2/3; size tokens Z 3/3; manifest and pinned table X 3/5; rule-table rows RT 8/8. The builder's sample re-run (W1-W7, U1-U6, R1-R5, P1-P6, O1-O3, T1-T12, C1-C7, V1-V6, D1-D10, M1-M2d, Rc1-Rc8, K2-K6, S1-S2, Z1-Z2, X1, RT): all killed as the builder reported. New ones added beyond the builder's list: W8, W9, U9-U11, R6-R8, P7, P8, O4-O7, T4d, T4e, T5c, T7c, T11b, T14-T17, C1b/C1c (both boundary directions), V1c, V1d, V7, V8, D3c, D11, D12, M2e, M3-M5, Rc9-Rc11, K7-K9, S3, Z3, X2-X5.

Punch-listed survivors: O4, D12, K8, S3 (above).

Accepted residue (13), one line each:

- `W9` (number word matched as a suffix, so `X_NAN` becomes a row): only a keyword ending in `nan`/`inf`/`infinity` tells; no real `.cube` keyword does. The prefix mutant (W3) is killed.
- `R7`, `R8` (one Resolve keyword left out of the early check): equivalent; the match's own Resolve arm returns `Unsupported` at the same column, and `mark_seen` is false for them.
- `O6` (second size checked before the repeat): equivalent; a second size keyword is always the first of its own kind.
- `O7` (repeat checked before Resolve): equivalent; `mark_seen` returns false for Resolve keywords.
- `T13` (builder's): agree, equivalent; the scanner trims trailing padding from a `TITLE` line, so `padding < after.len()` equals `!after.is_empty()`.
- `D3b` (builder's): agree, equivalent; `DOMAIN_MIN` and `DOMAIN_MAX` are on different lines (a repeat is an error), so line numbers never tie.
- `Rc6` (builder's): agree, equivalent in output; extra rows always end in `RowCount` before the table is built. Memory stays proportional to the input.
- `Rc7` (builder's, code review): agree; `reader.rs:346-348` reserves `declared.min(remaining / 6 + 1)` from the first row's offset, and only once.
- `Rc9` (too few rows not checked): equivalent; `from_table` then refuses with `TableError::Length`, mapped to the same `RowCount { expected, found }` at the size token.
- `Rc11` (number-word rows not counted): equivalent; such a row always fails `parse_number` on its first token, so it never reaches the count.
- `X3`, `X4` (pinned-versus-manifest class check and the missing-pin report turned off): test-side only, no parser output changes; the pinned and manifest columns agree today (checked by `parse_matches_manifest` and by hand below). Worth a red case in a later round, not a punch item.

### Other checks

- **Pinned table by hand** against the committed bytes and the manifest: `domain_min_ge_max` (3, 14) ch 1, `domain_min_eq_max` (3, 16) ch 2, `title_unquoted` (1, 7), `keyword_unknown` (2, 1), `keyword_repeated` (2, 1), `keyword_after_data` (10, 1), `rows_short` {8, 7} at (1, 13), `rows_extra` {8, 9} at (10, 1), `rows_1d_wrong` {2, 3} at (4, 1), `domain_and_range` (4, 1), `input_range_only` (2, 1), `shaper_3d` (2, 1): all correct.
- **Memory:** `Reader` holds no lines; `parse` walks `LineScanner::next_line` once; `scan_lines` is only a loop over `LineScanner`; `reserve` is as above.
- **No `if strict` outside `diag.rs`:** `git grep` finds none; the reader passes `strict` only to `decide`, `check_keyword` and `parse_number`.
- **Never-panic probes (new, run through `parse` in both modes, throwaway test not committed):** a size header followed by runs of 1, 2, 7, 300 and 10 000 copies of each of the 256 byte values, and the same after `TITLE `; `TITLE "` with and without a terminator; bare `TITLE` at end of input (lenient `MissingSize` (1, 6), strict `Strict(UnquotedTitle)` (1, 6)); 300 KB of digits alone, after a header, and as a size token; 100 000 unknown keywords; 200 000 rows; a million newlines. No panic.
- **Deviations judged:** `is_padding` made `pub` (crate-internal module, `pub(crate) mod lines`): fine, it avoids a second definition of padding. `Rule::DomainInverted` through `decide` with the real sink: fine and better than a direct error, because the RT mutants show it.
- **Scope and hygiene:** no dependency; `Cargo.toml` and `Cargo.lock` unchanged; no home path or user name in the diff; `decisions/` untouched; the manifest diff is exactly the two note cells, with the spec's text; the README sentence is updated.
- **Gates (all on `2dc83ec`):** `ci/gates.sh` fmt, clippy, test (default, `--no-default-features`, `--features std`), msrv (rustc 1.90.0), nostd, wasm-build, wasm-test (wasmtime 51.0.0: `tests/parse.rs` 75 and `tests/parse_core.rs` 8 ran; `tests/corpus.rs` 0, host-only), deny and zero-deps all exit 0 with `REQUIRE_ALL=1`; `just validate` passes; `just decisions-audit --changed main` is advisory only (DEC-009 for the manifest and README edits, which are the ones the spec asks for).
- **Docs:** `docs/api-contract.md` and `docs/data-model.md` match what landed.

### Cost self-report

- **Tokens (total):** 10997622 (input 158 + cache creation 232504 + cache read 10704086 + output 60874 over 60 messages, a floor: measured before the final commit)
- **Estimated USD:** null (no list rates for the model in the repo)
- **Duration (minutes):** about 75
- **Source of the number:** harness transcript, measured per docs/cost-tracking.md (each message.id once, its largest usage)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in behaviour; the four gaps are missing tests.
- **Follow-up work identified:** none new; a red case for the pinned-versus-manifest agreement check (X3/X4) could ride along with the punch-list tests.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The "Order of errors" section states the per-line order (scanner rules, then this spec's rules for that line), but "Nearest wrong behaviour" only lists the whole-file version (scan everything first), so the adjacent-line variant was not in the builder's list.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write the order mutants first (every "X before Y" in the spec, and every "checked at A, not at B"): all four survivors are of that kind, and they were the only ones that needed thought.

4. **Which kind of context problem was the worst one above?**
   — none
