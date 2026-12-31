# Fuzzing

How lut-rs is fuzzed, how to run it, and where the evidence for each release is. The decisions behind it are
DEC-010 (what must run, and for how long) and DEC-014 (the toolchain, the targets' flags and
licences); `guidance/toolchain-brief.md` has the toolchain facts for a cold build.

## The targets

`fuzz/` is a separate, unpublished crate (cargo-fuzz, libFuzzer, AddressSanitizer). It has eight targets:

| Target | What it feeds the library |
|---|---|
| `parse` | raw bytes into the `.cube` parser |
| `parse_structured` | files from a hand-written generator into the parser |
| `parse_write_parse` | parse, write, parse again; the written text and the second parse must agree |
| `eval` | a parsed LUT evaluated at generated points |
| `apply` | a parsed LUT, or a built 1D, 3D or shaped table, applied to generated pixels and checked against a reference path; some inputs also run a tiled mode (262,144 pixels, to reach the `u16` table path) or a strided mode (padded rows) |
| `resample` | a built 3D table (size 2 to 5) resampled to a size the target picks from 0, 1, 257 or 2 to 17; every entry must be `eval` at its node, errors exact, the own size a copy (SPEC-031) |
| `compose` | two built cubes (each a 1D, 3D or shaped body), composed to a size the target picks from 0, 1, 257 or 2 to 17; every entry must be sequential evaluation at its node, errors exact (SPEC-032) |
| `lut_from_hald` | a level (0 to 17, 255, 256 or 65535), a pixel count (exact `level^6` up to level 7, one fewer or more, 0, or 0 to 4,096) and little-endian `f32` pixel values; errors must be exact, and on `Ok` every entry must be its pixel's bits. Levels 8 to 16 appear with wrong counts only, under `-malloc_limit_mb=2`, so an implementation that allocates before the count check crashes (SPEC-033) |

Every target runs with the same flags: `-max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048`, new
inputs written to `fuzz/corpus/<target>` (git-ignored) and `tests/corpus/tier1` as read-only seeds.
A separate `memory_bound` binary then checks the memory bound, and the gate checks that
`fuzz/Cargo.lock` and the tier-1 corpus did not change. Toolchain: `nightly-2026-07-11` and cargo-fuzz
0.13.2, both pinned.

## The 10-minute gate

`./ci/gates.sh fuzz` (or `just fuzz`) runs every target for `FUZZ_SECONDS` (default 600), then the
memory bound and the two checks. `FUZZ_TARGETS` narrows it to some targets. The `fuzz` job in
`.github/workflows/ci.yml` runs it on every change to code, tests, fuzz targets, scripts or CI.

The default list is the first five targets. Five at 10 minutes each fill that job's 60 minutes, so the
derived-table targets (`resample`, `compose` and `lut_from_hald`) have a second job, `fuzz-derived` (`gate fuzz (derived tables, 10 minutes each, then
the memory bound)`), a copy of the first that runs `FUZZ_TARGETS='resample compose lut_from_hald' ./ci/gates.sh fuzz` and uploads
`fuzz-artifacts-derived` on a failure. The `fuzz` job's name is a required check of the `main` ruleset; this one's is to be added to the required checks.
The 24-hour run covers all eight targets.

## The 24-hour run

DEC-010 requires every target to run clean for 24 hours before release. A hosted job is cancelled
after 6 hours, setup included, so the run is the `fuzz-long` workflow
(`.github/workflows/fuzz-long.yml`): **five chained jobs of 17,280 s (4.8 hours) per target**, 86,400 s
of fuzzing in all. In the v0.1 and v0.2 runs each chunk job took 4 h 49 m to 4 h 55 m, setup and the
memory bound included: at least 34 minutes inside the jobs' 330-minute timeout and at least 64 inside
GitHub's 6-hour limit. Each chunk is the gate above on one
target with a longer time, so it has the same flags, the same memory bound and the same checks.

- **The corpus is carried.** A chunk uploads `fuzz/corpus/<target>` as the artifact
  `corpus-<target>-<chunk>`, and the next chunk downloads it before fuzzing. Nothing minimises or
  merges the corpus in between.
- **A crash stops that target's chain.** The chunk fails, uploads `fuzz/artifacts/` as
  `crash-<target>-<chunk>`, and the later chunks of that target do not fuzz (they write no record). The
  other targets carry on.
- **Stats.** Every chunk writes one record, `fuzz-stats/<target>-<chunk>.stats`, uploaded as the
  artifact `stats-<target>-<chunk>`. It is `key=value` lines: `target`, `chunk`, `requested_seconds`,
  `fuzzed_seconds` (what libFuzzer reports on its `Done` line, which can exceed the request),
  `runs`, `new_units`, `peak_rss_mb`, `corpus_start` (the files libFuzzer found in the target's corpus
  at the start), `corpus_end` (the files in it afterwards), `result` (`clean` or `crash`) and, for a
  crash, `crash_file`. A crashed chunk still writes its record. The gate writes it with
  `FUZZ_STATS=<file>` and `FUZZ_CHUNK=<n>`; without `FUZZ_STATS` the gate is the 10-minute gate.

### Running it

- **Full run:** Actions, `fuzz-long`, Run workflow, on `main`. The input `chunk_seconds` defaults to
  17280. From a terminal: `gh workflow run fuzz-long.yml --ref main`. It takes about 25 hours, because
  the five chunks of a target run one after another.
- **Trial run:** a push to a branch named `fuzz-long/<anything>` runs the same workflow with 60-second
  chunks (about 15 minutes in all). That shows the wiring (the artifacts between jobs, the matrix and the
  summary) without a 24-hour run. Never merge such a branch.

### Reading the summary

The last job, `summary`, reads every stats record and runs `./ci/gates.sh fuzz-summary`. It prints one
line per target to the job log and to the run's summary page, and it is red if any target fails:

```text
fuzz-summary: parse clean, 86412 s in 5 chunks, 412345678 runs, corpus 0 -> 23456 files, peak rss 812 MB
fuzz-summary: eval CRASH in chunk 3 (crash-<hash>)
fuzz-summary: apply MISSING chunk 4 of 5
fuzz-summary: apply CHAIN BROKEN: chunk 2 starts from 0 files, chunk 1 ended with 1155
fuzz-summary: parse_structured TOO FEW SECONDS: 86000 s fuzzed, 86400 s required
```

A target is clean when it has all five records, none crashed, each chunk started from the corpus the
one before ended with (`corpus_start` equal to the previous `corpus_end`), and the `fuzzed_seconds` add
up to at least `5 x chunk_seconds` (86,400 s by default). A crash is reported alone, because the chunks
after it did not run. The gate takes `FUZZ_STATS_DIR`, `FUZZ_CHUNKS` (default 5),
`FUZZ_REQUIRED_SECONDS` (default 86400) and `FUZZ_TARGETS`, so the same check runs locally on
downloaded records. It is not part of `just gates`. The chunk jobs' own logs hold libFuzzer's output;
a chunk job can also fail on the memory bound or the lock and corpus checks, and then the summary job
fails too.

### Where things are

- **Corpus:** the `corpus-<target>-<chunk>` artifacts (kept 7 days); locally `fuzz/corpus/<target>`.
- **Crashing inputs:** the `crash-<target>-<chunk>` artifacts (kept 30 days); locally `fuzz/artifacts/`.
  Reproduce one with `cargo +nightly-2026-07-11 fuzz run <target> <file>`.
- **Stats records:** the `stats-<target>-<chunk>` artifacts (kept 30 days).

### Showing it red

`ci/gates-selftest.sh` shows the summary red four ways, each next to a passing control and each with real
10-second chunks of the `parse` target, not hand-written records: `fuzz-long-crash` (a planted panic),
`fuzz-long-chain-broken` (the corpus emptied between two chunks), `fuzz-long-missing-chunk` and
`fuzz-long-short` (the required seconds one above the reported sum). The workflow's wiring is shown by
pushes to `fuzz-long/**` branches, one green and one with a planted panic in one target.

## The run that serves as v0.1 evidence

- **Run:** [49021168841](https://github.com/jysf/lut-rs/actions/runs/49021168841), `fuzz-long`, dispatched by hand on `main` with the default `chunk_seconds` (17280).
- **Commit:** `5bf01be` (main after SPEC-025's build merged; the only later change before it, #128, added spec documents and no code).
- **When:** 2026-12-12 20:16 UTC to 2026-12-13 20:24 UTC. All 25 chunk jobs and the summary passed.
- **Summary**, copied from the `summary` job:

```text
fuzz-summary: parse clean, 86405 s in 5 chunks, 1349995144 runs, corpus 0 -> 21501 files, peak rss 714 MB
fuzz-summary: parse_structured clean, 86405 s in 5 chunks, 761415609 runs, corpus 0 -> 3120 files, peak rss 629 MB
fuzz-summary: parse_write_parse clean, 86405 s in 5 chunks, 341761754 runs, corpus 0 -> 3302 files, peak rss 651 MB
fuzz-summary: eval clean, 86405 s in 5 chunks, 624506903 runs, corpus 0 -> 27144 files, peak rss 686 MB
fuzz-summary: apply clean, 86405 s in 5 chunks, 1227478164 runs, corpus 0 -> 29332 files, peak rss 724 MB
```

GitHub keeps a run's logs and artifacts for a limited time (90 days by default), so the lines above are the lasting record.

## The run that serves as v0.2 evidence

- **Run:** [52653359955](https://github.com/jysf/lut-rs/actions/runs/52653359955), `fuzz-long`, dispatched by hand on `main` with the default `chunk_seconds` (17280).
- **Commit:** `6620b27` (main; since this commit `src/` changed only in doc comments, and the fuzz targets not at all).
- **When:** 2026-12-30 01:18 UTC to 2026-12-31 01:33 UTC. All 40 chunk jobs and the summary passed.
- An earlier run found a symmetry bug in `compare`, which was fixed before this run.
- **`apply` did far fewer runs than in the v0.1 run:** 3,517,356 against 1,227,478,164, in the same time.
  The tiled mode added for the faster `u16` path applies a table to 262,144 pixels, and the fuzzer favours
  those inputs: measured on an Apple M4 Pro, they are 26% to 32% of runs and 97% of the time. The 24 hours
  are met, but they cover much less search for this target than in v0.1. The integer paths are also checked
  exhaustively in CI: every `u8` RGB input and every `u16` value, for all 58 corpus tables.
- **Summary**, copied from the `summary` job:

```text
fuzz-summary: parse clean, 86405 s in 5 chunks, 1247415450 runs, corpus 0 -> 21357 files, peak rss 739 MB
fuzz-summary: parse_structured clean, 86405 s in 5 chunks, 752006657 runs, corpus 0 -> 3409 files, peak rss 627 MB
fuzz-summary: parse_write_parse clean, 86405 s in 5 chunks, 196832712 runs, corpus 0 -> 3649 files, peak rss 651 MB
fuzz-summary: eval clean, 86405 s in 5 chunks, 642769638 runs, corpus 0 -> 24507 files, peak rss 632 MB
fuzz-summary: apply clean, 86405 s in 5 chunks, 3517356 runs, corpus 0 -> 7641 files, peak rss 445 MB
fuzz-summary: resample clean, 86405 s in 5 chunks, 147537476 runs, corpus 0 -> 186 files, peak rss 436 MB
fuzz-summary: compose clean, 86405 s in 5 chunks, 30283028 runs, corpus 0 -> 1500 files, peak rss 440 MB
fuzz-summary: lut_from_hald clean, 86405 s in 5 chunks, 185997699 runs, corpus 0 -> 162 files, peak rss 391 MB
```

GitHub keeps a run's logs and artifacts for a limited time (90 days by default), so the lines above are the lasting record.
