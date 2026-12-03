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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 2908217               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 5
  branch: feat/spec-003-table-types
  pr: null
  completed_at: 2026-12-02               # YYYY-MM-DD
  notes: "tokens_total is a FLOOR: summed from the build subagent transcript (25 unique message ids; input 49, cache creation 144574, cache read 2730758, output 32836) after the code commit and push but before the handback commit, PR creation and final steps, which add a small tail. estimated_usd is null because list rates for claude-sonnet-5-5 are not in the repo. duration_minutes is the first-to-last message span of that transcript."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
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

- **Branch / PR:** feat/spec-003-table-types; PR #PRNUM
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** yes. Host, MSRV 1.90.0 (inside `ci/gates.sh msrv`) and wasmtime tests pass; `just gates` exits 0; `just gates-selftest` 21 passed, 0 failed, 0 skipped; `cargo doc` has no warnings.
- **For `verify`:** n/a

### Cost self-report

- **Tokens (total):** 2,908,217, a floor: summed after the code commit and push but before the handback commit and PR
- **Estimated USD:** null (list rates for the model that ran are not in the repo)
- **Duration (minutes):** 5 (transcript span)
- **Source of the number:** transcript: unique message ids, largest output each, input + cache creation + cache read + output

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none to the public surface. Internally a shared private `axis` helper in `src/model/mod.rs` computes node coordinates for both table types, and `Lut3d::identity` uses the same private fill loop as `bake` rather than calling `bake`.
- **Adversarial checks (end-node pin removed; non-finite check removed):** both went red and were restored. Pin removed: only `bake_pins_end_nodes` failed, with last node 0x3F666665 against 0x3F666666. `Lut3d::from_table` non-finite check removed: only `from_table_rejections_and_order` failed, returning `Ok` for the table holding NaN and infinity instead of `NonFinite { index: 2, channel: 2 }`.
- **Time taken by the size-256 `identity` test (debug):** about 0.21 s for the whole `size_bounds_3d` test, which includes the 256 identity; not ignored.
- **Follow-up work identified:** none

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocked me and every probed bit pattern reproduced first time. One small gap: the spec does not say what `identity` reports if the (unreachable) length computation overflows; I reused `SizeError::OutOfRange`, which can only happen on a 16-bit `usize`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. DEC-003, DEC-004, DEC-006 and DEC-012 covered it.

3. **If you did this task again, what would you do differently?**
   — Write the shared node-axis helper first; the end-node pin and the 3D reuse then fall out of one function.

4. **Which kind of context problem was the worst one above?**
   — none
