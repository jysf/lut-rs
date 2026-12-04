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
  id: HANDOFF-022
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model)
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 7365594            # input 91 + cache creation 211627 + cache read 7070313 + output 83563
  estimated_usd: null              # no list rates for this model in the repo; not invented
  duration_minutes: 11
  branch: feat/spec-007-reader-core
  pr: 40
  completed_at: 2026-12-04
  notes: "Floor: measured from this agent's own transcript (46 deduplicated messages, subagents/ file of this agent) before the handback commit, the advance-cycle run and the CI wait, so it excludes those steps; no sub-agents were spawned. estimated_usd is null because the repo holds no list rates for claude-sonnet-5-5."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-022: <Task Title — same as the spec's title>

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-007`
to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-007-reader-core-tokenizer-own-number-grammar-parseoptions-and-si.md` (read Behaviour and the rule table twice)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-007-build.md`
- **Reviewer brief (OPTIONAL, verify handoffs):** `./guidance/agents/<lens>.md` —
  pick a lens if this review should look at one thing hard. Omit for a
  general review; see `./guidance/agents/README.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md` — this repo's test
  framework, lint quirks, runtime globals and gotchas. Read it; it exists so a
  cold agent doesn't rediscover them (DEC-004 rule 5).

### Decisions that apply

- `DEC-005` — every reader rule and the number grammar. Do not edit it; contradictions go to `guidance/questions.yaml` and the handback.
- `DEC-003` — panic lints are deny-level outside tests; use `get`, iterators and `checked_*`.
- `DEC-010` — a fuzz target arrives in SPEC-010; keep the scanner and number functions callable on arbitrary bytes.
- `DEC-011` — public-friendly content.
- `DEC-012` — tests must run on the MSRV toolchain and under wasmtime.

### Constraints that apply

- `no-unsafe-no-panics` — no `unsafe`, no panic path.
- `zero-runtime-dependencies` — none, including dev-dependencies.
- `test-before-implementation` — write the failing tests first and watch them fail.
- `oracles-shown-red` — each rule-table row is mutated once and its test seen to fail for the stated reason.
- `public-friendly-content`.

### Prior related work

- SPEC-003 (`src/error.rs`, `src/model/`) — style for typed errors, `Display`, and `check_size`.
- SPEC-005 — the corpus manifest (`tests/corpus/tier1/MANIFEST.tsv`) whose lenient and strict columns the rule table mirrors. Decided 2026-12-04: DEC-005 wins over the brief on the two open rows; the line limit does not count the terminator.

## Expected Deliverables

*(For a `verify` handoff, replace this block with the verify contract below.)*

- Code changes implementing SPEC-007's Acceptance Criteria.
- All failing tests in SPEC-007 now passing.
- Any new tests required to cover edge cases.
- A PR against `main` from branch `feat/spec-007-reader-core`.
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

- The public `parse` function, `Cube`, `Body`, `Dialect` (SPEC-008).
- File-level rules: repeated keyword, keyword after data, row count against data, domain order, unknown keywords, `TITLE` quoting, dialect detection, shaper.
- The fuzz target (SPEC-010) and the writer (SPEC-011).
- Any edit to DEC-005, the corpus or the manifest.
- Matching OpenColorIO where it disagrees.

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

- **Branch / PR:** `feat/spec-007-reader-core`, PR #40 (not merged)
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes. Host and MSRV 1.90.0 `cargo test --locked`, wasm32-wasip1 under wasmtime, `just gates` (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps) and `just validate` all pass.
- **Test-first record:** the tests and type stubs were written first; against the stubs 48 of the 56 unit tests failed (the other 8 test code that was already complete: the rule table, the sink, `Display`, the options default, empty input, `column_at`, the std-parser canary, and unknown-keyword). The 7 `tests/parse_core.rs` tests did not get a separate red run because the lib tests failed first and cargo stopped.
- **Probe:** the spec's number probe was re-run on rustc 1.90.0 (MSRV) and the host (rustc 1.100.1 stable). Output was identical between the two and matched every line of the spec's "Verified at design time" paragraph, so no stop was needed.
- **Rule-table rows mutated (14 of 14, each once, each restored):** BOM, CRLF, lone CR, line over 250 bytes, non-ASCII outside a comment, indented comment, trailing comment, blank line, padding, keyword case, number with `+`, number with trailing dot, valid non-ASCII in a comment, invalid UTF-8 in a comment. Rows whose two modes agree (non-ASCII outside a comment, padding, invalid UTF-8) were changed to a different outcome; the others had lenient and strict swapped. Every mutation failed `parse::diag::tests::rule_table_rows` (which pins the whole table) and also failed that rule's own behavioural tests in `lines.rs`, `number.rs` or `keyword.rs`; no mutation left the tests green.

### Cost self-report

- **Tokens (total):** 7,365,594 (floor, see notes)
- **Estimated USD:** null (no list rates for this model in the repo)
- **Duration (minutes):** 11
- **Source of the number:** transcript, deduplicated by `message.id`, largest `output_tokens` per message, this agent's own file only

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - Signatures gained position arguments: `parse_number(token, strict, line, column, sink)`, `declared_3d_rows(size, opts, line, column)`, `declared_1d_rows(...)`, `check_text(bytes, line, column, strict, sink)`. The spec's sketches omit them, but every error needs a line and column.
  - Added crate-internal `check_keyword` (classification plus the `KeywordCase` rule) so that row has a unit test here; the spec leaves the rule to "the caller".
  - `scan_lines` returns `Result<Vec<Line>, ParseError>` and `Line` carries `number`, `offset` (start of the line in the input, after a BOM on line 1), `column` (of the first content byte), `content` and `class`. A `tokens` iterator gives tokens with columns.
  - Integration tests reach the internals through `lut_rs::__test_support` (the spec's first choice); no cleaner route was found. It is `#[doc(hidden)]` and listed as unstable in `docs/api-contract.md`.
  - Choices the spec leaves open, all documented in code and covered by tests: within a line the checks run in the order content (left to right), length, terminator; the 250-byte limit and columns do not count a BOM; `LineTooLong` is reported at column 251; `CRLF` and lone CR at the column of the CR; `NoDigits` is reported where a digit was expected, `BadExponent` at the `e`, `TooLarge` at the token start; `5.e3` is also a trailing-dot case.
- **Follow-up work identified (for SPEC-008):**
  - The scanner strips everything from the first `#` on a keyword or data line as a trailing comment, as the spec says. A quoted `TITLE "a # b"` would be cut at the `#`. SPEC-008 needs either to treat `TITLE` lines specially or the scanner needs a rule for it; I did not decide that here.
  - A size token longer than 10 digits is refused even when its value is small (`00000000017`, 40 zeros), taken literally from the spec; the error then reports the value the digits spell. SPEC-008 may prefer to ignore leading zeros when counting.
  - `ParseErrorKind::TooLarge` is also used when the row count or byte cost does not fit; it cannot happen for sizes up to 256 on any target, so that path has no test.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The function signatures omit the line and column arguments the errors need, the order of checks within one line, and what column some errors take (`NoDigits`, `BadExponent`, the terminator rules). Each was a small choice, but I made them myself and recorded them above; none contradicts DEC-005.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The clippy `arithmetic_side_effects` deny applies to test code too (only unwrap, expect, indexing and panic are allowed in tests by `clippy.toml`), which the toolchain brief does not say; it cost a `#[allow]` with a reason on each test module.

3. **If you did this task again, what would you do differently?**
   — Write the mutation script before the implementation, so each rule-table row is mutated as soon as its first test exists, and keep each shell step simple: this environment refuses compound commands from a worktree-isolated agent, so file edits are better done with the edit tools or a script file.

4. **Which kind of context problem was the worst one above?**
   — actionability

### Rework 4 note (verify round 4, tests only, at 4f73bfe)

- **Tests added to `src/parse/lines.rs` (code unchanged), passing on the unchanged code first:** `title_must_be_a_whole_token` (`TITLE"café"`, `TITLE"a#b"`, `TITLE#x`) and `title_as_another_keywords_value_is_not_the_keyword` (`DOMAIN_MIN TITLE "café"`, `LUT_3D_SIZE TITLE # x`), both modes with exact kind, line, column and content. Named in SPEC-007's Failing Tests list.
- **Mutants built and killed (each alone, then restored):** T24 a token ending at a quote counts as TITLE and T27 a token ending at `#` counts as TITLE (each killed by `title_must_be_a_whole_token`); T26 TITLE recognised as the second token (killed by `title_as_another_keywords_value_is_not_the_keyword` and by every earlier TITLE test).

### Rework 3 note (verify round 3, tests only, at 0d415a3)

- **Tests added to `src/parse/lines.rs` (code unchanged), all passing on the unchanged code first:** `title_rule_needs_title_as_the_first_token`, `title_text_check_covers_text_after_a_hash`, `title_keyword_in_any_case` (Title, tItLe, title, TITLE). The rework-2 tests and these are now named in SPEC-007's Failing Tests list.
- **Mutants built and killed (each alone, then restored):** T20 TITLE recognised as any token on the line (killed by `title_rule_needs_title_as_the_first_token`); T22 TITLE text check stops at the first `#` (killed by `title_text_check_covers_text_after_a_hash`); T18 TITLE matched only as `TITLE` or `title` (killed by `title_keyword_in_any_case`).

### Rework 2 note (verify round 2, tests only, at 758dfac)

- **Tests added to `src/parse/lines.rs` (code unchanged):** `title_after_a_tab`, `title_text_column_counts_padding`, `title_hash_near_the_closing_quote`, `title_after_line_one`, each in both modes with exact kind, line and column, and full content kept (`#` included) in the silent cases. All passed on the unchanged code before any mutant was built.
- **Mutants built and killed (each run alone, then restored):** T03 split on space only (killed by `title_after_a_tab`); T07 text column ignores leading padding and T16 text check skipped when trailing padding exists (both killed by `title_text_column_counts_padding`); T10 a `#` right after a quote stripped and T11 a `#` just before a quote stripped (both killed by `title_hash_near_the_closing_quote`); a `#` after a space stripped (killed by four tests); T12 TITLE recognised only on line 1 (killed by `title_after_line_one`).

### Rework note (verify round 1, punch list at a10942c)

- **Tests added first:** `lone_cr_after_250_bytes_only_warns_lone_cr`, `final_251_byte_line_without_terminator`, `columns_count_leading_padding`, and the four `title_*` tests. On the unchanged code the `title_*` tests and the strict half of the indented-comment case failed; the terminator and padding-column tests passed at once, because the code already counted columns after padding, so they pin behaviour rather than drive a fix.
- **Code changes (`src/parse/lines.rs` only):** a line whose first token is `TITLE` (any case) is text after the keyword: `check_text` runs on the rest and no `#` is stripped, so there is no `TrailingComment`; other keyword lines keep `NonAscii`. In a comment line the text check now runs before the indentation rule, so strict mode reports `Strict(NonAsciiText)` at column 7 for ` # caf\xC3\xA9`, as asked. The surface is unchanged, so `docs/api-contract.md` is untouched.
- **Spec and SPEC-008:** SPEC-007's Behaviour (line scanner, a new `TITLE lines` paragraph, Non-ASCII) and test list updated; a "Carried from SPEC-007" section added to the SPEC-008 outline.
- **Mutants re-run (my own reconstructions; the verifier's L03, L24, L13, L15, L16 definitions were not given to me):** length counting the terminator, length skipped without a terminator, non-ASCII, comment-text and trailing-comment columns ignoring padding, `TITLE` not recognised, `TITLE` text not checked. Each failed at least one of the new tests; the original 14 rule-table mutations were not re-run (the table is unchanged).
