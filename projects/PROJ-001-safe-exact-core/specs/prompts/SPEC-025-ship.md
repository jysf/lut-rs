Cycle: ship. Verify round 1 (HANDOFF-069) APPROVED SPEC-025 at commit 86ed709 (the merge of PR https://github.com/jysf/lut-rs/pull/129; tests first at `7c179a6`, implementation `faa9472`, disclosed test edit and handback `6e21462`, cost `3531a7e`). The full run's evidence in `docs/fuzzing.md` was checked at `30e1c74` on `verify/spec-025`. PR 129 is already merged, so there is nothing to merge for the code. SPEC-025 adds:
- `ci/gates.sh fuzz` with an optional `FUZZ_STATS` record per target (`FUZZ_CHUNK`), written even when the target crashes; without `FUZZ_STATS` the gate is unchanged;
- `ci/gates.sh fuzz-summary` (`FUZZ_STATS_DIR`, `FUZZ_CHUNKS`, `FUZZ_REQUIRED_SECONDS`, `FUZZ_TARGETS`; not part of `all`), one line per target, red on a crash, a missing chunk, a broken chain, too few seconds, a duplicate or a malformed record;
- four self-test cases with real 10-second chunks: `fuzz-long-crash`, `fuzz-long-chain-broken`, `fuzz-long-missing-chunk`, `fuzz-long-short`;
- `.github/workflows/fuzz-long.yml`: five chained jobs of 17,280 s per target, the corpus carried as an artifact, and a `summary` job;
- `docs/fuzzing.md` (new) and `guidance/toolchain-brief.md`.

No change under `src/`, `tests/`, `fuzz/`, `decisions/` or `.github/workflows/ci.yml`.

**The evidence.** `docs/fuzzing.md`, section "The run that serves as v0.1 evidence", holds the v0.1 evidence that SPEC-026 cites: run 49021168841, dispatched on `main` at `5bf01be` with `chunk_seconds=17280`, every target `clean, 86405 s in 5 chunks`. The verifier read the summary job's log, and its five lines match the doc exactly. GitHub drops the logs after 90 days, so the doc's lines are the lasting record.

**What the verifier found:**
- **Deviations:** all five harmless or a fair reading. `result=crash` with a separate `crash_file=` line is a fair reading. The `fuzz-long-short` edit after tests-first tightens the oracle (it reads libFuzzer's `Done` line) and loosens nothing. Chunk jobs 2 to 5 differ only in the chunk number and `needs`. The extra failing step in `summary` is a strengthening. `actions/download-artifact@9000827…` is tag v8.0.2.
- **Mutants: 15 run, 12 killed by the self-test.** The 3 survivors are accepted residue, because none can let a crash, a broken chain, a missing chunk or too few seconds pass as clean through the shipped code and workflow:
  - seconds summed across targets: the self-test uses one target. The verifier's reading and a two-target probe show the real summary keys everything by target;
  - a later record overwriting a crash: the workflow never runs a chunk after a crash, as trial 48951345130 shows;
  - a stats write failure ignored: no record means the summary reports MISSING.
- **Independent checks.**
  - Each new case is red at `7c179a6` ("FUZZ_STATS wrote no record").
  - On the host, 18 `fuzz-*` cases passed.
  - The `parse` chain in the full run is 0→1608→12683→17399→19947→21501, with runs summing to 1,349,995,144.
  - Each chunk ran the gate's flags and the memory bound.
  - In the crash trial, `parse_structured` was named, its artifact uploaded, and the other four targets were clean.
  - Without `FUZZ_STATS`, the gate prints the same at `68502ff` and `86ed709`.
  - `just gates`, `just validate` and `just decisions-index --check` pass.

**Wording to update (text only, at ship):**
- `README.md` line 44 still says "Planned for v0.1: a 24-hour fuzz run". Move it to "Done" and point at `docs/fuzzing.md`.
- STAGE-004 says "chained 6-hour jobs" (line 74). It should say five chained jobs of 17,280 s, with a pointer to `docs/fuzzing.md`. The target list there also omits `parse_structured`. Mark SPEC-025 shipped in the backlog.
- SPEC-026 should cite `docs/fuzzing.md`, not the run's logs, because the logs expire.

**Signals to record in `guidance/signals.yaml` (candidates):**
- `hosted-job-6h-cap-includes-setup`:
  - a GitHub-hosted job's 6-hour limit counts checkout, toolchain, `cargo install` and the build;
  - measured: each 17,280 s chunk job took 4 h 49 m to 4 h 50 m, about 2 minutes of setup plus the memory bound;
  - that leaves about 40 minutes under `timeout-minutes: 330`, and about 70 minutes under the 360-minute cap;
  - `docs/fuzzing.md` says "about an hour of headroom", which is true against the cap.
- A single-target self-test cannot kill a cross-target mutant: when a judge is keyed by target, add a two-target check or rely on reading, and say which.

**Cost.** The orchestrator re-sums the transcripts. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Append the "## Reflection" block to the spec, drafted from HANDOFF-068's and HANDOFF-069's handbacks. Question 5 takes two lines: a plain one, then a `Technical:` one.
  - **Plain line:** before, the release had no proof that the fuzzers had run for a day without finding a problem. Now a hand-started workflow runs every fuzzer for 24 hours and prints one line per fuzzer, and the first run was clean.
  - **`Technical:` line:** five targets, each run as 5 chained chunks of 17,280 s on ubuntu-latest, with the corpus carried as artifacts. Run 49021168841 at `5bf01be` was clean at 86,405 s per target, with 0.34 to 1.35 billion runs and peak RSS 629 to 724 MB. The judge is `ci/gates.sh fuzz-summary`. Linux x86_64 only, with AddressSanitizer only.
  - **Worst defect caught:** `build` (a mutant showed the first `fuzz-long-short` let a writer store the requested seconds; the builder tightened it).
- Run `just advance-cycle SPEC-025 ship --verdict approved` and `just archive-spec SPEC-025`. `verify_rounds` should record one round: approved.
