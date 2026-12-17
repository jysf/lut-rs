---
project:
  id: PROJ-001
  status: shipped
  activity: null
  priority: high
  target_ship: null

repo:
  id: lut-rs

created_at: 2026-12-02
shipped_at: 2026-12-16
closed_reason: null

value:
  thesis: >-
    A `.cube` LUT library can be small (zero runtime dependencies, `no_std + alloc`),
    safe on hostile input (no panics, size limits before allocation, fuzzed) and exact
    (documented numerics, bit-identical output on x86_64 and aarch64, byte-stable writer)
    at the same time, and that exactness can be demonstrated against independent
    oracles rather than asserted.
  beneficiaries:
    - Developers of desktop and mobile apps that preview LUTs on the GPU and need a CPU reference that matches
    - Developers of batch and server pipelines that process untrusted LUT files and large pixel buffers
    - Developers of browser/wasm tools that need a dependency-free LUT library
    - Authors of other crates that build on LUT types and need public construction and table access
  success_signals:
    - Every row of the oracle tolerance table passes against OpenColorIO and ffmpeg, and each oracle comparison has been shown red against a deliberate fault
    - The parser and the eval/apply fuzz targets run clean (10 minutes in CI, 24 hours before release) and the security fixtures all return typed errors
    - Output is bit-identical on x86_64 and aarch64 in CI, and the wasm32 build and tests pass
    - '`cargo tree` shows zero runtime dependencies and the `no_std`, MSRV and licence-policy jobs are green'
    - Throughput is measured per CPU in the benchmark suite and recorded for the release, and the same-job slowdown gate passes on every change (amended 2026-12-11 with DEC-010; the original target of at least 50 megapixels/s for tetrahedral `u16` RGB on one x86-64 core was dropped after SPEC-024 measured 27.6 to 43.2 on hosted runners)
  risks_to_thesis:
    - Bit-identical numerics may need rules the brief has not foreseen, such as operation order or subnormal handling, and wasm32 may not match
    - Oracles disagree with each other or with the specification (OCIO, ffmpeg and the Adobe text differ on edge cases), so "exact" has to be defined per case
    - Zero dependencies plus `forbid(unsafe_code)` plus deny-level indexing lints may cost too much throughput to reach the 50 MP/s target
    - Reading only permissively licensed sources may leave format facts (the Resolve extensions) unverified for longer than planned

value_realized:
  thesis_held: true
  signals_observed:
    - "Oracles: OCIO agrees per sample on all 50 accepted corpus files for both interpolations, ffmpeg per image on 40 files within [-0.05, 1.05] and 1 code (10 exclusions re-checked each run); each comparison shown red against a deliberate fault with a passing control"
    - "Fuzzing: every target 10 minutes in CI on every change, and a 24-hour clean run of all five targets (run 49021168841 at 5bf01be, about 4.3 billion runs); src/ changed only in doc comments after it; every security fixture returns a typed error"
    - "Portability: output digests bit-identical on x86_64, aarch64 and wasm32, except the bits of a NaN result and the sign of a zero tie result, both recorded in DEC-006"
    - "Release gate: zero runtime dependencies, no_std + alloc, MSRV 1.90, licence policy, numeric contract and encoding note first in the docs; lut-rs 0.1.0 published 2026-12-16, tag v0.1.0 at 73375c9, the published crate byte-identical to the tag"
    - "Throughput: per CPU in the benchmark suite, tetrahedral u16 27.6 to 43.2 MP/s on four x86_64 runner CPU models after SPEC-024 (1.7x to 2.0x), with the same-job slowdown gate on every change; the 50 MP/s target was recalibrated (DEC-010)"
  evidence: "SPEC-026's Success Criteria Evidence table and Cut Record (specs/done/), docs/fuzzing.md, docs/benchmarks.md, docs/provenance.md, and the STAGE-001 to STAGE-004 reflections"
  notes: "Held with three recorded narrowings: NaN result bits and the sign of a zero tie result are outside the bit-identity claim (DEC-006), the ffmpeg bound skips samples ffmpeg itself overflows (DEC-009), and throughput is reported per CPU instead of against 50 MP/s (DEC-010). Each narrowing came from a measurement, not an assertion."

roadmap:
  - item: "v0.2: resample, compose, fast integer paths, Hald from pixels, compare, canonical bytes"
    kind: goal
    horizon: next
    resume_when: "after v0.1 ships"
  - item: "v0.3: reference WGSL shader with CPU/GPU parity tests, inversion, CLF and .3dl"
    kind: goal
    horizon: later
    resume_when: "after v0.2 ships, and only if there is demand for CLF and .3dl"
---

# PROJ-001: safe-exact-core (lut-rs v0.1)

## What This Project Is

Build and release v0.1 of `lut-rs`, a small, pure-Rust library for `.cube` colour lookup
tables. v0.1 reads 1D, 3D and Resolve shaper-plus-3D files in both dialects (strict or
lenient), writes them byte-stably, evaluates them with trilinear and tetrahedral
interpolation under a written numeric contract, applies them to `f32`, `u16` and `u8`
RGB/RGBA/BGRA buffers with uniform or per-pixel strength, builds tables from closures or
raw data, and exports GPU-ready tables. It has zero runtime dependencies and
`no_std + alloc`. The working design is in `docs/brief/lut-rs-technical-brief.md`; the
decisions and specs written during this project take precedence where they differ.

## Why Now

The brief defines a normative numeric contract and a set of external oracles before any
code exists. Building the oracle harness and corpus first means every later spec lands
against a measurement instead of an opinion. Releasing v0.1 as its own wave also keeps the
thesis scorable: "small, safe and exact" can be judged on this release without the v0.2
features (resample, compose, compare) in the way.

## Success Criteria

- v0.1 is published on crates.io under `MIT OR Apache-2.0`, with `Cargo.toml` MSRV 1.90 and an empty `[dependencies]`.
- Every row of the oracle tolerance table passes (OCIO per-sample, ffmpeg whole-image, grid nodes, `u16` versus `f32` then quantise), and each oracle comparison has been shown red against a deliberate fault with a passing control.
- The parser and the `eval`/`apply_*` fuzz targets run clean (10 minutes in CI on every change, 24 hours before release), and every security case in the brief has a fixture that returns a typed error.
- Evaluation, writing and conversion output is bit-identical on x86_64 and aarch64, and the wasm32-unknown-unknown build and tests pass in CI.
- The release gate holds: `no_std` and wasm32 builds, zero runtime dependencies in `cargo tree`, the licence-policy job, and the numeric contract and encoding note at the top of the docs.
- The benchmark suite runs in CI and the stated throughput target is met or recalibrated with the measurement recorded.

## Scope

### In scope
- Crate skeleton and CI gates (MSRV, `no_std`, wasm32, licence policy, lints).
- Table types and construction: `Domain`, `Lut1d`, `Lut3d`, `identity`, `bake`, `from_table`, table access, `Send + Sync`.
- Oracle harness and test corpus (tiers 1 to 3 committed, tier 4 fetched).
- `.cube` reader: Adobe/IRIDAS and Resolve dialects, shaper plus 3D, strict and lenient modes, size limits before allocation, the full error and warning taxonomy, security fixtures and fuzzing.
- `.cube` writer for both dialects, `Fixed(6)` and `RoundTrip`, byte-stable.
- The encoding-metadata comment (read and write).
- Trilinear (1D and 3D) and tetrahedral (3D) evaluation; apply paths for `f32`, `u16` and `u8`; RGB, RGBA and BGRA layouts; strength blend.
- GPU table export (RGBA `f32`, and RGBA `f16` bits that error on overflow, plus an explicit saturating variant) and the interpolation specification.
- Benchmarks, with throughput recorded per CPU and a slowdown gate (amended 2026-12-12 with DEC-010).
- The v0.1 release (a release spec).

### Explicitly out of scope
- Colour-space conversion; image decoding or encoding; file I/O beyond optional `std` helpers; GPU code.
- `resample`, `compose`, `compare`, fast integer paths, Hald CLUT input and canonical bytes (v0.2, PROJ-002).
- A reference WGSL shader, inversion, CLF and `.3dl` (v0.3 and later).
- An expression language, perceptual metrics, and look authoring or fitting.

## Stage Plan

- [x] STAGE-001 (shipped on 2026-12-03) Foundations: crate skeleton and CI gates, table types and construction, oracle harness and corpus
- [x] STAGE-002 (shipped on 2026-12-07) Cube I/O: Adobe parser with size limits, Resolve dialect and shaper, error taxonomy with security fixtures and fuzzing, writer, encoding metadata
- [x] STAGE-003 (shipped on 2026-12-09) Evaluation: trilinear, tetrahedral, apply paths and strength, OCIO per-sample and ffmpeg whole-image agreement
- [x] STAGE-004 (shipped on 2026-12-16) GPU, performance and release: GPU export, benchmarks, throughput, 24-hour fuzz, v0.1 release

**Count:** 3 shipped / 0 active / 1 pending

Proposed spec backlog, to be confirmed when each stage is framed:

| Stage | Specs (brief IDs) |
|---|---|
| STAGE-001 | crate skeleton (LUT-S); provenance ledger; table types and construction (LUT-008a); oracle harness and corpus (LUT-000) |
| STAGE-002 | Adobe parser (LUT-001); Resolve dialect (LUT-002); error taxonomy, fixtures, fuzzing (LUT-003); writer (LUT-004); encoding metadata (LUT-008b) |
| STAGE-003 | trilinear (LUT-005); tetrahedral (LUT-006); apply paths and strength (LUT-007) |
| STAGE-004 | GPU export (LUT-009); benchmarks (LUT-010); v0.1 release spec |

## Dependencies

### Depends on
- External: Adobe *Cube LUT Specification* 1.0 (facts only); ACES CLF specification, Appendix A (interpolation); Resolve developer documentation (secondary copy until the docs shipped with Resolve are checked); IEEE 754-2019.
- External tools, run but never read or linked: ffmpeg (`lut3d`, `lut1d`) and OpenColorIO tools, in a pinned CI container.
- Dev-dependencies, each needing its own licence audit and decision: `lut-cube` (differential fuzzing) and `ocio` (second oracle).
- Previous projects: none.

### Enables
- Future projects: PROJ-002 (v0.2: resample, compose, fast integer paths, Hald from pixels, compare, canonical bytes) and later the v0.3 shader and format work.
- Downstream crates and applications that depend on the public types without relying on internals.

## Project-Level Reflection

*Written at the project close, 2026-12-16.*

- **Did the project deliver its success criteria?** Yes, all six. `lut-rs` 0.1.0 is on crates.io under `MIT OR Apache-2.0`, MSRV 1.90, with an empty `[dependencies]`. Every oracle row passes and was shown red; the fuzz targets ran 10 minutes per change and 24 hours before release; output is bit-identical on x86_64, aarch64 and wasm32 within DEC-006; the release gate holds; and the benchmark suite runs in CI, with the throughput target recalibrated from measurement (DEC-010).
- **Did the thesis hold?** Yes. A `.cube` library can be small, safe and exact at once, and the exactness was demonstrated against OpenColorIO and ffmpeg rather than asserted. Two risks to the thesis came true and were handled by narrowing the claim on the evidence: bit-identity needed rules the brief had not foreseen (NaN bits, signed zeros), and the oracles disagreed on edge cases (ffmpeg's own overflow). The third, that the safety rules would cost the 50 MP/s target, also came true on hosted runners; the user dropped the absolute target rather than relax a rule. A refinement for the thesis: "exact" is a per-case contract, written down and measured, not a single property.
- **Summary.**
  - **Scope:** the brief's scope held. One example was added (raw video through ffmpeg, SPEC-027), and the throughput criterion changed from a target to a per-CPU record.
  - **Smooth and painful:** STAGE-001 and STAGE-002 were the expensive ones (244.6M and 464.5M tokens against 50M and 290M estimated, with up to five verify rounds on one spec), while the harnesses, corpus and parser rules settled. STAGE-003 came within 1% of its estimate and STAGE-004 about 10% under, with every STAGE-004 spec verified in one round.
  - **Decisions:** none was superseded. DEC-006, DEC-009 and DEC-010 were amended from measurement, each with the user's approval; DEC-013 (native oracle mode) is still `proposed`.
- **Cost.** 27 specs, 1,304.1M tokens against 965M estimated, plus about 441.6M of orchestration measured for STAGE-002 to STAGE-004 (STAGE-001's orchestration was in an earlier session and is not counted). One patch (PATCH-001, 11.4M) was closed unmerged.
- **What carries to the next project (input to PROJ-002's frame, v0.2):**
  - A first patch: fix the `bench-bit-moved` self-test (no exact path count, show the table on failure), and a DEC-010 amendment for the user making `parse_65` report-only or giving it its own threshold (`bench-placement-false-alarm`, `bench-selftest-exact-count`).
  - v0.2 scope from the roadmap: `resample`, `compose`, fast integer paths, Hald from pixels, `compare`, canonical bytes; the `lut-cube` and `ocio` reference implementations as dev-dependencies, which trigger the deny gate's dev-dependency check (`deny-gate-dev-dependencies`).
  - From SPEC-027: a strided `apply_*` and YUV input.
  - From SPEC-026: the `package` gate cannot see `/README.md` dropped from `include`, and the `docs` gate does not catch repo-relative links in crate docs.
  - Context cost: budget a sub-template extraction or a stack gotchas companion when framing (`context-coldread-cost`).
  - Six open questions in `guidance/questions.yaml` (the Resolve and Adobe documents, IEEE 754, the CLF terms, tier-3 authorship, and `native-oracle-dec` with DEC-013).
- **Recommendation.** Mark PROJ-001 shipped and frame PROJ-002 for v0.2, rather than a PROJ-001 phase 2: v0.1's scope is complete and published, and what remains is new scope.
- **Signals dispositioned at this close.** Every project-close signal was walked on 2026-12-16.
  - Rejected: `lightweight-verify-lane` and `collapse-build-completion-and-reflection` (template-level, to raise in the template repository), `estimate-low-by-half` (did not persist; `just calibration`'s bands replace it).
  - Accepted: `bench-placement-false-alarm` and `bench-selftest-exact-count` (PROJ-002's first patch), `context-coldread-cost` (PROJ-002's frame).
  - Watch, to the PROJ-002 close: `solo-discipline-erosion` (the habits held), `disclose-test-edits`, `deny-gate-dev-dependencies` (with its trigger).
  - Watch, below bar, to PROJ-002's first stage close: 14 lessons, none at N=3.
- **Updates to AGENTS.md, guidance or templates.** None landed: no lesson reached its bar. For the template repository: a release spec template that lists every `Cargo.lock` and treats the CHANGELOG preamble as published text, and the two rejected process-debt items.
