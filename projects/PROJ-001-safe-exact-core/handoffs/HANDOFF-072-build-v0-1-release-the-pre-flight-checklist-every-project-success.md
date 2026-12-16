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
  id: HANDOFF-072
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-15
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-026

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

# HANDOFF-072: v0.1 release, Phase 1 (prep)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-026` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle: the reversible Phase 1 of the v0.1 release. The user runs Phase 2 (publish and tag).

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-026-v0-1-release-the-pre-flight-checklist-every-project-success.md`. It is a release spec (`task.type: release`). Read "Verified at design time", "Outputs", "Acceptance Criteria", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Project:** `./projects/PROJ-001-safe-exact-core/brief.md`, "Success Criteria" (the rows of the evidence table).
- **Release process:** AGENTS.md "Cutting a release", `projects/_templates/release-spec.md`.
- **Code and config:** `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/write.rs`, `src/parse/lines.rs`, `ci/gates.sh`, `ci/gates-selftest.sh`, `.github/workflows/ci.yml`, `app.just`.
- **Docs:** `README.md`, `CHANGELOG.md`, `SECURITY.md`, `docs/api-contract.md` "Guarantees", `docs/fuzzing.md`, `docs/benchmarks.md`, `docs/brief/lut-rs-technical-brief.md` ("Numeric contract", "Colour-encoding metadata", "Release gate for v0.1"), `guidance/toolchain-brief.md`.

### Decisions that apply

All read-only:
- DEC-001: no dependency of any kind.
- DEC-002: MSRV 1.90.
- DEC-006: the numeric contract the docs must state, no stronger.
- DEC-007 and DEC-015: the encoding comment.
- DEC-010: the evidence the release cites.
- DEC-011: public-friendly content.
- DEC-012: one gate script, every gate shown red.

### Constraints that apply

- `test-before-implementation`, `zero-runtime-dependencies`, `license-policy`, `public-friendly-content`, `no-secrets-in-code`.
- **Signals** (`guidance/signals.yaml`): `disclose-test-edits`, `harness-red-end-to-end`, `sandbox-rejects-eval-word`.

### Prior related work

- SPEC-001: the gate script and its self-test, the model for the two new gates and their cases.
- SPEC-025: the 24-hour fuzz evidence the release cites.
- SPEC-023 and SPEC-024: the benchmark figures.
- SPEC-027: the video example and docs, the most recent docs.

## Expected Deliverables

- The changes in SPEC-026's "Outputs", tests first.
- The spec's "Release Pre-Flight" and "Success Criteria Evidence" sections filled with evidence: CI run ids on the PR's head, docs and gates.
- The `cargo publish --dry-run --locked` output and the clean-consumer runs, in the handback.
- A PR from `release/v0.1.0`, with its description from `just pr-body SPEC-026 build` and the spec's "Release Notes" pasted in.

## Out of Scope

- Running `cargo publish` (only `--dry-run`), creating or pushing any tag, or a GitHub Release.
- Any non-comment change to `src/`; any change to `tests/`, `fuzz/`, `bench/`, `decisions/`, the brief or templates.
- Re-running the 24-hour fuzz workflow or dispatching any workflow.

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
