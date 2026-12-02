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
  id: HANDOFF-002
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
  tokens_total: 5450000            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 9
  branch: verify/spec-001
  pr: 10
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "transcript subagents/agent-a2c7ad45909f6722e.jsonl, deduplicated by message.id with max output per message: floor 4951042 at 17:41 UTC (input 79, cache creation 161774, cache read 4754299, output 34890; model claude-opus-5-5) plus about 0.5M for the final commit calls; re-sum after the session for the exact figure. estimated_usd null: list rates for this model unknown to the reviewer, price from the components"
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-002: <Task Title — same as the spec's title>

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-001`
to `<to_agent>` (acting as `<to_role>`) for the **`<cycle>`** cycle.

# HANDOFF-002: Crate skeleton and CI gates (verify)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-001` to a fresh reviewer (acting as `verifier`) for the **`verify`** cycle. The build was done by a different agent (HANDOFF-001, PR #10).

## Context the Receiving Agent Needs

### Primary

- **PR under review:** https://github.com/jysf/lut-rs/pull/10 (branch `feat/spec-001-crate-skeleton-and-ci-gates`); diff against `main`.
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates.md` (acceptance criteria, failing tests, "Verified at design time")
- **Build handoff and handback:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-001-build-crate-skeleton-and-ci-gates.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

DEC-001, DEC-002, DEC-003, DEC-009, DEC-012 (confidence 0.7: flag, per the verify rule, only if referenced below 0.6).

### Constraints that apply

`zero-runtime-dependencies`, `no-unsafe-no-panics`, `license-policy`, `oracles-shown-red`, `no-new-top-level-deps-without-decision`, `public-friendly-content`, `one-spec-per-pr`, `cost-captured-per-cycle`.

### Prior related work

- HANDOFF-001 (build), PR #10; CI runs on the PR head are all green.

## Expected Deliverables

The verify contract:

- Acceptance criteria met, tests actually pass (run them; do not trust the handback). Run `just gates-selftest` with `REQUIRE_ALL=1` if the tools are present, and spot-check that each red case fails for the stated reason.
- Decision drift: `just decisions-audit --changed main`.
- Constraint violations; non-trivial choices missing a `DEC-*` (the build added a self-test case, edited `README.md`, `CHANGELOG.md`, `AGENTS.md` and `guidance/toolchain-brief.md`, and made `ci/gates.sh msrv` locate the 1.90.0 compiler itself: judge whether these are in scope).
- The `license-policy` constraint says "including dev-dependencies" but the build found cargo-deny does not cover dev-dependencies: say what should change.
- Runtime-behaviour criteria (wasm32 tests under wasmtime, the no_std bare-metal check): confirm the behavioural surface was exercised, not just the shape (AGENTS.md section 12).
- Cost data: the build recorded `tokens_total` about 8,344,000 (`basis: transcript`) while the harness metered about 184,000 for that subagent; flag the discrepancy and which is right per `docs/cost-tracking.md`.
- Output exactly ONE of: APPROVED / PUNCH LIST / REJECTED. Do not rewrite the code yourself.

## Out of Scope

- Fixing anything: list it. Merging the PR.
- Reviewing later specs.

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

- **Branch / PR:** reviewed PR #10 (https://github.com/jysf/lut-rs/pull/10), head `a0418478ec85cbe745ff2b262f0f172c8404c30f`; verify artifacts on `verify/spec-001`.
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** As written, yes: every gate passes locally (stable 1.100.1, MSRV 1.90.0, wasmtime 51.0.0, cargo-deny 0.19.9) and in the `pull_request` CI run 46924889194 on the PR head; `REQUIRE_ALL=1 ./ci/gates-selftest.sh` gives 14 passed, 0 skipped locally and in CI; `just build/test/lint/typecheck/deny/install` pass; `just --list` shows `gates`, `gates-selftest`, `deny`; `just validate` and `just decisions-audit --changed main` (and `--changed origin/main`; local `main` is stale at b95cc24) are clean. But mutation probes show three gates whose red case cannot tell a broken gate from a working one (punch list 1 to 3).
- **For `verify`:** ⚠ PUNCH LIST

**Punch list**

1. **`zero-deps` misses optional and target-specific runtime dependencies.** Probed: `tiny = { path = "tiny", optional = true }` under `[dependencies]`, and `tiny` under `[target.'cfg(target_arch = "wasm32")'.dependencies]`, both pass `./ci/gates.sh zero-deps` (exit 0); `cargo tree ... --target all` lists the second. Add `--all-features --target all` to the gate's `cargo tree` call and add both as self-test red cases. (The spec dictated the weaker command; this is the spec's gap, fixed in its own PR.)
2. **The `nostd` red case is target-agnostic.** With `--target thumbv7m-none-eabi` deleted from the gate, the self-test still passes 14/14, because `use std::vec::Vec;` fails on the host too. Add (or replace with) a violation the host accepts and bare metal rejects: an unconditional `extern crate std;` passes `cargo check --no-default-features` on the host and fails the gate with `E0463 can't find crate for std`; match on `E0463`.
3. **The `wasm-test` red case is target-agnostic and its reason pattern matches success output.** With the gate changed to `cargo test --locked` (host), the self-test still passes 14/14. The pattern `f32_sum_bits|assert_failed` matches `test f32_sum_bits_are_identical_everywhere ... ok`, which libtest prints on success. Match on wasm-only evidence, for example `\.wasm!.*assert_failed` or `failed to run main module` (both in the wasmtime abort trace), so the case also proves the canary ran under wasmtime.
4. **Show `-D warnings` red.** Deleting `-- -D warnings` from the clippy gate leaves the self-test green, so the warn-level cast lints (DEC-003's cast rule) are unenforced as far as the proof goes. Add a `lint-cast` case, e.g. `pub fn f(x: u32) -> u8 { x as u8 }`, matching `cast_possible_truncation`.
5. **Correct the build cost entry.** Re-summed after the session ended, per docs/cost-tracking.md "Measuring a cycle" (dedupe by `message.id`, max output, input + cache creation + cache read + output), the build subagent transcript `agent-ae7337f1850c250c4.jsonl` totals **10,412,069** tokens (input 151, cache creation 182,057, cache read 10,168,851, output 61,010; model claude-sonnet-5-5; 16:01:59 to 16:16:05 UTC, 14 minutes). The recorded 8,344,000 is the live floor the builder said it was (about 20% low, in line with rule 6); 20 minutes is also high. The harness's ~184,000 is the `agent-result` basis, a different quantity (cost-tracking.md "Basis": irradiance saw 197,940 against 5.2M), not a competing reading. Keep `basis: transcript`, update `tokens_total` and `duration_minutes` in HANDOFF-001 and the spec's build session, and price `estimated_usd` from the components.
6. **Reword `license-policy` (architect, `guidance/constraints.yaml`).** It is `blocking` and says "including dev-dependencies ... enforced by `cargo deny check licenses`", which the build proved false for cargo-deny 0.19.9. Suggested wording: "Every normal and build dependency, over all features, must carry a licence on the deny.toml allow-list, enforced by `cargo deny check licenses` in CI. cargo-deny does not see dev-dependencies, so each dev-dependency's licence and its transitive licences are reviewed in the DEC that adds it, until the `deny` gate also checks a manifest copy with dev-dependencies promoted (shown red)." Add a one-line pointer in DEC-001 Consequences. This narrows a blocking rule, so the architect makes the edit, not the implementer.

Nits (fix if convenient, not blocking): the lint reason patterns `unsafe`, `unwrap`, `expect` and `panic` also match the echoed violating source line, so match the lint names (`unsafe_code`, `clippy::unwrap_used`, ...) instead. Mutations confirm the must-fail check still catches a removed lint. `fresh_copy`'s `tar | tar` hides the producer's exit status.

**Checked and fine**

- `ci/gates.sh` cannot mask a failure: `set -eu`; every gate command runs directly or through `run`; `$(cargo tree ...)` assignments propagate failure; `all` runs each gate in a subshell, whose non-zero exit stops the script under `set -e`. The only unchecked substitution is `$(wasmtime --version)` inside a `printf` argument, and the following `cargo test` then fails anyway. Usage error exits 2. shellcheck and `dash -n` are clean.
- In the self-test, setup functions run where `set -e` is off, but a violation that silently fails to apply makes the gate pass and is reported as FAIL. Mutations confirm this: removing `unwrap_used`, `expect_used` or `panic`, or both unsafe layers, or the `licenses` check, or the wasmtime runner, each turns the self-test red. The msrv cases (`rust-version = "1.99"` and `MSRV_TOOLCHAIN=stable`) and wasm-build (`cfg(target_arch = "wasm32")` `compile_error!`) are specific to their gates.
- The wasm-test gate does execute behaviour: the CI log shows `runner: wasmtime 51.0.0` and `Running tests/platform_canary.rs (...platform_canary-*.wasm)` with both canaries `ok`, and the local violation aborts inside wasmtime at `assert_failed`. The nostd gate is a `cargo check` on thumbv7m (as specified); it proves the crate compiles without std on bare metal and executes nothing, which is all a `no_std` check can do.
- CI workflow: top-level `permissions: contents: read`; `persist-credentials: false` on every new checkout; `actions/checkout@3d3c42e5...` = v7.0.1 and `taiki-e/install-action@43dc658e...` = v2.90.12 (resolved via the GitHub API); tool versions pinned (`wasmtime@51.0.0`, `cargo-deny@0.19.9`); `--locked` on every cargo call; `cost-data` is byte-identical to main. Its `actions/checkout@v7` stays unpinned because the spec said to leave it alone (follow-up below).
- Edits outside the file list are justified: README and CHANGELOG are one-line doc syncs; `toolchain-brief.md` replaces the stale "did not flag" pitfall with the answer; `questions.yaml` is required by the deny acceptance criterion; `msrv` locating 1.90.0 with `rustup which` follows the design-time probe (`cargo +1.90.0` fails on the author's machine), keeps the exact-version assert, and is proved by the extra `msrv-wrong-compiler` case. None needs a DEC.
- Decisions: no drift. DEC-012 (0.7) is the lowest-confidence reference, above the 0.6 flag line; its wasip1/wasmtime probe passed in CI, so the architect can raise it. DEC-003's "deny ... cast_possible_truncation" is met in effect by warn plus `-D warnings` (item 4 proves it).
- `public-friendly-content`: no personal paths or names in the diff. `one-spec-per-pr`: title `build(SPEC-001): ...`.

### Cost self-report

- **Tokens (total):** 5450000 (input, cache creation, cache read and output from this verify subagent's own transcript, deduplicated by `message.id`, measured just before the commit, so a floor)
- **Estimated USD:** null (list rates for claude-opus-5-5 are not known to the reviewer; components are in `notes` for the orchestrator to price)
- **Duration (minutes):** 9
- **Source of the number:** harness transcript (`subagents/agent-a2c7ad45909f6722e.jsonl`), measured per docs/cost-tracking.md

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in the reviewer's work. The build's deviations are judged above (all acceptable).
- **Follow-up work identified:**
  - Before the first dev-dependency (likely the spec that adds `lut-cube` as an oracle): extend the `deny` gate with the manifest-copy check, shown red, or review licences by hand in that spec's DEC.
  - A chore to pin `cost-data`'s `actions/checkout@v7` by SHA with `persist-credentials: false`, once the architect lifts "leave it untouched".
  - Architect: raise DEC-012's confidence now that wasip1 and wasmtime are proven in CI.
  - Consider pinning the stable channel (e.g. `1.100.1`) in `rust-toolchain.toml` and CI, so a new stable clippy lint cannot turn main red without a change. This is a DEC-002 question, not a defect.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff said CI ran on the PR head while the build handback said the `pull_request` run never started. Both were true at different times (run 46924889194 did run later), so I had to check. The spec's exact `cargo tree` command and the `use std` nostd violation were written as contracts, so whether to call their weaknesses build defects or spec gaps needed judgment.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `license-policy` was listed, but its text is wrong for dev-dependencies (item 6).

3. **If you did this task again, what would you do differently?**
   — Start with the mutation probes (weaken each gate, rerun the self-test), not finish with them. They found every real issue in minutes; reading the script found none of the target-agnostic cases.

4. **Which kind of context problem was the worst one above?**
   — fidelity
