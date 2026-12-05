# Toolchain Brief

> **Per-repo toolchain facts a cold build sub-agent needs.** A fresh
> build/verify sub-agent re-imports its model's generic tool-priors and burns
> loops rediscovering this repo's specifics (a lint plugin that isn't installed,
> a test helper that is, which files run under Node). This is the one place the
> template *can't* fill in — these are per-repo truths. **Fill it in once, keep
> it short and current, and inject it into every build prompt** (see AGENTS.md
> §15 "During build"). If a fact here goes stale, a sub-agent will trust it and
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

None yet. Each dev-dependency is added by the spec that first needs it, with a DEC.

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
- **Flags.** `-max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048`, seeded from
  `tests/corpus/tier1`, with `fuzz/corpus/<target>` as the first corpus directory (libFuzzer
  writes new inputs to the first one, so it is never the tier-1 directory). cargo-fuzz builds with
  AddressSanitizer, debug assertions and overflow checks.
- **Run it.** `just fuzz` is `./ci/gates.sh fuzz`: 600 seconds per target by default, then the
  `memory_bound` bin, then a check that `fuzz/Cargo.lock` did not change. `FUZZ_SECONDS=60 just
  fuzz` is the local smoke run. The gate is not part of `all` (`just gates`); the `fuzz` CI job
  runs it. `memory_bound` also checks that no single allocation within `-max_len` reaches the 2 MiB `-malloc_limit_mb` (the worst case is 1.5 MiB, the `extra` list). The gate self-test shows it red three ways (`LUT_RS_FUZZ_FAULT=panic`,
  `LUT_RS_FUZZ_FAULT=alloc`, `LUT_RS_MEMORY_RATIO=1`).
- **The only `unsafe`.** The counting allocator in `fuzz/src/bin/memory_bound.rs`. The library
  stays `#![forbid(unsafe_code)]`.

## Known gotchas

- `f32::floor`, `round`, `trunc` and `mul_add` do not exist in `core`; use the cast-based idioms from DEC-006.
- `str::parse::<f32>` accepts `nan`, `inf`, `+`, `5.` and `007`; use the crate's own number grammar (DEC-005).
- `cargo deny` (0.19.9) does not check *dev*-dependency licences at all (answered in `guidance/questions.yaml`, details in `deny.toml`): the spec that adds the first dev-dependency must review its licences by hand or extend the `deny` gate.
- On the author's machine Homebrew `rustc` precedes the rustup proxies in `PATH`, so `cargo +1.90.0` fails and `rustup run` can pick the wrong compiler; put `~/.cargo/bin` (or the toolchain's own `bin`) first. `rust-toolchain.toml` and the gate script handle this in CI; locally put the toolchain's own `bin` first (e.g. `PATH=$HOME/.rustup/toolchains/stable-<host>/bin:$PATH`). `ci/gates.sh msrv` finds 1.90.0 itself with `rustup which`.
- The gates are `ci/gates.sh <gate>`; `just gates-selftest` shows each red (`REQUIRE_ALL=1` fails on a skip). `wasm-test` runs the test binaries on `wasm32-wasip1` under `wasmtime`; a failed assert there aborts the module rather than printing a normal test failure.
- Check size limits before allocating, and use checked arithmetic for `size^3 * 3`.
