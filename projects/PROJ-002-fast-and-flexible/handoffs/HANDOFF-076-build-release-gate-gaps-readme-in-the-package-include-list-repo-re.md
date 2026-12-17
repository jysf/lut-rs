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
  id: HANDOFF-076
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-028

project:
  id: PROJ-002
  stage: STAGE-005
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

# HANDOFF-076: Release-gate gaps: README in the package include list, repo-relative links in crate docs

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-028` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. Verify is a separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re.md`. Read "What the design probe found", "Outputs", the token rule, "Failing Tests" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-005-carry-over-and-groundwork.md`
- **Project brief:** `./projects/PROJ-002-fast-and-flexible/brief.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **Code:** `ci/gates.sh` (`package_files`, `gate_package`, `gate_package_in`, `gate_docs`), `ci/gates-selftest.sh` (`run_case`, `run_control`, `append_lib`, the `package-*` and `docs-broken-link` cases), `Cargo.toml` (`readme`, `include`), `ci/package-files.txt`.

### Toolchain: read this before running anything

On this Mac, Homebrew `rustc` 1.99.1 (`/opt/homebrew/bin`) comes before rustup on PATH. It has no wasm32 or thumbv7m targets, and its clippy fails on `tests/*.rs`. Run **every** cargo, `just` and `sh ci/...` command with:

    export PATH=$HOME/.cargo/bin:$PATH   # rustup's rustc 1.100.1, all targets

Check with `rustc --version` first.

### Decisions that apply

- `DEC-012`: one gate script, and a self-test that shows each gate red against a deliberate violation after a passing control. Both new checks follow it.
- `DEC-011`: public-friendly content. No host names or user paths in anything committed.
- `DEC-001`: no dependency of any kind.

### Constraints that apply

- `test-before-implementation`: the eight self-test cases first, seen failing (or, for the two pass cases, seen not matching their pattern) before the gates change.
- `no-new-top-level-deps-without-decision`.
- `public-friendly-content`.

### Prior related work

- SPEC-026 (PROJ-001): built the `package` and `docs` gates and recorded both gaps as residue.
- PATCH-002: the most recent change to `ci/gates-selftest.sh` (`run_bench_case`).

## Expected Deliverables

- The two checks in `ci/gates.sh`, the `run_control` setup argument and the eight cases in `ci/gates-selftest.sh`, and the `Cargo.toml` comment, as the spec's Outputs say.
- Red evidence for each new case before the fix, in a commit message or the handback.
- Gates green: `just gates`, `just gates-selftest` (every case), `just validate`.
- Commits on branch `feat/spec-028-release-gate-gaps`, pushed, and the PR opened with `just pr-body SPEC-028 build`.
- In the handback notes: every existing test or self-test case you edited, and why.

## Out of Scope

- Any change to `src/`, `tests/`, `bench/`, `fuzz/`, `include`, `readme`, `ci/package-files.txt`, `decisions/` or the workflow files (CI job names stay as they are).
- Checking that `http(s)` links resolve, or links in `README.md`.
- STAGE-005's other specs (SPEC-029, SPEC-030) and DEC-013.
- If the include check cannot be done without changing the published files, or the token rule rejects a link rustdoc needs, stop: add a question to `guidance/questions.yaml` and hand back `blocked`.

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
