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
  id: HANDOFF-026
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-4-7           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                  # pending | accepted | completed | rejected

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 3904983               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 10
  branch: verify/spec-007
  pr: https://github.com/jysf/lut-rs/pull/40
  completed_at: 2026-12-04               # YYYY-MM-DD
  notes: "Floor: own transcript (agent-a01a2b1de63972c15.jsonl), deduplicated by message.id, largest output_tokens per message, measured before the handback edit and the verify commit. USD null: no list rates for claude-opus-5-5 in the repo."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-026: Reader core: tokenizer, own number grammar, `ParseOptions` and size limits (verify round 4)

## Delegation Summary

One sentence: `claude-opus-4-7` (acting as `architect`) hands `SPEC-007`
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

### Round 4: what to check

Round 3 (HANDOFF-025, PUNCH LIST at 0d415a3: tests only) and rework 3 (HANDOFF-022 handback, head 4f73bfe, PR 40) are your inputs. Read the round-3 handback first. Rework 3 changed no code, only tests in `src/parse/lines.rs`, SPEC-007's Failing Tests list and the handoff note.

- **Confirm no code changed:** `git diff 0d415a3 4f73bfe -- src` must touch only `#[cfg(test)]` code in `src/parse/lines.rs`.
- **Re-run your own T18, T20, T22** against 4f73bfe with your own definitions. Each must die for the stated reason. Then re-run T03, T07, T10, T11, T12, T16 once more. T13, T14, O03 and S07 stay accepted.
- **Judge the three new tests** for exact kind, line, column and content in both modes, and try two or three more nearest-wrong mutants of the TITLE rule that you have not tried (for example a TITLE token followed directly by a quote with no space, `TITLE"x"`; a keyword that starts with `TITLE` such as `TITLES`; `TITLE` as a value of another keyword). Do not invent a new round for equivalent mutants: record them as equivalent.
- **Regression:** re-run a third of the 72 round-1 mutants plus the probes on the new head.
- **Spec text:** confirm SPEC-007's Failing Tests list names the seven new tests and that its Behaviour text still matches the code.
- **Scope and hygiene** as in round 3. The builder's costs (7.37M, 4.02M, 2.29M, 2.10M) are floors; do not re-sum them.
- If the only survivors are equivalent or already accepted, APPROVE and say so.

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

- **Branch / PR:** reviewed PR https://github.com/jysf/lut-rs/pull/40 at head 4f73bfe; verify notes on branch `verify/spec-007` (not pushed).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** The code is right on every case probed, and all three round-3 survivors (T18, T20, T22) now die for the stated reason. Three new nearest-wrong `TITLE` mutants, built from the cases this handoff named, survive. Each changes observable output and no test catches it, so none is equivalent. Tests only again; no code change needed.
- **For `verify`:** ⚠ PUNCH LIST (round 4).

**No code changed.** `git diff 0d415a3 4f73bfe -- src` touches only `src/parse/lines.rs`, one hunk at line 804 (+40 lines), inside `mod tests` (`#[cfg(test)]` is at line 310). The other files in the commit are the HANDOFF-022 rework-3 note and one line in SPEC-007's Failing Tests list. `git diff --check` is clean. The merged branch's `src/` equals 4f73bfe.

**Checks run by the verifier.** `cargo test --locked` in a clean clone at 4f73bfe: 70 unit tests (67 plus the 3 new ones), 7 in `tests/parse_core.rs`, all other suites green. `just gates` exit 0, including MSRV rustc 1.90.0, wasm32-wasip1 under wasmtime 51.0.0 and thumbv7m. `just validate` exit 0. Every CI check on PR 40 is green at 4f73bfe, and the PR is mergeable. Scope against `origin/main` is unchanged from round 3: `docs/api-contract.md`, `src/lib.rs`, `src/parse/`, `tests/parse_core.rs`, the SPEC-007 text and timeline, the SPEC-008 outline and HANDOFF-022. `Cargo.toml`, `Cargo.lock`, `decisions/` and `tests/corpus/` are untouched.

**Round-3 survivors, re-run with my own definitions** (`mutate_r3.py`, unchanged, run via `mutate_r4.py`):
- T18 (`TITLE` matched as `TITLE` or `title` only) is killed by `title_keyword_in_any_case`.
- T20 (`TITLE` recognised as any token on the line) is killed by `title_rule_needs_title_as_the_first_token`.
- T22 (the `TITLE` text check stops at the first `#`) is killed by `title_text_check_covers_text_after_a_hash`.
- T03, T07, T10, T11, T12 and T16 are still killed. T13, T14, O03 and S07 survive as before and stay accepted.

**The three new tests, judged.** All use `assert_warns_then_errors` or `assert_errors_both`, so each checks exact kind, line and column in both modes. Columns are right: `LUT_3D_SIZE 2 # TITLE "x"` gives `TrailingComment` at 15 and `LUT_3D_SIZE 2 TITLE # x` at 21, with contents `LUT_3D_SIZE 2` and `LUT_3D_SIZE 2 TITLE`. `TITLE "a" # caf\xC3\xA9` gives `NonAsciiText` at 16 with the `#` kept, and `TITLE "a" # \xFF` gives `InvalidUtf8` at 13. `Title`, `tItLe`, `title` and `TITLE` each give `NonAsciiText` at 11 and class `Keyword`. SPEC-007's Failing Tests list names all seven rework-2 and rework-3 tests. Its `TITLE` paragraph ("first token is the keyword `TITLE` (matched ignoring case)", `check_text` on everything after the keyword token, no `#` stripped) still matches `scan_line`.

**Regression.** I re-ran all 102 mutants, not a third: the 72 round-1 mutants, T01 to T23, O01 to O03 and the four new ones below. 95 are killed. The survivors are S07, T13, T14 and O03 (all accepted) and three new ones. `git status src` was clean after the run.

**Probes** (temporary test file in a separate clone at 4f73bfe, never committed):
- Never-panic probes found no panic. They covered all 65,536 byte pairs in both modes, and 2,342,560 four-byte-word scans over the round-3 22-byte set and five prefixes.
- `TITLE` edge cases at 4f73bfe are all correct per the spec (the first token is delimited by spaces and tabs only):
  - `TITLE"caf\xC3\xA9"` gives `NonAscii` at column 10 in both modes.
  - `TITLE"a#b"` gives `TrailingComment` at column 8, with content `TITLE"a`.
  - `TITLES "caf\xC3\xA9"` gives `NonAscii` at column 12.
  - `TITLES "a # b"` gives `TrailingComment` at column 11.
  - `LUT_3D_SIZE TITLE # x` gives `TrailingComment` at column 19.
  - `DOMAIN_MIN TITLE "caf\xC3\xA9"` gives `NonAscii` at column 22.
  - `TITLE#x` gives `TrailingComment` at column 6, with content `TITLE`.
  - A bare `TITLE` is silent.
  - `title\t#\xC3\xA9` gives `NonAsciiText` at column 8, with the `#` kept.

**New mutants (each applied alone, restored):**
- T25 (a token that starts with `TITLE`, such as `TITLES`, counts as `TITLE`) is killed by `title_rule_is_only_for_the_title_keyword`.
- **Survived, and real** (each confirmed by applying it in the probe clone):
  - T24: the first token also ends at a `"`, so `TITLE"x"` counts as `TITLE`. `TITLE"caf\xC3\xA9"` becomes lenient `NonAsciiText` at column 10 instead of `NonAscii` in both modes, and `TITLE"a#b"` loses its `TrailingComment`. No test has `TITLE` followed directly by a quote.
  - T26: `TITLE` as the second token, the value of another keyword, also counts. `DOMAIN_MIN TITLE "caf\xC3\xA9"` becomes lenient `NonAsciiText` instead of `NonAscii`, and `LUT_3D_SIZE TITLE # x` loses its `TrailingComment` and keeps `# x` in its content. The round-3 test has `TITLE` as the third token only.
  - T27: the first token also ends at a `#`, so `TITLE#x` counts as `TITLE`. It becomes silent with content `TITLE#x`, instead of `TrailingComment` at column 6 with content `TITLE`. No test has a `#` touching the keyword.

**PUNCH LIST** (tests only; the code already behaves correctly on each case):
1. Kill T24. Add `TITLE` followed directly by a quote, in both modes. `TITLE"caf\xC3\xA9"` errors `NonAscii` at column 10 in both modes. `TITLE"a#b"` warns `TrailingComment` at column 8, strict errors there, and the content is `TITLE"a`.
2. Kill T26. Add `TITLE` as the value of another keyword, in both modes. `DOMAIN_MIN TITLE "caf\xC3\xA9"` errors `NonAscii` at column 22 in both modes. `LUT_3D_SIZE TITLE # x` warns `TrailingComment` at column 19, strict errors there, and the content is `LUT_3D_SIZE TITLE`.
3. Kill T27. Add a `#` touching the keyword. `TITLE#x` warns `TrailingComment` at column 6, strict errors there, and the content is `TITLE`.

These three are the last nearest-wrong first-token edges I can find: the token start (padding, T19), its end (padding T03/T17; quote T24; hash T27), its spelling (T01, T02, T18, T25) and its position (T20, T26). One test with these five lines would close the family.

**Carried items.** Unchanged from round 3 and recorded in SPEC-008's "Carried from SPEC-007": `TITLE` quoting and the text after the closing quote, size tokens over 10 digits, and S07.

### Cost self-report

- **Tokens (total):** 3,904,983 (floor, measured before this handback edit and the verify commit)
- **Estimated USD:** null (no list rates for claude-opus-5-5 in the repo)
- **Duration (minutes):** about 10
- **Source of the number:** this agent's own transcript (`subagents/agent-a01a2b1de63972c15.jsonl`), deduplicated by `message.id`, largest `output_tokens` per message. The builder's costs (7.37M, 4.02M, 2.29M, 2.10M) are not re-summed here.

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** none beyond the punch list.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff's suggested cases (`TITLE"x"`, `TITLES`, `TITLE` as a value) turned straight into mutants. Two of the three survive.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The spec does not define "token" in the `TITLE` paragraph. The tokenizer splits on spaces and tabs, so T24 and T27 are wrong by that rule. A one-line note in the spec ("the first token ends at a space or tab") would make it explicit.

3. **If you did this task again, what would you do differently?**
   — In round 2 I would have listed every edge of the first token (start, end delimiter, spelling, position) as one mutant family. That would have folded rounds 3 and 4 into round 2.

4. **Which kind of context problem was the worst one above?**
   — none
