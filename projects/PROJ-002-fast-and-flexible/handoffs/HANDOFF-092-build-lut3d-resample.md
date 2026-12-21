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
  id: HANDOFF-092
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-031

project:
  id: PROJ-002
  stage: STAGE-006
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-031-resample
  pr: 161
  completed_at: 2026-12-20               # YYYY-MM-DD
  notes: "Round 2: three text fixes and the oracle comparison count, tests first. tokens_total is left null: the orchestrator re-sums it from the transcript after the session."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-092: `Lut3d::resample` (build, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-031` to `claude-sonnet-5-5` (acting as
implementer) for the **round-2 rework build**. Verify round 1 (HANDOFF-091) returned a three-item
punch list, all text, and the architect added one oracle item. The spec's "Round 2" section lists
each item, its input and its fix. Fix exactly those.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/build.md`: read it whole, first, and follow it.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-031-lut3d-resample.md`, the "Round 2"
  section above Non-Goals.
- **Punch list and its inputs:** HANDOFF-091's `## Handback`.
- **Round 1 build:** HANDOFF-090.
- **Branch:** `feat/spec-031-resample`, already checked out; PR #161.
- **Files you may change:**
  - `decisions/DEC-006-numeric-contract-and-determinism.md` (the Resample bullet only);
  - `src/model/lut3d.rs` (the `resample` rustdoc only; no code change);
  - `CHANGELOG.md` (the resample line), `docs/api-contract.md`, `docs/fuzzing.md`, `oracle/FINDINGS.md`;
  - `oracle/resample.sh` (the count check, `RESAMPLE_SIZES`, the two self-test cases);
  - HANDOFF-090 (its reflection), this handoff, and the SPEC-031 timeline.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh: run word-list loops under `sh`.

### Decisions and constraints

- `DEC-006`, `DEC-009`. `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

## Expected Deliverables

1. **Tests first (item 4):** add `resample_size_count` and its control to the self-test, run them
   against today's script (the red case passes the fault, so it fails as a case), then add the
   count check and run them again. Record both runs.
2. Items 1, 2 and 3 as the Round 2 section says. Grep every place the bound is stated
   (`128 * f32::EPSILON`, "multiple of") and show they now agree.
3. **Checks:** `./oracle/resample.sh` (last line) and `--selftest` (every case, 14 expected);
   `just gates`; `just validate`; `just decisions-index --check`. `REQUIRE_ALL=1 just
   gates-selftest` is not needed (no `ci/` change); say so.
4. **Push** the branch. Do not open or change the PR.

## Out of Scope

- Any change to `resample`'s code, the tests in `tests/resample.rs`, the fuzz target or CI.
- The verifier's other follow-ups (the fuzz target list in two places; a bound that grows with N).

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch. Do not open or change the PR.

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

- **Branch / PR:** `feat/spec-031-resample` (pushed; PR #161 not touched)
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes. `REQUIRE_ALL=1 just gates-selftest` was not run (no `ci/` change).
- **Item 4, tests first:** `resample_size_count_control` (`RESAMPLE_SIZES=2,9,33,65`) and `resample_size_count` (`RESAMPLE_SIZES=2,9,33`, exit 1, `reason=comparison_count`, `got 3 wanted 4`) were added to the self-test before the script changed. Against today's script the control passed and the fault case failed: `FAIL resample_size_count: exit 0, wanted 1` (the script ignored the variable and ran all four sizes). After the count check, `--selftest` passes all 14 cases.
- **Items 1 to 3:** the bound reads the same in DEC-006, the rustdoc, CHANGELOG and `docs/api-contract.md` (`k` 2 to 4, `size <= 129`, plus the sentence on larger refinements, C up to about 180 at size 256). `docs/fuzzing.md` and HANDOFF-090's reflection fixed. The worst figure names its platforms in api-contract and FINDINGS.
- **Oracle:** `RESAMPLE files=39 pass=39 worst=6.55651e-07 worst_file=tier3/green_to_white.cube worst_size=65`, 156 comparisons.

### Cost self-report

- **Tokens (total):** null; the orchestrator re-sums it from the transcript (basis `transcript`)
- **Estimated USD:** null
- **Duration (minutes):** about 25
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - `RESAMPLE_SIZES` accepts commas as well as spaces (the self-test's `case_run` splits environment words on spaces), like `RESAMPLE_ONLY`.
  - The spec's own older wording (lines 131 and 196) still says "multiple of"; it is not in this handoff's file list.
- **Follow-up work identified:** none beyond the verifier's other follow-ups (out of scope).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing; the Round 2 section gave each item, input and fix. The only choice was how to pass a size list through `case_run`, which splits on spaces.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — The same: tests first for the one code-like item, then the text in one pass with a grep over every place the bound is stated.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — none
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
