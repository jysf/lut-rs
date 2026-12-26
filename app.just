# app.just — YOUR project's commands (build, dev, test, deploy, …)
#
# This file is PROJECT-OWNED. The root `justfile` is template-managed and
# imports this one (`import? 'app.just'`), so:
#   - Put every app-specific recipe HERE, not in the root justfile. Template
#     updates then never conflict with your commands.
#   - Everything defined here is a normal `just` recipe: `just build`,
#     `just dev`, `just test`, etc. Run `just --list` to see them alongside
#     the template's workflow commands (`status`, `new-spec`, …).
#   - These should mirror the "Commands (exact)" block in AGENTS.md §6 — that
#     section documents them for humans; these make them runnable.
#
# Gate commands live in ci/gates.sh (one definition per CI gate, DEC-012); the
# recipes below call cargo directly or that script, never a copy of its commands.

# Fetch dependencies (there are none at runtime; this resolves the lockfile)
install:
    cargo fetch --locked

# A library has no dev server; run the tests instead
dev:
    @echo "lut-rs is a library and has no dev server. Run 'just test'."

# Build the library (release)
build:
    cargo build --locked --release

# Run the crate's test suite (distinct from `just template-selftest`)
test:
    cargo test --locked

# Format check and clippy with the deny-level panic lints
lint:
    ./ci/gates.sh fmt
    ./ci/gates.sh clippy

# Type check: no_std on bare metal, and wasm32 for the browser
typecheck:
    ./ci/gates.sh nostd
    ./ci/gates.sh wasm-build

# Run every CI gate (needs the toolchains, targets, cargo-deny and wasmtime)
gates:
    ./ci/gates.sh all

# Fuzz the `parse` targets, then the memory bound (needs the pinned nightly and cargo-fuzz,
# DEC-014). FUZZ_SECONDS sets the time per target (default 600; `FUZZ_SECONDS=60 just fuzz`).
fuzz:
    ./ci/gates.sh fuzz

# Run the benchmark workload once on the working tree and print one result line per path (SPEC-023).
# Not a gate: `BENCH_BASE=<commit> ./ci/gates.sh bench` is the same-job A/B comparison.
bench:
    cargo run --locked --release --manifest-path bench/Cargo.toml -- run

# Write the named AGENTS.md sections whole, in order, to target/agents-section-N-N.md and print that
# path: the read a build or verify session gets (SPEC-030). A file, not stdout, because a shell
# output filter can cut long output. `just agents-section 5 6 9 11 12 13`. No argument exits 2; an
# unknown section exits 1.
agents-section *SECTIONS:
    sh ci/agents-section.sh --write {{SECTIONS}}

# Show every gate red against a deliberate violation (REQUIRE_ALL=1 fails on a skip)
gates-selftest:
    ./ci/gates-selftest.sh

# Run the oracle self-test in the default (native) mode: ffmpeg built from the checksummed tarball and
# the hashed OpenColorIO wheel, cached outside the repository, no Docker (SPEC-006, DEC-009, DEC-013).
# ORACLE_HOST=1 runs on the host's own ffmpeg and OCIO for development only.
oracle-selftest:
    ./oracle/run.sh selftest

# Run the same self-test in the pinned container (needs Docker): the reference environment.
oracle-selftest-container:
    ORACLE_MODE=container ./oracle/run.sh selftest

# Show native oracle mode red against its faults (stub builds, one case needs the network).
oracle-native-selftest:
    sh oracle/native-selftest.sh

# Licence, ban and source policy over the dependency graph (cargo-deny)
deny:
    ./ci/gates.sh deny

# Do OpenColorIO and ffmpeg load or reject each written sample file as expected? (SPEC-011)
# Native oracle mode by default; add `--selftest` to see the fault and a missing tool shown red.
# Not part of CI, which does not run the oracle.
write-oracle *args:
    sh tests/write_oracle.sh {{args}}

# Write every finite f32 up to 1e37 in magnitude, read it back, compare bits (SPEC-011): about
# 4.19 billion values, release build, all cores. Not part of `cargo test` or CI.
write-exhaustive:
    cargo test --release --locked --test write roundtrip_digits_every_f32 -- --ignored --nocapture

# Every u8 RGB input for every accepted corpus table, apply_u8 against apply_f32 and the
# quantiser (SPEC-034): 348 cases, release build, all cores. Also run by `ci/gates.sh test`.
u8-exhaustive:
    cargo test --release --locked --test apply_u8_exhaustive -- --nocapture

# `apply_u16` on 1,114,112 pixels for every accepted corpus table (SPEC-035): 580 cases, release
# build, all cores. Also run by `ci/gates.sh test`.
u16-corpus:
    cargo test --release --locked --test apply_u16_corpus -- --nocapture
