---
insight:
  id: DEC-010
  type: decision
  confidence: 0.7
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
  - "fuzz/**"
  - "benches/**"
tags:
  - fuzzing
  - benchmarks
  - wasm
  - ci
---

# DEC-010: Verification budgets: fuzzing, benchmarks and wasm32 bit-identity evidence

## Decision

Fuzz targets (cargo-fuzz, in a separate `fuzz/` crate so the main crate's dependency list stays empty) ship with the spec that adds the code they exercise: `parse`, parse then write then parse, `eval`, `apply_*` and, in v0.2, `resample`, `compose` and `lut_from_hald`. CI runs each target for 10 minutes on every change to code, tests, fuzz targets, scripts or CI, and on every push to main; a pull request that changes only docs or project files (`docs/`, `projects/`, `decisions/`, `guidance/`, `feedback/`, `reports/`, and top-level markdown and metadata files; the list is in `ci/slow-gates-needed.sh`) skips it, because nothing the targets run has changed (amended 2026-12-08). A 24-hour run must be clean before release. Benchmarks are part of v0.1 and run in CI against stated targets (at least 50 megapixels/s for tetrahedral `u16` RGB on one core of a recent x86-64 desktop; aarch64, `f32` and 65-cubed parse are reported first and targeted after a first measurement). A regression gate uses a relative comparison against a baseline: the base commit, built and run interleaved with the change in the same CI job on the same runner, because hosted runners differ in hardware between runs; measured numbers are recorded for reporting, not as the gate's reference (amended 2026-12-11). wasm32 bit-identity is tested in CI from v0.1 and any mismatch is a bug.

## Context

The brief commits to fuzzing, throughput targets and cross-platform bit-identity, but the 50 megapixels/s figure has no measurement behind it yet, and timing on shared CI runners is noisy.

## Alternatives Considered

- **Fuzz only the parser**
  - Why rejected: `eval` and `apply_*` take untrusted floats and buffers too.
- **Absolute-time benchmark gate**
  - Why rejected: noisy on shared runners; relative gating against a baseline is more stable.
- **Stored baseline numbers as the gate's reference** (considered 2026-12-11, SPEC-023 design)
  - Why rejected: on a loaded host, absolute runs of the same code swung 10% to 65%, and hosted runners change hardware between runs; separately built binaries of identical apply code, run interleaved, agreed within 0.6%. User decision 2026-12-11.
- **Chosen: per-spec fuzz targets, relative benchmark gate (same-job A/B against the base commit)**

## Consequences

- **Positive:** every public entry point that takes untrusted input has a fuzz target from the spec that adds it.
- **Negative:** CI minutes; the benchmark tool (a std-only harness is preferred, `criterion` would need its own DEC) is decided in the benchmark spec.
- **Neutral:** cargo-fuzz needs a nightly compiler, confined to the `fuzz/` crate and its job.

## Validation

Targets run clean at the stated budgets. Confidence is 0.7 because the throughput target and the noise-resistant gate are unmeasured; both are tracked as open questions until the first benchmark run.

## References

- Related specs: error taxonomy and fuzzing (STAGE-002), evaluation specs (STAGE-003), benchmarks (STAGE-004)
- Related decisions: DEC-002, DEC-003, DEC-006
