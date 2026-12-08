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
  id: HANDOFF-051
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-08
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-017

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
  branch: feat/spec-017-ocio-per-sample
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-051: OCIO per-sample oracle

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-017` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-017-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr.md`. "Verified at design time" gives each fact's file and line as read on `main` at `3b8daa2`, and the figures from the design probe. STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-017-build.md`
- **The oracle harness:** `oracle/oracle.py`, `oracle/run.sh`, `oracle/selftest.sh`, `oracle/FINDINGS.md`, `.github/workflows/oracle.yml`.
- **The corpus:** `tests/corpus/README.md` and `tests/corpus/tier1/MANIFEST.tsv`.
- **Shipped SPEC-016** (`specs/done/`): `Cube::eval`, and the shaper-then-3D order.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-009`: the oracles and their tolerances. Its OCIO clause is what this spec measures. The user chose the new form on 2026-12-08: relative above magnitude 1, plus a slope allowance for shaper files. The decision text is edited at ship, not here.
- `DEC-006`: the numeric contract `Cube::eval` follows.
- `DEC-011`: public-friendly content.
- `DEC-012`: gates and CI structure.

Every decision is read-only here, and so is the brief.

### Constraints that apply

- `oracles-shown-red`: every comparison ships with a fault that must fail and a control that must pass.
- `zero-runtime-dependencies`: the example is std only; no dependency anywhere.
- `test-before-implementation`: the self-test cases come first and fail first.
- `provenance-and-clean-room`: OCIO is run as a tool, never read.
- `public-friendly-content`.

### Prior related work

- SPEC-004 (the oracle harness), SPEC-006 (native mode), SPEC-013 (the tier-2 corpus checks), SPEC-014 (the aarch64 native oracle leg).
- Signals that apply:
  - `red-case-both-sides`;
  - `harness-red-end-to-end`;
  - `equivalence-needs-two-faults`;
  - `sandbox-rejects-eval-word` (put any shell line containing that word in a script file).

## Expected Deliverables

- `examples/oracle_samples.rs`, `oracle/per_sample.sh` with `--selftest`, the `compare` options and the header-reader fix in `oracle/oracle.py`, the new `oracle/selftest.sh` cases, and the `oracle.yml` changes, all as the spec says.
- The per-file table in `oracle/FINDINGS.md`, from the container job.
- In the handback, the proposed replacement text for DEC-009's OCIO clause and the brief's two lines.
- A PR against `main` from branch `feat/spec-017-ocio-per-sample`, with the description from `just pr-body SPEC-017 build`.

## Out of Scope

- Any change under `src/`. A disagreement with OCIO is reported, not fixed.
- Tetrahedral and ffmpeg per-sample checks (SPEC-018, SPEC-020).
- Editing any decision, the brief or a template, and renaming any CI job.
- Making the oracle jobs required checks.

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
