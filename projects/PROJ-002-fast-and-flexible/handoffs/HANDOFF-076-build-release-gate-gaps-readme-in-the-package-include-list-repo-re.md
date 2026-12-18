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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                  # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 3820388               # REAL combined count — what cost-audit reads
  estimated_usd: 0.92              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 36
  branch: feat/spec-028-release-gate-gaps
  pr: https://github.com/jysf/lut-rs/pull/147
  completed_at: 2026-12-17         # YYYY-MM-DD
  notes: "re-summed by the orchestrator from the builder transcript per docs/cost-tracking.md (37 messages deduped by message.id, max output each: input 76, cache creation 123,459 (all 5m), cache read 3,672,410, output 24,443). Priced at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $0.10 cache-read per MTok). The Agent result's subagent_tokens (124,703) is a different quantity and is not used. Duration from the Agent result (2,141,968 ms). PR opened by the orchestrator against design/spec-028 (#146 unmerged). Orchestrator reran the package and docs gates on rustc 1.100.1: both pass with the new log lines."
  synced_at: 2026-12-17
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

- **Branch / PR:** `feat/spec-028-release-gate-gaps` (cut from `design/spec-028`); PR opened by the orchestrator
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** yes
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null in the front-matter's sense: no transcript figure was available to the session; the orchestrator re-sums
- **Estimated USD:** null
- **Duration (minutes):** about 45, most of it the full gate runs
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none. Existing tests or self-test cases edited: none; `run_control` gained an optional fourth argument (existing calls unchanged). The docs link check returns before the two `cargo doc` runs when it fails.
- **Red evidence (before the fix, unchanged gates, commit 181eec8):** `package-readme-not-included`, `package-readme-key-removed`, `docs-relative-link`, `docs-relative-no-slash`, `docs-relative-reference`, `docs-relative-example`: the gate passed on the violation. `package-include-control` and `docs-valid-links`: the log did not match the pattern.
- **Nearest wrong behaviour (each built in a scratch edit of gates.sh, caught, restored):** rewrite-only `readme =` line (sed): `package-readme-key-removed` fails. Reject only targets with `/`, and accept any target containing `#`: `docs-relative-no-slash` fails in both. Scan `///` only: `docs-relative-reference` and `docs-relative-example` fail. Inline links only: `docs-relative-reference` fails. Scan `src/` only: `docs-relative-example` fails. Allow-list without the disambiguator, without `!`, or without `()`: `docs-valid-links` fails each time.
- **Follow-up work identified:** none

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material; the probe findings in the spec held exactly (29 paths, 14 links in 22 files).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing; the single-case scratch self-test (10 s) made the red runs cheap.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — none
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
