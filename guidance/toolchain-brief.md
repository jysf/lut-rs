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
`cargo test <name>`. Oracle comparisons run in a pinned container in CI, never from `cargo test`.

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

## Known gotchas

- `f32::floor`, `round`, `trunc` and `mul_add` do not exist in `core`; use the cast-based idioms from DEC-006.
- `str::parse::<f32>` accepts `nan`, `inf`, `+`, `5.` and `007`; use the crate's own number grammar (DEC-005).
- `lut-cube` shows a `non-standard` licence on crates.io (its repo is MIT): `deny.toml` needs a `clarify` entry before it can be a dev-dependency.
- Check size limits before allocating, and use checked arithmetic for `size^3 * 3`.
