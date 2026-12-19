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
  id: HANDOFF-083
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-029

project:
  id: PROJ-002
  stage: STAGE-005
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

# HANDOFF-083: Deny gate checks dev-dependency licences (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-029` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-081) returned a three-item punch list, and a
rework build (HANDOFF-082) addressed it. You did not do either round. Review cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences.md`. It was amended for round 2; search "Round 2" and "Round-1 punch list".
- **Round-1 verify:** HANDOFF-081's `## Handback`, with the punch list, each item's input, and the accepted residue.
- **Builds:** HANDOFF-080 (round 1) and HANDOFF-082 (round 2). Treat their claims as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/150, against `main`. The round-2 code is `git diff 0d67502..1fd22ae -- ci/`; the whole build is `git diff origin/main...HEAD`.
- **Code:** `ci/gates.sh` (`copy_tree`, `gate_deny`, `gate_deny_dev`), `ci/gates-selftest.sh` (the eleven SPEC-029 cases, including the `deny-dev-checkout-untouched` function).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1, cargo-deny 0.19.9).

### Decisions and constraints

- `DEC-001` (amended), `DEC-012`, `DEC-011`. `license-policy`, `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each round-1 punch item, with its own input from HANDOFF-081:**
   - Show it is fixed.
   - Rebuild round 1's behaviour and show the new case catches it:
     - item 1: the exact-header build rule;
     - item 2: a first-header-only rename;
     - item 3: a gate that also rewrites the checkout.
2. **New edges from round 2:**
   - The wider refusal on `build-dependencies` in a `description`, or in a trailing comment after a value. It fails closed. Say whether that is acceptable residue.
   - An indented `[build-dependencies]` header.
   - An inline `build-dependencies = { ... }` under a `[target.'cfg(...)']` table.
   - Whether `deny-dev-checkout-untouched` counts in the passed/failed/skipped totals and skips without cargo-deny.
3. **No regressions:**
   - `just gates` passes.
   - `just gates-selftest` passes 70 of 70. It is slow: log it to the scratchpad and wait for it.
   - `just validate` and `just decisions-index --check` pass.
   - Read CI on #150 if it has reported.
4. **Docs against code:** the comment above `gate_deny` against the amended spec. Confirm that `deny.toml`, DEC-001, `license-policy`, the toolchain brief and `questions.yaml` are still accurate.
5. **Decision drift:** run `just decisions-audit --changed main`.
6. **Verdict:** exactly one of:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST (numbered, each with its input, and whether it is in code, tests or text);
   - ❌ REJECTED.

   Round-1 accepted residue stays accepted unless round 2 made it worse.

## Out of Scope

- Fixing anything, merging, or changing the PR.
- `fuzz/` and `bench/`, advisories, SPEC-030 and DEC-013.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Commit only this handoff and the timeline, push, and return your verdict. Do not merge or change the PR.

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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — <one word>
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
