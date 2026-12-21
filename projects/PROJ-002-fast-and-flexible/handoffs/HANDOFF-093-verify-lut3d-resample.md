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
  id: HANDOFF-093
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-093: `Lut3d::resample` (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-031` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-091) returned a three-item punch list, all
text; the round-2 build (HANDOFF-092, Sonnet 5.5) fixed it and added an oracle comparison count
(architect item 4). You did none of the design, the builds or round 1. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-031-lut3d-resample.md`, its "Round
  2" section first, then the rest as the contract.
- **Round 1 verdict and its inputs:** HANDOFF-091's `## Handback`.
- **Round 2 build:** HANDOFF-092 and its handback. Its claims are claims, not evidence.
  Deviation to judge: `RESAMPLE_SIZES` accepts commas or spaces.
- **The change since round 1:** `git diff 6cd18ac..b98ffdc` (`323f7c1` and `a7d5c66` are records;
  the code head of round 1 was `1b5007b`, reviewed at `6cd18ac`). The PR is #161.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively. The shell is zsh: run word-list
loops under `sh`.

### Decisions and constraints

- `DEC-006`, `DEC-009`. `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each round-1 item closed,** shown from the tree: the bound's wording agrees in DEC-006, the
   rustdoc, the CHANGELOG and `docs/api-contract.md` and matches what T3 tests;
   `docs/fuzzing.md`'s two statements; HANDOFF-090's reflection.
2. **Item 4.** `oracle/resample.sh` fails with `reason=comparison_count` when a size is dropped,
   passes on the full run (156 comparisons), and `--selftest` shows the new case red with its
   control (14 cases). Rebuild at least two wrong versions of the count check in a scratch copy
   (for example, one that counts files only, or compares with a literal 156 so a dropped file and
   an extra size cancel) and say what catches each.
3. **No regressions.** `just gates`; `just validate`; `just decisions-index --check`;
   `cargo test --release --test resample`. Round 2 changed nothing under `ci/` or `tests/`, so the
   gate self-test is not required; say whether you agree.
4. **Text against code:** grep the round-2 figures (`k (N - 1) + 1`, `about 180`, `6.56e-7`,
   `5.07e-7`, `156`) and confirm each statement.
5. **CI on #161:** read the latest run's results with `gh`; name any failing or pending job.
6. **Your own cold read:** what you read, and whether it was enough.
7. **Verdict:** exactly one of ✅ APPROVED (at commit SHA), ⚠ PUNCH LIST (numbered, each with its
   input and location), ❌ REJECTED. Weaknesses that need no change before ship go under
   "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- Re-opening round 1's approved areas (code, tests, fuzz target, CI) unless round 2 changed them.
- The round-1 follow-ups not taken into round 2 (the fuzz target list in two places; a bound that
  grows with N; signal `tetra-eval-overflow-near-max`).

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict in your final message. Do not commit or push; the orchestrator commits your handback.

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
