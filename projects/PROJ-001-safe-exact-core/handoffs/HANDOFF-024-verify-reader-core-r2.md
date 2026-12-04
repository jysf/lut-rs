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
  id: HANDOFF-024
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
  tokens_total: 3472791            # input 63 + cache creation 146816 + cache read 3305168 + output 20744
  estimated_usd: null              # no list rates for claude-opus-5-5 in the repo; not invented
  duration_minutes: 15
  branch: verify/spec-007
  pr: 40
  completed_at: 2026-12-04
  notes: "Floor: this agent's own subagent transcript, 30 messages deduplicated by message.id with the largest output_tokens each, measured before writing this handback and the verify commit. No sub-agents were spawned." # double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-024: <Task Title — same as the spec's title>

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

### Round 2: what to check

Round 1 (HANDOFF-023, PUNCH LIST at a10942c) and the rework (HANDOFF-022 handback, head 758dfac, PR 40) are your inputs. Read the round-1 handback first.

- **Re-run your own surviving mutants L03, L24, L13, L15, L16** against 758dfac. Do not trust the builder's equivalents (it did not have your definitions). Each must now die for the stated reason. Re-run S07 only to confirm it is still the accepted unreachable branch.
- **The TITLE rule** (architect decision 2026-12-04): a line whose keyword is TITLE is text after the keyword, `check_text` applies (valid non-ASCII: lenient warns, strict errors; invalid UTF-8 errors in both modes), no `#` is stripped. Mutate it: TITLE recognised case-sensitively only, `TITLEX`, `TITLE` with no value, `TITLE` with a tab, `#` just before and after a closing quote, non-ASCII on another keyword line (must stay NonAscii), TITLE after data. Judge whether the tests tell the right behaviour from the nearest wrong one.
- **The deviation to judge:** comment lines now run the text check before the indentation rule, so lenient ` # caf\xC3\xA9` records NonAsciiText (column 7) then IndentedComment (column 1), and strict gives Strict(NonAsciiText) first. Confirm it matches the spec text, the manifest outcomes for `comment_indented*.cube` and `comment_non_ascii.cube`, and does not change any other row. Mutate the order.
- **Regression:** re-run a sample (at least a third, chosen by you) of the 72 round-1 mutants, including every one touching comment lines and keyword lines, to confirm the TITLE and order change did not open a hole. Re-run the byte-pair and 4-byte probes.
- **Carried items:** confirm the SPEC-008 outline's new "Carried from SPEC-007" section lists TITLE quoting and text after the closing quote, size tokens over 10 digits, and the unreachable TooLarge branch.
- **Scope and hygiene** as in round 1: only `src/parse/` and `src/lib.rs` under `src/`, no dependency, `Cargo.lock` unchanged, DEC-005, the corpus and the manifest untouched, `cargo test --locked` on host and MSRV, `just gates`, `just validate`.
- The builder's costs (7.37M build, 4.02M rework) are floors; do not re-sum them.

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

- **Branch / PR:** reviewed PR https://github.com/jysf/lut-rs/pull/40 at head 758dfac; verify notes on branch `verify/spec-007` (not pushed).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** The code is right on every case I probed, and every round-1 item is closed. But the new `TITLE` rule is only partly pinned by tests: nine of the nineteen new `TITLE` and order mutants survive. Six of them are real wrong behaviours that no test catches (below).
- **For `verify`:** ⚠ PUNCH LIST (round 2).

**Checks run by the verifier.** `cargo test --locked` on the host (rustc 1.100.1): 63 unit tests, 7 in `tests/parse_core.rs`, all other suites green. `just gates` exit 0; it includes `cargo test --locked` on MSRV 1.90.0, wasm32-wasip1 under wasmtime and thumbv7m. `just validate` exit 0. Every CI check on PR 40 is green at 758dfac. `Cargo.toml`, `Cargo.lock`, `decisions/` (DEC-005) and `tests/corpus/` (with the manifest) are unchanged against `origin/main`. Under `src/` only `src/lib.rs` and `src/parse/` changed. The rework touched only `src/parse/lines.rs`, the SPEC-007 text, the SPEC-008 outline and HANDOFF-022.

**Round-1 survivors re-run with my own definitions** (`mutate.py` from round 1, L23 re-targeted to the new code):
- L03 (length counts a lone CR) is killed by `lone_cr_after_250_bytes_only_warns_lone_cr`.
- L24 (length checked only with a terminator) is killed by `final_251_byte_line_without_terminator`.
- L13, L15 and L16 (columns ignoring padding) are killed by `columns_count_leading_padding`.
- S07 still survives. It is the accepted unreachable branch, now recorded in SPEC-008.

**Regression.** I re-ran all 72 round-1 mutants, more than the third asked for. 71 are killed and S07 survives as before. That includes every comment-line and keyword-line mutant: D05 to D07, D15, D16, L09, L10, L13 to L16, L18 to L20, L22, L23 and K01 to K04.

**Probes** (temporary test files in a copy of the tree, never committed):
- I scanned all 54 tier-1 corpus files with `scan_lines` in both modes at a10942c and at 758dfac. The output (lines, warnings, errors) is identical. The rework changes no corpus row.
- `comment_indented*.cube` gives `IndentedComment` at column 1, warning or strict error. `comment_non_ascii.cube` gives `NonAsciiText` at column 6. `comment_invalid_utf8.cube` gives `InvalidUtf8` in both modes. All of these match the manifest.
- Never-panic probes found no panic in debug or release. They covered all 65,536 byte pairs and every 4-byte word over a 22-byte significant set, which now includes `"`. Each word was tried after five prefixes: none, `TITLE `, `  title\t`, `TITLE`, and a BOM plus `TITLE `. Also covered: 300 KB runs of 12 bytes, a 300 KB `TITLE "` line of `0xC3`, and 50,000 repeats of a mixed line with a `TITLE`.
- `TITLE` behaviour at 758dfac is correct on every case I tried. All of these keep the `#` and the full content, with no `TrailingComment`:
  - a tab after `TITLE`
  - a padded `TITLE` (column 13)
  - lower or mixed case
  - `TITLE "a#"`, `TITLE "a"#x` and `TITLE "a" # x`
  - `TITLE` on line 2 or after data
  - a bare `TITLE` and `TITLE` with trailing padding (silent)
  - `TITLE "\xFF"` (`InvalidUtf8` at column 8 in both modes)

  Other keyword lines behave as expected. `TITLEX` and `DOMAIN_MIN é` stay `NonAscii`. `TITLE#x` is not the keyword: it gives `TrailingComment` at column 6, which is a defensible reading.

**The deviation (comment-line order).** It matches the spec's new Non-ASCII paragraph. Lenient ` # caf\xC3\xA9` gives `NonAsciiText` (column 7) and then `IndentedComment` (column 1). Strict mode gives `Strict(NonAsciiText)` at column 7. `\t# \xFF` now gives `InvalidUtf8` at column 4 in both modes, where before it gave `IndentedComment`. No corpus row changes, per the probe above. O01 (order reverted) and O02 (text skipped when indented) are both killed. Accepted.

**New mutants (19; each restored; `git status src` clean after the run):**
- Killed: T01 (case-sensitive `TITLE`), T02 (prefix match, so `TITLEX` counts), T04 (`TITLE` text not checked), T05 (`#` still stripped), T06 (`TITLE` text gets `NonAscii`), T08 (text column one off), T09 (rule on every keyword line), T15 (text check skips the separator), O01 and O02.
- Survived, and equivalent:
  - T13 (`TITLE` needs a value): a bare `TITLE` has no text and no `#`.
  - T14 (text check includes the keyword): the keyword is ASCII and the columns are the same.
  - O03 (`TITLE` text check before the padding rule): `Padding` is `Accept` in both modes.
- **Survived, and real** (punch list):
  - T03: the first token ends only at a space. `TITLE\t"a # b"` then loses `# b"` with a `TrailingComment`, and `TITLE\t"café"` is `NonAscii`.
  - T07: the `TITLE` text column ignores leading padding. `  TITLE "café"` would report column 11 instead of 13.
  - T10 and T11: a `#` after the closing quote, or just before it, is stripped as a comment. The spec says no `#` is stripped anywhere on a `TITLE` line.
  - T12: `TITLE` is recognised only on line 1. Every `TITLE` test is on line 1.
  - T16: the `TITLE` text check is skipped when the line has trailing padding. `TITLE "café"  ` would pass silently.

**PUNCH LIST** (tests only; the code already behaves correctly on each case):
1. Kill T03: add a tab separator case to the `TITLE` tests, in both modes. `TITLE\t"caf\xC3\xA9"` warns `NonAsciiText` at column 11, and strict mode errors there. `TITLE\t"a # b"` is silent and keeps its full content.
2. Kill T07 and T16: a padded `TITLE` and a `TITLE` with trailing padding, in both modes. `  TITLE "caf\xC3\xA9"` gives `NonAsciiText` at column 13. `TITLE "caf\xC3\xA9"  ` gives `NonAsciiText` at column 11.
3. Kill T10 and T11: `#` around the closing quote. `TITLE "a#"`, `TITLE "a"#x` and `TITLE "a" # x` are each silent in both modes, and each keeps its full content, `#` included.
4. Kill T12: a `TITLE` line after line 1. For example, `# a\nTITLE "caf\xC3\xA9"` gives `NonAsciiText` at line 2, column 11. One case after a data line would also pin "TITLE after data" at scanner level.

**Carried items.** SPEC-008's new "Carried from SPEC-007" section lists all three: `TITLE` quoting and the text after the closing quote, size tokens over 10 digits, and the unreachable `TooLarge` branch (S07). Confirmed.

### Cost self-report

- **Tokens (total):** 3,472,791 (floor, measured before this handback and the verify commit)
- **Estimated USD:** null (no list rates for claude-opus-5-5 in the repo)
- **Duration (minutes):** about 15
- **Source of the number:** this agent's own transcript (`subagents/agent-*.jsonl`), deduplicated by `message.id`, largest `output_tokens` per message

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by the verifier. The builder's comment-line order change is judged above and accepted.
- **Follow-up work identified:** none beyond the punch list. `TITLE#x` (no separator) is not treated as `TITLE`. That is consistent with "first token" but worth a line in SPEC-008 if it ever matters.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the spec. My one false start was mine: I built two tree copies with `git archive` into a shared `CARGO_TARGET_DIR`, and cargo reused the old build because the archived files keep commit-time mtimes. Separate target dirs fixed it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write the `TITLE` mutants straight from the handoff's list, which I did. That list was exactly what found the gaps, so the next round should do the same for any new rule.

4. **Which kind of context problem was the worst one above?**
   — none
