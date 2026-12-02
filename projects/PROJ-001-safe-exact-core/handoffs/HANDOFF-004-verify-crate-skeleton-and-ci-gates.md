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
  id: HANDOFF-004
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
  tokens_total: 5316322             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 11
  branch: verify/spec-001-r3
  pr: 10
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "Round 3 verify of PR 10 at eaa816c. tokens_total is a floor: subagents/agent-a9a07374e811180d6.jsonl deduplicated per docs/cost-tracking.md (one count per message.id, largest output), taken just before the commit; input 81, cache creation 164076, cache read 5113195, output 38970, 41 messages. estimated_usd null: docs/cost-tracking.md lists no rates for this model."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-004: <Task Title — same as the spec's title>

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-001`
to `<to_agent>` (acting as `<to_role>`) for the **`<cycle>`** cycle.

# HANDOFF-004: Crate skeleton and CI gates (verify, round 3)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-001` to a fresh reviewer (acting as `verifier`) for the third **`verify`** round, after the build agent addressed round 2's punch list (commit eaa816c).

## Context the Receiving Agent Needs

### Primary

- **PR under review:** https://github.com/jysf/lut-rs/pull/10, branch `feat/spec-001-crate-skeleton-and-ci-gates`, head `eaa816c`; diff against `main`.
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates.md`
- **Build handoff and handback:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-001-build-crate-skeleton-and-ci-gates.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

DEC-001, DEC-002, DEC-003, DEC-009, DEC-012.

### Constraints that apply

`zero-runtime-dependencies`, `no-unsafe-no-panics`, `license-policy` (reworded on main by PR #11), `oracles-shown-red`, `no-new-top-level-deps-without-decision`, `public-friendly-content`, `one-spec-per-pr`, `cost-captured-per-cycle`.

### Prior related work

- Two earlier verify rounds returned punch lists. Round 2 (commit 37268b8 on the unpushed local branch `verify/spec-001-r2`) found: the three `zero-deps` red cases could pass vacuously (pattern matched the case directory), and the rework cost entry was about 4x low (3,758,510 tokens, about 7 minutes, is the re-summed figure). Read `git show 37268b8:projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-003-verify-crate-skeleton-and-ci-gates.md` ONLY AFTER your own independent review, to confirm each item is resolved. Do not review from it.

## Expected Deliverables

The verify contract:

- Acceptance criteria met; run the tests and gates yourself and do not trust the handback.
- Weaken each gate on purpose (remove a flag, change a target, swap a runner, disable a helper such as `refresh_lock`) and check that the self-test goes red for the right reason. Look for red cases that can pass vacuously: patterns that match the case path, the echoed source line, or a success line. Count the cases and check the number stated in the spec.
- Decision drift: `just decisions-audit --changed main`. Constraint violations; non-trivial choices missing a DEC.
- Cost data: check every build session entry and the handoff figures against `docs/cost-tracking.md` "Measuring a cycle" by re-summing the build transcript yourself. The builder left HANDOFF-001's front-matter `tokens_total` at the first-round figure and put the later rounds only in the Handback section and the spec: judge whether that satisfies `just handback-sync` and `cost-audit`.
- Output exactly ONE of: APPROVED (with the reviewed commit SHA) / PUNCH LIST / REJECTED. Do not rewrite the code yourself.

## Out of Scope

- Fixing anything: list it. Merging the PR.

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

- **Branch / PR:** reviewed PR #10 (https://github.com/jysf/lut-rs/pull/10), head `eaa816cd6d79d14d8aa04157e4664601bb6e89ed`; verify artifacts on `verify/spec-001-r3`.
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** Yes as the spec words them. Locally (stable 1.100.1 with its `bin` first in PATH, MSRV 1.90.0, wasmtime 51.0.0, cargo-deny 0.19.9): `./ci/gates.sh all` exits 0, no argument and a bad gate name exit 2; `REQUIRE_ALL=1 just gates-selftest` gives 20 passed, 0 failed, 0 skipped (20 cases, matching the spec's count); with Homebrew's rustc first and no `REQUIRE_ALL` it prints honest `SKIP` lines for the three target cases. `just validate`, `just lint`, `just test`, `just build`, `just typecheck`, `just cost-audit` pass; `just --list` shows `gates`, `gates-selftest`, `deny`; shellcheck `-s sh` and `dash -n` are clean. `just decisions-audit --changed main` is advisory only (DEC-001, 002, 003, 012; re-read, consistent). CI on eaa816c: a `pull_request` run (46940855758) and a dispatch run, all eleven jobs green, self-test 20/0/0, msrv on `rustc 1.90.0`, canaries run as wasm under wasmtime. Action SHAs re-resolved: `actions/checkout` v7.0.1 = 3d3c42e5…, `taiki-e/install-action` v2.90.12 = 43dc658e…, both match.
- **For `verify`:** ⚠ PUNCH LIST

**Punch list**

1. **Correct the round-2 rework build cost entry.** The spec's third build session (and the HANDOFF-001 Handback "Rework round 2" paragraph) records 3,181,114 tokens, measured before the final commit. Re-summed after the session ended, per docs/cost-tracking.md "Measuring a cycle", every message of `subagents/agent-ae7337f1850c250c4.jsonl` after 17:53:11 UTC (21 messages, claude-sonnet-5-5) is **4,557,774**: input 48, cache creation 227,168, cache read 4,314,728, output 15,830. That is 1,376,660 (30%) low. It splits as 823,724 for four calls at 18:19:57 to 18:20:15 (woken by a background-task notification after the round-1 handback) and 3,734,050 for the round-2 rework proper (18:23:15 to 18:31:17, about 8 minutes active). The whole transcript re-sums to 18,728,353 against 17,351,693 recorded across the three build sessions; the first two entries (10,412,069 and 3,758,510, inclusive of the 17:53:11 message) re-sum exactly. Update that session's `tokens_total`, `notes` (drop "measured before the final commit") and `duration_minutes` (36 is wall clock including a 26-minute idle gap), the matching Handback paragraph, and the timeline's build line, which still quotes only the first round.
2. **The `test` gate's non-std runs are not shown red.** Deleting both `run cargo test --locked` and `run cargo test --locked --no-default-features` from `ci/gates.sh`, leaving only `--features std`, keeps `REQUIRE_ALL=1` self-test at 20 passed: `test-fails` is caught by the std run too, and `test-fails-std` only proves the std run. The crate's primary configuration (`no_std`, no features) can therefore lose its test run silently. Add the mirror of `test-fails-std`: a failing test behind `#[cfg(not(feature = "std"))]` (pattern its own test name), show it red by deleting the two runs, and update the spec's case count (21) and list. (Default and `--no-default-features` are identical while `default = []`, so one case covers both today.)

Nits (not blocking; take with the rework if cheap, otherwise carry):

- The `msrv` gate's `cargo test` is not shown red: deleting it keeps the self-test green (the `msrv` case is caught by `cargo build`). A failing-test violation run through the `msrv` gate would prove the canary runs on 1.90.0.
- `wasm-build`'s `--release` is not shown red (removing it stays green). A `#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(debug_assertions)))] compile_error!` would pin it.
- `lint-unsafe`'s pattern `unsafe.code` matches only the echoed source line `#![forbid(unsafe_code)]` in the "lint level is defined here" note, not the error itself (`usage of an `unsafe` block`). It is not vacuous today (the note only appears when the lint fires, and removing both forbids turns the case red), but matching the message is what the spec asks for. Likewise `licence`'s `GPL-3.0` also matches the echoed `license = "GPL-3.0-only"` manifest line; `failed to satisfy license requirements` is the gate's own message.
- Carried: DEC-012's confidence (0.7) can be raised now that wasip1, thumbv7m and wasmtime have run in CI three times; the `cost-data` job's `actions/checkout@v7` stays unpinned by instruction; HANDOFF-001 and HANDOFF-004 still carry the template's placeholder title and delegation lines above the real ones.

**HANDOFF-001 front-matter question.** `tokens_total: 10412069` (first round) with `synced_at` set satisfies the tools: `just handback-sync SPEC-001 --dry-run` skips it as already synced, and `cost-audit` reads the spec's `cost.sessions`, where each round has its own entry. So leaving the front-matter at round 1 is acceptable, provided the spec sessions are right, which item 1 is about.

**Checked and fine (my own review, mutation by mutation)**

Each weakening was applied to a copy of the tree in the scratchpad (the worktree was never edited), and `REQUIRE_ALL=1 sh ci/gates-selftest.sh` run there. Red = self-test failed, with the case named:

- clippy without `-D warnings`: red (lint-cast). Without `--all-targets`: red (lint-tests-target). Replaced by `cargo check`: red (seven lint cases; lint-unsafe stays green because `unsafe_code` is a rustc lint, correct). `#![forbid(unsafe_code)]` or the Cargo.toml `unsafe_code = "forbid"` removed alone: green (two layers); both removed: red.
- `cargo fmt` without `--check`: red. test without `--features std` run: red (test-fails-std). Default run replaced by `cargo build`: green (see item 2).
- msrv version assert removed, or loosened to `"rustc 1."*`: red (msrv-wrong-compiler). PATH assignment removed: red (controls fail). `cargo build` removed: green (covered by `cargo test`, fine); `cargo test` removed: green (nit).
- nostd without `--target`: red. wasm-build on `wasm32-wasip1`: red; without `--release`: green (nit).
- wasm-test runner swapped to `true`: red. `--no-run`: red. On the host: red, wrong reason.
- deny without `licenses`: red. `GPL-3.0-only` added to the allow-list: red.
- zero-deps without `--all-features`: red (optional). Without `--target all`: red (target). Line-count check disabled: red (all three). `refresh_lock` a no-op: red, all three "not for the expected reason".
- Pattern vacuity: with the work directory kept, every pattern was grepped in every control log (zero matches each) and violation log. All patterns match diagnostics, none a path (cases run in `case-<n>`); see the `lint-unsafe`/`licence` nit.
- Workflow: `permissions: contents: read`; new checkouts `persist-credentials: false`; actions and tools pinned; `--locked` everywhere; `cost-data` job body unchanged (only the header comment changed). Constraints: no dependency, no `unsafe`, no personal paths, one spec in the PR.

**Round-2 punch list (compared after my own review)**

1. Zero-deps vacuous patterns: resolved (gate's own message, `case-<n>` directories; `refresh_lock` no-op turns all three red).
2. Rework round-1 cost: resolved (3,758,510 recorded, re-sums exactly). The new round-2 entry repeats the floor problem (item 1 above).
   Nits: test gate red case: partly (default run still unproven, item 2); `--all-targets` proof: resolved; wasm-build target pin: resolved; redundant `export PATH`: removed.

### Cost self-report

- **Tokens (total):** 5316322 (input 81, cache creation 164076, cache read 5113195, output 38970, 41 messages; a floor, taken just before the commit)
- **Estimated USD:** null (docs/cost-tracking.md has no list rates for claude-opus-5-5)
- **Duration (minutes):** 11
- **Source of the number:** harness transcript `subagents/agent-a9a07374e811180d6.jsonl`, deduplicated per docs/cost-tracking.md "Measuring a cycle"

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the review. The build's deviations (msrv selecting 1.90.0 with `rustup which`, the extra `msrv-wrong-compiler` case, reason matching, `readme` in `Cargo.toml`) are justified and need no DEC.
- **Follow-up work identified:**
  - The nits above if not taken in this rework; raise DEC-012's confidence (architect).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Which build-transcript messages belong to which rework round: the 18:19 calls sit between rounds, after a handback, and no record says where they go. Stating "the cycle's sessions must sum to the transcript" would settle it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Script the weakenings against scratch copies from the start (one sed per mutation, run in parallel); it made a full mutation sweep cheap and left the worktree untouched.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — fidelity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
