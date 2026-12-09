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
  id: HANDOFF-053
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-018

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
  status: pending                  # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-018-tetrahedral
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-053: Tetrahedral interpolation

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-018` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-018-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde.md`. Its "User decisions" section fixes the form and the tie rule. "Verified at design time" gives the probe's figures and each fact's file and line on `main` at `d79a228`; STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-018-build.md`
- **Shipped work to reuse:**
  - SPEC-015's `map`, `cell` and `lerp` (`src/eval.rs`);
  - SPEC-016's `Lut3d::corners`, its tests, independent reference, bounds and digests (`tests/eval_3d.rs`);
  - SPEC-017's oracle (`examples/oracle_samples.rs`, `oracle/per_sample.sh`, `oracle/oracle.py`).
  All three specs are archived under `specs/done/`, with their handoffs.
- **CLF Appendix A** (provenance P-04, CC BY 4.0), `docs.acescentral.com/clf/specification`: the six tetrahedra. You may read it. OCIO is run as a tool and never read.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-006`: the numeric contract. Its tetrahedral bullet was amended in the design PR, with the user's approval, to name the weighted-sum form and the tie rule. It is read-only from here.
- `DEC-009`: the per-sample OCIO rule (relative above magnitude 1, 1e-6, the 2 ULP shaper slack).
- `DEC-011`: public-friendly content.
- `DEC-012`: gates and CI structure.

Every decision, and the brief, is read-only in this cycle.

### Constraints that apply

- `no-unsafe-no-panics` and `numeric-contract-operations`: only `+ - * /`, comparisons and conversions; no `mul_add`, and nothing reordered.
- `zero-runtime-dependencies`.
- `test-before-implementation`: a separate tests-first commit, pushed, failing against stubs.
- `oracles-shown-red`: every comparison has a fault that fails and a control that passes.
- `provenance-and-clean-room`, `public-friendly-content`.

### Signals that apply

- `red-case-both-sides`, `harness-red-end-to-end`, `harness-mutant-needs-pair`, `equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`.
- `sandbox-rejects-eval-word`: put any shell line containing that word in a script file.

## Expected Deliverables

- `Interp::Tetrahedral`, the reduction, the `Lut3d::eval` arm, and the docs and contract text, as the spec says.
- The tests in "Failing Tests". The tetrahedral digest is pinned on three platforms, and both existing digests are unchanged.
- The fuzz target covering both interpolations.
- The oracle changes: `run`'s interpolation argument, `per_sample.sh --interp tetrahedral`, the header-reader order fix, the `oracle.yml` steps, and the FINDINGS table from the container job.
- A PR against `main` from branch `feat/spec-018-tetrahedral`, with the description from `just pr-body SPEC-018 build`.

## Out of Scope

- Any change to trilinear or to its digest.
- `apply_*`, integer paths and ffmpeg (SPEC-019 and SPEC-020).
- Editing any decision, the brief or a template, and renaming any CI job.
- Performance.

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
