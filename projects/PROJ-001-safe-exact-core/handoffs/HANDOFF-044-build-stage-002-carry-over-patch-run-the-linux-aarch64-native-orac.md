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
  id: HANDOFF-044
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-014

project:
  id: PROJ-001
  stage: STAGE-003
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

# HANDOFF-044: STAGE-002 carry-over patch

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-014` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **STAGE-002 close:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`, "Carried to STAGE-003's first patch". It says where the four items come from.
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-014-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac.md`. Four numbered items. "Verified at design time" gives each item's file and line as read on `main` at `27ed19a`; STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-014-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **SPEC-005 verify item 10:** `HANDOFF-017`, punch item 10, and `HANDOFF-018`'s R4b and R4c rows. They are the mutants item 2 must kill.

### Decisions that apply

- `DEC-005` and `DEC-015`: the reader rules and the encoding comment, the sources of the DEC rows in item 2.
- `DEC-006`: the half-up integer rounding that P-09 cites.
- `DEC-009`: the oracle runs the tools and never reads them; every comparison is shown red.
- `DEC-011`: provenance and public content.
- `DEC-012` and `DEC-014`: gates, their self-test and the fuzz flags (item 4).
- `DEC-013`: native oracle mode, and `run.sh --mode`.

Every decision is read-only here.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`.

### Prior related work

- SPEC-002 (`specs/done/`): the provenance ledger and its checks.
- SPEC-005 (`specs/done/`): the corpus, the manifest and `READER_ROWS`.
- SPEC-013 (`specs/done/`): its reflection lists the three tidy-ups.
- Signals that apply:
  - `pinned-list-same-file`: the literal maps in item 2 must not be built from the files they check;
  - `harness-red-end-to-end`;
  - `red-case-both-sides`;
  - `equivalence-needs-two-faults`.

## Expected Deliverables

- All four items, with their red cases and mutants listed in the handback, including the command and its output.
- The oracle workflow green on the PR with three native legs, and the arm leg's measurements in `oracle/FINDINGS.md`.
- For item 3, a list of every source that could not be read: the row, each URL tried, and the status or reason.
- A PR against `main` from branch `feat/spec-014-carry-over`, with the description from `just pr-body SPEC-014 build`.

## Out of Scope

- Changing any brief fact a provenance read contradicts. Raise it as a question instead.
- Changing any oracle pin or DEC-009 bound.
- Library code, and evaluation.
- Editing any decision.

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
