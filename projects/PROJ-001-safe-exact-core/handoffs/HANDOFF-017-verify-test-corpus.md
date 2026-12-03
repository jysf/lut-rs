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
  id: HANDOFF-017
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-005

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

# HANDOFF-017: Test corpus (verify)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-005` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle. PR 29 was merged before verify, so you review merged `main` at fea208f, on branch `verify/spec-005`.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Check beyond the acceptance criteria

- Build handoff and handback: `HANDOFF-015`. Spec: `specs/SPEC-005-test-corpus.md`. Decisions DEC-005, DEC-009, DEC-011, DEC-012; constraints `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`.
- **Mutate, do not just run.** For each rule in `tests/corpus.rs`, `regen_tier2.sh --check/--selftest`, `fetch_tier4.sh`, `fetch_selftest.sh` and the tightened `oracle/selftest.sh` margins: for each, ask whether it can tell the right behaviour from the nearest wrong one that gives the same output (generator off by one node, a manifest row swapped, a file edited by one byte, a manifest expectation flipped, a notice entry removed, the size budget +1, slack of 1e-5 on the two margins). List each mutant and the case that caught it; a survivor is a punch-list item. Restore every mutation.
- **Spec ambiguities the builder resolved alone:** row naming for pair rows, and recording `open` rows as DEC-005 values with an `OPEN:` note. Judge both.
- **Tier 3:** read both licence pages yourself (CC0 claim, commit pins, checksums); confirm the two no-redistribution sources were not touched and `NOTICE` matches the files.
- **Tier 2:** committed bytes are the container's; host `--check` prints INFO for three files. Is that a silent pass for a real fault? Does `--check` still go red for a damaged file on those three?
- **OCIO disagreement (14 of 54):** each has a manifest note and question; confirm none is hidden.
- **`oracle/run.sh exec` addition**: any way it lets a tool run unpinned or with an implicit interpolation.
- **Scope and hygiene:** nothing under `src/`, no dependency, public-friendly (DEC-011), no network at `cargo test` time, wasm32-wasip1 gate sensible, corpus size budget.
- The builder's cost (39,852,271) is a floor; do not re-sum it.

### Context the Receiving Agent Needs (primary)

### Primary

- **Project brief:** `./projects/PROJ-001-<slug>/brief.md`
- **Stage:** `./projects/PROJ-001-<slug>/stages/STAGE-001-<slug>.md`
- **Spec:** `./projects/PROJ-001-<slug>/specs/SPEC-005-<slug>.md`
- **Reviewer brief (OPTIONAL, verify handoffs):** `./guidance/agents/<lens>.md` —
  pick a lens if this review should look at one thing hard. Omit for a
  general review; see `./guidance/agents/README.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md` — this repo's test
  framework, lint quirks, runtime globals and gotchas. Read it; it exists so a
  cold agent doesn't rediscover them (DEC-004 rule 5).

### Decisions that apply

- `DEC-NNN` — <one-line summary of why this matters here>
- `DEC-MMM` — <one-line summary>

### Constraints that apply

Check `./guidance/constraints.yaml` for full text. These constraints
apply to the paths touched by this task:

- `constraint-id-1` — <one-line summary>
- `constraint-id-2` — <one-line summary>

### Prior related work

- `HANDOFF-YYY` — <one-line summary, if relevant>
- `PR #NNN` — <link, if relevant>

## Expected Deliverables

*(For a `verify` handoff, replace this block with the verify contract below.)*

- Code changes implementing SPEC-005's Acceptance Criteria.
- All failing tests in SPEC-005 now passing.
- Any new tests required to cover edge cases.
- A PR against `main` from branch `feat/spec-XXX-<slug>`.
- PR description from `just pr-body SPEC-005 build`: it fills this
  handoff ID, the spec, stage and project IDs, the referenced and new
  `DEC-*`, and the constraints the diff touches (tick the ones you checked).

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered
  honestly (*"nothing was unclear"* is suspicious)?
- Decision drift — run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- For any criterion claiming **runtime behavior** (a component registers, a hook
  fires, a binary resolves on PATH, a config takes effect), confirm the
  *behavioral* surface was exercised — not just the shape validated. That is the
  defect class that escapes (AGENTS.md §12).
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

Explicit list of what this handoff does NOT include. If the receiving agent
thinks any of these need to happen, they should create a new spec in
the stage's backlog, not expand this handoff.

- Editing code, corpus files or decisions (report; do not fix).
- Starting Docker. Use `ORACLE_HOST=1`; the container ran in CI only and its green run is evidence.
- SPEC-006 (native oracle) and its `oracle/run.sh` overlap.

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
