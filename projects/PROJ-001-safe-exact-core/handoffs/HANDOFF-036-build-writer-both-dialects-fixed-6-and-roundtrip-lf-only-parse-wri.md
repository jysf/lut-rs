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
  id: HANDOFF-036
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-011

project:
  id: PROJ-001
  stage: STAGE-002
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

# HANDOFF-036: Writer: both dialects, `Fixed(6)` and `RoundTrip`, LF only, `parse(write(c)) == c`, OCIO and ffmpeg load every written file, parse-write-parse fuzz target

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-011` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-011-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md`. Read these sections twice: "The format", "Refusals and their order", "The round-trip guarantee", "Nearest wrong behaviour" and "Failing Tests". The design-time probe results (the digits, the reader's text rules, and the OCIO and ffmpeg table) are measured facts. Do not re-derive them; STOP if you observe something different.
- **DEC-007:** `./decisions/DEC-007-writer-and-encoding-metadata.md`, the writer's contract.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-011-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-007`: one explicit dialect, LF only, byte-identical output, `Fixed(6)` and `RoundTrip`, errors instead of lossy collapse.
- `DEC-004` and `DEC-005`: `Cube`, `Body`, the dialects, the keywords and the number grammar.
- `DEC-006` and the constraint `numeric-contract-operations`: `src/write.rs` is on its path list.
- `DEC-009` and `DEC-013`: the oracle runs the tools, never reads them, and runs in native mode by default.
- `DEC-010` and `DEC-014`: the new fuzz target, its flags, and the fuzz crate's dependencies, which stay unchanged.
- `DEC-012`: every gate is one case of `ci/gates.sh`, shown red by `ci/gates-selftest.sh`.
- `DEC-003`: no `unsafe`, deny-level panic lints.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `numeric-contract-operations`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- SPEC-008 to SPEC-010 (`specs/done/`). The reader's rules are the arbiter of what the writer may emit.
- `fuzz/src/check.rs` already has `same_cube_bits`, `check_results` and a test-only parse stand-in. Reuse that pattern for `check_write`.
- The host has OCIO 2.6.0 and ffmpeg 9.0.2. The native oracle mode provisions the pinned versions (`oracle/native.sh`).

## Expected Deliverables

- Code implementing SPEC-011's Acceptance Criteria, with all of its Failing Tests passing.
- The golden file, generated once with `LUT_RS_BLESS=1` and checked by eye before it is committed.
- `tests/write_oracle.sh` and `--selftest` run in native mode, with their output in the handback.
- `just write-exhaustive` run once, with its count and failures in the handback.
- The fuzz gate run locally with `FUZZ_SECONDS=60` for all three targets, and the gate self-test run with `REQUIRE_ALL=1`.
- The "Nearest wrong behaviour" mutants, each listed in the handback with the test that killed it, or a reason it is equivalent.
- A PR against `main` from branch `feat/spec-011-writer`, with the description from `just pr-body SPEC-011 build`.

## Out of Scope

- The encoding comment and the `encoding` field (SPEC-012).
- `std::io::Write` streaming.
- Per-sample tool agreement (STAGE-003).
- New reader rules or `ParseOptions` fields.
- Any dependency, or a change to `deny.toml`.
- Editing DEC-007, DEC-010 or DEC-014. A contradiction goes to `guidance/questions.yaml` and the handback.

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
