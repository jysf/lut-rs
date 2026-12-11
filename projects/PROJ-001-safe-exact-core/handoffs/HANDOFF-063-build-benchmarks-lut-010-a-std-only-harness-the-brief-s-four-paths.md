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
  id: HANDOFF-063
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-11
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-023

project:
  id: PROJ-001
  stage: STAGE-004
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

# HANDOFF-063: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-023` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-023-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths.md`. Read "Behaviour", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Brief:** `docs/brief/lut-rs-technical-brief.md`, "Performance".
- **Code:** `src/apply.rs`, `src/model/lut3d.rs` (`bake`), `src/write.rs`, `src/parse/reader.rs`, `fuzz/Cargo.toml` (the separate-crate pattern), `ci/gates.sh`, `ci/gates-selftest.sh` (`run_case`), `ci/slow-gates-needed.sh`, `.github/workflows/ci.yml`, `justfile`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-010 (amended 2026-12-11): benchmarks in v0.1 and the same-job A/B regression gate. It is read-only.
- DEC-001: no external dependency without its own DEC, so no `criterion`.
- DEC-003: no `unsafe`; the bench crate forbids it.
- DEC-006: the outputs the bench digests must not move.
- DEC-011: public-friendly content.
- DEC-012: CI gates live in `ci/gates.sh`, are shown red in the self-test, and existing job names stay.
- DEC-014: the separate `fuzz/` crate, the pattern `bench/` follows.

### Constraints that apply

- `zero-runtime-dependencies`, `no-new-top-level-deps-without-decision`, `no-unsafe-no-panics`, `test-before-implementation`, `public-friendly-content`.
- **Signals** (`guidance/signals.yaml`):
  - `harness-red-end-to-end` and `harness-mutant-needs-pair`: the decision is a pure function with its own red cases, and the gate has end-to-end red cases;
  - `red-case-both-sides`: the 0.90 threshold gets a case on each side, and one exactly on it;
  - `equivalence-needs-two-faults`;
  - `selftest-host-cannot-show-strict-red`: say which cases only CI can show;
  - `disclose-test-edits`;
  - `sandbox-rejects-eval-word`.

### Prior related work

- SPEC-019 and SPEC-020 (`apply_f32`, `apply_u16`, `apply_u8`, the measured subject), SPEC-013 (the fuzz gate and its self-test cases, the pattern for a gate outside `all`).

## Expected Deliverables

- The changes in SPEC-023's "Outputs", tests first.
- A PR from `feat/spec-023-benchmarks`, with its description from `just pr-body SPEC-023 build`.

## Out of Scope

- Any change under `src/`, `tests/`, `fuzz/`, `decisions/` or the brief, and the root `Cargo.toml` and `Cargo.lock`.
- Optimisation (SPEC-024), or failing on the 50 MP/s target.
- An external dependency, a stored-baseline gate, RGBA or BGRA layouts, or other table kinds.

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
