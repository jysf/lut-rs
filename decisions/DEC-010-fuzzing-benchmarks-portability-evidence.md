---
insight:
  id: DEC-010
  type: decision
  confidence: 0.8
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

Fuzz targets (cargo-fuzz, in a separate `fuzz/` crate so the main crate's dependency list stays empty) ship with the spec that adds the code they exercise: `parse`, parse then write then parse, `eval`, `apply_*` and, in v0.2, `resample`, `compose` and `lut_from_hald`. CI runs each target for 10 minutes on every change to code, tests, fuzz targets, scripts or CI, and on every push to main; a pull request that changes only docs or project files (`docs/`, `projects/`, `decisions/`, `guidance/`, `feedback/`, `reports/`, and top-level markdown and metadata files; the list is in `ci/slow-gates-needed.sh`) skips it, because nothing the targets run has changed (amended 2026-12-08). A 24-hour run must be clean before release. Benchmarks are part of v0.1 and run in CI. Their figures are recorded per CPU and are not held to an absolute target (amended 2026-12-11: the original target of at least 50 megapixels/s for tetrahedral `u16` RGB on one x86-64 core was dropped after SPEC-024 measured 27.6 to 43.2 MP/s across four hosted x86_64 runner CPU models, 1.7x to 2.0x the code before it (range corrected 2026-12-12 to include all runs of the same code), and 93.9 MP/s on an Apple M4 Pro; the per-CPU table in `docs/benchmarks.md` is the v0.1 throughput record). A regression gate uses a relative comparison against a baseline: the base commit, built and run interleaved with the change in the same CI job on the same runner, because hosted runners differ in hardware between runs; measured numbers are recorded for reporting, not as the gate's reference (amended 2026-12-11). That gate is the only ongoing throughput check. wasm32 bit-identity is tested in CI from v0.1 and any mismatch is a bug.

## Context

The brief commits to fuzzing, throughput targets and cross-platform bit-identity, but the 50 megapixels/s figure has no measurement behind it yet, and timing on shared CI runners is noisy.

## Alternatives Considered

- **Fuzz only the parser**
  - Why rejected: `eval` and `apply_*` take untrusted floats and buffers too.
- **Absolute-time benchmark gate**
  - Why rejected: noisy on shared runners; relative gating against a baseline is more stable.
- **Stored baseline numbers as the gate's reference** (considered 2026-12-11, SPEC-023 design)
  - Why rejected: on a loaded host, absolute runs of the same code swung 10% to 65%, and hosted runners change hardware between runs; separately built binaries of identical apply code, run interleaved, agreed within 0.6%. User decision 2026-12-11.
- **Absolute throughput target or CI floor** (the original 50 MP/s target; a 25 MP/s floor on every x86_64 run was considered 2026-12-11, SPEC-024 build)
  - Why rejected: hosted runners do not pin a CPU, and the same code measured 27.6 to 43.2 MP/s across the four models seen. A floor with a 10% margin would fail unrelated pull requests the day a slower model appears. User decision 2026-12-11.
- **Chosen: per-spec fuzz targets, relative benchmark gate (same-job A/B against the base commit)**

## Consequences

- **Positive:** every public entry point that takes untrusted input has a fuzz target from the spec that adds it.
- **Negative:** CI minutes; the benchmark tool (a std-only harness is preferred, `criterion` would need its own DEC) is decided in the benchmark spec.
- **Negative:** the slowdown gate compares each change only with its base commit and allows up to 10%, so several small slowdowns in a row can each pass. A comparison against the previous release, run the same way, would catch that; it is not built.
- **Neutral:** cargo-fuzz needs a nightly compiler, confined to the `fuzz/` crate and its job.

## Validation

Targets run clean at the stated budgets. The relative gate was shown stable and red in SPEC-023, and throughput was measured per CPU in SPEC-023 and SPEC-024 (question `throughput-target`, answered 2026-12-11). Confidence is 0.8: the remaining gap is slowdown that adds up across changes, described under Consequences.

## References

- Related specs: error taxonomy and fuzzing (STAGE-002), evaluation specs (STAGE-003), benchmarks (STAGE-004)
- Related decisions: DEC-002, DEC-003, DEC-006
