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
  id: HANDOFF-087
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-030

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

# HANDOFF-087: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-030` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-085) returned a five-item punch list. A
Sonnet 5.5 builder did the rework (HANDOFF-086), and the orchestrator fixed one leftover
comment in `app.just` afterwards (commit `bf19b32`). You did none of this. Review cold.

This verify again uses the change under review as its own first read. Report how it went.

## Context the Receiving Agent Needs

### Your first read (the change under review)

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole.
2. It tells you to run `just agents-section 6 9 11 12 13 16` and read the file it writes.
   Read that file with your file tool, not `cat`.
3. Then read `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-030-cold-read-context-cut-for-build-and-verify-sessions.md`. Read its "## Round 2 (verify round-1 punch list, HANDOFF-085)" section: it lists the five items and what done means for each.
- **Round 1 verdict:** HANDOFF-085's Handback (the punch list and its inputs).
- **Rework:** HANDOFF-086, including "Deviations from spec". Treat its claims as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/153, against `main`. The round-2 change is `git diff 7c6e808..HEAD` (round 1 ended at `ca5ceca`); the whole spec is `git diff origin/main...HEAD`.
- **Code and text:** the new `agents` job in `.github/workflows/ci.yml`; `gate_agents` and `agents_cycle` in `ci/gates.sh`; the `agents-*` cases in `ci/gates-selftest.sh`; `guidance/cycles/build.md` and `verify.md`; the `agents-section` recipe in `app.just`; `guidance/toolchain-brief.md`'s header; `docs/decisions/DEC-004-subagent-execution-mode.md`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.

### Decisions and constraints

- `DEC-004` (the delegation DEC in `docs/decisions/`), `DEC-012`. `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each punch item closed.** For each of the five round-1 items, show from the tree (not the handback) that it is fixed, or say what is left:
   1. the `agents` gate runs in CI on every change, including a docs-only one; check the job with `actionlint` and read its result on #153 if it has reported;
   2. the build read reaches §9's timeline markers and the verify read reaches §9 and §16's confidence rule;
   3. the verify read reaches §11;
   4. the three tightened self-test cases and the new `agents-pointer-removed` case: rebuild the wrong behaviour each one targets (at least the raised limit, the larger-read margin and the missing pointer path) and show the case catches it;
   5. the stale text in the spec, DEC-004 and the toolchain brief.
2. **No rule lost, again.** With the new section sets, name any rule a build or verify session needs that its cycle file still does not reach. Name any section now read that the session does not need, if it costs more than it is worth.
3. **Budget margin.** Both reads are near the 38,000-byte limit. Report the gate's pass line and say whether the margin is a risk for the next edit to `AGENTS.md`.
4. **No regressions:**
   - `just gates` passes.
   - `REQUIRE_ALL=1 just gates-selftest` passes 79 of 79. It is slow: log it to your scratch directory and wait for it. Do not edit the tree while it runs.
   - `just validate` and `just decisions-index --check` pass.
5. **Decision drift:** run `just decisions-audit --changed main`.
6. **Your own cold read:** what you read, whether it was enough to do this verify, and anything you had to look up in `AGENTS.md` beyond it.
7. **Verdict:** exactly one of:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST (numbered, each with its input, and whether it is in code, tests or text);
   - ❌ REJECTED.

   Weaknesses that round 1 did not ask to fix and that need no change before ship go under "Follow-up work identified", not the punch list.

## Out of Scope

- Fixing anything, merging, or changing the PR.
- Rewording the moved rules, design and ship rules, the template's own files, and the token measurement.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict. Commit only this handoff and, if your verdict is ✅, the spec's verify timeline line; do not push or change the PR.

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
