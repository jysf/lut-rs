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
  id: HANDOFF-028
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-008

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

# HANDOFF-028: Adobe parser: 1D and 3D bodies, keywords, strict and lenient rows, `Cube` construction, corpus manifest check

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-008` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-008-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md` (read "Behaviour", the pinned outcomes table and "Nearest wrong behaviour" twice)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-008-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md` — this repo's test
  framework, lint quirks, runtime globals and gotchas. Read it; it exists so a
  cold agent doesn't rediscover them (DEC-004 rule 5).

### Decisions that apply

- `DEC-005` — every reader rule, the number grammar and the size limits. Do not edit it; contradictions go to `guidance/questions.yaml` and the handback.
- `DEC-004` — `Cube` and `Body`, validated tables with private fields; the spec settles `Cube`'s visibility (`#[non_exhaustive]`, public fields, `Cube::new`).
- `DEC-003` — panic lints are deny-level outside tests; use `get`, iterators and `checked_*`.
- `DEC-009` — the corpus manifest is the oracle for reader outcomes; every comparison is shown red.
- `DEC-010` — the fuzz target arrives in SPEC-010; keep `parse` callable on arbitrary bytes.
- `DEC-011` — public-friendly content.
- `DEC-012` — tests run on the MSRV toolchain and under wasmtime (`tests/parse.rs` must not read files).

### Constraints that apply

- `no-unsafe-no-panics` — no `unsafe`, no panic path; sizes checked before allocation.
- `zero-runtime-dependencies` — none, dev-dependencies included.
- `test-before-implementation` — write the failing tests first and watch them fail.
- `oracles-shown-red` — each new rule-table row mutated once; the manifest comparison shown red.
- `public-friendly-content`.

### Prior related work

- `HANDOFF-022` to `HANDOFF-027` and SPEC-007 (`specs/done/`) — the reader core this builds on; its reflection explains why token ends and rule owners are spelled out in this spec.
- SPEC-005 — the corpus generator, the manifest and the check-function pattern in `tests/corpus.rs`.
- PRs #40 to #42 (SPEC-007 build, verify records, ship).

## Expected Deliverables

- Code changes implementing SPEC-008's Acceptance Criteria.
- All failing tests in SPEC-008 now passing, the pinned outcomes table first.
- The "Nearest wrong behaviour" mutants run by you, each listed in the handback with the test that killed it or why it is equivalent.
- A PR against `main` from branch `feat/spec-008-adobe-parser`.
- PR description from `just pr-body SPEC-008 build`: it fills this
  handoff ID, the spec, stage and project IDs, the referenced and new
  `DEC-*`, and the constraints the diff touches (tick the ones you checked).

## Out of Scope

- The Resolve dialect (`*_INPUT_RANGE`, shaper, video-range flags, `dialect`): SPEC-009. Refuse it with `Unsupported` exactly as the spec says.
- The final error taxonomy, security fixtures, the fuzz target, caps on comments or unknown keywords: SPEC-010.
- The writer and encoding metadata: SPEC-011, SPEC-012.
- Any edit to DEC-004, DEC-005, the corpus files, or any manifest cell other than the two notes the spec names.
- Matching OpenColorIO where it disagrees.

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
