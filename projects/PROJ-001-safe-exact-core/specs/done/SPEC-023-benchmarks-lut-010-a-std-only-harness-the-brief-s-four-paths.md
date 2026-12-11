---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-023
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-004
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-11

references:
  decisions: [DEC-001, DEC-003, DEC-006, DEC-010, DEC-011, DEC-012, DEC-014]                    # [DEC-NNN, DEC-MMM]
  constraints: [zero-runtime-dependencies, no-new-top-level-deps-without-decision, no-unsafe-no-panics, test-before-implementation, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-013, SPEC-019, SPEC-020, SPEC-024]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-004's <capability>". Optional; null is acceptable.
value_link: "STAGE-004's benchmark suite and regression gate (LUT-010, DEC-010): the measurement SPEC-024 optimises against and the gate that guards it"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 45000000
  sessions:
    - cycle: build
      handoff: HANDOFF-063
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 38892979
      estimated_usd: null
      duration_minutes: 220
      recorded_at: 2026-12-11
      notes: "tokens_total re-summed by the orchestrator from the full build transcript (160 messages, each message.id once with its largest output_tokens): 38,892,979; the builder reported a floor of 35,700,000. estimated_usd null (no rate card). The gate continues past a failed bench-crate check; see Deviations. The AGENTS.md `just bench` line was approved by the user on 2026-12-11."
    - cycle: verify
      handoff: HANDOFF-064
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 15190680
      estimated_usd: null
      duration_minutes: 75
      recorded_at: 2026-12-11
      notes: "Re-summed by the orchestrator from the full verify transcript (92 messages, each message.id once with its largest output_tokens): 15,190,680. The verifier reported a floor of 14,737,306. PUNCH LIST of 3: a gate self-test gap (a failed bench-crate check), and two text items (the x86_64 runner CPU varies; the spec gate-order wording). estimated_usd is null because the per-model rates were not looked up."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-11
      notes: "orchestrator ship session, main-loop, not separately metered; the punch-list fix PR #119 (items 1 and 2) was also written in the main loop, not separately metered"
  totals:
    tokens_total: 54083659
    estimated_usd: null
    session_count: 3
shipped_at: 2026-12-11
---

# SPEC-023: Benchmarks (LUT-010): a std-only harness, the brief's four paths plus `u8`, CI jobs on x86_64 and aarch64, a same-job A/B regression gate shown red, and the first x86-64 measurement against the 50 MP/s target

## Context

LUT-010 and DEC-010 put benchmarks in v0.1, measured in CI against the brief's targets:
- at least 50 megapixels/s for tetrahedral `u16` RGB on one x86-64 core;
- aarch64, the `f32` path and a 65-cubed parse reported first, and targeted after a first measurement.

The target has never been measured on x86-64 (question `throughput-target`). The framing probe (Apple M4 Pro, 2026-12-09) gave 33.3 MP/s, before any optimisation. SPEC-024 optimises against the numbers this spec produces, so this spec has to give a measurement it can trust and a gate that catches a slowdown without flaking.

**Gate design (user decision 2026-12-11, DEC-010 amended in this PR).** Each CI run builds the base commit and the change on the same runner and runs them interleaved. It fails if any path is more than 10% slower. Measured numbers are recorded for reporting, but the gate never compares against a stored number. The reason is the design probe below: hosted runners differ in hardware between runs, and absolute numbers swing far more than 10%.

## Goal

Add a std-only benchmark crate that measures six apply paths and a 65-cubed parse. Add a CI gate on x86_64 and aarch64 that compares each change against its base commit in the same job and fails a slowdown over 10% or any moved output bit. Show the gate red against a planted slowdown and a planted bit change, each next to a passing control. Record the first measurements, including x86-64 tetrahedral `u16` against 50 MP/s.

## Verified at design time

Probe on the design host (Apple M4 Pro, load average about 41 from other work, 1,000,000 RGB pixels, a 33-cubed table, release build). Programs in the orchestrator's scratchpad, not committed.

- **Absolute runs are noisy.**
  - Three back-to-back runs of 15 repetitions each gave tetrahedral `u16` medians of 30.9, 29.3 and 26.8 MP/s.
  - The spread within one run (max minus min, over the median) was 4% to 65% across the six paths.
  - A gate against stored numbers would need a threshold of at least 25%.
- **Interleaved A/B is steady.**
  - In one process, alternating two identical measurements gave best-of ratios from 0.989 to 1.006, and median ratios from 0.995 to 1.004, over 8 trials.
  - Two separately built binaries also agree. Their libraries are main at `440faec` and at `17202da`, with no change under `src/apply.rs`, `src/eval.rs` or `src/model`. Interleaved 9 times each, with best of 7 per run, they gave ratios of medians from 0.994 to 1.000 on four paths. Pairwise ratios ran from 0.983 to 1.014.
  - So a 10% threshold is more than 5 times the noise seen here. CI runners are unmeasured; the build measures them (STOP below).
- **Throughput on the host:**

  | path | MP/s |
  |---|---|
  | tetrahedral `u16` | 31.2 |
  | tetrahedral `f32` | 35.9 |
  | trilinear `u16` | 34.9 |
  | trilinear `f32` | 39.7 |

  These are medians of best-of-7.
- **Parse:** the 65-cubed table below, written with `Precision::Fixed(6)` in the Adobe dialect, is 7,414,890 bytes and parses in about 28 to 30 ms.

## Inputs

- `docs/brief/lut-rs-technical-brief.md` "Performance"; DEC-010 (as amended here), DEC-001, DEC-003, DEC-006, DEC-012, DEC-014 (the separate `fuzz/` crate is the pattern to follow).
- `src/apply.rs` (`apply_u16`, `apply_u8`, `apply_f32`, `Apply`, `Layout`, `Strength`), `src/model/lut3d.rs` (`Lut3d::bake`), `src/write.rs` (`write`, `WriteOptions`), `src/parse/reader.rs` (`parse`).
- `ci/gates.sh`, `ci/gates-selftest.sh` (`run_case`), `ci/slow-gates-needed.sh`, `.github/workflows/ci.yml` (the `test` matrix and the `changes` job), `fuzz/Cargo.toml`.

## Outputs

- **`bench/`**: a new crate, `lut-rs-bench`, `publish = false`, with an empty `[workspace]` table, as `fuzz/` does. Its only dependency is `lut-rs = { path = ".." }`. It has no external dependency, and `bench/Cargo.lock` is committed. Its `[lints.rust]` sets `unsafe_code = "forbid"`. It uses the default release profile and no `RUSTFLAGS`, so it measures what a user's release build gets.
  - `bench/src/workload.rs`: the fixed workload and the timed runs.
  - `bench/src/compare.rs`: the gate's decision, a pure function over parsed results.
  - `bench/src/main.rs`, a CLI:
    - `lut-rs-bench run` prints one result line per path to stdout;
    - `lut-rs-bench compare <dir>` reads `base-*.tsv` and `head-*.tsv` from `<dir>`, prints the report and exits 0 (pass), 1 (fail) or 2 (malformed input or usage).
- **`ci/gates.sh`**: a `bench` gate, not part of `all`, as `fuzz` is not, and named in the usage line and header comment. It reads `BENCH_BASE`, a commit, which is required. Unset or not a commit, the gate exits non-zero with a message naming `BENCH_BASE`.
- **`ci/gates-selftest.sh`**: cases `bench-slowdown` and `bench-bit-moved` (see Red cases).
- **`.github/workflows/ci.yml`**: a `bench` job:
  - a matrix like `test`'s: `ubuntu-latest` named `gate bench (same-job A/B against the base commit)`, and `ubuntu-24.04-arm` with ` on aarch64` appended;
  - `needs: changes` and the same `if:` as `fuzz`, so docs-only pull requests skip it;
  - `timeout-minutes: 30`, checkout with `fetch-depth: 0`;
  - a step that prints `uname -m` and the CPU model (`lscpu`);
  - `ci/gates.sh bench` with `BENCH_BASE` set:
    - pull requests: `github.event.pull_request.base.sha` (the checked-out head is GitHub's merge commit, so the difference is exactly the PR);
    - pushes to main: `github.event.before`, or `HEAD^1` when that is all zeros;
    - `workflow_dispatch`: `HEAD^1`.

  An `if: always()` step uploads the result directory as `bench-results-<arch>`. No existing job is renamed.
- **`ci/slow-gates-needed.sh`**: the comments name the bench job as a third slow job. The path list is unchanged.
- **`justfile`**: a `bench` recipe that runs `lut-rs-bench run` once on the working tree.
- **`docs/benchmarks.md`** (new):
  - the workload, how to run it locally, the gate rule and why it is same-job A/B;
  - a "Recorded measurements" table: the host's and each CI runner's medians per path, the CPU model, the commit and the date;
  - tetrahedral `u16` on x86_64 against 50 MP/s, and `f32` against "within 2× of `u16`" (the brief's row), each stated as met or not met.

  Say the x86_64 runner is a shared server VM, not the brief's "recent x86-64 desktop".
- **README**: one line in the status section linking `docs/benchmarks.md`.
- **`guidance/questions.yaml`**: append the first CI measurements to `throughput-target`'s notes. It stays `open`, for SPEC-024.
- **No change** under `src/`, `tests/`, `fuzz/` or `decisions/` (the DEC-010 amendment lands in this design PR). The root `Cargo.toml` and `Cargo.lock` are also unchanged.

## Behaviour

**Workload (`workload.rs`)**, fixed and deterministic:
- **Table:** `Lut3d::bake(33, Domain::default(), f)` with `f([r, g, b]) = [g * g, r * 0.7 + b * 0.3, (1.0 - r) * b]`, as a `Cube` with `Body::D3`.
- **Pixels:** 1,000,000 RGB pixels (3,000,000 samples).
  - `u16` samples come from xorshift64 with seed 12345. Each sample is one step (`s ^= s << 13; s ^= s >> 7; s ^= s << 17`) and takes the low 16 bits of `s`.
  - The `u8` buffer is each `u16` sample `>> 8`.
  - The `f32` buffer is each `u16` sample `as f32 / 65535.0`.
- **Paths, in this order:**
  1. `tetrahedral_u16_rgb`
  2. `tetrahedral_u8_rgb`
  3. `tetrahedral_f32_rgb`
  4. `trilinear_u16_rgb`
  5. `trilinear_u8_rgb`
  6. `trilinear_f32_rgb`
  7. `parse_65`

  The apply paths use `Layout::Rgb` and `Strength::Uniform(1.0)`.
- **`parse_65`:**
  - The input is `write` of `Lut3d::bake(65, Domain::default(), f)` with `WriteOptions { dialect: Dialect::Adobe, precision: Precision::Fixed(6) }`. It is 7,414,890 bytes; a different length is an error.
  - It is parsed with `ParseOptions::default()`.
- **Timing:** per path, one untimed warm-up, then 7 timed repetitions.
  - Each apply repetition copies the pristine buffer into a work buffer before the clock starts, then times one `apply_*` call on it, through `std::hint::black_box`.
  - The value is the best repetition: the highest rate.
  - Apply rates are in megapixels/s (`1e6` pixels). The parse rate is in MB/s of input (`1e6` bytes).
- **Output digest:** FNV-1a 64 over the little-endian bytes of the last repetition's output buffer. For `parse_65`, it is taken over the parsed 3D table's entries' `f32` bits, in table order.
- **Errors:** a run exits non-zero if any `apply_*` or `parse` returns `Err`, or if the 65-cubed text length differs.
- **Output format:** one line per path, tab-separated: `<path>\t<rate>\t<unit>\t<digest>`. The rate has 3 decimals, the unit is `MP/s` or `MB/s`, and the digest is `0x` plus 16 lowercase hex digits. No other line goes to stdout.

**The gate (`ci/gates.sh bench`)**:
1. **Check the bench crate:** `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked --release`, each with `--manifest-path bench/Cargo.toml`. A failed check is recorded, not fatal: the steps below still run, so the comparison's report prints (a moved output bit fails the pinned unit tests first, and the report names the paths). The gate then fails at step 5 even when the comparison passes. *Amended at ship, 2026-12-11: matches what was built (verify round 1, punch-list items 1 and 3; fix PR #119).*
2. **Build the head binary:** build `lut-rs-bench` in release from the checkout as it is, working-tree changes included.
3. **Build the base binary:**
   - Create a detached `git worktree` of `BENCH_BASE` in a temporary directory.
   - Replace its `bench/` with the head's bench sources (`bench/Cargo.toml`, `bench/Cargo.lock`, `bench/src/`, never a `target/`). Both binaries then run the same workload code, and the base needs no bench crate of its own. That is the case for this spec's own PR.
   - Build it in release with its own target directory.
   - If the base does not build, fail with a message saying so.
4. **Run 5 rounds.** Odd rounds run base then head, even rounds head then base. Each run writes `base-<round>.tsv` or `head-<round>.tsv` into a results directory.
5. **Compare:** run `lut-rs-bench compare <results dir>`. Its exit code is the gate's, except that a passing comparison becomes a failure when a step 1 check failed, with a message saying so. *Amended at ship, 2026-12-11: matches what was built (verify round 1, punch-list items 1 and 3; fix PR #119).*
6. **Clean up:** remove the worktree on every exit path.

The round count (5) and the threshold (0.90) are constants in one place each, with no environment override.

**The decision (`compare.rs`)**, a pure function over the parsed runs of each side:
- **Valid input.** Malformed input is an error (CLI exit 2), not a fail. It is valid only if:
  - each side has at least 3 runs, and every run of a side lists the same paths in the same order;
  - every rate is finite and greater than 0;
  - each path's unit agrees across both sides.
- **Per path present on both sides:**
  - Take the **median** of the base rates and the median of the head rates. With an odd count it is the middle value; with an even count it is the mean of the two middle values.
  - Compute `ratio = head_median / base_median`.
  - The path **fails "slower"** when `ratio < 0.90`. At exactly 0.90 it passes.
  - It **fails "output changed"** when any head digest differs from the base digests.
  - It **fails "nondeterministic"** when the digests within one side disagree. This check comes first, and the message names the side.
- **Path sets:**
  - a path in base but not in head fails ("missing");
  - a path in head but not in base passes, reported as "new, no baseline".
- **Verdict:** the run fails if any path fails.
- **Report:** one row per path: path, base median, head median, ratio (3 decimals), verdict and reason. Then a last line, `bench: PASS` or `bench: FAIL (<n> paths)`.

## Acceptance Criteria

- [ ] `lut-rs-bench run` prints exactly 7 lines in the format above, on the host and on both CI runners. The workload's input digest and the 7 output digests are pinned by tests.
- [ ] `compare.rs`'s tests (Failing Tests) pass, each red case failing for its own named reason.
- [ ] `ci/gates.sh bench` passes with `BENCH_BASE` set to main, on the host and in both CI `bench` jobs.
- [ ] `bench-slowdown` and `bench-bit-moved` pass in the gate self-test, each with its control green and its violation red for the named reason, on the host and in the `gates-selftest` job.
- [ ] The CI `bench` jobs run on pull requests that change code, skip docs-only ones, and upload their results.
- [ ] `docs/benchmarks.md` records the measurements, including x86_64 tetrahedral `u16` against 50 MP/s. `throughput-target` is updated and still open.
- [ ] `[dependencies]` of the root crate stays empty, and `bench/Cargo.toml` has no dependency but `lut-rs`.
- [ ] Every existing test and digest passes unchanged.

## Failing Tests

Written first, red against stubs: `compare` always passes, and `run` prints nothing.

- **`bench/src/compare.rs` (unit tests, synthetic runs):**
  - `identical_runs_pass`: the control. Five equal runs on each side of all 7 paths pass.
  - `slower_boundary`: base 100.0 on every round.
    - Head 89.99 fails naming the path, "slower" and ratio 0.900.
    - Head 90.01 passes.
    - Head exactly 90.0 passes.
  - `faster_passes`: head 150.0 against base 100.0 passes.
  - `head_median_not_mean_or_min`:
    - head [85, 85, 85, 130, 130] against base [100 ×5] fails, though the mean is 103;
    - head [50, 95, 95, 95, 95] passes, though the minimum is 50.
  - `base_median_not_max_or_mean`:
    - base [100, 100, 100, 100, 140] with head [92 ×5] passes; the maximum would give 0.657;
    - base [100, 100, 100, 60, 60] with head [85 ×5] fails; the mean (84) would give 1.01.
  - `even_count_median`: with 4 runs per side, base [90, 100, 110, 120] has median 105. Head [94.4 ×4] gives 0.899 and fails; head [94.6 ×4] gives 0.901 and passes.
  - `one_path_fails_the_run`: only `trilinear_u8_rgb` is slower. The report fails it alone, every other row passes, and the verdict is FAIL.
  - `last_path_does_not_decide`: the first path is slower and the last passes. The verdict is FAIL.
  - `digest_change_fails`: equal rates, but one head digest differs on `tetrahedral_u16_rgb`. It fails as "output changed", naming that path only.
  - `nondeterministic_side_fails`: base round 3's digest differs on one path. It fails as "nondeterministic", naming base.
  - `missing_path_fails` and `new_path_passes`.
  - `invalid_input_is_an_error`, one assertion each:
    - a NaN rate, an infinite rate, a zero rate and a negative rate;
    - a line with 3 fields and an unparsable rate;
    - a unit mismatch between the sides;
    - two runs on a side;
    - a run that lists paths in a different order.

    Each is an `Err`, never a pass.
  - `nan_ratio_never_passes`: a NaN rate reaching the ratio check is an error, not a pass. Guard the `ratio < 0.90` comparison, which is false for NaN.
- **`bench/src/workload.rs` (unit tests, run in release by the gate):**
  - `workload_inputs_pinned`: the table has 33 points per side and the buffer holds 3,000,000 samples. The `u16` input buffer's FNV-1a 64 digest is pinned, and so are the `u8` and `f32` buffers'. The 65-cubed text is 7,414,890 bytes.
  - `workload_outputs_pinned`: each of the 7 paths' output digests is pinned. Fill the values from the host and confirm them in the CI logs of both architectures.
  - `run_output_format`: the 7 lines are in order with 4 tab-separated fields, a 3-decimal rate, the right unit and a `0x`-prefixed 16-digit digest.
- **Red cases (`ci/gates-selftest.sh`).** Each runs in the repository copy after `git init`:
  1. Commit the untouched copy as commit A, with a fixed identity.
  2. Commit the violation as commit B.
  3. Run the gate with `BENCH_BASE=A` on the checkout at B.

  The control runs the same steps with an empty commit B and must pass.
  - `bench-slowdown`: in `Cube::apply_samples`, each pixel goes through `apply_pixel` twice, the first result through `core::hint::black_box` and discarded. The gate must fail. The report must say "slower" for all six apply paths and must not fail `parse_65`.
  - `bench-bit-moved`: in the `u16` implementation of the private `Sample::store` (`src/apply.rs`), add 1 to every result code below 65535. The gate must fail with "output changed" for `tetrahedral_u16_rgb` and `trilinear_u16_rgb` only.

  - `bench-check-fails`: the workload applies with `Layout::Rgba`. Both sides run the head's bench sources, so the comparison passes; the pinned `workload_outputs_pinned` test fails, and the gate must fail with "the comparison passed, but the bench crate's own checks failed". *Amended at ship, 2026-12-11: matches what was built (verify round 1, punch-list items 1 and 3; fix PR #119).*

  None needs the network or the container. All run on the host and in CI.

## Nearest wrong behaviour

Build each one as a mutant and show it red, by name. Before calling any survivor equivalent, pair it with a second fault (signal `equivalence-needs-two-faults`).

1. **Statistic:** the mean, the minimum or the maximum in place of the median, on the head side and on the base side. Also an even count's median taken as the upper or the lower middle value.
2. **Threshold:**
   - `<=` in place of `<`;
   - 0.85 or 0.95 in place of 0.90;
   - the ratio inverted (`base / head`).
3. **NaN:** the validity check dropped, so a NaN ratio passes.
4. **Digests:**
   - the head-versus-base check dropped;
   - the within-side check dropped;
   - only the first round's digest compared.
5. **Verdict:**
   - only the last path decides;
   - a missing path ignored;
   - a new path failed.
6. **Gate:**
   - the base built from the head tree, or from `HEAD` instead of `BENCH_BASE` (`bench-slowdown` must catch both: that is why the violation is its own commit);
   - the compare's exit code ignored;
   - one round in place of 5.
7. **Workload:**
   - a different seed;
   - `Layout::Rgba`;
   - `Strength::Uniform(0.5)`;
   - the 65-cubed text written with `RoundTrip`;
   - the `u8` buffer taken from the low byte.

Not killable by a test, so check them by reading and list them in the handback:
- rounds that don't alternate their order;
- the buffer copy inside the timed region;
- `black_box` dropped.

## Non-Goals

- Optimising anything (SPEC-024), or failing the build on the 50 MP/s target. The target is reported only.
- `criterion` or any external dev-dependency (it would need its own DEC under DEC-001).
- RGBA or BGRA layouts, per-pixel strength, a 17-cubed table, or the 1D and shaped bodies. The brief's paths are RGB on a 3D table.
- A stored-baseline gate, or a warning against stored numbers (user decision 2026-12-11).
- A root `Cargo.toml` `exclude` list for `bench/`. Cargo leaves nested packages out of `cargo package`, and the release spec checks the package contents.

## Notes for the Implementer

- **STOP and report, without tuning the threshold or the round count, if:**
  - on either CI runner, the control (identical code on both sides) gives any path a ratio outside [0.95, 1.05] in any run you observe. List every ratio from every run;
  - a `bench` job takes over 20 minutes;
  - any existing digest or test changes.
- **Record in the handback** the control ratios from each CI `bench` job and from the `gates-selftest` job, and both runners' CPU models.
- **Measurements.** `docs/benchmarks.md` records the medians from the first green CI `bench` run of each architecture, and from the host, with the commit. The x86_64 tetrahedral `u16` figure goes into `throughput-target`'s notes as "first x86-64 measurement". Do not mark the question answered.
- **The self-test copy.** It already excludes `.git`. `git init` it and commit with `-c user.name=selftest -c user.email=selftest@invalid`, so no host identity is needed.
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those.
- **Public-friendly** (DEC-011): the CPU model strings are fine to commit; host names and user paths are not.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-063), the verify round (HANDOFF-064) and the fix PR #119; edit if you disagree.*

1. **What would I do differently next time?**
   — Give every way the gate can fail its own red case in the spec, including the path the builder adds. The spec's step 1 (fatal checks) conflicted with `bench-bit-moved`'s expected reason; the builder rightly made the checks non-fatal, but no self-test case reached the new "checks failed, comparison passed" branch, so deleting it passed every case. The verifier's punch list added `bench-check-fails` in fix PR #119. Also record the runner's CPU with each CI figure: `ubuntu-latest` drew four x86_64 CPUs in four runs (14.2 to 24.0 MP/s for the same code). The spec came in at 54.08M against a 45M estimate, with one verify round (punch list) and a main-loop fix PR.

2. **Does any template, constraint, or decision need updating?**
   — No decision, brief or template change. DEC-010 as amended at design describes the same-job A/B gate that was built; the CPU spread does not touch it, because the gate compares ratios from one machine. Fixed here: the spec's gate steps 1 and 5 and its red cases now match what was built. Fixed in PR #119: `docs/benchmarks.md`, the `throughput-target` notes and the toolchain brief list the runner CPUs. **Signals** in `guidance/signals.yaml`:
   - `harness-red-end-to-end` gains SPEC-023 evidence (the gate's check-failed branch had no red case).
   - `equivalence-needs-two-faults` gains SPEC-023 evidence (4d equivalent alone, killed paired with a dropped within-side check).
   - `estimate-low-by-half` gains SPEC-023 evidence (45M estimated, 54.08M actual).
   - New lesson `runner-cpu-not-pinned` at N=1.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new one. SPEC-024 (optimisation) is already in the STAGE-004 backlog; it should compare absolute x86_64 figures only on the same CPU model, or use the gate's ratios, and every x86_64 figure so far (14.2 to 24.0 MP/s) is under the 50 MP/s target.

4. **Where was the worst defect caught?** — verify

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, nobody knew how fast the library was or would notice it getting slower; now its speed is measured on two kinds of machine, and a change that makes it more than 10% slower or alters any output is stopped before it is merged.
     Technical: std-only `bench/` crate (`lut-rs-bench`, no dependency but `lut-rs`); 33-cubed table, 1,000,000 RGB pixels, tetrahedral and trilinear over `u16`/`u8`/`f32` plus `parse_65` (7,414,890 bytes); best of 7 reps, FNV-1a 64 output digests pinned; `ci/gates.sh bench` builds `BENCH_BASE` and the head on one runner, 5 interleaved rounds, fails a path whose median ratio is under 0.90 or whose output moves; control ratios 0.965 to 1.039 in CI; three self-test red cases; first x86_64 tetrahedral `u16` 20.8 MP/s on a Xeon 6975P-C (14.2 to 24.0 across four runner CPUs), aarch64 18.3 (Neoverse-N2), host 30.5 (Apple M4 Pro): the 50 MP/s target is not met and is reported, not gated.
