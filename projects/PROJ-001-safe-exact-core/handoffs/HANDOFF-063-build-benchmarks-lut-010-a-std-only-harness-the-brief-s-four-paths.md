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
  id: HANDOFF-063
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-11
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-023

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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 38892979               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 220
  branch: feat/spec-023-benchmarks
  pr: 116
  completed_at: 2026-12-11               # YYYY-MM-DD
  notes: "tokens_total re-summed by the orchestrator from the full build transcript (160 messages, each message.id once with its largest output_tokens): 38,892,979; the builder reported a floor of 35,700,000. estimated_usd null (no rate card). The gate continues past a failed bench-crate check; see Deviations. The AGENTS.md `just bench` line was approved by the user on 2026-12-11."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-063: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-023` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-023-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths.md`. Read "Behaviour", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Brief:** `docs/brief/lut-rs-technical-brief.md`, "Performance".
- **Code:** `src/apply.rs`, `src/model/lut3d.rs` (`bake`), `src/write.rs`, `src/parse/reader.rs`, `fuzz/Cargo.toml` (the separate-crate pattern), `ci/gates.sh`, `ci/gates-selftest.sh` (`run_case`), `ci/slow-gates-needed.sh`, `.github/workflows/ci.yml`, `justfile`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-010 (amended 2026-12-11): benchmarks in v0.1 and the same-job A/B regression gate. It is read-only.
- DEC-001: no external dependency without its own DEC, so no `criterion`.
- DEC-003: no `unsafe`; the bench crate forbids it.
- DEC-006: the outputs the bench digests must not move.
- DEC-011: public-friendly content.
- DEC-012: CI gates live in `ci/gates.sh`, are shown red in the self-test, and existing job names stay.
- DEC-014: the separate `fuzz/` crate, the pattern `bench/` follows.

### Constraints that apply

- `zero-runtime-dependencies`, `no-new-top-level-deps-without-decision`, `no-unsafe-no-panics`, `test-before-implementation`, `public-friendly-content`.
- **Signals** (`guidance/signals.yaml`):
  - `harness-red-end-to-end` and `harness-mutant-needs-pair`: the decision is a pure function with its own red cases, and the gate has end-to-end red cases;
  - `red-case-both-sides`: the 0.90 threshold gets a case on each side, and one exactly on it;
  - `equivalence-needs-two-faults`;
  - `selftest-host-cannot-show-strict-red`: say which cases only CI can show;
  - `disclose-test-edits`;
  - `sandbox-rejects-eval-word`.

### Prior related work

- SPEC-019 and SPEC-020 (`apply_f32`, `apply_u16`, `apply_u8`, the measured subject), SPEC-013 (the fuzz gate and its self-test cases, the pattern for a gate outside `all`).

## Expected Deliverables

- The changes in SPEC-023's "Outputs", tests first.
- A PR from `feat/spec-023-benchmarks`, with its description from `just pr-body SPEC-023 build`.

## Out of Scope

- Any change under `src/`, `tests/`, `fuzz/`, `decisions/` or the brief, and the root `Cargo.toml` and `Cargo.lock`.
- Optimisation (SPEC-024), or failing on the 50 MP/s target.
- An external dependency, a stored-baseline gate, RGBA or BGRA layouts, or other table kinds.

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

### Execution notes

- **Branch / PR:** `feat/spec-023-benchmarks`, PR #116 (https://github.com/jysf/lut-rs/pull/116).
- **Completed at:** 2026-12-11
- **All acceptance criteria met?** yes. The 50 MP/s figure is reported as not met (20.8 MP/s on the x86_64 runner), as the spec asks; it is not a gate.
- **Tests-first commit:** `c32e2e4` (bench crate stubs, every test, the bench gate and the two self-test cases). Implementation `569729b`. Later commit: the digest-precedence test, `docs/benchmarks.md`, the questions note, the AGENTS.md and toolchain-brief lines, and this handback.
- **Each test against the stubs** (`cargo test --release --manifest-path bench/Cargo.toml`: 20 failed, 1 passed):
  - `compare::tests::identical_runs_pass`: `report.rows.len()` 0, not 7.
  - `slower_boundary`, `one_path_fails_the_run`, `head_median_not_mean_or_min`, `base_median_not_max_or_mean`, `even_count_median`, `digest_change_fails`, `digest_change_in_one_head_round_fails`, `nondeterministic_side_fails`, `missing_path_fails`: `assert!(!report.passed())` (the stub passes everything).
  - `faster_passes`, `new_path_passes`, `last_path_does_not_decide`: no rows ("the path is in the report", "rows").
  - `invalid_input_is_an_error`: "NaN rate in head: expected an error". `nan_ratio_never_passes`: "a NaN rate passed or was reported".
  - `parse_run_reads_the_run_format`: 0 rows, not 2.
  - `tests::compare_dir_exit_codes`: exit 0 where 1 was expected.
  - `workload::tests::workload_inputs_pinned`: table size 2, not 33. `workload_outputs_pinned`: `[]` against 7 digests. `run_output_format`: 0 lines, not 7.
  - `fnv1a_known_vectors` passes against the stubs by design (the hash is real in the stub).
  - The gate self-test cases never get past the control against the stubs: the gate fails at the bench crate's unit-test step.
- **Tests edited after the tests-first commit:** only the pinned constants in `workload.rs` (0 filled from the host, as the spec says). One test was added after it: `changed_and_slower_reports_output_changed`, for mutant 4e (below). No assertion was changed or weakened.
- **Pinned digests** (host; the unit tests pass with them on both CI architectures). Inputs: u16 `0x5945dc3d9055b47e`, u8 `0xe307e5297c56ec56`, f32 `0x9e381200ab2ac812`, 65-cubed text `0x60d6292d34e507e0`. Outputs: `tetrahedral_u16_rgb 0x353f4099f57318e3`, `tetrahedral_u8_rgb 0x0d0116f1d1ab0c3e`, `tetrahedral_f32_rgb 0xac9f0e2031ec8e83`, `trilinear_u16_rgb 0x045b8bdd977e2637`, `trilinear_u8_rgb 0x993e868c46c0a7c1`, `trilinear_f32_rgb 0xc3ea4cfabaebe202`, `parse_65 0xa1b7c5a5d0b8fb0c`.
- **CI** (run 48746718004, commit `569729b`; each job log read with `gh api --allow-escape-sequences .../jobs/<id>/logs`): `bench` x86_64 job 149852169089, `bench` aarch64 job 149852169186, `gates self-test` job 149852169165 (38 passed, 0 failed, 0 skipped; `PASS bench-slowdown`, `PASS bench-bit-moved`).
- **Control ratios** (the gate's median ratio per path, identical code on both sides; in the two `bench` jobs the base is main and the head is this PR, which changes nothing under `src/`). Order: tetrahedral u16, u8, f32, trilinear u16, u8, f32, parse.
  - host (Apple M4 Pro), two runs: 0.998 1.003 0.999 1.001 1.005 1.002 1.006, then 1.000 0.997 1.000 1.003 1.007 0.998 1.001.
  - x86_64 `bench` job: 1.001 1.001 1.003 1.001 1.001 1.001 1.011.
  - aarch64 `bench` job: 1.003 1.023 1.001 1.006 1.034 1.004 0.997.
  - `gates-selftest` job, `bench-slowdown` control: 0.999 1.004 1.005 0.996 1.000 1.007 0.985; `bench-bit-moved` control: 0.997 1.002 0.999 0.992 0.998 0.997 1.001.
  - All 42 are inside [0.95, 1.05]; the extremes are 0.985 and 1.034. Only the gate's medians were read, not the per-round pairs (the artifacts were not downloaded).
  - Violation reports in the self-test: slowdown ratios 0.512 to 0.578 on the six apply paths, `parse_65` 1.029 (PASS); bit-moved fails only the two `u16` paths, as "output changed".
- **CPU models:** x86_64 runner Intel Xeon 6975P-C (`ubuntu-latest`), aarch64 runner Neoverse-N2 (`ubuntu-24.04-arm`), host Apple M4 Pro.
- **Recorded medians** (head side, 5 rounds; MP/s, parse MB/s), x86_64 / aarch64 / host: tetrahedral u16 20.764 / 18.257 / 30.537; tetrahedral u8 20.677 / 18.630 / 30.406; tetrahedral f32 24.862 / 20.156 / 35.520; trilinear u16 23.408 / 17.011 / 35.188; trilinear u8 23.360 / 17.459 / 34.795; trilinear f32 30.625 / 19.393 / 39.695; parse_65 196.462 / 143.406 / 271.424. First x86-64 measurement of tetrahedral u16: 20.8 MP/s against 50, not met. `f32` within 2x of `u16`: met.
- **Job time:** each `bench` job took a few minutes, far under 20.

### Mutants (bench crate: `cargo test --release`; gate: the self-test bench cases on the host)

Killed (31 of the list in the spec):
- 1 statistic: head mean, min, max (`head_median_not_mean_or_min`, `even_count_median`); base mean, min, max (`base_median_not_max_or_mean`, `even_count_median`); even median upper or lower middle (`even_count_median`); median without sorting (three tests).
- 2 threshold: `<=` (`slower_boundary`); 0.85 and 0.95 (`slower_boundary` and others); ratio inverted (8 tests).
- 3 NaN: validity check dropped (`invalid_input_is_an_error`, `nan_ratio_never_passes`); `is_finite` alone and `> 0` alone dropped (`invalid_input_is_an_error`); `MIN_RUNS` 2 (`invalid_input_is_an_error`, `compare_dir_exit_codes`).
- 4 digests: head-versus-base dropped (`digest_change_fails`); within-side dropped, both sides and each side alone (`nondeterministic_side_fails`, `digest_change_in_one_head_round_fails`); within-side over the first two rounds only (both); output-changed checked after slower (the added `changed_and_slower_reports_output_changed`).
- 5 verdict: only the last path decides, only the first path decides, missing ignored, new failed (`last_path_does_not_decide`, `missing_path_fails`, `new_path_passes` and others).
- 6 gate: base built from the head tree, and base built from `HEAD` instead of `BENCH_BASE`: both self-test cases red (`bench-slowdown` passed on the violation; `bench-bit-moved` had no "output changed" row). Compare exit code ignored: `bench-slowdown` red (gate passed on the violation); `bench-bit-moved` still passes, because the bench crate's own test also fails there. One round in place of 5: both controls fail (compare needs 3 runs, exit 2).
- 7 workload: seed (`workload_inputs_pinned`, `workload_outputs_pinned`); `Layout::Rgba` and `Strength::Uniform(0.5)` (`workload_outputs_pinned`); `RoundTrip` text (inputs and format tests); u8 from the low byte (inputs and outputs).

Survivors:
- 4d, head-versus-base compares the last head round in place of the first: equivalent alone, since the within-side check already makes every head round equal. Pairs tried: 4d with the head within-side check dropped (killed by `digest_change_in_one_head_round_fails` and `nondeterministic_side_fails`); 4d with the base within-side check dropped (killed by `nondeterministic_side_fails`). The spec's "only the first round's digest compared" is my implementation's own head-versus-base step; with the within-side check dropped it is killed (the entry above).
- 6, rounds that do not alternate (base first every round): both self-test cases still pass. Not killable by a test, as the spec says; see below.

By reading, the three items:
- Rounds alternate: `ci/gates.sh`, `if [ $((round % 2)) -eq 1 ]` gives `base head` for odd rounds and `head base` for even ones; all three CI job logs show rounds 1 to 5 as base/head, head/base, base/head, head/base, base/head.
- The buffer copy is outside the timed region: `time_apply` in `bench/src/workload.rs` does `work.copy_from_slice(pristine)` before `Instant::now()`; `time_parse` copies nothing.
- `black_box` is kept: the work slice and the options go in through `black_box`, the buffer goes through it again after the call, and the parse input and result likewise.

Residue: none that changes output on input a real run could contain.

### Cost self-report

- **Tokens (total):** about 35.7 million, a floor: summed from the transcript before the last commit, push and CI wait of this report (cache reads are 98.8% of it). The orchestrator re-sums after the session.
- **Estimated USD:** null (no rate card in the session; the components are input 302, cache creation 315,725, cache read 35,250,622, output 121,182).
- **Duration (minutes):** about 220 elapsed, mostly CI waits.
- **Source of the number:** transcript, per `docs/cost-tracking.md` (each message id once, largest output).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The gate does not stop at a failed bench-crate check (fmt, clippy, unit tests): it records the failure, still runs the A/B comparison, and fails at the end. Reason: with the unit tests first and fatal, `bench-bit-moved` fails in `cargo test` on the pinned output digest, and the report that names `tetrahedral_u16_rgb` and `trilinear_u16_rgb` as "output changed" never prints. Step 1 still runs first and still fails the gate. Flagged for the verifier: the spec's step 1 and the case's expected reason conflict.
  - The base build does not pass `--locked` (the head build does): the bench lock names only `lut-rs`, whose version differs at a release commit.
  - Extras: `bench/results/` in `.gitignore`; the self-test prints the control and violation reports (so the ratios are in the CI log); the `just bench` recipe is in `app.just` (the project-owned file); one line each in `AGENTS.md` section 6 and the toolchain brief; a text digest pinned alongside the spec's input digests.
  - Unchanged: `src/`, `tests/`, `fuzz/`, `decisions/`, the root `Cargo.toml` and `Cargo.lock`.
- **Follow-up work identified:** SPEC-024 against the 20.8 MP/s x86_64 figure. The runner numbers are far below the host's, so the 50 MP/s target needs real gains or recalibrating.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The gate's step 1 (unit tests, fatal) and the expected reason of `bench-bit-moved` ("output changed") cannot both hold, because the pinned-digest unit test fails first. I resolved it by letting the gate record check failures and continue.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run a filtered self-test (the bench cases only) from the first commit, since the full one takes about 40 minutes in CI; and state the precedence of "output changed" over "slower" in the spec.

4. **Which kind of context problem was the worst one above?** — clarity
