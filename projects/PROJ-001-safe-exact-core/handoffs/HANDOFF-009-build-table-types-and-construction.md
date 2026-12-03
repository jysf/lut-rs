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
  id: HANDOFF-009
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-4-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-02
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-009: Table types and construction

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-003` to `claude-sonnet-4-6` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work.

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-003-table-types-and-construction.md` (read "Verified at design time", "Public surface" and "Notes for the Implementer" twice; where it differs from the brief's API sketch, the spec wins)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-003-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-004` — private fields, validating constructors, typed errors, `Send + Sync`. It leaves the exact visibility to this spec; the spec's "Public surface" is the answer.
- `DEC-006` — the `bake` node-coordinate formula (end nodes pinned) and the no-`floor`/`round`/`trunc`/`mul_add` rule. The probed bit patterns in the spec must reproduce.
- `DEC-003` — deny-level panic lints; no panic on any input; write the size and index arithmetic so it is visibly safe.
- `DEC-011` — public-friendly content.
- `DEC-012` — tests run on the MSRV toolchain and under wasmtime (`wasm32-wasip1`); the crate builds `no_std` on `thumbv7m-none-eabi`.

### Constraints that apply

- `no-unsafe-no-panics` — the point of the constructors.
- `numeric-contract-operations` — only basic float operations in the node formula.
- `zero-runtime-dependencies` — no dependency of any kind.
- `public-friendly-content` — docs and comments describe the crate generically.

### Prior related work

- `PR #10` — the crate skeleton, lints and gates; copy the test style and keep the gates green.
- SPEC-001 and SPEC-002 verify rounds: tests passed for the wrong reason, and cost figures were taken before the final commit. Assert exact error values, not `is_err()`, and sum cost after your last commit.

## Expected Deliverables

- `src/error.rs`, `src/model/*`, the `src/lib.rs` re-exports and `tests/table_types.rs` as the spec describes, all tests passing, `just gates` and `just gates-selftest` green.
- `docs/api-contract.md` and `docs/data-model.md` updated for the surface and the deviations from the brief's sketch.
- A PR against `main` from branch `feat/spec-003-table-types`, description from `just pr-body SPEC-003 build`; tick the constraints you checked.
- In the handback: the two adversarial checks the spec names (both went red and were restored), the time the size-256 `identity` test takes, and anything in the spec that was ambiguous.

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

- Editing any decision (report; the architect amends).
- `Cube`, `Body`, parsing, writing, evaluation, GPU export, encoding metadata.
- A mutation API, a `get(r, g, b)` accessor, an allocation-failure error.
- Any dependency, CI job or `unsafe`.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** <branch>; PR #<n>
- **Completed at:** <YYYY-MM-DD>
- **All acceptance criteria met?** <yes | partly, with which not and why>
- **For `verify`:** n/a

### Cost self-report

- **Tokens (total):** <real number, summed after your last commit and push, or label it a floor>
- **Estimated USD:** <number | null with the reason>
- **Duration (minutes):** <n>
- **Source of the number:** <transcript | other, how>

### Drift and new artifacts

- **New decisions emitted:** <none | list>
- **Deviations from spec:** <none | list>
- **Adversarial checks (end-node pin removed; non-finite check removed):** <both went red and were restored | what happened>
- **Time taken by the size-256 `identity` test (debug):** <seconds; ignored or not>
- **Follow-up work identified:** <none | list>

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

4. **Which kind of context problem was the worst one above?**
   — <one word: fidelity | scope | stale | missing | none>
