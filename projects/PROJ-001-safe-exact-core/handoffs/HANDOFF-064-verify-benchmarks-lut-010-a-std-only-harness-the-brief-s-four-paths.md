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
  id: HANDOFF-064
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-11
  status: completed                  # pending | accepted | completed | rejected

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 15190680               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-023
  pr: 116
  completed_at: 2026-12-11               # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the full verify transcript (92 messages, each message.id once with its largest output_tokens): 15,190,680. The verifier reported a floor of 14,737,306. PUNCH LIST of 3: a gate self-test gap (a failed bench-crate check), and two text items (the x86_64 runner CPU varies; the spec gate-order wording). estimated_usd is null because the per-model rates were not looked up."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-11
---

# HANDOFF-064: Verify SPEC-023 (benchmarks: the std-only harness, the same-job A/B regression gate, the CI jobs and the first measurements), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-023` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-023-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths.md`.
  - Your checklist: "Behaviour", "Acceptance Criteria", "Failing Tests" and "Nearest wrong behaviour" (items 1 to 7, plus the three read-only items).
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-063-build-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths.md`. Read the handback for:
  - the failing-first evidence against the stubs;
  - the pinned input and output digests;
  - the 42 control ratios and both runners' CPU models;
  - the 31 kills and the two survivors (4d, and the round order);
  - the deviations, above all the gate order (below).
- **Decision:** DEC-010 as amended in the design PR (the same-job A/B gate; stored baseline numbers rejected).
- **Code:** `bench/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/compare.rs`, `src/workload.rs`), `ci/gates.sh` (the `bench` gate), `ci/gates-selftest.sh` (`bench-slowdown`, `bench-bit-moved`), `ci/slow-gates-needed.sh`, `.github/workflows/ci.yml` (the `bench` job), `app.just`, `.gitignore`.
- **Docs:** `docs/benchmarks.md`, `README.md`, `guidance/toolchain-brief.md` (Benchmarks), `AGENTS.md` (one `just bench` line, approved by the user on 2026-12-11), question `throughput-target` in `guidance/questions.yaml`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-010 (amended), DEC-001, DEC-004, DEC-011 and DEC-012, all read-only.

### Constraints that apply

- `zero-runtime-dependencies`, `no-unsafe-no-panics`, `test-before-implementation`, `public-friendly-content`.
- **Signals:** `equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`, `disclose-test-edits`, `sandbox-rejects-eval-word`, `sampled-max-is-lower-bound`.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/116, merged into main at `71cf0da` (first parent `3bac000`, head `b5623d4`). PR #117 (a cost backfill, not part of this spec) merged between the design and this PR, so review the change with `git diff 71cf0da^1 71cf0da` or `gh pr diff 116`, not from `888fcba`. Its commits:
  - `c32e2e4`: tests first, against stubs, with the gate and the two self-test cases;
  - `569729b`: the implementation, the CI job and the recipe;
  - `0535c0a`: the digest-precedence test, `docs/benchmarks.md`, the handback;
  - `b5623d4`: the orchestrator's re-summed cost.
- **CI run 48753528490** on `0535c0a`, all green (read by the orchestrator): `bench` x86_64 job 149875233529, `bench` aarch64 job 149875233667, gates self-test 149875233570 (38 passed, including `PASS bench-slowdown` and `PASS bench-bit-moved`), fuzz 149875233434. Run 48746718004 on `569729b` is the one the builder's handback cites (cancelled by the next push; its finished job logs are readable). Run 48761981783 on `b5623d4` is docs-only.

### How to run this round

**1. Judge the deviations first.**
- **Gate order (the main one).** The spec's step 1 runs the bench crate's fmt, clippy and release unit tests, and the spec does not say they continue on failure. The builder made a failed check recorded but not fatal: the A/B comparison still runs and the gate fails at the end. Their reason: in `bench-bit-moved` the pinned output digest fails `cargo test` first, so the "output changed" report the spec requires would never print. Decide:
  - Is this the right reading of a conflict in the spec, or a weakening?
  - Can a failed check ever end in a passing gate? Show it with a mutant (for example a deliberately failing unit test with a clean A/B).
  - Does a failure in step 1 still leave a clear message in the log?
- **`--locked` omitted on the base build.** Is the reason (the bench lock names `lut-rs`, whose version differs at a release commit) sound? Can the base resolve a different dependency than the head? `bench/Cargo.toml` must have no dependency but `lut-rs`.
- **Extras:** `bench/results/` in `.gitignore`, the self-test printing both reports, the recipe in `app.just`, the extra pinned text digest, the added test `changed_and_slower_reports_output_changed`. Say whether each is harmless.

**2. Mutants, all in this round,** each applied in your worktree and restored after:
- every "Nearest wrong behaviour" item 1 to 7, with your own patches, not the builder's;
- survivor 4d: pair it with a second fault yourself, and agree or disagree with the builder's equivalence claim;
- the round order: try a non-alternating order and confirm by reading that nothing can kill it; is that acceptable residue?
- the gate's cleanup: the worktree is left behind on a failure path;
- the bench-source replacement in the base: the base keeps its own `bench/` (or a stale `target/` is copied);
- re-run at least 5 of the builder's kills.

The gate self-test is slow (about 40 minutes for all cases in CI) and has no case filter. Run the two bench cases from a scratch copy of `ci/gates-selftest.sh` trimmed to them, kept outside the repository and not committed. Touch each restored file, or clean the build, so a stale binary is not reused.

**3. The stop rule.** A survivor goes on the punch list only if it lets a wrong result pass: a slower change through the gate, a moved output bit through the gate, or a wrong workload through the pinned tests. Record the rest as accepted residue, one line each.

**4. Re-measure independently:**
- Build the tests-first commit `c32e2e4` on its own, in a detached worktree, and confirm each new test is red against the stubs for its own reason.
- Recompute the workload's `u16` input digest with your own program outside the repository (xorshift64, seed 12345, low 16 bits, FNV-1a 64 over little-endian bytes), and compare with the pinned value.
- Recompute the 65-cubed text length (7,414,890) another way, or confirm the pin from the written text.
- Run `ci/gates.sh bench` with `BENCH_BASE=origin/main^` or another real base on the host, and record every ratio.
- Read the two `bench` job logs and the self-test log of run 48753528490 yourself; quote the ratios you see and both CPU model strings.

**5. Docs.** Grep each changed claim (`50 MP/s`, `20.8`, `0.90`, `5 rounds`, `BENCH_BASE`, `just bench`, "A/B", "baseline") across `docs/`, `README.md`, `guidance/`, `AGENTS.md` and the brief. Look for stale wording, and for any text that still describes a stored baseline. Check `docs/benchmarks.md` against the CI logs. `throughput-target` must be updated and still open.

**6. Also check:**
- `git diff 71cf0da^1 71cf0da -- src/ tests/ fuzz/ decisions/ docs/brief/ Cargo.toml Cargo.lock` is empty.
- The root crate's `[dependencies]` is empty; `bench/` is not a workspace member and is not in the published package (`cargo package --list --allow-dirty` shows no `bench/` file).
- CI: the `bench` jobs run on code changes, skip docs-only PRs (run 48761981783), and upload their results.
- Run `just validate`, `just gates`, `cargo test --locked`, the bench crate's `cargo test --locked --release`, the self-test's bench cases, and `just decisions-index --check`.
- **Cost:** the orchestrator re-sums the builder's figure. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing any decision or the brief.
- Optimisation (SPEC-024), or failing on the 50 MP/s target.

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

- **Branch / PR:** reviewed PR #116 (https://github.com/jysf/lut-rs/pull/116), merged at `71cf0da` (head `b5623d4`), as `git diff 71cf0da^1 71cf0da`. Verdict committed on the local branch `verify/spec-023`, not pushed.
- **Completed at:** 2026-12-11
- **All acceptance criteria met?** The code meets them. One gate behaviour that the build added has no red case (item 1), and two text items remain (items 2 and 3).
- **For `verify`:** ⚠ PUNCH LIST, 3 items. The PR is merged, so they become a follow-up fix PR.

**Punch list**

1. **The gate's self-test: no case shows a failed bench-crate check failing the gate.** (Defect in the gate's proof. The gate code is right.)
   - The gate records fmt, clippy and unit-test failures and turns a passing comparison into exit 1. Nothing tests that.
   - Mutant G5 changes `if [ "$status" -eq 0 ] && [ "$checks" -ne 0 ]` to `if false`. It passes both bench self-test cases:
     - `bench-slowdown`: the checks pass, so they play no part;
     - `bench-bit-moved`: the comparison already fails.
   - Input that shows it: a deliberately failing test appended to `bench/src/main.rs`, then `BENCH_BASE=HEAD ./ci/gates.sh bench`.
     - Real gate: `test result: FAILED`, `bench: PASS`, `bench: the comparison passed, but the bench crate's own checks failed (above)`, exit 1.
     - With G5: the same test output and `bench: PASS`, exit 0.
   - This is the stop rule's third class. The `bench` job is the only CI job that runs the pinned workload tests. A change to `bench/src/workload.rs` (for example `Layout::Rgba`) fails those tests but gives a clean A/B, because both sides run the head's bench sources. Under G5 it would pass CI.
   - Fix: add a third self-test case, for example `bench-check-fails`. Violation B changes the workload (for example `Layout::Rgb` to `Layout::Rgba` in `bench/src/workload.rs`). The gate must fail, the report must show `bench: PASS`, and the log must show the "own checks failed" line.
2. **The x86_64 runner is not one CPU.** (Text only: `docs/benchmarks.md` and the `throughput-target` notes.)
   - Both say the x86_64 runner is an Intel Xeon 6975P-C, and give its 20.8 MP/s as "the" x86-64 measurement.
   - Across the four `bench` x86_64 jobs, `ubuntu-latest` drew four CPU models. Tetrahedral `u16` head medians:

     | run | commit | job | CPU | MP/s |
     |---|---|---|---|---|
     | 48746718004 | `569729b` | 149852169089 | Intel Xeon 6975P-C | 20.764 |
     | 48753528490 | `0535c0a` | 149875233529 | AMD EPYC 7763 | 14.240 |
     | 48761981783 | `b5623d4` | 149904058256 | AMD EPYC 9V45 | 24.032 |
     | 48836373603 | `71cf0da`, main push | 150164254497 | Intel Xeon Platinum 8573C | 19.182 |

   - aarch64 was Neoverse-N2 every time, at 18.2 to 18.6 MP/s.
   - The 20.8 figure is right for its run. But a 14.2 to 24.0 range on identical code means SPEC-024 cannot read a later x86_64 number against 20.8 without the CPU.
   - Fix: say the x86_64 pool varies and list the models and figures seen. Tell SPEC-024 to compare same-CPU numbers, or to use the gate's ratios. This strengthens the "same-job A/B" rationale; it does not change it.
3. **The spec's gate order should be amended to match what was built.** (Text only: the spec's "The gate" step 1, at ship.)
   - Step 1 should say the bench-crate checks run first, and a failure is recorded, not fatal.
   - The A/B still runs, so `bench-bit-moved` can report "output changed", and the gate exits non-zero at the end.

**Deviations, judged**

- **Gate order.** The spec conflicts with itself, and the builder read it correctly. This is not a weakening.
  - Step 1 fatal, plus a library bit change, means `workload_outputs_pinned` stops the gate before "output changed" can print. I confirmed this by reading the `c32e2e4` gate.
  - A failed check cannot end in a passing gate:
    - compare exit 0 with `checks=1` becomes 1;
    - compare exit 1 or 2 is kept;
    - a check failure that also breaks the head build exits through `set -e`.
  - I showed it on the host: a failing unit test with a clean A/B gives exit 1.
  - The log is clear enough: the cargo failure, then the report, then the "own checks failed" line, which is the last line. Nit: it follows a `bench: PASS` line from compare, so a reader who reads only that line is misled.
  - The gap is the missing red case (item 1).
- **`--locked` omitted on the base build.** Sound.
  - `bench/Cargo.toml` has one dependency, `lut-rs = { path = ".." }`. `bench/Cargo.lock` lists only `lut-rs 0.0.0` and `lut-rs-bench`.
  - The base resolves the base commit's root crate. Its `[dependencies]` is empty at every base the zero-deps gate has passed, so no registry crate can enter. Only `lut-rs`'s version field can differ.
  - Any lock rewrite happens in the temporary worktree.
  - CI used the replacement path with bases that have no `bench/`: `888fcba` on the PR and `3bac000` on the main push.
- **Extras: all harmless.**
  - `bench/results/` in `.gitignore`: gate output.
  - The self-test prints both reports. They are what makes the CI ratios readable.
  - The recipe is in `app.just`, the project-owned file the other recipes use. The spec said `justfile`, which has no project recipes.
  - The extra pinned text digest is stricter than the spec.
  - `changed_and_slower_reports_output_changed` is an added test, disclosed, that kills mutant 4e. No other test was changed after `c32e2e4` except the pinned constants, which were 0 placeholders (`git diff c32e2e4 71cf0da`).

**Mutants (my own patches; every file restored and touched)**

- **Bench crate (`cargo test --locked --release`), 44 run.**
  - 1, statistic: head mean, min and max; base mean, min and max; even median upper and lower; sort removed. All 9 killed (`head_median_not_mean_or_min`, `base_median_not_max_or_mean`, `even_count_median`).
  - 2, threshold: `<=`, 0.85, 0.95, ratio inverted. All killed (`slower_boundary` and others).
  - 3, NaN: validity check dropped, `is_finite` alone dropped, `> 0` alone dropped, `MIN_RUNS` 2. All killed (`invalid_input_is_an_error`, `nan_ratio_never_passes`, `compare_dir_exit_codes`).
  - 4, digests. All killed:
    - head-versus-base dropped (`digest_change_fails`, `changed_and_slower_...`, `compare_dir_exit_codes`);
    - within-side dropped, both sides, base only and head only (`nondeterministic_side_fails`, `digest_change_in_one_head_round_fails`);
    - within-side over the first two rounds only;
    - slower checked before changed (4e).
  - 4d: "last head round" and "last base round" each survive alone. Paired, each is killed:
    - last head round with the head within-side check dropped;
    - last head round with the base within-side check dropped;
    - last base round with the base within-side check dropped.

    I agree with the builder: equivalent, because the within-side check makes every round equal first.
  - 5, verdict: only the last path decides, only the first path decides, missing not a failure, missing row skipped, new path failed. All killed.
  - 7, workload: seed 12346, `Layout::Rgba`, `Strength::Uniform(0.5)`, `RoundTrip`, `u8` from the low byte. Also four of my own: f32 divisor 65536, low 15 bits, shift 12 in place of 13, parse digest never taken. All killed (`workload_inputs_pinned`, `workload_outputs_pinned`, `run_output_format`).
- **Gate (`ci/gates.sh` mutated, the two bench self-test cases from a trimmed copy outside the repository), 8 run.**
  - G1, base from `HEAD`: killed. `bench-slowdown` passed on the violation; `bench-bit-moved` had no "output changed" row.
  - G2, base binary is the head binary: killed, the same way.
  - G3, compare exit ignored: killed by `bench-slowdown`. `bench-bit-moved` still passes, as the builder said.
  - G4, one round: killed. Both controls fail, because compare needs 3 runs.
  - G5, check failure not propagated: **survives**. This is item 1.
  - G6, rounds do not alternate: survives. Not killable by a test, since order only biases drift. Read: `round % 2` alternates, and all five CI `bench` logs I read show base/head, head/base, base/head, head/base, base/head. Accepted residue.
  - G7, the base keeps its own `bench/`: survives, because commit A carries the same `bench/`. Accepted residue:
    - with an unchanged bench it measures the same thing;
    - with no `bench/` at the base it fails to build (a false fail, never a false pass);
    - CI ran the replacement path twice.
  - G8, `cp -R bench` with the head's `target/`: survives, and `bench-slowdown` stayed red. The base still measured the base library, because cargo fingerprints by path, so a copied target is harmless. Accepted residue.
- **Cleanup.** Not killable: the self-test throws its repository away. Read: `trap bench_cleanup EXIT` is set right after `mktemp`, and `set -e`, the INT/TERM/HUP trap and explicit returns all exit through it. On the host there were 0 `lut-rs-bench` worktrees and 0 temp directories after:
  - a pass (`origin/main^`);
  - a failure (a failing unit test);
  - a base that does not build (root commit `a4f8e5e`: "does not build with the bench crate", exit 1).
- **Re-ran the builder's kills:** all 31 named in HANDOFF-063 have a counterpart above, and all are red.
- **Other accepted residue:**
  - With an even run count near `f64::MAX`, `(a + b) / 2` overflows and a NaN ratio would pass. This is unreachable: the gate always gives 5 runs, and real rates are small.
  - `BENCH_BASE` unset or not a commit: exit 1 with a message naming it (checked).
- **Read-only items:**
  - The buffer copy is before `Instant::now()` in `time_apply`.
  - `black_box` wraps the work slice and the options, the buffer after the call, and the parse input, options and result.
  - The rounds alternate (above).

**Independent measurements**

- **Tests-first.** `c32e2e4` in a detached worktree: 20 failed, 1 passed (`fnv1a_known_vectors`, real in the stub by design). Each fails for its own reason:
  - the stub passes, so `!report.passed()` fails;
  - empty rows;
  - NaN accepted;
  - 0 lines;
  - table size and digest placeholders;
  - exit 0 where 1 was expected.

  This matches the builder's list.
- **Input digests.** Recomputed by my own Python, outside the repository (xorshift64 seed 12345, low 16 bits, FNV-1a 64 over little-endian bytes): `u16 0x5945dc3d9055b47e`, `u8 0xe307e5297c56ec56`, `f32 0x9e381200ab2ac812`. All equal the pins.
- **65-cubed text length.** Every entry of `f` lies in [0, 1], so each `Fixed(6)` line is 3 × 8 + 2 + 1 = 27 bytes. 65³ × 27 = 7,414,875, plus `LUT_3D_SIZE 65\n` (15 bytes; the Adobe writer adds no domain lines for the default domain) = 7,414,890. This equals the pin.
- **Host gate, Apple M4 Pro**, `BENCH_BASE=origin/main^` (`3bac000`, no `bench/`): PASS. Ratios 0.999 0.999 1.002 1.000 1.006 1.002 1.004.
- **Other host gate runs:**
  - failing-test run: 1.000 1.003 1.002 1.003 1.003 0.997 1.007;
  - self-test controls: 0.999 0.999 1.002 1.001 1.002 1.001 0.995, and 1.000 1.000 1.004 1.003 0.998 1.005 1.005.

  All are inside [0.95, 1.05], so no rerun was needed.
- **Host self-test, the two bench cases** (trimmed copy, 96 s): both PASS.
  - `bench-slowdown` violation: 0.500 to 0.560 on the six apply paths, `parse_65` 0.990 PASS.
  - `bench-bit-moved`: only the two `u16` paths fail, as "output changed".
- **CI logs read** (each with `gh api --allow-escape-sequences .../jobs/<id>/logs`):
  - Run 48753528490 (`0535c0a`):
    - x86_64 149875233529, `AMD EPYC 7763 64-Core Processor`: 1.003 0.997 1.000 1.000 1.000 0.998 1.016;
    - aarch64 149875233667, `Neoverse-N2`: 1.001 1.002 1.000 0.998 1.002 0.999 0.999;
    - self-test 149875233570: 38 passed, `PASS bench-slowdown` (controls 0.987 to 1.004; violation 0.513 to 0.576, `parse_65` 1.032 PASS) and `PASS bench-bit-moved` (controls 0.991 to 1.004).
  - Run 48746718004: x86_64 149852169089, `Intel(R) Xeon(R) 6975P-C`; aarch64 149852169186, Neoverse-N2. These match `docs/benchmarks.md` to the digit.
  - Run 48761981783: x86_64 149904058256, `AMD EPYC 9V45 96-Core Processor`: 1.039 1.000 1.000 0.969 1.015 1.037 0.994. aarch64 149904058202: 1.003 to 1.032.
  - Main push run 48836373603 on `71cf0da`, base `github.event.before` = `3bac000`, correct:
    - x86_64 150164254497, `INTEL(R) XEON(R) PLATINUM 8573C`: 0.995 to 1.001;
    - aarch64 150164254341: 0.965 to 1.028.

  The widest identical-code ratios in CI are 0.965 and 1.039, still inside [0.95, 1.05]. That is about 2.5 times the noise below the 0.90 threshold. Every `bench` job took about 1 minute. Run 48753528490 uploaded `bench-results-x86_64` and `bench-results-aarch64`.
- **Docs-only skip.** Run 48761981783 is not a docs-only run. Its `changes` job printed `slow=true`, because a `pull_request` run diffs the whole PR, and both `bench` jobs ran. No docs-only PR has run since the job was added. The skip is checked by reading only: the `bench` job has the same `if:` as `fuzz`, and `fuzz` and the self-test were skipped in docs-only run 48750079821. `bench/` is outside the docs-only path list, so a bench change runs the slow jobs.
- **Docs grep.**
  - No changed claim is stale except item 2.
  - `throughput-target` is updated and still `open`. Its first, dated note ("prefer a relative gate against a recorded baseline", 2026-12-02) is history, superseded by the 2026-12-11 note, and can stay.
  - DEC-010 (read-only) still says the noise-resistant gate is "unmeasured" as the reason for confidence 0.7. That is for the ship prompt, with the user's approval.
- **Also checked:**
  - `git diff 71cf0da^1 71cf0da -- src/ tests/ fuzz/ decisions/ docs/brief/ Cargo.toml Cargo.lock` is empty.
  - The root `[dependencies]` is empty and the root has no `[workspace]`.
  - `cargo package --list --allow-dirty` lists no `bench/` file.
  - `just validate`, `just decisions-index --check`, `cargo test --locked` (20 suites ok) and `just gates` all pass. So do the bench crate's `cargo test --locked --release` (22 passed), fmt and clippy `-D warnings`.

### Cost self-report

- **Tokens (total):** 14,737,306 (floor). Summed from this subagent's transcript before the final commit (each message id once, largest output); the last few messages are not included.
- **Estimated USD:** null (no rate card used in this session).
- **Duration (minutes):** about 75.
- **Source of the number:** transcript, per `docs/cost-tracking.md`.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The builder's deviations are judged above.
- **Follow-up work identified:**
  - the fix PR for items 1 and 2, with item 3 done at ship;
  - SPEC-024 should record the runner CPU beside every x86_64 figure.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff calls run 48761981783 docs-only, but a `pull_request` run diffs the whole PR, so its `bench` jobs ran. It also does not say that `ubuntu-latest` changes CPU between runs.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Read the CPU model line in every CI log first: the runner variation changed how I read the docs.

4. **Which kind of context problem was the worst one above?** — fidelity
