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
  id: HANDOFF-065
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-11
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-024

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 21161648           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 300
  branch: feat/spec-024-throughput
  pr: 122
  completed_at: 2026-12-11
  notes: "STOP rule fired: every x86_64 CI bench run of the final code commit had tetrahedral u16 under 50 MP/s (27.6 to 33.8). User decision 2026-12-11: DEC-010 recalibrated, no absolute target; the per-CPU table is the v0.1 record, so the build completes. Everything else in the spec is done and green. tokens_total re-summed by the orchestrator from the full subagent transcript after the session ended (the builder reported a 19,305,918 floor). Duration is wall clock, most of it waiting on the 40-minute fuzz job before the bench jobs could be re-run."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-065: Throughput optimisation: reach 50 MP/s tetrahedral `u16` RGB on every x86-64 CI CPU with every digest unchanged, or bring the per-CPU measurement to the user

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-024` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-024-throughput-optimisation-reach-50-mp-s-tetrahedral-u16-rgb-on.md`. Read "Verified at design time", "Outputs", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Brief:** `docs/brief/lut-rs-technical-brief.md`, "Performance".
- **Code:** `src/model/lut3d.rs`, `src/eval.rs`, `src/apply.rs`, `src/model/cube.rs`; the pinned digests in `tests/eval_tetra.rs`, `tests/eval_3d.rs`, `tests/apply_f32.rs`, `tests/apply_int.rs`, `tests/gpu_export.rs`; `bench/` and `docs/benchmarks.md` (SPEC-023).
- **Toolchain brief:** `./guidance/toolchain-brief.md` (Benchmarks, and the runner-CPU note).

### Decisions that apply

- DEC-010: the 50 MP/s target and the same-job A/B gate. Read-only. A shortfall goes to the user (user decision 2026-12-11: met only if every x86_64 CPU seen reaches it).
- DEC-006: the operation order every output depends on. No reordering, fusing or reciprocal.
- DEC-003: no `unsafe`, no panics; the deny lints stay.
- DEC-001: no dependency.
- DEC-011: public-friendly content.
- DEC-012: CI jobs and gates unchanged.

### Constraints that apply

- `no-unsafe-no-panics`, `numeric-contract-operations`, `zero-runtime-dependencies`, `test-before-implementation`, `public-friendly-content`.
- **Signals** (`guidance/signals.yaml`):
  - `equivalence-needs-two-faults`: the unreachable fallback and any survivor;
  - `signed-zero-in-exactness-claims`: the zero-sum, tie tests;
  - `runner-cpu-not-pinned`: record the CPU with every x86_64 figure;
  - `disclose-test-edits`;
  - `sandbox-rejects-eval-word`.

### Prior related work

- SPEC-018 (the tetrahedral rule and its ties), SPEC-019 and SPEC-020 (the apply paths), SPEC-023 (the bench, the gate and the first measurements).

## Expected Deliverables

- The changes in SPEC-024's "Outputs", tests first.
- A PR from `feat/spec-024-throughput`, with its description from `just pr-body SPEC-024 build`.

## Out of Scope

- SIMD, `unsafe`, a dependency, multi-threading, a new public API.
- Any change that moves an output bit.
- Editing DEC-010, the brief, the bench workload or the gate, or changing `throughput-target`'s status.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-024-throughput`, draft PR #122 (https://github.com/jysf/lut-rs/pull/122). Opened as a draft early because CI only runs on pull requests; the description is still a stub and the cycle has NOT been advanced to verify.
- **Completed at:** 2026-12-11
- **All acceptance criteria met?** No: the throughput target is not met. Every x86_64 CI `bench` run of the final code commit has tetrahedral `u16` under 50 MP/s, so the spec's STOP rule applies. Every other criterion is met (below).
- **For `verify`:** n/a

**What was built.** Tests-first commit `246bf45` (stubs: an all-zero case table and a `[0.0; 3]` step; `Lut3d::locate` is a behaviour-preserving refactor of `eval_with`), then `7a9c7a9`: `Lut3d::tetrahedral_at` reads `c000`, the two middle corners and `c111` through one base index and the strides 1, N, N*N, with the tetrahedron from the constant 8-entry `TETRA_CASES` indexed by the three comparisons; `Lut3d::eval`'s tetrahedral arm calls it (the input comes back if an index does not exist). `eval::tetrahedral` is the reference and is now `#[cfg(test)]`. No `unsafe`, no `#[allow]` of a deny lint, no dependency, no public item, no `apply_*` allocation. Then a documentation commit: `docs/benchmarks.md` "After SPEC-024" and the `throughput-target` notes.

**Tests first (`246bf45`), each test against the stubs** (all 7 red; the other 96 library tests green):

| Test | Failure against the stubs |
|---|---|
| `tetra_case_table_matches_branches` | `k = 0: fraction order`, left `[0, 0, 0]`, right `[2, 1, 0]` |
| `tetra_case_table_matches_reference_paths` | `f [0.75, 0.5, 0.25], corner 3`: the stub path lacks corner 3 |
| `tetra_fast_matches_reference_on_grid` | zeros against the reference's bits at the first lattice point |
| `tetra_fast_matches_reference_on_ties` | zeros against the reference's bits at `f = [0, 0, 0]` |
| `tetra_fast_matches_reference_on_special_inputs` | zeros against the reference's bits at the first non-trivial cell |
| `tetra_fast_matches_reference_random` | zeros against the reference's bits at the first random input |
| `tetra_fast_matches_reference_on_zero_sums` | zeros against the reference's bits at `f = [0, 0, 0]` |

The spec's single `tetra_fast_matches_reference_on_grid` (grid, ties and special values in one test) is split into three tests (`on_grid`, `on_ties`, `on_special_inputs`) so each failure names its input set. `tetra_case_table_matches_reference_paths` is an addition: it probes `eval::tetrahedral` itself, so the case-table test is not only a restatement of the branches. `trilinear_fetch_matches_reference` was not written because trilinear's fetch was not changed. Each equivalence test also checks `Lut3d::eval` against `eval_with(eval::tetrahedral)`.

**Tests edited after the tests-first commit:** none. No file under `tests/` is edited, and no pinned digest.

**Optimisation commits and host gate ratios** (head over base, `ci/gates.sh bench` on the host, Apple M4 Pro, heavily loaded, load average 15 to 40):

| Commit | Change | `tetrahedral_u16` | `tetrahedral_u8` | `tetrahedral_f32` | Trilinear (3 paths) | Kept? |
|---|---|---|---|---|---|---|
| `7a9c7a9` vs `246bf45` | four corners and case table | 2.859 | 2.758 | 3.036 | 1.009, 1.003, 1.010 | kept |
| not committed, vs `7a9c7a9` | `apply.rs`: match the table and interpolation once, outside the pixel loop (a closure per arm) | 1.085, then 1.021 on a quieter second run | 1.057, 1.028 | 0.869, then 1.174 (noise) | noisy first run, then 1.003 to 1.041 | dropped: under the 3% bar on the quiet run |

Trilinear's base-index fetch was not tried: it is not the target, and the STOP rule applies to the tetrahedral `u16` shortfall. Digests: the bench crate's pinned outputs passed on both architectures in every CI run (no "output changed", no "slower").

### The per-CPU table (code commit `7a9c7a9`, run 48893375233, attempts 1 to 5; each `bench` job log read)

| Runner CPU | Job id | Tetrahedral `u16` head median MP/s | Head/base | At least 50? |
|---|---|---|---|---|
| AMD EPYC 9V74 | 150365530430 | 33.7 | 1.987 | No |
| Intel Xeon Platinum 8573C | 150390686676 | 28.5 | 1.724 | No |
| AMD EPYC 9V74 | 150391131534 | 33.7 | 1.978 | No |
| AMD EPYC 9V74 | 150391572555 | 33.8 | 1.990 | No |
| AMD EPYC 7763 | 150391994757 | 27.6 | 1.967 | No |
| Neoverse-N2 (aarch64), not a target | 150365530435 | 37.3 | 2.052 | n/a |
| Apple M4 Pro (host), not a target | local gate | 93.9 | 2.859 | n/a |

The spec asks for at least four x86_64 runs; there are five, which drew three CPU models (the EPYC 9V74 three times). SPEC-023 also saw the Xeon 6975P-C and the EPYC 9V45 (20.8 and 24.0 MP/s on unchanged code); those two were not drawn. Every figure is under 50, and the gain over the same-job base is about 2x on the runners, against 2.9x on the host. On each x86_64 run `tetrahedral_f32` is much closer to the target (50.4 and 51.8 on the EPYC 9V74 and the Xeon 8573C, 37.3 on the EPYC 7763): the `u16` path is held back by the integer conversion (three divisions on the way in and the quantiser on the way out), whose exact operations the spec's non-goals keep. The user's options: accept 28 to 34 MP/s, recalibrate DEC-010, or authorise further work on the pixel loop and the integer path on x86_64 (the host measured under 3% for the dispatch lift, so the room there is unproven).

### CI jobs read (run 48893375233)

- `bench` x86_64: 150365530430, 150390686676, 150391131534, 150391572555, 150391994757 (each: `bench: PASS`, `workload::tests::workload_outputs_pinned ... ok`, no "output changed", no "slower"; each job took about 1 to 2 minutes, none near 20).
- `bench` aarch64: 150365530435 (same checks; the aarch64 job was carried over unchanged in the later attempts).
- `gates self-test` 150365530407: `gates-selftest: 39 passed, 0 failed, 0 skipped`.
- `gate fuzz` 150365531123: success (600 s per target, then the memory bound).
- `gate wasm-test` 150365482300, `gate wasm-build` 150365482185, `gate test` x86_64 150365482284 and aarch64 150365482522, msrv 150365482232, clippy 150365482219, fmt 150365482341, nostd 150365481726, deny 150365482453, zero-deps 150365482119: success. The whole run concluded `success`.

### Mutants (each built; the library tests and `eval_tetra`, `eval_3d`, `apply_f32`, `apply_int`, `gpu_export` run in release; the file restored with `git checkout` and its mtime touched)

| Mutant | Result | Caught by (examples) |
|---|---|---|
| 1a cases k=1 and k=2 swapped | killed (17) | `tetra_case_table_matches_branches`, the grid, tie and random tests, `eval_tetra_digest_is_pinned`, `tetra_case_table` |
| 1b case k=7 `b` and `c` swapped | killed (19) | the same set |
| 1c unreachable k=3 mapped differently | killed (1): `tetra_case_table_matches_branches` only, as the spec says | |
| 1c' unreachable k=4 mapped differently | killed (1): the same test only | |
| 1d `>` for `>=` on `fr`/`fg` | killed (5) | `tetra_zero_sign_pinned`, `tetra_fast_matches_reference_on_zero_sums`, `eval_tetra_digest_is_pinned`, `apply_f32_digest_is_pinned`, `tetra_matches_independent_reference` |
| 1d' `>` for `>=` on `fg`/`fb` | killed (5) | the same five |
| 1d'' `>` for `>=` on `fr`/`fb` | killed (3) | `tetra_fast_matches_reference_on_zero_sums`, `eval_tetra_digest_is_pinned`, `tetra_matches_independent_reference` |
| 2a `c111` missing `N*N` | killed (20) | the grid, tie and random tests, `tetra_affine_*`, the digests |
| 2b second middle corner at the first's offset | killed (19) | the same family, `tetra_zero_sign_pinned` |
| 2c green and blue strides swapped | killed (20) | the same family |
| 2d last-cell cap lost (`min(n - 1)` in `eval::cell`) | killed (29) | `eval::tests::cell_positions`, `top_of_domain`, `exact_nodes`, the digests, and the grid, special-input and random tests (the fast step returns `None` at the top of the domain, which their `unwrap` rejects; both it and the reference share `locate`, so a plain comparison would not see the cap) |
| 3a sum regrouped | killed (13) | `eval_tetra_digest_is_pinned`, `tetra_ties_same_bits`, `tetra_fast_matches_reference_random` |
| 3b `a * p1 - b * p1` for `w1 * p1` | killed (13) | the same family |
| 3c `map` with a reciprocal multiply | killed (6) | `eval::tests::map_divides_by_the_span`, `eval_3d_digest_is_pinned`, `per_channel_domains` |
| 5 fallback returns zeros, alone | **survived**: equivalent alone, the arm is unreachable, as the spec says | |
| 5 paired with 2d (cap lost) | killed (30) | the grid, special-input and random tests, `top_of_domain` and the rest of 2d's set |

Residue: none; `git status` was clean after the run. Item 4 (apply lifts) does not apply: the one lift tried was dropped, so there is no `apply.rs` change to mutate. Item 3c's "if spans are hoisted": spans were not hoisted, and the plain reciprocal mutant is killed. Checked by reading, not by a test: no `unsafe` (`forbid(unsafe_code)` unchanged; none in `src/model/lut3d.rs`); no new `#[allow]` of `indexing_slicing`, `arithmetic_side_effects`, `unwrap_used` or `panic` (the only `allow`s added in the cycle were two `dead_code` allows on the stubs, removed in `7a9c7a9`); no allocation in `apply_*` (`tetrahedral_at` uses only stack arrays and `get`).

### Checks run

`cargo test --locked` and `cargo test --locked --release`: all green (104 library tests in release). Clippy on the library with `-D warnings`, unit tests included (`cargo clippy --locked --lib --profile test`), is clean, and CI's clippy gate passed. `just validate` and `just decisions-index --check` pass. `ci/gates.sh bench` with `BENCH_BASE` at the tests-first commit passed. Not clean locally: `just gates` stops at `cargo clippy --locked --all-targets -D warnings`, which on this machine (Homebrew 1.99, rustup stable 1.100) reports 71 and 7 `expect` and indexing errors in the untouched integration tests `tests/corpus.rs` and `tests/properties.rs`; CI's clippy gate, the same command, is green on this commit, so this is a local toolchain difference and not from this change. The other gates were not run locally because CI ran them on the same code.

### Cost self-report

- **Tokens (total):** 19,305,918, a **floor**: summed from the transcript (119 deduplicated messages: input 238, cache creation 218,009, cache read 19,022,213, output 65,458) before the final edit of this file and the report. The orchestrator re-sums after the session.
- **Estimated USD:** null
- **Duration (minutes):** about 300 wall clock, most of it waiting on the 40-minute fuzz job before the bench jobs could be re-run.
- **Source of the number:** transcript (`docs/cost-tracking.md` "Measuring a cycle").

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The grid test is split into three tests, plus one added test (`tetra_case_table_matches_reference_paths`).
  - A draft pull request (#122) was opened before the end of the cycle, because CI runs only on pull requests; its description is a stub.
  - `eval::tetrahedral` moved under `#[cfg(test)]` (the spec allows it).
  - `Lut3d::locate` was factored out of `eval_with` in the tests-first commit (behaviour-preserving).
  - Under the STOP rule the cycle was not advanced (`just advance-cycle` not run), `just pr-body` was not applied, and the timeline is `[?]`, not `[x]`; `task.blocked` is left to the orchestrator.
  - The `apply.rs` dispatch lift was tried, measured, dropped and not committed; trilinear's fetch was not tried.
  - Five x86_64 runs drew three CPU models, not four.
- **Follow-up work identified:**
  - The user's decision on the x86_64 shortfall (accept, recalibrate DEC-010, or a further spec).
  - If a further spec: the `u16` and `u8` paths' integer conversion and the pixel loop on x86_64 (the `f32` path already reaches 50 MP/s on the two faster CPUs).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The wait: the bench jobs of a pull request can only be re-run once its whole run, including the 40-minute fuzz job, has finished, and CI only runs on pull requests, which the build prompt reaches only at its end. The spec's host-to-runner ratio (0.68 in SPEC-023) was optimistic: the gain is 2.0x on the runners and 2.9x on the host.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The STOP rule covered exactly what happened.

3. **If you did this task again, what would you do differently?**
   — Open the draft PR right after the tests-first push, so the first x86_64 figure arrives while the implementation is still under way; and run the mutants from a script on a quiet machine from the start.

4. **Which kind of context problem was the worst one above?**
   — actionability (nothing says how to get CI runs before the pull request exists)
