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
  id: HANDOFF-025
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
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 3843892               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 35
  branch: verify/spec-007
  pr: https://github.com/jysf/lut-rs/pull/40
  completed_at: 2026-12-04               # YYYY-MM-DD
  notes: "Floor: own transcript (agent-a823f18a677b23e37.jsonl), deduplicated by message.id, largest output_tokens per message, measured before the verify commit. USD null: no list rates for claude-opus-5-5 in the repo."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-025: Reader core: tokenizer, own number grammar, ParseOptions and size limits (verify round 3)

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

### Round 3: what to check

Round 2 (HANDOFF-024, PUNCH LIST at 758dfac: tests only) and rework 2 (HANDOFF-022 handback, head 0d415a3, PR 40) are your inputs. Read the round-2 handback first. Rework 2 changed no code, only tests in `src/parse/lines.rs` and the handoff note.

- **Confirm no code changed:** `git diff 758dfac 0d415a3 -- src` must touch only `#[cfg(test)]` code in `src/parse/lines.rs`. If anything else changed, that is a finding.
- **Re-run your own survivors T03, T07, T10, T11, T12, T16** against 0d415a3, with your own definitions (the builder built its own from descriptions). Each must now die for the stated reason. T13, T14 and O03 stay accepted as equivalent; S07 stays the accepted unreachable branch.
- **Judge the new tests**, not just their count: does each assert exact kind, line and column in both modes, and for the silent cases that the content is kept in full? Look for a test that would still pass under the nearest wrong behaviour (a `TITLE` with a tab elsewhere in the line, `TITLE` after a blank line, uppercase and lowercase `title`, a `#` before the keyword on a keyword line).
- **Regression:** re-run at least a third of the 72 round-1 mutants (your choice, include comment-line and keyword-line ones) and the byte-pair and 4-byte probes on the new head.
- **Scope and hygiene:** as in round 2.
- The builder's costs (7.37M build, 4.02M rework 1, 2.29M rework 2) are floors; do not re-sum them.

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

- **Branch / PR:** reviewed PR https://github.com/jysf/lut-rs/pull/40 at head 0d415a3; verify notes on branch `verify/spec-007` (not pushed).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** The code is right on every case I probed, and all six round-2 survivors now die for the stated reason. Three new mutants aimed at the handoff's "nearest wrong behaviour" list survive. Each is a real wrong behaviour that no test catches (below). Tests only again; no code change needed.
- **For `verify`:** ⚠ PUNCH LIST (round 3).

**No code changed.** `git diff 758dfac 0d415a3 -- src` touches only `src/parse/lines.rs`, and only lines 736 to 806, inside `mod tests` (the `#[cfg(test)]` starts at line 310). The other file in the commit is HANDOFF-022 (the rework 2 note). `git diff --check` is clean. The merged branch's `src/` equals 0d415a3.

**Checks run by the verifier.** `cargo test --locked` on the host: 67 unit tests (63 plus the 4 new ones), 7 in `tests/parse_core.rs`, all other suites green. `just gates` exit 0, which includes MSRV 1.90.0, wasm32-wasip1 under wasmtime 51.0.0 and thumbv7m. `just validate` exit 0. Every CI check on PR 40 is green at 0d415a3, and the PR is mergeable. Scope against `origin/main` is as in round 2: `docs/api-contract.md`, `src/lib.rs`, `src/parse/`, `tests/parse_core.rs`, the SPEC-007 text, the SPEC-008 outline and HANDOFF-022. `Cargo.toml`, `Cargo.lock`, `decisions/` and `tests/corpus/` are untouched.

**Round-2 survivors, re-run with my own round-2 definitions** (`mutate_v2.py`, unchanged, in a separate clone at 0d415a3):
- T03 (first token ends only at a space) is killed by `title_after_a_tab`.
- T07 (text column ignores padding) and T16 (text check skipped with trailing padding) are killed by `title_text_column_counts_padding`.
- T10 (`#` after the closing quote stripped) and T11 (`#` just before it stripped) are killed by `title_hash_near_the_closing_quote`.
- T12 (`TITLE` only on line 1) is killed by `title_after_line_one`.
- T13, T14 and O03 survive as before and stay accepted as equivalent. S07 survives as the accepted unreachable branch.

**The new tests, judged.** Each uses `assert_warns_then_errors`, `assert_errors_both` or `assert_silent`. These check exact kind, line and column in both modes, or no warnings in either mode and equal lines. Every silent case also checks the full content with `#` kept. The tab test covers both a non-ASCII value and a `#` value. The padding test covers lead and trailing padding, plus an `InvalidUtf8` column under both. The later-line test covers after a comment line and after data.

**Regression.** I re-ran all 72 round-1 mutants, not only a third. 71 are killed and S07 survives as before. That includes every comment-line and keyword-line mutant (D05 to D07, D15, D16, L09, L10, L13 to L16, L18 to L20, L22, L23, K01 to K04).

**Probes** (temporary test file in a separate clone, never committed):
- Never-panic probes found no panic in debug or release. They covered all 65,536 byte pairs in both modes, and every 4-byte word over a 22-byte significant set (including `"`, `#`, BOM bytes, `0xC3 0xA9`, `0xFF`, `0x80`). Each word was tried after five prefixes: none, `TITLE `, `  title\t`, `TITLE` and a BOM plus `TITLE `. That is 2,342,560 scans.
- `TITLE` cases at 0d415a3 are all correct:
  - after a blank line (`NonAsciiText` at line 2, column 11)
  - `Title` and `tItLe` (recognised)
  - `TITLE "a\tb # c"` (silent, full content)
  - `TITLE "a" \t# caf\xC3\xA9` (`NonAsciiText` at column 14)
  - `TITLE "a" # \xFF` (`InvalidUtf8` at column 13 in both modes)
  - `# TITLE "a # b"` (a comment)
  - `LUT_3D_SIZE 2 # TITLE "x"` (`TrailingComment` at column 15)
  - `LUT_3D_SIZE 2 TITLE # x` (`TrailingComment` at column 21)
  - `\tTITLE\t"caf\xC3\xA9"\t` (`NonAsciiText` at column 12)

**Mutants (98 in total; each restored; `git status src` clean after the run):**
- The 72 round-1 mutants and the 19 round-2 T and O mutants are as above.
- Seven new ones target the handoff's "nearest wrong behaviour" list:
  - Killed: T17 (a tab anywhere turns the `TITLE` rule off), T19 (a padded `TITLE` not recognised), T21 (`#` after a space stripped on a `TITLE` line) and T23 (`#` before the first quote stripped).
  - **Survived, and real:**
    - T20 (`TITLE` recognised as any token on the line, not only the first). `LUT_3D_SIZE 2 # TITLE "x"` and `LUT_3D_SIZE 2 TITLE # x` would lose their `TrailingComment`. A non-ASCII byte on such a line would also skip `NonAscii`. No test has `TITLE` after the first token, or after a `#`, on a non-`TITLE` line.
    - T22 (the `TITLE` text check stops at the first `#`). `TITLE "a" # caf\xC3\xA9` and `TITLE "a" # \xFF` would be silent. The spec says `check_text` covers everything after the keyword token, and no `TITLE` test has non-ASCII or bad UTF-8 after a `#`.
    - T18 (`TITLE` matched as `TITLE` or `title` only). `Title "caf\xC3\xA9"` would be `NonAscii`. The scanner tests use upper and lower case only. The keyword tests cover mixed case through `classify_keyword`, but nothing pins that the scanner keeps going through it. This one matters least.

**PUNCH LIST** (tests only; the code already behaves correctly on each case):
1. Kill T20. Add a case where `TITLE` is not the first token on a keyword line, in both modes. `LUT_3D_SIZE 2 # TITLE "x"` warns `TrailingComment` at column 15, and strict mode errors there, with content `LUT_3D_SIZE 2`. `LUT_3D_SIZE 2 TITLE # x` warns `TrailingComment` at column 21.
2. Kill T22. Add a `TITLE` case with text after a `#`, in both modes. `TITLE "a" # caf\xC3\xA9` warns `NonAsciiText` at column 16, strict errors there, and the content keeps the `#`. `TITLE "a" # \xFF` gives `InvalidUtf8` at column 13 in both modes.
3. Kill T18. Add a mixed-case `TITLE` at scanner level. `Title "caf\xC3\xA9"` warns `NonAsciiText` at column 11, and strict mode errors there.

**Carried items.** These are unchanged from round 2 and recorded in SPEC-008's "Carried from SPEC-007": `TITLE` quoting and the text after the closing quote, size tokens over 10 digits, and S07.

### Cost self-report

- **Tokens (total):** 3,843,892 (floor, measured before this handback edit and the verify commit)
- **Estimated USD:** null (no list rates for claude-opus-5-5 in the repo)
- **Duration (minutes):** about 35, mostly the 98-mutant run
- **Source of the number:** this agent's own transcript (`subagents/agent-a823f18a677b23e37.jsonl`), deduplicated by `message.id`, largest `output_tokens` per message. The builder's costs (7.37M, 4.02M, 2.29M) are not re-summed here.

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** none beyond the punch list. The four new tests are not named in SPEC-007's test list, which names the original `title_*` tests only. This is optional to fix.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff's list of nearest wrong behaviours converted straight into mutants.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — In round 2 I would have written the "`TITLE` not the first token" and "text after `#`" mutants alongside T01 to T16. That would have folded this round's items into the last one.

4. **Which kind of context problem was the worst one above?**
   — none
