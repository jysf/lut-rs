---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-025
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved         # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]         # every verify outcome, oldest first, appended by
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
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-010, DEC-011, DEC-012, DEC-014]
  constraints: [test-before-implementation, no-new-top-level-deps-without-decision, public-friendly-content, no-secrets-in-code]
  related_specs: [SPEC-016, SPEC-020, SPEC-023, SPEC-024, SPEC-026]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-024]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-004's <capability>". Optional; null is acceptable.
value_link: "The 24-hour clean run of every fuzz target that DEC-010 requires before release, as a repeatable workflow whose logs SPEC-026 cites; STAGE-004's release deliverable"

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
  tokens_estimate: 40000000
  sessions:
    - cycle: build
      handoff: HANDOFF-068
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 19689333
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-13
      notes: "tokens_total re-summed by the orchestrator from the builder transcript (108 messages, all claude-sonnet-5-5), replacing the builder's 450000 estimate; no cost.sessions entry written."
    - cycle: verify
      handoff: HANDOFF-069
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 12550541
      estimated_usd: null
      duration_minutes: 75
      recorded_at: 2026-12-13
      notes: "tokens_total re-summed by the orchestrator from the verifier transcript after its final report (91 messages, all claude-opus-5-5), replacing the verifier's floor of 11994219. Verdict APPROVED at 86ed709; docs evidence checked at 30e1c74."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-13
      notes: "orchestrator ship session, main-loop, not separately metered; the full 24-hour run (49021168841) was dispatched and read from the main loop and used hosted runner time, not tokens."
  totals:
    tokens_total: 32239874
    estimated_usd: null
    session_count: 3
shipped_at: 2026-12-13
---

# SPEC-025: 24-hour fuzz workflow: manually triggered, each target in five chained jobs carrying the corpus as an artifact, a summary line per target, shown red on a planted crash

## Context

DEC-010 requires a clean 24-hour run of every fuzz target before release, and DEC-014 says that run uses the same targets and flags as the 10-minute CI gate, with a longer time. STAGE-004 frames it as a manually triggered workflow of chained jobs that carry the corpus forward, with the logs as the evidence (user decision 2026-12-09). SPEC-026 (the v0.1 release) cites that evidence. The library's code is final for v0.1 after SPEC-024, so the run can happen now.

There are five targets: `parse`, `parse_structured`, `parse_write_parse`, `eval` and `apply`. `ci/gates.sh fuzz` runs them (FUZZ_TARGETS and FUZZ_SECONDS narrow and lengthen it), writing new inputs to `fuzz/corpus/<target>` (git-ignored) with the tier-1 corpus as read-only seeds, then runs the memory bound and checks that `fuzz/Cargo.lock` and the tier-1 corpus did not change.

**Why five jobs, not four.** A GitHub-hosted job is cancelled after 6 hours of execution, and that limit includes checkout, the toolchain, `cargo install cargo-fuzz` (about 2 minutes), the AddressSanitizer build and the memory bound. Four 6-hour fuzzing chunks cannot fit; five chunks of 17,280 s (4.8 hours) give 86,400 s of fuzzing per target with about an hour of headroom per job. The stage's intent (24 hours, chained jobs, corpus carried) is unchanged.

## Goal

Add a workflow, run by hand, that fuzzes every target for at least 24 hours in total as five chained jobs per target, carrying each target's corpus between jobs, and ends with one summary line per target that says clean or crashed, the seconds fuzzed and the corpus growth. Show its checks red on a planted crash, a broken chain, a missing chunk and too few seconds, each next to a passing control, then run it for the full 24 hours on main.

## Verified at design time

On the host (Apple M4 Pro), `FUZZ_TARGETS=parse FUZZ_SECONDS=20 ./ci/gates.sh fuzz` passed in 33 s and printed everything a chunk summary needs:

- `INFO:        0 files found in fuzz/corpus/parse` and `INFO:       70 files found in tests/corpus/tier1` (the carried corpus and the seeds, counted at start);
- `Done 469489 runs in 21 second(s)` (the seconds actually fuzzed, which can exceed the requested 20);
- `stat::number_of_executed_units: 469489`, `stat::new_units_added: 5241`, `stat::peak_rss_mb: 587`;
- `fuzz/corpus/parse` held 1,155 files afterwards.

The repository is public, so hosted-runner minutes are free; the full run is about 5 targets x 5 jobs x 5 hours.

## Inputs

- `ci/gates.sh` (`gate_fuzz`, `check_one_malloc_limit`), `ci/gates-selftest.sh` (the `fuzz-*` cases, `fresh_copy`, the control-and-violation pattern), `.github/workflows/ci.yml` (the `fuzz` job: the toolchain, cargo-fuzz and artifact steps, actions pinned by SHA).
- `fuzz/` (the five targets, `memory_bound`), DEC-010, DEC-012, DEC-014, `guidance/toolchain-brief.md`.

## Outputs

- **`ci/gates.sh`:**
  - `gate_fuzz` gains an optional `FUZZ_STATS=<file>`: when set, after each target it writes one record of `key=value` lines: `target`, `chunk` (from `FUZZ_CHUNK`, default 1), `requested_seconds`, `fuzzed_seconds` (from `Done N runs in S second(s)`), `runs`, `new_units`, `peak_rss_mb`, `corpus_start` (the `INFO:` count for `fuzz/corpus/<target>`), `corpus_end` (files in `fuzz/corpus/<target>` after the run), and `result` (`clean`, or `crash` with the first crash file name). A crash still fails the gate as today; the record is written before it returns. Without `FUZZ_STATS`, the gate's behaviour and output are unchanged.
  - A new gate, `ci/gates.sh fuzz-summary`, reads every stats record under `FUZZ_STATS_DIR` and `FUZZ_CHUNKS` (default 5) and `FUZZ_REQUIRED_SECONDS` (default 86400), and prints one line per target:
    `fuzz-summary: <target> clean, 86412 s in 5 chunks, 412345678 runs, corpus 0 -> 23456 files, peak rss 812 MB`
    or `fuzz-summary: <target> CRASH in chunk 3 (crash-<hash>)`. It fails if any target crashed, has a chunk missing, has a chunk whose `corpus_start` differs from the previous chunk's `corpus_end` (the chain broke), or fuzzed fewer than `FUZZ_REQUIRED_SECONDS` in total. Each failure names its target and cause. It is not part of `all`.
- **`.github/workflows/fuzz-long.yml`:**
  - Triggers: `workflow_dispatch` with one input, `chunk_seconds` (default `17280`), and `push` to branches matching `fuzz-long/**`, where the chunk is 60 s (so the wiring can be shown on GitHub before merge without a 24-hour run).
  - Five jobs, `chunk-1` to `chunk-5`, each a matrix over the five targets with `fail-fast: false`, `timeout-minutes: 330`, the same toolchain and cargo-fuzz steps as `ci.yml`'s `fuzz` job, and actions pinned by SHA. Chunk k > 1 needs chunk k-1, runs `if: ${{ !cancelled() }}`, downloads the target's corpus and stats artifacts from chunk k-1, and does not fuzz a target whose earlier chunk crashed or is missing (it writes no record, so the summary reports it).
  - Each chunk runs `FUZZ_TARGETS=<target> FUZZ_SECONDS=<chunk_seconds> FUZZ_CHUNK=<k> FUZZ_STATS=<file> ./ci/gates.sh fuzz`, then uploads the corpus and its stats record as artifacts named by target and chunk, and on failure the crashing inputs (`fuzz/artifacts/`).
  - A final `summary` job (needs all chunks, `if: ${{ always() }}`) downloads every stats record, runs `FUZZ_REQUIRED_SECONDS=<5 x chunk_seconds> ./ci/gates.sh fuzz-summary`, and writes its lines to the log and the job summary.
- **`ci/gates-selftest.sh`:** the red cases below.
- **Docs:** a new `docs/fuzzing.md` (the targets and flags, the 10-minute gate, the long workflow, how to dispatch it, how to read the summary, where the corpus and crash artifacts are, and the run that serves as v0.1 evidence, filled in after the full run); `guidance/toolchain-brief.md` (the new gate and workflow); `README.md` only if it names fuzzing evidence.
- **No change** to `src/`, `tests/`, `fuzz/` sources or `fuzz/Cargo.lock`, the flags in `gate_fuzz`, `ci.yml`'s jobs, or any decision.

## Behaviour

1. A chunk is the existing gate with one target and a longer time; the flags (`-max_len=65536`, `-malloc_limit_mb=$FUZZ_MALLOC_LIMIT_MB`, `-rss_limit_mb=2048`), the memory bound and the lock and tier-1 checks run in every chunk, exactly as in the 10-minute gate.
2. The corpus carried into chunk k is the corpus chunk k-1 ended with; nothing minimises or merges it between chunks.
3. `fuzzed_seconds` is what libFuzzer reports, not what was requested, so a run that stopped early is counted short.
4. The summary is the only judge of the 24 hours: one line per target, and a red job if any check fails.
5. A crash stops that target's chain and keeps the crashing input; the other targets carry on.

## Acceptance Criteria

- [ ] `ci/gates.sh fuzz` without `FUZZ_STATS` behaves and prints as before; the existing fuzz self-test cases pass unchanged.
- [ ] `ci/gates.sh fuzz-summary` prints one line per target and fails, naming target and cause, on each of: a crash, a missing chunk, a broken chain and too few seconds.
- [ ] Each of those four is shown red by a self-test case next to a passing control, end to end with real short fuzz runs, not hand-written stats files (see Failing Tests).
- [ ] The workflow is shown on GitHub before merge by two pushes to `fuzz-long/**` branches with 60-second chunks: one green, whose summary shows every target clean with each chunk's `corpus_start` equal to the previous `corpus_end`; one red, from a branch with a planted panic in one target, whose summary names that target's crash and whose other targets still finish clean. The planted branch is never merged.
- [ ] After merge, the workflow is dispatched on main with the default chunk (17,280 s): every target clean, at least 86,400 s each. The run id, each target's summary line and the commit go into `docs/fuzzing.md` in a follow-up PR (see Notes).
- [ ] CI is green, including the gates self-test with the new cases.

## Failing Tests

Written first, in `ci/gates-selftest.sh`, each a violation next to a control from the same fresh copy, with short real runs (for example 10 to 20 s per chunk, two or three chunks, one target), red against today's script because `FUZZ_STATS` and `fuzz-summary` do not exist yet:

- **`fuzz-long-crash`:** a planted panic in the `parse` target (reuse the existing panic variant). The chunk fails as today, its record says `result=crash`, and `fuzz-summary` fails with `parse CRASH in chunk 1`. Control: no plant, summary clean.
- **`fuzz-long-chain-broken`:** two chunks, with `fuzz/corpus/parse` emptied between them. `fuzz-summary` fails naming the chain. Control: the corpus carried.
- **`fuzz-long-missing-chunk`:** `FUZZ_CHUNKS=3` with only chunks 1 and 2 run. `fuzz-summary` fails naming chunk 3. Control: `FUZZ_CHUNKS=2`.
- **`fuzz-long-short`:** two chunks of S seconds with `FUZZ_REQUIRED_SECONDS` above their reported sum. `fuzz-summary` fails naming the seconds. Control: the requirement at the reported sum.

Each case checks its own cause in the output, so a case cannot pass because the summary failed for another reason. Only GitHub can show the workflow's wiring (artifacts between jobs, the matrix, the summary job); the two `fuzz-long/**` pushes show it.

## Nearest wrong behaviour

1. **Seconds:** the summary sums `requested_seconds` instead of `fuzzed_seconds`; counts a crashed chunk's seconds toward the total; or accepts the total of one target for another.
2. **Chain:** chunk k starts from an empty corpus (artifact not downloaded, or downloaded to the wrong path) and still passes; the corpus artifact of another target is used; `corpus_start` is read from the tier-1 `INFO:` line instead of the target's own.
3. **Missing chunk:** a target with four records passes because only the total seconds are checked; a missing stats file is skipped silently.
4. **Crash:** a crash record is overwritten by a later chunk's record; the summary prints `clean` for a target whose chunk 1 crashed and whose later chunks did not run.
5. **Gate unchanged:** with `FUZZ_STATS` unset the gate prints or fails differently; a stats write failure is ignored; the flags in a chunk differ from the 10-minute gate's.
6. **Workflow:** `fail-fast` left on, so one crash cancels the other targets; a chunk job without `if: !cancelled()` skips the whole next chunk; `timeout-minutes` above 360 or below the chunk plus setup; the summary job not run when a chunk failed.

Items 1 to 5 are killed by the self-test cases or by reading; item 6 by the two GitHub trials and by reading.

## Non-Goals

- Changing any fuzz target, the flags, the toolchain pins (DEC-014) or the 10-minute gate's time.
- Minimising, merging or committing the corpus; seeding the next release from it.
- Running on more than one platform, or with other sanitizers.
- Fixing a crash the 24-hour run finds: that is a STOP and a new spec.

## Notes for the Implementer

- Keep the gate the single definition (DEC-012): the workflow calls `ci/gates.sh`, it does not repeat the fuzz command or its flags.
- Stats parsing reads libFuzzer's own lines; parse with `awk` or `sed` that work on both BSD (host) and GNU (runner), and note the tab-versus-space difference (`grep-tab-bsd-vs-gnu`).
- Artifact names must be unique per target and chunk within a run. Pin `actions/download-artifact` by SHA like the other actions, and say which release the SHA is.
- The `eval` target's name trips the sandbox: put commands naming it in a script file.
- **STOP and report** if: the gate's behaviour without `FUZZ_STATS` changes; a chunk cannot fit in 330 minutes at 17,280 s; any target crashes in a trial or the full run (that is a library defect: report the input, do not fix it here); or the workflow cannot be shown on GitHub before merge.
- **The full 24-hour run** is dispatched on main after the build PR merges, by the orchestrator with the user's go-ahead, and its result goes into `docs/fuzzing.md` in the consolidate PR before verify. The verifier reads its logs.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-068) and the verify round (HANDOFF-069); edit if you disagree.*

1. **What would I do differently next time?**
   — Measure a hosted job's whole duration before choosing a chunk length: the stage's "four 6-hour jobs" could not fit, because GitHub's 6-hour limit counts checkout, the toolchain, `cargo install cargo-fuzz` and the build. Five 17,280 s chunks fitted with about 40 minutes to spare under the 330-minute timeout; the design's "about an hour" was measured against the cap, not the timeout, and was corrected at ship. Give a self-test a second target whenever the judge keys its figures by target: the one-target cases could not kill a mutant that sums seconds across targets, and only a probe and reading covered it. The spec came in at 32.24M against a 40M estimate, with one verify round, approved.

2. **Does any template, constraint, or decision need updating?**
   — No decision. Text corrected at ship: the README now lists the 24-hour run as done, STAGE-004's success criterion names all five targets and the five 17,280 s jobs and points at `docs/fuzzing.md`, the SPEC-026 row cites `docs/fuzzing.md` rather than logs that expire, and the headroom wording in `docs/fuzzing.md` and `fuzz-long.yml` gives the measured job time. **Signals** in `guidance/signals.yaml`:
   - New lesson `hosted-job-cap-includes-setup` (the 6-hour cap counts setup; chunk jobs took 4 h 49 m to 4 h 50 m), N=1.
   - New lesson `single-target-selftest-misses-cross-target` (a one-target self-test cannot kill a cross-target mutant), N=1.
   - `estimate-low-by-half` gains SPEC-025 evidence (40M estimated, 32.24M actual).

3. **Is there a follow-up spec I should write now before I forget?**
   — No. SPEC-026 (the v0.1 release) cites `docs/fuzzing.md`. A later release reruns `fuzz-long` on its own final commit; carrying the corpus between releases is out of scope (Non-Goals).

4. **Where was the worst defect caught?** — build

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, the release had no proof that the fuzzers had run for a day without finding a problem; now a hand-started workflow runs every fuzzer for 24 hours and prints one line per fuzzer, and the first run was clean.
     Technical: `.github/workflows/fuzz-long.yml` runs the five targets (`parse`, `parse_structured`, `parse_write_parse`, `eval`, `apply`) as five chained chunks of 17,280 s each on ubuntu-latest, each chunk being `ci/gates.sh fuzz` with the 10-minute gate's flags and memory bound, the corpus carried as an artifact; `ci/gates.sh fuzz-summary` judges the `FUZZ_STATS` records (red on a crash, a broken chain, a missing chunk or too few fuzzed seconds, each shown red by a self-test case); run 49021168841 at `5bf01be` was clean at 86,405 s per target, 0.34 to 1.35 billion runs, peak RSS 629 to 724 MB; Linux x86_64 with AddressSanitizer only.
