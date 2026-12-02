---
insight:
  id: DEC-002
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-sonnet-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: lut-rs

created_at: 2026-12-02
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "rust-toolchain.*"
  - ".github/workflows/**"
tags:
  - toolchain
  - msrv
  - semver
  - no-std
  - wasm
---

# DEC-002: Toolchain, versioning and portability: edition 2024, MSRV 1.90, semver, no_std + alloc, wasm32

## Decision

The crate uses Rust edition 2024 with `rust-version = "1.90"`, checked by a CI job that builds and tests on exactly that compiler. It is `#![no_std]` with `extern crate alloc`; an optional `std` feature adds only `io::Read`/`io::Write` helpers. `wasm32-unknown-unknown` is built and tested in CI. Releases use semver (`.repo-context.yaml` `spec.version.scheme: semver`), and raising the MSRV is a deliberate, changelogged decision.

## Context

The crate is a library whose version is a compatibility promise, so the template's default calver does not fit (`docs/versioning.md`). Embedding targets include browsers and constrained builds, which rules out depending on `std`. On `no_std`, `f32::floor`, `round`, `trunc` and `mul_add` are not available in `core` (verified: rustc 1.99.1 reports E0599 for each under `#![no_std]`), which shapes how the numeric contract is implemented (DEC-006).

## Alternatives Considered

- **calver (template default)**
  - Why rejected: consumers pin ranges against the API; semver is how Cargo expresses compatibility.
- **`std` by default, `no_std` as an opt-in feature**
  - Why rejected: the opt-out direction lets `std` creep into the core unnoticed; building the core as `no_std` always keeps it honest.
- **A newer MSRV or no MSRV promise**
  - Why rejected: 1.90 gives edition 2024 and the language features needed; a promise with a CI job is cheap to keep and costly to add later.
- **Chosen: edition 2024, MSRV 1.90, `no_std + alloc`, semver, wasm32 in CI**

## Consequences

- **Positive:** the same code runs on desktop, server and browser; consumers get a stable promise.
- **Negative:** float rounding and truncation are written with casts and comparisons instead of `floor`/`round`; format and parse code cannot use `std` helpers.
- **Neutral:** wasm32 test execution needs a runner (a dev tool, chosen in the skeleton spec); the `VERSION` file remains template provenance, not the crate version.

## Validation

The MSRV, `no_std` and wasm32 jobs are green and each has been shown red against a deliberate violation. Revisit the MSRV when a needed language or library feature lands in a newer compiler and the cost of raising it is accepted.

## References

- Related decisions: DEC-001, DEC-003, DEC-006
- External docs: `docs/versioning.md`; Rust RFC 3514 (float semantics)
