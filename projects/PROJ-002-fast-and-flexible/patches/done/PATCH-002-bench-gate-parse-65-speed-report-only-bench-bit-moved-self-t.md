---
# A PATCH is a lightweight fix to ALREADY-SHIPPED behavior (a bug or UX
# papercut) that adds NO new feature/command and doesn't warrant a full
# spec + stage. See AGENTS.md "Patch lane" and docs/decisions/DEC-003.
#
# Collapsed cycle: patch -> verify -> ship (design+build fused into one
# test-first pass; the INDEPENDENT verify is KEPT). It uses the same task.*
# schema as a spec, so `just validate`, `just cost-audit`, and `just status`
# treat a patch as first-class.

task:
  id: PATCH-002
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: ship  # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false
  priority: medium
  complexity: S                    # S | M  (an L fix is probably a spec, not a patch)
  verify_verdict: punch-list  # docs-only punch list fixed at ship (22b8a93), no second round
  verify_rounds: [punch-list]

project:
  id: PROJ-002
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: lut-rs

agents:
  implementer: claude-sonnet-5-5  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5-5        # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-16

references:
  decisions: [DEC-010]            # amended: parse_65 speed is report-only (user decision 2026-12-17)

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      handoff: HANDOFF-074
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 4066637
      estimated_usd: 1.37
      duration_minutes: 43
      recorded_at: 2026-12-17
      notes: "re-summed by the orchestrator from the builder transcript per docs/cost-tracking.md (40 messages deduped by message.id, max output each: input 94, cache creation 324,726 (all 5m), cache read 3,723,401, output 18,416). Priced at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $0.10 cache-read per MTok). The Agent result's subagent_tokens (121,918) is a different quantity and is not used. Duration from the Agent result (2,590,888 ms). Orchestrator reran the gates on the rustup toolchain (rustc 1.100.1): clippy, nostd, wasm-build, wasm-test exit 0; gates-selftest 47 passed, 0 failed, 0 skipped. The builder's red lint, nostd and wasm results came from Homebrew rustc 1.99.1 first on PATH."
    - cycle: verify
      handoff: HANDOFF-075
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 4654343
      estimated_usd: 2.06
      duration_minutes: 28
      recorded_at: 2026-12-17
      notes: "re-summed by the orchestrator from the verifier transcript per docs/cost-tracking.md (45 messages deduped by message.id, max output each: input 92, cache creation 131,837 (all 5m), cache read 4,497,570, output 24,844). Priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok). The Agent result's subagent_tokens (133,862) is a different quantity and is not used. Duration from the Agent result (1,663,163 ms). Verdict PUNCH LIST at e931608 (code at 012e856): code correct; three stale statements of the gate rule in guidance/toolchain-brief.md, ci/gates.sh and docs/benchmarks.md."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-17
      notes: "orchestrator ship session, main-loop, not separately metered. Includes the HANDOFF-075 punch-list fix (22b8a93): the parse_65 report-only exception stated in guidance/toolchain-brief.md, ci/gates.sh and docs/benchmarks.md."
  totals:
    tokens_total: 8720980
    estimated_usd: 3.43
    session_count: 3
---

# PATCH-002: Bench gate: parse_65 speed report-only, bench-bit-moved self-test without an exact count

## Problem

Two faults in the shipped bench gate (`bench/src/compare.rs`, `ci/gates-selftest.sh`),
both carried from the PROJ-001 close (signals `bench-placement-false-alarm` and
`bench-selftest-exact-count`, accepted for this patch).

1. **`parse_65` fails on unchanged code.** The same-job A/B gate fails any path whose head
   median is below 0.90 of base. `parse_65` fell below that three times with the parser
   unchanged: SPEC-024 (identical parser machine code at base `03d8dbd` and head `15b5978`,
   0.888 and 0.885 on an AMD EPYC 9V45, run 48904128235; about 6% on the Apple M4 Pro host),
   PATCH-001 (6 of 21 parser symbols moved on Linux with the parse path in its own binary),
   and SPEC-027 (no library or bench change, 0.897, run 49607291073; green on re-run). The
   cause is code placement: unrelated code growing beside the parser moves it, and some
   CPUs time the same instructions differently at different addresses.
2. **`bench-bit-moved` fails without a reason.** `check_bench_bit_moved` requires exactly
   `bench: FAIL (2 paths)`, so a third path dipping under 0.90 on a noisy runner fails the
   case, and `run_bench_case` prints only `sed -n '1,60p'` of the log, which ends before
   the comparison table. Seen in SPEC-024 (run 48932802551, empty reason) and SPEC-026
   (run 49706296982 on a markdown-only commit, passed on re-run).

## Decision

**User decision 2026-12-17: `parse_65`'s speed is report-only.** The gate still measures
`parse_65`, prints its ratio, and still fails it on a changed output, nondeterminism or a
missing path. Only "slower" stops counting as a failure. Reason: no v0.2 spec changes
the parser, STAGE-007's fast paths will move code beside it, and its three red results so
far were all placement noise. A future spec that changes the parser re-enables the gate
for it (or sets a threshold) as part of that spec. Rejected: its own looser threshold
(observed noise reaches about 12%, so it would sit near 20% and still trip on a larger
placement effect), and leaving the gate unchanged with a manual machine-code check (the
cost PROJ-001 paid three times).

Recorded as a DEC-010 amendment in this patch (Decision text, Consequences, and the
amendment date), with `docs/benchmarks.md` updated to match.

## Fix

Bounded to the gate and its self-test. No change to `src/`, the workloads, the threshold
for any other path, or the A/B method.

- **`bench/src/compare.rs`:** a named list of report-only paths (today exactly
  `parse_65`). For such a path, a ratio under `THRESHOLD` gives a new non-failing verdict
  (for example `Verdict::SlowerReported`, rendered `PASS slower (report-only)`), not counted
  by `failures()`. Nondeterminism, `OutputChanged` and `Missing` are unchanged and still
  fail for every path, `parse_65` included. The report says which paths are report-only.
- **`ci/gates-selftest.sh`:**
  - `check_bench_bit_moved` checks that `tetrahedral_u16_rgb` and `trilinear_u16_rgb` both
    show `FAIL output changed` and that the gate failed (`bench: FAIL`), without requiring
    an exact path count.
  - `run_bench_case`, on a failed check, prints the comparison table (the rows from `path`
    through the `bench:` line, the same grep the passing branch uses) instead of the first
    60 lines.
  - `check_bench_slowdown` keeps its check that `parse_65` does not fail.
- **`decisions/DEC-010-…md`:** the amendment above.
- **`docs/benchmarks.md`:** the `parse_65` section says its speed is report-only, why, and
  how a parser-changing spec turns the gate back on.

## Failing Tests

Write these first, in the patch pass:

- **`bench/src/compare.rs`**: `"parse_65_slower_is_reported_not_failed"`. `parse_65` at
  ratio 0.85 with equal digests gives the report-only verdict, `failures() == 0`, and
  `bench: PASS`, with the ratio printed.
- **`bench/src/compare.rs`**: `"parse_65_output_change_still_fails"`. `parse_65` with
  different digests gives `OutputChanged` and `bench: FAIL (1 paths)`, so report-only never
  hides a correctness fault.
- **`bench/src/compare.rs`**: `"gated_path_slower_still_fails"`. Any other path at 0.85
  still gives `FAIL slower` (control).
- **`ci/gates-selftest.sh`**: `bench-bit-moved` passes when a third path is also slower
  (simulate it with a log fixture or a check-function unit run), and on a deliberately
  broken check prints the comparison table.
- Existing tests that assert on `parse_65` verdicts (around `compare.rs` lines 579 to 586
  and 637 to 642) are kept or updated; list every test edited in the handback
  (signal `disclose-test-edits`).

## Verification (independent — KEPT)

Run in a separate session from the patch pass.

- `just gates` (fmt, clippy, tests, no_std, wasm32, deny) and `cargo test` in `bench/`.
- `just gates-selftest`: every case green, `bench-slowdown` and `bench-bit-moved` included.
- Adversarial: remove `parse_65` from the report-only list and confirm the new test fails;
  change `parse_65`'s output on the head side and confirm the gate fails.
- Read DEC-010 and `docs/benchmarks.md` against the code: report-only covers speed only.
- Output: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

*Filled at the end of the patch pass, before verify.*

- **Branch / PR:** `patch/patch-002-bench-gate-parse-65` (PR opened by the orchestrator)
- **Fix summary:** `bench/src/compare.rs` gains `REPORT_ONLY` (`["parse_65"]`) and `Verdict::SlowerReported` (renders `PASS slower (report-only)`, not counted by `failures()`); the report adds a `report-only (speed): parse_65` line. Nondeterminism, output change and missing still fail for every path. `ci/gates-selftest.sh`: `check_bench_bit_moved` checks both u16 rows show `FAIL output changed` and a `bench: FAIL` line, not an exact count; `run_bench_case` prints the comparison table on a failed check. DEC-010 and `docs/benchmarks.md` amended.
- **New decision emitted:** none new; DEC-010 amended (user decision 2026-12-17)
- **Reflection (1 line):** The three new tests pinned the behaviour cleanly; the root clippy gate fails in this environment on code this patch does not touch (see handoff notes).
- **Defect-catch-stage:** build

## Ship

- CHANGELOG `[Unreleased] → Fixed`: the bench gate no longer fails on `parse_65` placement
  noise, and its self-test reports why it failed.
- Signals `bench-placement-false-alarm` and `bench-selftest-exact-count` move to `done`
  with this patch's ID.
- Append cost sessions (patch and verify metered; ship null-with-note), compute
  `cost.totals`, run `just cost-audit`.
- `just advance-cycle PATCH-002 ship`, then `just archive-patch PATCH-002`.
