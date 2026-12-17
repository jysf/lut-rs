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
  id: HANDOFF-074
  cycle: build                 # build | verify (the patch pass: PATCH-002's `patch` cycle) — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-16
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-002

project:
  id: PROJ-002
  stage: null                  # a patch attaches to the project, not a stage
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

# HANDOFF-074: Bench gate: parse_65 speed report-only, bench-bit-moved self-test without an exact count

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-002` to `claude-sonnet-5-5` (acting as
implementer) for the **patch pass**: design and build fused, test-first. Verify is a
separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Primary

- **Patch (the spec for this pass):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-002-bench-gate-parse-65-speed-report-only-bench-bit-moved-self-t.md`. Problem, Decision, Fix and Failing Tests are all there; follow it.
- **Project brief:** `./projects/PROJ-002-fast-and-flexible/brief.md`
- **Stage context (the patch attaches to the project, but STAGE-005 framed it):** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-005-carry-over-and-groundwork.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`, especially "Benchmarks (SPEC-023, DEC-010)".
- **Code:** `bench/src/compare.rs` (the `Verdict` enum, `compare`, `render`, `failures`, and the tests that assert on `parse_65`), `ci/gates-selftest.sh` (`check_bench_slowdown`, `check_bench_bit_moved`, `run_bench_case` and its two `sed -n '1,60p'` lines), `docs/benchmarks.md` (the `parse_65` sections).

### Decisions that apply

- `DEC-010` — the bench gate's method (same-job A/B against the base commit, 0.90 threshold). Amend it in this pass: `parse_65`'s speed is report-only (user decision 2026-12-17); its output, nondeterminism and missing checks stay gated. Add the amendment the way earlier ones are written (dated, in the Decision text and Consequences; keep the rejected alternatives the patch lists).
- `DEC-003` — lint and safety policy; the bench crate keeps `unsafe_code = "forbid"` and the deny-level lints.
- `DEC-001` — no new dependencies, dev ones included.

### Constraints that apply

- `test-before-implementation` — write the three `compare.rs` tests and the self-test change first and see them fail.
- `no-new-top-level-deps-without-decision` — add none.
- `public-friendly-content` — docs and DEC text are public.

### Prior related work

- SPEC-023 (the gate and its self-test), SPEC-024 (the first `parse_65` false alarm), PATCH-001 (PR #123, closed unmerged: tried isolating the parse binary; it did not stop the effect), SPEC-027 (third false alarm, run 49607291073), SPEC-026 (the self-test's empty failure reason, run 49706296982).

## Expected Deliverables

- The fix in `bench/src/compare.rs` and `ci/gates-selftest.sh` as PATCH-002's Fix section describes.
- The three new `compare.rs` tests and the self-test coverage, failing first, then passing.
- The DEC-010 amendment and the `docs/benchmarks.md` update.
- Gates green: `just gates`, `cargo test` and `cargo clippy` in `bench/`, `just gates-selftest` (all cases).
- PATCH-002's `## Patch Completion` filled; `task.cycle` advanced to `verify` (`just advance-cycle PATCH-002 verify`).
- Commits on branch `patch/patch-002-bench-gate-parse-65` (already exists and is checked out; do not create another), pushed. Do **not** open the PR; the orchestrator opens it after reconciling.
- In the handback notes: every existing test you edited, and why (signal `disclose-test-edits`).

## Out of Scope

- Any change to `src/`, the bench workloads, the 0.90 threshold for other paths, or the A/B method.
- Link-order pinning or moving the parse path into its own binary (PATCH-001 tried it).
- STAGE-005's other items (release-gate gaps, deny gate, cold-read cut, DEC-013).
- The CHANGELOG, signal updates and `just archive-patch`: those are ship.
- If the fix turns out to need a new command or flag, or the report-only rule cannot be kept to speed alone, stop: add a question to `guidance/questions.yaml` and hand back `blocked`.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch (build; the orchestrator opens the PR) or return your verdict (verify).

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
