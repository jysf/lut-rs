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
  id: HANDOFF-011
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-4-7           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-02
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-003

project:
  id: PROJ-001
  stage: STAGE-001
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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-011: Table types and construction (verify, round 2, narrow)

## Delegation Summary

Round 1 (HANDOFF-010, local branch `verify/spec-003`, not in this branch) returned a PUNCH LIST of five items against PR #19 at 9d83af4. The builder fixed them in one commit. Review that fix cold, narrowly.

## Context the Receiving Agent Needs

- **PR:** https://github.com/jysf/lut-rs/pull/19 at head e3cb1c4 (`git diff 9d83af4 e3cb1c4` is the whole change under review; `gh pr diff 19` is the full PR).
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-003-table-types-and-construction.md`; **build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-009-build-table-types-and-construction.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`. Decisions and constraints as in round 1: `DEC-003`, `DEC-004`, `DEC-006`, `DEC-011`, `DEC-012`.

The round-1 punch list, for reference:

1. `Domain::new` check order not pinned (add a row such as `lo [inf,0,0]`, `hi [1,1,1]` -> `NonFinite { channel: 0 }`, in the spec table and the test).
2. DEC-006 operation order not pinned (domain [-0.7, 0.9]: n=6, k=3 gives `0x3E851EB8` against `0x3E851EB6`; n=8, k=2 gives `0xBE78AF8A` against `0xBE78AF8C`).
3. `display_is_one_line` did not check `min`.
4. `clone_and_eq` did not test that equality includes the domain.
5. `docs/data-model.md` said `Domain` has `size()`, `table()` and so on.
6. Cost: the build entry (was a floor, 2,908,217) re-summed to 5,523,044 tokens over 42 messages.

## What to check (narrow)

1. **Each fix works.** For items 1 to 4, apply the opposite mutation yourself (items: swap the check order; change the formula to `lo + (hi - lo) * k / (n - 1)`; drop `{min}` from the `SizeError` `Display`; make `Domain`'s `PartialEq` ignore the value) and confirm exactly the intended test goes red and no other test does. Restore after each. Confirm the new tests are not trivially true (the spec's table row and the test row agree; the bit patterns are the ones above).
2. **Nothing else changed.** `git diff 9d83af4 e3cb1c4` touches only the files you expect (tests, spec table and cost entries, HANDOFF-009 cost fields, the data-model doc, the timeline). No library code (`src/`) change.
3. **Cost bookkeeping, carefully.** The spec has a first build entry (must equal HANDOFF-009 `handback.tokens_total`, 5,523,044), a second build entry for the rework (320,622, a floor), design null, and totals. Check the arithmetic, that `just handback-sync SPEC-003 --dry-run` would append nothing, and re-sum the builder transcript yourself (`subagents/agent-aa6f33b60597a31c8.jsonl` in the scratch task area; per `docs/cost-tracking.md`) for the rework turn to say what the real figure is. Do not edit the entries. Report the true rework figure; the orchestrator corrects it.
4. Run `cargo test --locked`, `just gates`, `just gates-selftest`, `just validate`, `just cost-audit`, and check `gh pr checks 19`.

## Expected Deliverables

Output exactly ONE of: APPROVED (merge at commit SHA) / PUNCH LIST (numbered, specific) / REJECTED (reason). Edit only on local branch `verify/spec-003-r2`; do not push, do not merge, do not modify the PR branch. Fill the `handback:` block (real `tokens_total` summed after your last commit, or label a floor) and the `## Handback` section. Do not append to the spec's `cost.sessions`.

---

## Handback

*Filled in by the reviewer.*

### Verdict

<APPROVED at SHA | PUNCH LIST | REJECTED>

### Findings

<numbered list>

### Checks run

<commands, mutations and outcomes>

### Cost self-report

- **Tokens (total):** <real number>
- **Duration (minutes):** <n>
- **Source of the number:** <transcript | other>

### Reflection

1. **What was unclear?** — <answer>
2. **Where was the worst defect caught?** — <one word>
