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
  status: completed                  # pending | accepted | completed | rejected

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 1700000               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 5
  branch: verify/spec-003-r2
  pr: 19
  completed_at: 2026-12-02               # YYYY-MM-DD
  notes: "tokens_total is a FLOOR: the reviewer transcript (subagents/agent-a7b8049f1f960ba87.jsonl) re-summed to 1,510,776 over 18 unique message ids just before the records commit, rounded up to 1,700,000 for the commit and report steps that follow. estimated_usd is null (no list rates in the repo). Re-sum the transcript after the session for the exact figure."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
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

APPROVED — merge at commit e3cb1c4 (e3cb1c49d5f9e1ecffed2532b773a7c2123fbe16).

### Findings

1. **Round-1 items 1 to 5 are fixed.** Each of items 1 to 4 now has a test that goes red under the opposite mutation, and only that test (see Checks run). The new spec table row (`[inf,0,0]`, `[1,1,1]` -> `NonFinite { channel: 0 }`) matches the test row. The DEC-006 test asserts `0x3E851EB8` (n=6, k=3) and `0xBE78AF8A` (n=8, k=2) on domain [-0.7, 0.9]. A float32 re-computation confirms that each row on its own tells the two orders apart (rearranged: `0x3E851EB6`, `0xBE78AF8C`). `display_is_one_line` now compares the whole line, so `{min}` is pinned. `clone_and_eq` compares the same data on two domains for both `Lut1d` and `Lut3d`. `docs/data-model.md` now lists `Domain`'s `lo()`/`hi()` separately.
2. **Nothing else changed.** `git diff 9d83af4 e3cb1c4` touches only `tests/table_types.rs`, the spec (one table row, cost entries), HANDOFF-009 cost fields, `docs/data-model.md` and the timeline. There is no `src/` change.
3. **Cost (not blocking; the orchestrator corrects it): the rework entry is about 10x low.** The second `cycle: build` entry records 320,622 tokens as a floor ("messages 43 and 44"). Re-summed per docs/cost-tracking.md, the builder transcript `subagents/agent-aa6f33b60597a31c8.jsonl` is complete (it ends with the delivered report). The rework turn (after the coordinator message at 03:48:17Z) is 19 unique message ids, messages 43 to 61, totalling **3,181,158** tokens over about 2.5 minutes. The first 42 messages re-sum to exactly 5,523,044, so the first build entry and HANDOFF-009 `tokens_total` agree. The transcript total is 8,704,202, so `cost.totals.tokens_total` should be 8,704,202, not 5,843,666, before the verify entries. The recorded arithmetic (5,523,044 + 320,622 = 5,843,666, session_count 3) is internally consistent. The rework entry also has no `handoff:` key. The timeline's build line repeats the 320,622 figure.

### Checks run

- Mutations (each applied to `src/`, `cargo test --locked --no-fail-fast`, then `git checkout -- src`; `git status` showed no `src/` change afterwards):
  - Item 1, swap the NonFinite and Inverted checks in `Domain::new`: only `domain_cases_table` red.
  - Item 2, `lo + (hi - lo) * k as f32 / denominator` in `axis`: only `bake_node_operation_order` red.
  - Item 3, drop `{min}` from the `SizeError` Display: only `display_is_one_line` red.
  - Item 4a, `Domain`'s `PartialEq` always true: only `clone_and_eq` red.
  - Item 4b, `Lut3d`'s `PartialEq` ignores the domain: only `clone_and_eq` red.
  - Item 4c, `Lut1d`'s `PartialEq` ignores the domain: only `clone_and_eq` red.
- `cargo test --locked`: all pass (18 integration tests in table_types and the other test binaries).
- `just gates` exit 0; `just gates-selftest` 21 passed, 0 failed; `just validate` passes; `just cost-audit` passes.
- `just handback-sync SPEC-003 --dry-run`: HANDOFF-009 already synced and skipped, so nothing is appended for the build. Before this handback was filled, it flagged only HANDOFF-011 as not handed back.
- `gh pr checks 19`: 11 passed, 0 failed; PR open and mergeable at head e3cb1c4.

### Cost self-report

- **Tokens (total):** 1,700,000, a FLOOR: 1,510,776 over 18 unique message ids just before the records commit, rounded up for the remaining commit and report steps
- **Duration (minutes):** 5
- **Source of the number:** transcript (subagents/agent-a7b8049f1f960ba87.jsonl, unique message ids, largest output each)

### Reflection

1. **What was unclear?** — "Make `Domain`'s `PartialEq` ignore the value" could mean two things. It could mean `Domain` equality always true, or `Lut1d`/`Lut3d` equality ignoring the domain. Both were run and both are caught. The rework floor's basis ("messages 43 and 44") was also unclear until the transcript was re-summed.
2. **Where was the worst defect caught?** — verify
