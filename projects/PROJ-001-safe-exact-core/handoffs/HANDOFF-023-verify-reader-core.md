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
  id: HANDOFF-023
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-4-7           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-007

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
  tokens_total: 5458024            # input 77 + cache creation 183469 + cache read 5241416 + output 33062
  estimated_usd: null              # no list rates for claude-opus-5-5 in the repo; not invented
  duration_minutes: 75
  branch: verify/spec-007
  pr: 40
  completed_at: 2026-12-04
  notes: "Floor: this agent's own subagent transcript, 37 messages deduplicated by message.id with the largest output_tokens each, measured before writing this handback and the verify commit, so those last steps are excluded. No sub-agents were spawned."
  synced_at: 2026-12-04
---

# HANDOFF-023: <Task Title — same as the spec's title>

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-007`
to `claude-opus-4-7` (acting as `verifier`) for the **`verify`** cycle.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-007-reader-core-tokenizer-own-number-grammar-parseoptions-and-si.md`
- **Reviewer brief (OPTIONAL, verify handoffs):** `./guidance/agents/<lens>.md` —
  pick a lens if this review should look at one thing hard. Omit for a
  general review; see `./guidance/agents/README.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md` — this repo's test
  framework, lint quirks, runtime globals and gotchas. Read it; it exists so a
  cold agent doesn't rediscover them (DEC-004 rule 5).

### Decisions that apply

- `DEC-005` — every reader rule and the number grammar. `DEC-003` — deny-level panic lints. `DEC-010`, `DEC-011`, `DEC-012`.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- `HANDOFF-022` (build, with its handback) and PR https://github.com/jysf/lut-rs/pull/40.

### Check beyond the acceptance criteria

- **Mutate, do not just run.** The rule table in `src/parse/diag.rs` is the only place that may know lenient from strict. For every row and every other decision in `lines.rs`, `number.rs`, `keyword.rs`, `limits.rs`: ask whether a test can tell the right behaviour from the nearest wrong one that gives the same output. Candidates: the 250-byte boundary on each of 250 plus LF, 250 plus CRLF, 250 plus lone CR and 251; BOM only at byte 0; line numbering after a lone CR; column after a BOM; a trailing comment stripped in lenient mode but its content left in the data; `#` inside a number or keyword token; strict stopping at the first error; per-kind warning dedup keyed by kind and not by position; the magnitude test at exactly `1e37` and just above; `-0` sign bit; `1e-40` subnormal; `5.` and `+5` each in both modes; `.` alone, `-` alone, `1e`, `1e+`, `--1`, `1.2.3`; keyword case with a non-ASCII byte; size tokens `017`, `+3`, `3.0`, empty, 10 and 11 digits; the checked-arithmetic path on a 32-bit `usize`; an `if strict` anywhere outside `diag.rs` (`git grep`). A survivor is a punch-list item.
- **Never-panic claim.** Re-run the byte loops with larger sets; try inputs the builder did not (long runs of one byte, `
` at the very end, a BOM alone, a lone `#`, a line of only tabs, 300 KB of digits, deeply repeated warning kinds). Judge whether the loop in `tests/parse_core.rs` really exercises `scan_lines` and `parse_number`, and not only constructors.
- **Rule table against the manifest.** For every row of the spec's table, read the lenient and strict columns of `tests/corpus/tier1/MANIFEST.tsv` and confirm the outcome agrees (the manifest is the oracle). Report any row the spec table and the manifest disagree on.
- **Test-first evidence.** The builder says `tests/parse_core.rs` had no red run of its own. Judge whether that matters; check each of its tests can fail.
- **Deviations to judge** (HANDOFF-022 handback): extra line and column arguments, `check_keyword`, `scan_lines` returning `Result<Vec<Line>, ParseError>`, `__test_support`, the check order within a line, BOM not counted in the 250-byte limit, positions chosen for `LineTooLong`, `NoDigits`, `BadExponent`, `TooLarge`.
- **Carried to SPEC-008, confirm they are real and recorded:** `#` inside a quoted `TITLE`; size tokens over 10 digits refused even when small; the untested `TooLarge` row-count branch.
- **Scope and hygiene:** nothing in `src/` outside `src/parse/` and `src/lib.rs`; no dependency; `Cargo.lock` unchanged; no home path or username; DEC-005, the corpus and the manifest untouched; `cargo test --locked` on host and MSRV; `just gates`; `just validate`; `docs/api-contract.md` accurate.
- The builder's cost (7.37M) is a floor; do not re-sum it.

## Expected Deliverables

*(For a `verify` handoff, replace this block with the verify contract below.)*

- Code changes implementing SPEC-007's Acceptance Criteria.
- All failing tests in SPEC-007 now passing.
- Any new tests required to cover edge cases.
- A PR against `main` from branch `feat/spec-XXX-<slug>`.
- PR description from `just pr-body SPEC-007 build`: it fills this
  handoff ID, the spec, stage and project IDs, the referenced and new
  `DEC-*`, and the constraints the diff touches (tick the ones you checked).

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered
  honestly (*"nothing was unclear"* is suspicious)?
- Decision drift — run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- For any criterion claiming **runtime behavior** (a component registers, a hook
  fires, a binary resolves on PATH, a config takes effect), confirm the
  *behavioral* surface was exercised — not just the shape validated. That is the
  defect class that escapes (AGENTS.md §12).
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

Explicit list of what this handoff does NOT include. If the receiving agent
thinks any of these need to happen, they should create a new spec in
the stage's backlog, not expand this handoff.

- Editing code or decisions (report; do not fix).
- The public `parse`, `Cube` and file-level rules (SPEC-008 and later), the fuzz target, the writer.
- Pushing, merging, or modifying the PR branch on the remote.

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

- **Branch / PR:** reviewed PR https://github.com/jysf/lut-rs/pull/40 at head a10942c; verify notes on branch `verify/spec-007` (not pushed).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** Mostly. Every criterion has a test that passes, but six mutants survive (below), and one row of the rule table, non-ASCII in a `TITLE` value, cannot be met on top of this scanner.
- **For `verify`:** ⚠ PUNCH LIST (round 1).

**Checks run by the verifier.** `cargo test --locked` on the host (rustc 1.100.1): 56 unit tests, 7 in `tests/parse_core.rs`, all other suites green. `just gates` exit 0. It includes `cargo test --locked` on MSRV 1.90.0, on wasm32-wasip1 under wasmtime 51 (`parse_core` ran, 7 of 7) and on thumbv7m. Also green: `just validate`, `just decisions-audit --changed` (no matching decision) and every CI check on PR 40. `Cargo.toml`, `Cargo.lock`, DEC-005, `tests/corpus/` and the manifest are unchanged against `origin/main`. Only `src/lib.rs` and `src/parse/` changed under `src/`. No home path or username was found. `git grep` finds no `if strict` outside `src/parse/diag.rs`. `docs/api-contract.md` matches the code.

**Rule table against the manifest.** All 14 rows of the spec's table agree with the lenient and strict columns of `tests/corpus/tier1/MANIFEST.tsv`: `bom`, `crlf`, `lone_cr`, `long_line`/`long_line_250`, `non_ascii`, `comment_indented`/`_tab`, `comment_trailing`, `blank_lines`, `whitespace_padding`, `keyword_case`, `number_plus_sign`, `number_trailing_dot`, `comment_non_ascii` and `comment_invalid_utf8`. The table in `outcome` matches the spec row for row.

**Mutants (72 run, each restored with `git checkout`, tree clean afterwards).** All rows of the rule table (D01 to D16), the dedup sink keyed by position, keeping the last and not deduplicating at all (D17 to D19), 25 scanner mutants (L), 13 number-grammar mutants (N), 4 keyword mutants (K) and 11 size-limit mutants (S). Killed: 66. **Survived: 6.**
- L03: the length test counts a lone CR as part of the line. No test covers 250 bytes plus a lone CR.
- L24: the length is checked only when the line has a terminator. No test covers a final line of 251 bytes with no newline.
- L13: the `NonAscii` column ignores leading padding (`column_at(i)` instead of `lead + i`). Every test has the non-ASCII byte on an unpadded line.
- L15: the column passed to `check_text` for a comment ignores the indent. No test has non-ASCII or bad UTF-8 in an indented comment.
- L16: the `TrailingComment` column ignores leading padding. No test has a trailing comment on a padded line.
- S07: removing the 3D `rows * 12` byte-cost check. This cannot be reached for sizes up to 256 on any target, as the builder said. Accepted, but it should be recorded (item 4).

**Probes beyond the builder's tests (temporary test file, removed).**
- All 65,536 byte pairs, every 4-byte word over a 20-byte significant set, 300 KB runs of 12 different bytes, a BOM alone, a partial BOM and 50,000 repeats of a mixed-warning line. No panic; the inputs went through `scan_lines`, each token through `parse_number`, `check_keyword` and `declared_3d_rows`, and the whole input through each function.
- These all behaved as specified: 250 bytes plus a lone CR, the column after a BOM, BOM plus 250 bytes (not too long), a lone `#`, a tabs-only line, `\r\r\n\n` (lines numbered 1 to 3), `1#2`, `LUT_3D#_SIZE`, and 300 KB of digits (lenient `LineTooLong` at column 251, strict `LineTooLong { len: 300000 }`, `parse_number` gives `TooLarge`).
- More cases that behaved as specified: the `f32` one ulp above `1e37` (`TooLarge`), `.`, `-`, `1e`, `1e+`, `--1`, `1.2.3`, `+-1`, `.e1` and `#1` (exact reasons and columns, both modes), and `5.` and `+5` in both modes. `+5.` in strict mode reports the `+` first.
- Keywords with a non-ASCII byte are `None`. Size tokens `017`, `+3`, `3.0`, empty, `4294967296` (10 digits, above `u32`), `0000000256` (10 digits, accepted) and `00000000002` (11 digits, refused) all behave as specified.
- **`TITLE "café"` is refused with `NonAscii` at line 1, column 11 in both modes** (item 3).

**Deviations judged.**
- Accepted: the extra line and column arguments, `check_keyword`, `scan_lines` returning `Result<Vec<Line>, ParseError>`, and `__test_support` (marked doc-hidden and unstable in the api contract).
- Accepted: the check order within a line, the BOM not counted toward 250 bytes, and the positions chosen for `LineTooLong` (column 251), `NoDigits`, `BadExponent` and `TooLarge`. Each is reasonable, documented in code and pinned by tests.
- Test-first: `tests/parse_core.rs` had no red run of its own. That matters little. Its display and trait tests fail on a changed message or a dropped impl, and the never-panic loops drive `scan_lines` and `parse_number` directly on the raw input as well as through tokens, so they test real code and not only constructors.

**PUNCH LIST**
1. Add tests that kill L03 and L24: a 250-byte line ended by a lone CR is accepted with only `LoneCr` (column 251), and a final 251-byte line with no terminator gives `LineTooLong` at column 251 in lenient mode and `LineTooLong { len: 251 }` in strict mode.
2. Add tests that kill L13, L15 and L16, each in both modes:
   - `  \xC3\xA9` gives `NonAscii` at column 3.
   - An indented comment ` # caf\xC3\xA9` gives `NonAsciiText` at column 7, and ` # \xFF` gives `InvalidUtf8` at column 4.
   - `  1 0 0 # x` gives `TrailingComment` at column 9.
3. Non-ASCII in a `TITLE` value. The spec's Behaviour paragraph and DEC-005 say valid non-ASCII in `TITLE` is a lenient warning and a strict error. Today `scan_lines` rejects `TITLE "café"` with `NonAscii` in both modes, before any caller can apply the `TITLE` rule, so SPEC-008 cannot meet the row without changing the scanner. Pick one of these and record it: (a) the scanner treats the rest of a `TITLE` line as text, calls `check_text` on it, and adds a test; or (b) the architect records in `guidance/questions.yaml` and in SPEC-008 that the scanner change belongs to SPEC-008. The `#` inside a quoted `TITLE` has the same cause and should be settled with it.
4. Record the carried items where the next designer will read them. Today they exist only in HANDOFF-022's handback, and SPEC-008 is still a frame stub. Add them to SPEC-008 (or to the stage backlog notes): `#` inside a quoted `TITLE`, non-ASCII in `TITLE` (item 3), size tokens over 10 digits refused even when small, and the `TooLarge` row-count and byte-cost branch that cannot be reached for sizes up to 256 (S07).

### Cost self-report

- **Tokens (total):** 5,458,024 (floor, measured before this handback and the verify commit)
- **Estimated USD:** null (no list rates for claude-opus-5-5 in the repo)
- **Duration (minutes):** about 75
- **Source of the number:** this agent's own transcript (`subagents/agent-*.jsonl`), deduplicated by `message.id`, largest `output_tokens` per message

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by the verifier. The builder's deviations are judged above; all of them are accepted.
- **Follow-up work identified:** punch items 3 and 4 (the `TITLE` text rules at scanner level; record the carried items in SPEC-008).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec says non-ASCII is an error "outside a comment or the `TITLE` value", and it also says "the `TITLE` text is SPEC-008's". The spec never says whether the scanner must leave `TITLE` lines alone, and the builder read it as not.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the mutation script on `--lib` only, to halve the compile time per mutant, and add the padded-line column cases to the handoff's candidate list from the start.

4. **Which kind of context problem was the worst one above?**
   — clarity
