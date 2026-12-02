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
  id: HANDOFF-001
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-4-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-02
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-001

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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 10412069             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 14
  branch: feat/spec-001-crate-skeleton-and-ci-gates
  pr: 10
  completed_at: 2026-12-02        # YYYY-MM-DD
  notes: "tokens_total is the verify-corrected transcript re-sum for the first build round (one count per message.id, largest output, input 151 + cache creation 182,057 + cache read 10,168,851 + output 61,010). estimated_usd is null: docs/cost-tracking.md gives no list rates for this model. Rework rounds followed verify; each has its own session in the spec cost.sessions (this front-matter stays the first round)."   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-02
---

# HANDOFF-001: Crate skeleton and CI gates

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-001` to `claude-sonnet-4-6` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work.

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates.md` (read "Verified at design time" and "Notes for the Implementer" twice)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-001-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md` (it lists the `no_std` float gotcha and the Homebrew `PATH` quirk)

### Decisions that apply

- `DEC-001` — empty `[dependencies]`, dual licence, cargo-deny; its note on dev-dependency coverage is unresolved and is part of this spec.
- `DEC-002` — edition 2024, MSRV 1.90, `no_std + alloc`, semver, wasm32 built and tested in CI.
- `DEC-003` — `forbid(unsafe_code)` and the deny-level panic lints.
- `DEC-009` — every comparison and gate is shown red with a control.
- `DEC-012` — one gate script, the self-test, wasm32 tests on wasip1 under wasmtime (confidence 0.7; verify first).

### Constraints that apply

Full text in `./guidance/constraints.yaml`.

- `zero-runtime-dependencies` — `[dependencies]` stays empty.
- `no-unsafe-no-panics` — enforced by lints; `src/**` is almost empty here.
- `license-policy` — `cargo deny check licenses` in CI.
- `oracles-shown-red` — every gate has a deliberate violation and a control.
- `no-new-top-level-deps-without-decision` — this spec adds no dependency of any kind.
- `public-friendly-content` — describe the crate generically in files and comments.

### Prior related work

- None; this is the first build spec. Template CI (`cost-data`) already exists in `.github/workflows/ci.yml` and must be left as is.

## Expected Deliverables

- Every file under "Outputs" in the spec, and all Failing Tests passing (`just gates-selftest`, `cargo test`).
- A PR against `main` from branch `feat/spec-001-crate-skeleton-and-ci-gates`.
- PR description from `just pr-body SPEC-001 build`; tick the constraints you checked.
- The answer to `dev-dependency-licence-coverage` (cargo-deny and dev-dependencies) recorded in `deny.toml` comments, `guidance/questions.yaml` and, if the answer contradicts DEC-001 or DEC-012, a new superseding DEC.
- The selected GitHub Action SHAs listed in the PR description with their versions.

## Out of Scope

- Any library code, types, parsing or evaluation (SPEC-003 onward).
- Dev-dependencies, fuzzing, benchmarks, the oracle container and the corpus (later specs).
- A `clarify` entry for any crate.
- Publishing the crate or removing `publish = false`.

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

- **Branch / PR:** `feat/spec-001-crate-skeleton-and-ci-gates`, PR #10 (https://github.com/jysf/lut-rs/pull/10)
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** yes. Every gate passes locally and in CI (workflow_dispatch run on the branch: all eleven jobs green, the self-test with `REQUIRE_ALL=1` printed 14 passed, 0 skipped). The `pull_request` run did not start for the first push (GitHub created no run); the dispatch run covers the same jobs.
- **For `verify`:** n/a

### Cost self-report

- **Tokens (total):** 10412069 (basis: transcript, re-summed by verify: input 151, cache creation 182,057, cache read 10,168,851, output 61,010; model claude-sonnet-5-5)
- **Estimated USD:** null (docs/cost-tracking.md lists no rates for this model)
- **Duration (minutes):** 14
- **Source of the number:** harness transcript, measured per docs/cost-tracking.md

### Rework after verify (punch list items 1 to 5)

Gates and self-test strengthened: `zero-deps` now uses `--all-features --target all` (new red cases `zero-deps-optional`, `zero-deps-target`); the `nostd` violation is an unconditional `extern crate std;` matched on `E0463`; the `wasm-test` red case matches only wasmtime's `failed to run main module`; new `lint-cast` case shows `-D warnings` failing; lint patterns match lint names; `fresh_copy` no longer hides a failing `tar`. Each of items 2 to 4 was proved by temporarily weakening the gate (no `--target`, host `cargo test`, no `-D warnings`) and seeing the self-test go red, then restoring it. Rework round 1 cost: tokens_total 3758510 (input 42, cache creation 204,551, cache read 3,540,210, output 13,707), duration_minutes 7, basis transcript; the earlier 949,202 was a live-total delta and is withdrawn.

### Rework round 2 (verify round 2 punch list, plus non-blocking items)

`zero-deps` red cases now match the gate's own message (`expected exactly one line`) and run in neutral `case-<n>` directories (shown red by making the lockfile refresh a no-op); new red cases `test-fails`, `test-fails-std`, `lint-tests-target`; `wasm-build` violation pinned to `wasm32-unknown-unknown`; the redundant `export PATH` in the msrv gate removed (the msrv red cases stay green). 20 cases in all. Cost for this round (re-summed from the transcript per docs/cost-tracking.md, one count per message.id, largest output): tokens_total 4557774 (input 48, cache creation 227,168, cache read 4,314,728, output 15,830; 21 messages after 17:53:11 UTC; claude-sonnet-5-5), basis transcript, duration_minutes 9 of active working time. That total contains 823,724 tokens for four calls at 18:19:57 to 18:20:15 (a wake-up on a background notification after the round-1 handback, no rework) and 3,734,050 for the rework proper (about 18:23 to 18:31); the 26-minute idle gap before them is not counted. An earlier figure of 3,181,114 / 36 minutes was wrong (it started the window after the 17:53:11.758 message and counted the idle gap). Details in the spec cost.sessions.

### Rework round 3 (verify round 3 punch list)

Bookkeeping corrected as above, and one new red case: `test-fails-nostd` (a failing test behind `#[cfg(not(feature = "std"))]`), shown red by deleting the default and `--no-default-features` test runs from the gate so only the `--features std` run was left. 21 cases in all. Its cost is the fourth build session in the spec cost.sessions: tokens_total 1406575 (input 14, cache creation 236206, cache read 1163894, output 6461), 1 minutes, basis transcript, re-summed just before the final commit (so excluding the commit, push and CI wait).

### Drift and new artifacts

- **New decisions emitted:** none. DEC-012 holds: `wasm32-wasip1`, `thumbv7m-none-eabi` and wasmtime all worked locally (wasmtime 51.0.0) and in CI, so its confidence is unchanged at 0.7 pending the architect.
- **Answer to `dev-dependency-licence-coverage`:** cargo-deny 0.19.9 does not check dev-dependency licences (GPL-3.0 as normal or build dependency exits 4; as a dev-dependency, path or registry crate, with or without `exclude-dev = false`, exits 0 and is absent from `cargo deny list`). A manifest copy with `[dev-dependencies]` renamed to `[dependencies]` is flagged. `lut-cube` 0.3.1 needs no `clarify` entry (licence matched from file text as MIT; warning `no-license-field` only). Recorded in `deny.toml` and `guidance/questions.yaml`. This contradicts the constraint `license-policy` wording ("including dev-dependencies"), not DEC-001 or DEC-012, so no superseding DEC was written.
- **Deviations from spec:**
  - `ci/gates.sh msrv` selects 1.90.0 itself via `rustup which --toolchain 1.90.0 rustc` (override with `MSRV_TOOLCHAIN`), so it works where Homebrew's rustc precedes the rustup proxies; the self-test has an extra case `msrv-wrong-compiler` (not in the spec) proving the gate refuses a compiler that is not 1.90.0.
  - The self-test also greps each violation's output for the expected reason, so a gate cannot "fail" for the wrong reason.
  - `ci/gates.sh all` runs each gate in a subshell so the msrv PATH change cannot leak.
  - New jobs pin `actions/checkout` by SHA too; the existing `cost-data` job keeps `actions/checkout@v7` untouched as instructed.
  - `Cargo.toml` has `readme = "README.md"` (the file exists).
  - A failed assert on `wasm32-wasip1` aborts the wasm module rather than printing a normal test failure; the `wasm-test` red case matches on that.
- **Follow-up work identified:**
  - The first spec to add a dev-dependency must review dev-dependency licences by hand or extend the `deny` gate with the manifest-copy check, shown red.
  - The `license-policy` constraint text promises dev-dependency coverage the gate does not give; consider rewording it.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — How the `msrv` gate should select the compiler (the spec says "on that toolchain" only), and what a `zero-deps` violation should do to the lockfile under `--locked`. Both were resolved in the gate script and the self-test setup.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No decision; the `license-policy` constraint's "including dev-dependencies" is stronger than what cargo-deny delivers.

3. **If you did this task again, what would you do differently?**
   — Probe the dev-dependency behaviour before writing deny.toml, and put the self-test's per-case expected-failure pattern in from the start.

4. **Which kind of context problem was the worst one above?**
   — clarity
