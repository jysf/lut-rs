# Toolchain Brief

> **Per-repo toolchain facts a cold build sub-agent needs.** A fresh
> build/verify sub-agent re-imports its model's generic tool-priors and burns
> loops rediscovering this repo's specifics (a lint plugin that isn't installed,
> a test helper that is, which files run under Node). This is the one place the
> template *can't* fill in — these are per-repo truths. **Fill it in once, keep
> it short and current, and inject it into every build prompt** (see
> `guidance/cycles/build.md`). If a fact here goes stale, a sub-agent will trust it and
> waste the loop anyway — so prune aggressively.
>
> **REPLACE every `[REPLACE: …]` below.** Delete rows that don't apply; add ones
> that do. Keep it to facts that are non-obvious from reading `package.json` /
> `pyproject.toml` alone.

## Package manager

Cargo. Rust edition 2024, MSRV 1.90 (`rust-version = "1.90"`); CI also builds on stable. The
crate has **no runtime dependencies**: do not add one. Dev-dependencies need their own DEC
(constraint `no-new-top-level-deps-without-decision`). `just` wraps the commands below.

## Test framework + assertion library

The built-in test harness with `assert_eq!`/`assert!`. Unit tests sit beside the code; integration
tests are in `tests/`; the corpus is `tests/corpus/`. Full suite: `cargo test`. One test:
`cargo test <name>`. Oracle comparisons run natively from checksummed inputs (`oracle/run.sh`, cached outside the repository, no Docker) or in the pinned container (`ORACLE_MODE=container`), never from `cargo test`.

## Lint / format quirks

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`. Library code denies
`unwrap_used`, `expect_used`, `indexing_slicing`, `panic` and `arithmetic_side_effects`;
tests may `#[allow]` them with a reason. `#![forbid(unsafe_code)]` is crate-wide.

## Runtime globals / environments

Library code is `#![no_std]` with `extern crate alloc`: use `alloc::{vec::Vec, string::String, boxed::Box}`,
not `std::`. Only the optional `std` feature may use `std`. Tests and the fuzz, bench and oracle
tooling may use `std`.

## Installed test/dev utilities (don't re-add)

None yet. Each dev-dependency is added by the spec that first needs it, with a DEC. The `deny` gate checks its licences (SPEC-029).

## Fuzzing (SPEC-010, DEC-010, DEC-014)

- **Where.** `fuzz/` is a separate, unpublished crate (`lut-rs-fuzz`) with one dependency,
  `libfuzzer-sys = "=0.4.13"`, and a committed `fuzz/Cargo.lock`. It is not part of the main
  crate's dependency tree, `cargo deny` does not see it, and DEC-014 records its licences.
- **Toolchain.** `nightly-2026-07-11` (`rustup toolchain install nightly-2026-07-11 --profile
  minimal`) and `cargo install cargo-fuzz --version 0.13.2 --locked`. The gate checks the
  version. `FUZZ_TOOLCHAIN` overrides the toolchain.
- **Targets.** `parse` (raw bytes) and `parse_structured` (the hand-written generator in
  `fuzz/src/generate.rs`), both running `fuzz/src/check.rs` (properties P1 to P6). `check.rs`
  and `generate.rs` are also compiled into `tests/properties.rs` and `tests/security.rs`, so
  they must stay stable-std Rust with no crate attributes and no environment reads.
- **The write target (SPEC-011).** `parse_write_parse` (`fuzz/fuzz_targets/parse_write_parse.rs`) is
  the third target, run by the same gate with the same flags and corpus order. Its first input
  byte picks the route: even parses a `generate` file and writes it, odd takes a cube from
  `generate_cube`. `check_write` (W1 to W4) and `explain_refusal` (the spec's refusal table as a
  pure function, the oracle for W2) are in `check.rs`. `LUT_RS_FUZZ_FAULT=write` makes the target
  change one byte of the written text, so the gate self-test case `fuzz-write` must go red.
- **The ceiling is written once.** `ci/gates.sh` defines `FUZZ_MALLOC_LIMIT_MB=2` and uses it for
  every target's `-malloc_limit_mb` and, times 1,048,576, as `LUT_RS_SINGLE_ALLOC_LIMIT` (bytes)
  for `memory_bound` (unless the caller already set it, as the `fuzz-single-alloc` red case does).
  `memory_bound` has no default: unset or not a positive integer, it exits 2 before measuring
  (the `fuzz-ceiling-unset` case shows it).
- **Flags.** `-max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048`, seeded from
  `tests/corpus/tier1`, with `fuzz/corpus/<target>` as the first corpus directory (libFuzzer
  writes new inputs to the first one, so it is never the tier-1 directory). cargo-fuzz builds with
  AddressSanitizer, debug assertions and overflow checks.
- **Run it.** `just fuzz` is `./ci/gates.sh fuzz`: 600 seconds per target by default, then the
  `memory_bound` bin, then a check that `fuzz/Cargo.lock` did not change. `FUZZ_SECONDS=60 just
  fuzz` is the local smoke run. The gate is not part of `all` (`just gates`); the `fuzz` CI job
  runs it. `memory_bound` also checks that no single allocation within `-max_len` reaches the 2 MiB `-malloc_limit_mb` (the worst case is 1.5 MiB, the `extra` list). The gate self-test shows it red three ways (`LUT_RS_FUZZ_FAULT=panic`,
  `LUT_RS_FUZZ_FAULT=alloc`, `LUT_RS_MEMORY_RATIO=1`).
- **The 24-hour run (SPEC-025, DEC-010).** `.github/workflows/fuzz-long.yml` (manual, or a push to a
  `fuzz-long/**` branch with 60-second chunks) runs each target in five chained jobs of 17,280 s: a
  hosted job is cancelled after 6 hours, setup included, so four 6-hour chunks cannot fit. A chunk is
  `FUZZ_TARGETS=<target> FUZZ_SECONDS=<s> FUZZ_CHUNK=<k> FUZZ_STATS=<file> ./ci/gates.sh fuzz`; with
  `FUZZ_STATS` the gate also writes one `key=value` record per target (libFuzzer's own `INFO:`, `Done`
  and `stat::` lines, parsed with `awk`, which splits on tabs and spaces alike on BSD and GNU), and
  without it the gate is unchanged. The corpus travels between chunks as an artifact. `./ci/gates.sh
  fuzz-summary` (`FUZZ_STATS_DIR`, `FUZZ_CHUNKS`, `FUZZ_REQUIRED_SECONDS`; not part of `all`) prints one line
  per target and fails on a crash, a missing chunk, a broken chain or too few seconds; the self-test
  cases `fuzz-long-crash`, `fuzz-long-chain-broken`, `fuzz-long-missing-chunk` and `fuzz-long-short`
  show each red with real 10-second chunks. `docs/fuzzing.md` has the reading guide and, once the full run
  is done, its evidence. `actions/download-artifact` is pinned to v8.0.2 (the pair of upload-artifact v7).
- **The only `unsafe`.** The counting allocator in `fuzz/src/bin/memory_bound.rs`. The library
  stays `#![forbid(unsafe_code)]`.

## Benchmarks (SPEC-023, DEC-010)

- **Where.** `bench/` is a separate, unpublished crate (`lut-rs-bench`) with `lut-rs` as its only
  dependency, a committed `bench/Cargo.lock` and `unsafe_code = "forbid"`. `just bench` runs the
  workload once; `docs/benchmarks.md` has the workload, the gate rule and the recorded numbers.
- **The gate.** `BENCH_BASE=<commit> ./ci/gates.sh bench` (not part of `all`) builds that commit and
  the working tree, runs them interleaved for 5 rounds and fails on a path more than 10% slower or any
  moved output bit. `parse_65`'s speed is report-only (`REPORT_ONLY`, DEC-010 as amended 2026-12-17):
  it prints `PASS slower (report-only)` instead of failing; its output is still gated. The threshold (0.90) is in `bench/src/compare.rs`, the round count in `ci/gates.sh`.
  Its self-test cases are `bench-slowdown`, `bench-bit-moved` and `bench-check-fails` (host and CI,
  no network). A failed fmt, clippy or unit-test check of the bench crate does not stop the gate: the
  comparison still runs and prints, then the gate fails.
- **Runner CPUs.** `ubuntu-latest` draws different x86_64 CPUs from run to run (14 to 24 MP/s for
  the same code). Compare absolute figures only on the same CPU model, which each `bench` job logs.
- **Moving an output on purpose.** The unit tests in `bench/src/workload.rs` pin the input and output
  digests; an apply change that moves a bit (DEC-006 forbids one) fails them and the gate.

## The writer and its tool check (SPEC-011)

- `src/write.rs` is on the `numeric-contract-operations` path list: format with `core::fmt`
  (`{}` for `RoundTrip`, `{:.n$}` for `Fixed`), compare with `to_bits` and `abs`, and do no other
  float arithmetic. It reuses the reader's `MAX_MAGNITUDE`, `is_padding`, line scanner,
  `classify_keyword` and `is_number_word`: do not copy a rule from the reader.
- `tests/write.rs` holds the pinned bytes, digits, every refusal and the order rules. The golden
  file `tests/corpus/written/random9_roundtrip.cube` is embedded with `include_bytes!` (wasmtime
  reads no files); regenerate it only with `LUT_RS_BLESS=1 cargo test --test write
  golden_bytes_match`, read it by eye, then rebuild. An empty file is a failure, not a bless.
- `just write-exhaustive` (release, all cores, about a minute on 10 cores) writes and reads back
  every finite `f32` up to `1e37` in magnitude: 4,192,304,006 values. It is `#[ignore]`d in
  `cargo test`; `roundtrip_digits_sample` runs every 65,521st pattern there.
- `just u8-exhaustive` (SPEC-034; release, all cores, about 17 s on 12 cores) runs `tests/apply_u8_exhaustive.rs`:
  `apply_u8` against `apply_f32` plus the quantiser on all 2^24 RGB inputs for the 58 accepted corpus
  tables, both interpolations, three strength cases (348 cases), ending in `U8_EXHAUSTIVE tables=58
  cases=348 pixels=5838471168 mismatches=0`. It is ignored in debug; `ci/gates.sh test` runs it in release.
- `just u16-corpus` (SPEC-035; release, all cores, about 2 s on 14 cores) runs `tests/apply_u16_corpus.rs`:
  `apply_u16` on 1,114,112 pixels (65,536 on which every channel takes every value, then 2^20 seeded
  random ones) against `apply_f32` plus the quantiser for the 58 accepted corpus tables, both
  interpolations, five strength cases (580 cases), ending in `U16_CORPUS tables=58 cases=580
  pixels=646184960 mismatches=0`. Its companion, the unit test `fast_u16::tests::corpus_tables_equal_the_general_steps`
  (release only, `cargo test --release --lib fast_u16`, about 0.1 s), checks every table entry on all 65,536
  values of each channel and ends in `U16_TABLES tables=58 entries=23789568 mismatches=0`. Both are ignored
  in debug; `ci/gates.sh test` runs them in release.
- `just write-oracle` (`tests/write_oracle.sh`, native oracle mode by default) writes the 13 files
  of `tests/write_oracle.tsv` with `examples/write_samples.rs` and checks that OpenColorIO and
  ffmpeg load or reject each as expected, quoting the tool's message for every reject.
  `--selftest` shows the control (exit 0), `WRITE_ORACLE_FAULT=truncate` (exit 1) and a missing
  tool (exit 2). A tool that cannot be run is exit 2, never a reject. Not in CI.
- Measured, so do not re-derive: both tools reject any unknown keyword line; OCIO rejects a Resolve
  1D file with `TITLE`, ffmpeg loads it; ffmpeg's `lut3d` rejects every Resolve 3D file, so a
  caller who wants ffmpeg writes Adobe.
- Measured (SPEC-027, ffmpeg 9.0.2): decoding an 8-bit `tv` (or untagged) `yuv420p` source to
  `rgb48le` expands the range, black (Y 16) to 0 and white (Y 235) to 65021, not 65535 (65283
  with `scale=flags=accurate_rnd+full_chroma_int`); untagged sources use BT.601. An oracle that
  decodes `tv` sources must expect these codes. `examples/raw_video.rs` and `docs/video.md`.

## Known gotchas

- `f32::floor`, `round`, `trunc` and `mul_add` do not exist in `core`; use the cast-based idioms from DEC-006.
- `str::parse::<f32>` accepts `nan`, `inf`, `+`, `5.` and `007`; use the crate's own number grammar (DEC-005).
- `cargo deny` (0.19.9) does not check *dev*-dependency licences on its own (answered in `guidance/questions.yaml`, details in `deny.toml`). The `deny` gate checks them through a copy of the tree with the dev-dependency tables promoted to build-dependency tables (SPEC-029), so a dev-dependency needs no hand review of its licences. The gate refuses, and fails, when the manifest already has build-dependencies.
- On the author's machine Homebrew `rustc` precedes the rustup proxies in `PATH`, so `cargo +1.90.0` fails and `rustup run` can pick the wrong compiler; put `~/.cargo/bin` (or the toolchain's own `bin`) first. `rust-toolchain.toml` and the gate script handle this in CI; locally put the toolchain's own `bin` first (e.g. `PATH=$HOME/.rustup/toolchains/stable-<host>/bin:$PATH`). `ci/gates.sh msrv` finds 1.90.0 itself with `rustup which`.
- The gates are `ci/gates.sh <gate>`; `just gates-selftest` shows each red (`REQUIRE_ALL=1` fails on a skip). `wasm-test` runs the test binaries on `wasm32-wasip1` under `wasmtime`; a failed assert there aborts the module rather than printing a normal test failure.
- Check size limits before allocating, and use checked arithmetic for `size^3 * 3`.
- The agents' shell sandbox rejects any command line containing the word `eval` (so the `eval` fuzz target and the `eval_*` tests), and one that both exports `PATH` and runs `git`. Put such commands in a script file and run that.
