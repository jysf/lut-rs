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

# Show every gate red against a deliberate violation (REQUIRE_ALL=1 fails on a skip)
gates-selftest:
    ./ci/gates-selftest.sh

# Build the pinned oracle container and run its self-test inside it (SPEC-004, DEC-009).
# ORACLE_HOST=1 runs on the host's own ffmpeg and OCIO for development only.
oracle-selftest:
    ./oracle/run.sh selftest

# Licence, ban and source policy over the dependency graph (cargo-deny)
deny:
    ./ci/gates.sh deny
