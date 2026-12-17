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
  id: HANDOFF-075
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4654343            # REAL combined count — what cost-audit reads
  estimated_usd: 2.06              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 28
  branch: patch/patch-002-bench-gate-parse-65
  pr: https://github.com/jysf/lut-rs/pull/144
  completed_at: 2026-12-17         # YYYY-MM-DD
  notes: "re-summed by the orchestrator from the verifier transcript per docs/cost-tracking.md (45 messages deduped by message.id, max output each: input 92, cache creation 131,837 (all 5m), cache read 4,497,570, output 24,844). Priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok). The Agent result's subagent_tokens (133,862) is a different quantity and is not used. Duration from the Agent result (1,663,163 ms). Verdict PUNCH LIST at e931608 (code at 012e856): code correct; three stale statements of the gate rule in guidance/toolchain-brief.md, ci/gates.sh and docs/benchmarks.md."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-075: Bench gate: parse_65 speed report-only, bench-bit-moved self-test without an exact count

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-002` to `claude-opus-5-5` (acting as
verifier) for the **verify** cycle. You did not build this. A different agent did (HANDOFF-074).
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-002-bench-gate-parse-65-speed-report-only-bench-bit-moved-self-t.md`. Read its Decision, Fix, Failing Tests and `## Verification (independent — KEPT)`. That section is your checklist.
- **Build handoff:** `./projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-074-build-bench-gate-parse-65-speed-report-only-bench-bit-moved-self-t.md`. Treat its claims as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/144. Branch `patch/patch-002-bench-gate-parse-65` is already checked out in this worktree. The diff to review is `git diff origin/main...HEAD`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, especially "Benchmarks (SPEC-023, DEC-010)".
- **Code:** `bench/src/compare.rs`, `ci/gates-selftest.sh`, `docs/benchmarks.md`, `decisions/DEC-010-fuzzing-benchmarks-portability-evidence.md`.

### Toolchain: read this before running anything

On this Mac, Homebrew `rustc` 1.99.1 (`/opt/homebrew/bin`) comes before rustup on PATH. It has no wasm32 or thumbv7m targets, and its clippy fails on `tests/*.rs`. The builder's red clippy, nostd, wasm and lint-* self-test results came from that. Run **every** cargo, `just` and `sh ci/...` command with:

    export PATH=$HOME/.cargo/bin:$PATH   # rustup's rustc 1.100.1, all targets

Check with `rustc --version` first. A failure seen without this PATH is not a finding.

### Decisions that apply

- `DEC-010`: the bench gate method (same-job A/B against the base commit, 0.90 threshold). Amended in this patch: `parse_65`'s **speed** is report-only (user decision 2026-12-17). Its output change, nondeterminism and missing-path checks stay gated.
- `DEC-003`: lint and safety policy. The bench crate keeps `unsafe_code = "forbid"`.
- `DEC-001`: no new dependencies, dev ones included.

### Constraints that apply

- `test-before-implementation`, `no-new-top-level-deps-without-decision`, `public-friendly-content`.

### Prior related work

- SPEC-023 (the gate and its self-test), SPEC-024, SPEC-027 (`parse_65` false alarms), PATCH-001 (PR #123, closed unmerged), SPEC-026 (the self-test's empty failure reason).

## Expected Deliverables — the verify contract

You are **not** the agent that implemented this. Review it cold.

1. **Gates on the rustup toolchain:** `just gates`, then `cargo test` and `cargo clippy --all-targets` in `bench/`, then `just gates-selftest` (every case, `bench-slowdown`, `bench-bit-moved` and `bench-check-fails` included). Report pass, fail and skip counts. `gates-selftest` is slow (tens of minutes). Run it in the background and wait for it; do not cut it short.
2. **The patch's adversarial checks:**
   - Remove `parse_65` from `REPORT_ONLY`. Confirm `parse_65_slower_is_reported_not_failed` fails. Restore it.
   - Make `parse_65`'s output differ on the head side, through a unit test or a hand-built report pair. Confirm the gate fails. Do the same for nondeterminism and for a missing `parse_65`.
   - Confirm a gated path, for example a u8 or u16 apply path, below 0.90 still fails.
3. **Two items the builder left unexercised:**
   - **The new failure branch of `run_bench_case`** (prints the comparison table and `tail -n 5`). Break a check on purpose in a scratch copy of `ci/gates-selftest.sh` or in a throwaway edit you revert, for example by making `check_bench_bit_moved` expect a row that is not there. Confirm the failure output shows the table and a reason, not an empty reason (the SPEC-026 defect). Revert it, and show `git status` clean afterwards.
   - **A third path also slower in the bit-moved case.** Show that `check_bench_bit_moved` still passes when a path other than the two u16 rows also reports `FAIL` (that was the exact-count bug), and still fails when a u16 row does not show `FAIL output changed`. A small hand-made report fed to the check function is enough.
4. **The extra report line.** The builder added `report-only (speed): parse_65` before the `bench:` line without being asked. Check that nothing parses the report and breaks on it: the workflow in `.github/workflows/`, `ci/`, and `just` recipes. Say whether it should stay.
5. **Docs against code:** DEC-010 and `docs/benchmarks.md` say report-only covers speed only, and they match the code. The rejected alternatives are kept.
6. **Decision drift:** `just decisions-audit --changed`, plus `just validate`.
7. **Runtime surface (AGENTS.md section 12):** the gate's behaviour in CI is the bench workflow running `compare`. Confirm, by reading the workflow, that the code path you tested is the one CI runs, and that its exit code still comes from `failures()`.
8. **Verdict:** exactly one of ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED, with each punch-list item concrete.

## Out of Scope

- Fixing anything. If you find a defect, report it in the punch list. Don't fix it, except for reverting your own experiments.
- Any change to `src/`, the workloads, the threshold or the A/B method.
- Ship steps: CHANGELOG, signals, `advance-cycle ... ship`, `archive-patch`.
- STAGE-005's other items.
- Merging, editing the PR, or opening another PR.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Commit your handoff and any evidence to the branch and push it; return your verdict. Do not merge, and do not change the PR.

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

- **Branch / PR:** `patch/patch-002-bench-gate-parse-65`, https://github.com/jysf/lut-rs/pull/144
- **Completed at:** 2026-12-17
- **Verified at:** `e93160874386d5a5039bd4c0e273b352987dac55` (code change is `012e856`). Toolchain: `rustc 1.100.1` (rustup, `PATH=$HOME/.cargo/bin:$PATH` on every command).
- **All acceptance criteria met?** The code, tests and self-test changes are correct. Three docs and comments still state the old gate rule (punch list).
- **For `verify`:** the verdict is ⚠ PUNCH LIST (docs-only items; no code defect found)

#### Evidence

1. **Gates (rustup toolchain).**
   - `just gates`: exit 0. All 11 gates ran (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs). 113 `test result` blocks: 2,689 passed, 0 failed, 12 ignored.
   - `bench/`: `cargo test --locked` 25 passed, 0 failed (the 3 new tests included). `cargo clippy --locked --all-targets -- -D warnings` exit 0. `cargo fmt --check` exit 0.
   - `just gates-selftest`: exit 0, **47 passed, 0 failed, 0 skipped**. `bench-slowdown` PASS (6 apply paths at 0.48 to 0.50, `parse_65` 1.010 PASS, `bench: FAIL (6 paths)`). `bench-bit-moved` PASS (both u16 rows `FAIL output changed`, `bench: FAIL (2 paths)`). `bench-check-fails` PASS.
2. **Adversarial (scratch copy of the repo; the worktree was not edited).**
   - `REPORT_ONLY` emptied: `parse_65_slower_is_reported_not_failed` FAILS (`left: Slower, right: SlowerReported`), 19 passed, 1 failed. Restored.
   - Six extra scratch unit tests, all pass on the patch: `parse_65` nondeterministic in head at ratio 0.80 → `Nondeterministic(Head)`, fails; nondeterministic in base → `Nondeterministic(Base)`, fails; output changed at equal speed → `OutputChanged`, `bench: FAIL (1 paths)`; `parse_65` missing from head → `Missing`, 1 failure; each of `tetrahedral_u8_rgb`, `trilinear_u8_rgb`, `tetrahedral_u16_rgb`, `trilinear_u16_rgb`, `tetrahedral_f32_rgb` at 0.899 → `Slower`, 1 failure, and at 0.900 → `Pass`; `parse_65` at 0.50 plus `trilinear_u8_rgb` at 0.50 → 1 failure, not 2.
   - End to end through `lut-rs-bench compare <dir>` (the command CI runs) on hand-made TSVs, 3 rounds a side: `parse_65` at 0.80 → `PASS slower (report-only)`, `bench: PASS`, exit 0. `parse_65` output changed → exit 1. `parse_65` nondeterministic (head) → exit 1. `parse_65` missing → exit 1. `trilinear_u8_rgb` at 0.85 with `parse_65` at 0.80 → `bench: FAIL (1 paths)`, exit 1.
3. **The two items the builder left unexercised.**
   - **Failure branch of `run_bench_case`:** a scratch harness (the real prelude, the real `run_bench_case` and violation, `check_bench_bit_moved` changed to also expect `not_a_real_row`) ran the real gate. Output: `FAIL bench-bit-moved: gate 'bench' failed, but not for the expected reason: no 'FAIL output changed' row for not_a_real_row`, then the full comparison table through `bench: FAIL (2 paths)`, then `tail -n 5`. The reason is not empty (SPEC-026 defect not present). Harness exit 1, `0 passed, 1 failed`. The worktree was never edited; `git status --porcelain` is empty.
   - **Third path slower in bit-moved:** `check_bench_bit_moved`, sourced from the script, on hand-made reports: both u16 `FAIL output changed` plus `tetrahedral_u8_rgb FAIL slower`, `bench: FAIL (3 paths)` → exit 0. Exact two-path report → exit 0. `trilinear_u16_rgb` showing `FAIL slower` instead → exit 1, reason `no 'FAIL output changed' row for trilinear_u16_rgb`. `trilinear_u16_rgb` `PASS` → exit 1, same reason. Both rows changed but `bench: PASS` → exit 1, `no 'bench: FAIL' line`. For contrast, the `origin/main` version on the three-path report → exit 1 with an empty reason (the original bug).
4. **The `report-only (speed): parse_65` line.** Nothing parses the report: `.github/workflows/ci.yml` runs `./ci/gates.sh bench` and only uploads `bench/results/` (the TSVs, not the report); `ci/gates.sh` uses the exit code of `lut-rs-bench compare`; the self-test greps `^path|<row> +(unit|MP/s|MB/s) ` and `^bench: `, which the new line does not match and does not disturb (`bench: FAIL`/`bench: PASS` are still the last line). No `just` recipe reads it. **Keep it.** It was not unrequested: PATCH-002's Fix says "The report says which paths are report-only", so the builder's "deviation" and this handoff's "without being asked" are both mistaken.
5. **Docs against code.** DEC-010's amendment and the new `docs/benchmarks.md` paragraph match the code: speed only, output/nondeterminism/missing still fail, `PASS slower (report-only)`, `REPORT_ONLY` in `bench/src/compare.rs`, and how a parser spec re-enables it. The rejected alternatives (looser threshold; manual machine-code check) are recorded in DEC-010's Consequences. Three older statements of the rule were not updated (punch list).
6. **Decision drift.** `just decisions-audit --changed`: exit 0, advisory DEC-012 and DEC-014 (both via `ci/gates-selftest.sh`). The change is consistent with DEC-012: each bench gate is still shown red beside a control. DEC-014 (fuzz crate) is not touched in substance. `just validate`: exit 0, 28 artifacts valid, 132 parse. DEC-001: no dependency added. DEC-003: `unsafe_code = "forbid"` kept.
7. **Runtime surface.** `ci.yml` job `bench` sets `BENCH_BASE` and runs `./ci/gates.sh bench`. `gate_bench` runs `"$head_bin" compare "$BENCH_RESULTS"`, and its exit status is the gate's. `compare_dir` in `bench/src/main.rs` prints `report.render()` and returns `EXIT_PASS` only if `report.passed()`, that is `failures() == 0`. This is the path tested end to end in item 2.

#### Punch list

1. `guidance/toolchain-brief.md` lines 96 to 98 still say the gate "fails on a path more than 10% slower or any moved output bit". Add that `parse_65`'s speed is report-only (`REPORT_ONLY` in `bench/src/compare.rs`, DEC-010 amended 2026-12-17).
2. `ci/gates.sh` lines 410 to 413 (the comment over `BENCH_ROUNDS`) say the gate "fails if any path is more than 10% slower". Same carve-out.
3. `docs/benchmarks.md` line 45, the bold gate rule ("fails the run if any path's head median is below 0.90"), has no carve-out; the exception is 140 lines further down. Add "(except report-only paths, see below)". Also lines 176 to 177 still say, in the present tense, that a red `parse_65` "is checked against the parser's machine code before it is believed", which can no longer happen. Put it in the past tense or point to the 2026-12-17 decision.

Not on the punch list (cosmetic, noted only): the failure branch's `^bench: ` grep also prints the 11 `bench: base commit` / `bench: round N` progress lines, and `tail -n 5` then repeats the last four table rows. The passing branch has the same progress lines. Neither hides the table or the reason.

### Cost self-report

- **Tokens (total):** null. The orchestrator re-sums it from this verify session's transcript (basis: transcript).
- **Estimated USD:** null
- **Duration (minutes):** about 60, mostly `just gates-selftest`
- **Source of the number:** none available to the agent; transcript re-sum by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none in the code. The builder's handback lists the report line as a deviation, but the patch's Fix asked for it.
- **Follow-up work identified:** the three docs and comment fixes above (in this patch, before ship).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff said the report-only line was added "without being asked", but the patch's Fix asks for it. Checking that cost a re-read.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That `gates-selftest` copies the live worktree per case, so adversarial edits to the worktree during the run would leak into it. I used scratch copies for that reason.

3. **If you did this task again, what would you do differently?**
   — Grep every restatement of the gate rule (`10%`, `0.90`, `slower`) across docs, guidance and comments at the start, instead of at the docs step.

4. **Which kind of context problem was the worst one above?** — fidelity
