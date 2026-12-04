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
  id: HANDOFF-027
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
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 2945499               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 12
  branch: verify/spec-007
  pr: https://github.com/jysf/lut-rs/pull/40
  completed_at: 2026-12-04               # YYYY-MM-DD
  notes: "Floor: own transcript (agent-a3a457c58776e0175.jsonl), deduplicated by message.id, largest output_tokens per message, measured before the handback edit and the verify commit. USD null: no list rates for claude-opus-5-5 in the repo."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-027: Reader core: tokenizer, own number grammar, `ParseOptions` and size limits (verify round 5)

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

### Round 5: what to check

Round 4 (HANDOFF-026, PUNCH LIST at 4f73bfe: tests only) and rework 4 (HANDOFF-022 handback, head 2edf4bc, PR 40) are your inputs. Read the round-4 handback first. Rework 4 changed no code, only tests in `src/parse/lines.rs`, SPEC-007's Failing Tests list and the handoff note.

- **Confirm no code changed:** `git diff 4f73bfe 2edf4bc -- src` must touch only `#[cfg(test)]` code in `src/parse/lines.rs`.
- **Re-run your own T24, T26, T27** with your own definitions, then the full earlier set (round-1 72, T01 to T25, O01 to O03). T13, T14, O03 and S07 stay accepted.
- **Stop rule.** The TITLE first-token rule has now had four rounds. Before you send a punch list, decide for each new survivor whether it is (a) a real output change in a case a user's file could plausibly contain, or (b) an equivalent mutant or an exotic boundary no real file reaches. Record (b) in the handback as accepted residue and approve; only (a) goes on a punch list. State your reasoning for every survivor.
- **Scope and hygiene** as before. The builder's costs (7.37M, 4.02M, 2.29M, 2.10M, 1.90M) are floors; do not re-sum them.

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

- **Branch / PR:** reviewed PR https://github.com/jysf/lut-rs/pull/40 at head 2edf4bc; verify notes on branch `verify/spec-007` (not pushed).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** Yes. All three round-4 survivors (T24, T26, T27) now die for the stated reason. The round-5 survivors are equivalent mutants or an exotic boundary, recorded below as accepted residue under the HANDOFF-027 stop rule.
- **For `verify`:** ✅ APPROVED at 2edf4bc (round 5).

**No code changed.** `git diff 4f73bfe 2edf4bc -- src` touches only `src/parse/lines.rs`, one hunk at line 844 (+30 lines), inside `mod tests` (which starts at line 315). The other files in the commit are the HANDOFF-022 rework-4 note and one line in SPEC-007's Failing Tests list. `git diff --check` is clean.

**Checks run by the verifier.** `cargo test --locked` in a clean clone at the merged branch (src equal to 2edf4bc): green. `./ci/gates.sh all` exit 0 (fmt, clippy, test, MSRV, nostd, wasm-build, wasm-test, deny, zero-deps). `just validate` exit 0. Every CI check on PR 40 is green at 2edf4bc and the PR is mergeable. Scope is unchanged from round 4.

**Round-4 survivors, re-run with my own definitions** (`mutate_r4.py`, unchanged, run via `mutate_r5.py`):
- T24 (the first token also ends at a `"`) is killed by `title_must_be_a_whole_token`.
- T26 (`TITLE` as the second token also counts) is killed by `title_as_another_keywords_value_is_not_the_keyword`.
- T27 (the first token also ends at a `#`) is killed by `title_must_be_a_whole_token`.

**Regression.** All 108 mutants re-run, each applied alone and restored: the 72 round-1 mutants, T01 to T33 and O01 to O03. 100 are killed. `git status src` was clean after the run. Survivors: S07, T13, T14 and O03 (accepted in earlier rounds, unchanged) and four new ones below.

**New mutants (round 5).**
- T28 (the first token is a run of letters, digits and `_`, so `TITLE:` or `TITLE"` counts) is killed by `title_must_be_a_whole_token`.
- T29 (a `TITLE` line's content keeps trailing padding) is killed by `title_text_column_counts_padding` and `title_text_keeps_hash`.
- **Survivors, judged under the stop rule:**
  - T30 (no trailing-padding rule on a `TITLE` line) and T31 (no leading-padding rule on a `TITLE` line): **(b) equivalent.** `Rule::Padding` is `Accept` in both modes in the rule table, so `decide` returns `Ok(())` with no warning; skipping it changes nothing.
  - T33 (the `TITLE` text check runs on the text without trailing padding): **(b) equivalent.** For a `TITLE` line `code` is the whole body, so the trimmed text differs only by trailing spaces and tabs. `check_text` reacts only to non-ASCII bytes and `from_utf8`'s `valid_up_to`, and neither changes when trailing ASCII is removed.
  - T32 (a `TITLE` line is exempt from the 250-byte line-length rule): **(b) exotic boundary.** It changes output only for a `TITLE` line over 250 bytes. The length check reads the raw line and does not depend on `TITLE` in the code, and the 251-byte rule is already tested with exact columns on other lines. Real files keep titles far shorter. Accepted residue; an optional one-line test is listed as a follow-up.

**Carried items.** Unchanged and recorded in SPEC-008's "Carried from SPEC-007": `TITLE` quoting and the text after the closing quote, size tokens over 10 digits, and S07.

### Cost self-report

- **Tokens (total):** 2,945,499 (floor, measured before this handback edit and the verify commit)
- **Estimated USD:** null (no list rates for claude-opus-5-5 in the repo)
- **Duration (minutes):** about 12
- **Source of the number:** this agent's own transcript (`subagents/agent-a3a457c58776e0175.jsonl`), deduplicated by `message.id`, largest `output_tokens` per message. The builder's costs (7.37M, 4.02M, 2.29M, 2.10M, 1.90M) are not re-summed here.

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** optional: one `assert_warns_then_errors` case for a `TITLE` line over 250 bytes (`LineTooLong` at column 251) would kill T32.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The stop rule made the round-5 verdict a matter of classifying survivors, not hunting more edges.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Check the rule table before building a mutant that skips a `decide` call; T30 and T31 skip a rule that accepts in both modes, so they could not die.

4. **Which kind of context problem was the worst one above?**
   — none
