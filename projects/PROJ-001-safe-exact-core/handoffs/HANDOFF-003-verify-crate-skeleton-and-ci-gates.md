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
  id: HANDOFF-003
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-4-7           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4027337            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 10
  branch: verify/spec-001-r2
  pr: 10
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "Verify round 2 of PR 10 at 2758d67: punch list of 2 (zero-deps reason pattern matched by the copy path; rework build cost 949,202 re-sums to 3,758,510). tokens_total is this subagent transcript deduplicated by message.id (input 65, cache creation 151,103, cache read 3,849,813, output 26,356), taken before the commit, so a floor. estimated_usd null: docs/cost-tracking.md lists no rates for claude-opus-5-5."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-003: <Task Title — same as the spec's title>

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-001`
to `<to_agent>` (acting as `<to_role>`) for the **`<cycle>`** cycle.

# HANDOFF-003: Crate skeleton and CI gates (verify, round 2)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-001` to a fresh reviewer (acting as `verifier`) for the second **`verify`** round, after the build agent reworked the first round's punch list (commit 2758d67).

## Context the Receiving Agent Needs

### Primary

- **PR under review:** https://github.com/jysf/lut-rs/pull/10, branch `feat/spec-001-crate-skeleton-and-ci-gates`, head `2758d67`; diff against `main`.
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates.md`
- **Build handoff and handback:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-001-build-crate-skeleton-and-ci-gates.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

DEC-001, DEC-002, DEC-003, DEC-009, DEC-012.

### Constraints that apply

`zero-runtime-dependencies`, `no-unsafe-no-panics`, `license-policy` (its wording is being narrowed in PR #11, out of this PR), `oracles-shown-red`, `no-new-top-level-deps-without-decision`, `public-friendly-content`, `one-spec-per-pr`, `cost-captured-per-cycle`.

### Prior related work

- Round 1 verify returned a punch list. Its record is on the unpushed local branch `verify/spec-001` (commit `6b5188a`); read it with `git show 6b5188a --stat` and `git show 6b5188a:projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-002-verify-crate-skeleton-and-ci-gates.md` ONLY AFTER you finish your own independent review, to confirm each item is resolved. Do not review from it.

## Expected Deliverables

The verify contract, same as round 1:

- Acceptance criteria met; run the tests and gates yourself. Do not trust the handback.
- Try to weaken each gate on purpose (remove a flag, change a target, swap a runner) and check that the self-test goes red for the right reason; look for red cases that could pass vacuously and gates that could mask a failure.
- Decision drift: `just decisions-audit --changed main`. Constraint violations; non-trivial choices missing a DEC.
- Cost data: the handback figures are transcript-based; check them against `docs/cost-tracking.md` "Measuring a cycle".
- After your own review, confirm that each round-1 punch-list item (zero-deps coverage, nostd red case, wasm-test red case, `-D warnings` proof, cost figure, constraint wording) is resolved or deliberately deferred.
- Output exactly ONE of: APPROVED (with the reviewed commit SHA) / PUNCH LIST / REJECTED. Do not rewrite the code yourself.

## Out of Scope

- Fixing anything: list it. Merging the PR. The `license-policy` constraint reword (PR #11).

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

- **Branch / PR:** reviewed PR #10 (https://github.com/jysf/lut-rs/pull/10), head `2758d67f244e081d2f71afc715c76f5ea0afe551`; verify artifacts on `verify/spec-001-r2`.
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** Yes as written. Locally (stable 1.100.1, MSRV 1.90.0, wasmtime, cargo-deny) every `./ci/gates.sh <gate>` exits 0, a bad gate name and no argument exit 2, `REQUIRE_ALL=1 ./ci/gates-selftest.sh` gives 17 passed, 0 failed, 0 skipped; `just validate`, `just lint`, `just test`, `just build`, `just typecheck` pass and `just --list` shows `gates`, `gates-selftest`, `deny`; `just decisions-audit --changed main` (and `--changed origin/main`) is advisory only (DEC-012, re-read: consistent); shellcheck `-s sh` is clean. The workflow_dispatch run 46934879214 on 2758d67 ran all eleven jobs green, the self-test with 17 passed and 0 skipped, the msrv job on `rustc 1.90.0`, and the wasm-test job ran both canaries as `.wasm` under `wasmtime 51.0.0`. One self-test case set can pass vacuously (item 1), and the rework cost entry is a large undercount (item 2).
- **For `verify`:** ⚠ PUNCH LIST

**Punch list**

1. **The three `zero-deps` red cases match their reason on the copy's path, so they can pass vacuously.** The reason pattern is `zero-deps`, and each case runs in `$WORK/<case-id>`, whose id (`zero-deps`, `zero-deps-optional`, `zero-deps-target`) contains it. Any failure that prints the path matches. Probed: making `refresh_lock` a no-op leaves the lockfile stale, the gate then fails only with `error: cannot update the lock file .../zero-deps/Cargo.lock because --locked was passed`, and the self-test still reports 17 passed. Match the gate's own message instead (for example `expected exactly one line`), and preferably name copies so no case id can satisfy a pattern (for example `case-<n>`). Then show it: with `refresh_lock` disabled, the three cases must go red. (The gate itself is fail-closed; only the proof of its reason is weak.)
2. **Correct the rework build cost entry.** The spec's second build session records 949,202 tokens, 3 minutes, "a floor taken before the final commit". Re-summed after the session ended, per docs/cost-tracking.md "Measuring a cycle" (dedupe by `message.id`, largest output, input + cache creation + cache read + output), the build subagent transcript `subagents/agent-ae7337f1850c250c4.jsonl` from the rework message (17:46:35 UTC) to its end (17:53:11) is **3,758,510** tokens: input 42, cache creation 204,551, cache read 3,540,210, output 13,707, 19 messages, claude-sonnet-5-5, about 7 minutes. The recorded floor is about 4x low. The first round (messages before 17:00) re-sums to exactly 10,412,069, so that entry is right. Update the rework session's `tokens_total`, `duration_minutes` and `notes` (drop "floor").

Nits (not blocking; fix if convenient or carry as follow-ups):

- The `test` gate has no red case (the spec's Failing Tests list omits one), so `cargo test --locked` weakened to `--no-run` leaves the self-test green. A host case (change the canary bits, gate `test`, match `platform_canary` plus `assertion`) would close it.
- `clippy --all-targets` is unproven: removing `--all-targets` leaves the self-test green. A violation that `clippy.toml` does not exempt in test code (for example `x as u8` in a file under `tests/`) would prove it.
- The `wasm-build` red case matches any wasm32 target: switching the gate to `--target wasm32-wasip1` leaves it green. `#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]` would pin it to wasm32-unknown-unknown.
- `export PATH` in `gate_msrv` is redundant (PATH is already exported); harmless.

**Checked and fine (my own review, mutation by mutation)**

Each weakening below was applied to the working file, `REQUIRE_ALL=1 ./ci/gates-selftest.sh` rerun, and the file restored. Red means the self-test failed:

- clippy without `-D warnings`: red (lint-cast). Each of the five deny lints and `cast_possible_truncation` deleted from `Cargo.toml`: red (the matching case). `unsafe_code` deleted from `Cargo.toml`: green, because `#![forbid(unsafe_code)]` in `src/lib.rs` still rejects it (two layers; fine).
- `cargo fmt` without `--check`: red. nostd without `--target` or with `--target wasm32-unknown-unknown`: red. wasm-build without `--target`: red.
- wasm-test on the host (no `--target`): red, wrong reason. Runner not exported: red, control fails. `--no-run`: red.
- zero-deps without `--all-features`: red (optional). Without `--target all`: red (target). Line-count check removed: red (all three).
- deny without `licenses`: red. msrv version assert removed: red (msrv-wrong-compiler). msrv default toolchain `stable`, or its PATH assignment removed: red (controls fail).
- Lint reason patterns now match lint names (`unsafe.code`, `unwrap.used`, ...), not the echoed source. `format` (`Diff in`), `licence` (`GPL-3.0`), `msrv` (`1\.99`), `nostd` (`E0463`), `wasm-build` (`error: x`), `wasm-test` (`failed to run main module`) and `msrv-wrong-compiler` cannot be satisfied by their copy's path; only the zero-deps cases can (item 1).
- `ci/gates.sh` cannot mask a failure: `set -eu`, captured `cargo tree` output, `all` runs each gate in a subshell that stops the loop on failure. `fresh_copy` now fails on a failing `tar`.
- Workflow: `permissions: contents: read`; new checkouts `persist-credentials: false`; actions pinned by SHA with version comments; tools pinned; `--locked` everywhere; `cost-data` job unchanged (only the header comment changed).
- Constraints: no dependency added, `public-friendly-content` holds (no personal paths in the diff), one spec in the PR. The PR merges cleanly onto `origin/main` (abe559e, PR #11 touched only DEC-001 and `guidance/constraints.yaml`).

**Round-1 punch list (compared after my own review)**

1. zero-deps optional/target coverage: resolved (`--all-features --target all`, two new cases, each proven by mutation above).
2. nostd red case target-agnostic: resolved (`extern crate std;`, `E0463`; removing `--target` turns it red).
3. wasm-test red case target-agnostic: resolved (`failed to run main module`; the host run turns it red).
4. `-D warnings` proof: resolved (`lint-cast`).
5. Cost figure: resolved for the first round (10,412,069 re-sums exactly), but the new rework entry repeats the floor problem (item 2).
6. `license-policy` wording: resolved out of this PR by PR #11, now on `main` (dev-dependency carve-out stated).
   Nits: lint patterns now match lint names; `fresh_copy` no longer hides a `tar` failure. Both resolved.

**Missing `pull_request` CI run for 2758d67.** Nothing in `.github/workflows/ci.yml` explains it: `pull_request:` has no `types`, `branches` or `paths` filter (so `opened`, `synchronize`, `reopened` all trigger), the workflow has no job-level `if`, and the `concurrency` group only cancels runs, which would still be listed as cancelled. No run of any kind (and no check suite other than the dispatch one) exists for 2758d67. The PR history shows the same gap for its `opened` event (16:09, fde0256) and for both close/reopen cycles (17:18 and 17:53), while the `synchronize` at a041847 (16:22) did run (46924889194). The PR is mergeable (CLEAN), not a fork, and Actions is enabled for all actions, so this points to GitHub event delivery, not the workflow file. It does not block: `main` has no branch protection or required checks, the dispatch run tested the exact head SHA, and the only difference a `pull_request` run would add is the merge with `main`, which now differs only by PR #11 (DEC-001 and `constraints.yaml`; merge is clean). The push-to-main run after merge covers the merged tree. If a `pull_request` run appears for the post-rework head, prefer it over the dispatch run as the merge evidence.

### Cost self-report

- **Tokens (total):** 4027337 (input 65, cache creation 151,103, cache read 3,849,813, output 26,356; a floor)
- **Estimated USD:** null (docs/cost-tracking.md has no list rates for claude-opus-5-5; components are in the spec's session notes)
- **Duration (minutes):** 10
- **Source of the number:** harness transcript (`subagents/agent-a8e99ff65123b5138.jsonl`), deduplicated per docs/cost-tracking.md "Measuring a cycle", taken just before the commit, so a floor

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the review. The build's deviations (msrv selecting 1.90.0 with `rustup which`, the extra `msrv-wrong-compiler` case, reason matching, `readme` in `Cargo.toml`) are justified and need no DEC.
- **Follow-up work identified:**
  - The three nits above (test-gate red case, `--all-targets` proof, wasm-build target pin), if not taken in the rework.
  - Carried from round 1, still open: pin `cost-data`'s `actions/checkout@v7` by SHA once the architect lifts "leave it untouched"; raise DEC-012's confidence now that wasip1 and wasmtime are proven in CI; consider pinning the stable channel in `rust-toolchain.toml`.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The template block above the real HANDOFF-003 heading duplicates the title and delegation lines; and the verify prompt asks for a cost session "with real numbers" while the reviewer's own figure can only be a floor before its final commit.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Check every reason pattern against the copy's path first: the case directory is named after the case, so a pattern that repeats the case id is satisfied by any error that prints a path.

4. **Which kind of context problem was the worst one above?**
   — fidelity
