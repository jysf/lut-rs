---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-004                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-09
shipped_at: 2026-12-16

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >-
    Completes v0.1 and puts it in users' hands: the CPU reference a GPU shader can match,
    measured throughput under the exactness and safety rules, and a published crate whose
    every claim (zero dependencies, no_std, bit-identical output, oracle agreement, clean
    fuzzing) is backed by a gate or a recorded measurement.
  delivers:
    - "GPU table export: RGBA `f32`, and RGBA `f16` bits that return an error on overflow, plus an explicit saturating variant, with texel addressing and the parity tolerance documented (DEC-008)"
    - "A benchmark suite in CI with recorded baselines and a relative regression gate, and the throughput target met or recalibrated from measurement (DEC-010)"
    - "A 24-hour clean run of every fuzz target before release"
    - "lut-rs v0.1.0, ready for the user to publish on crates.io, with the numeric contract and the encoding note at the top of the docs"
  explicitly_does_not:
    - "Ship a GPU shader or run GPU parity tests (the reference WGSL shader is v0.3)"
    - "Use SIMD intrinsics, `unsafe` or any change that moves a digest bit to gain speed (DEC-003, DEC-006)"
    - "Add the `lut-cube` or `ocio` Rust reference implementations as dev-dependencies (deferred to v0.2, user decision 2026-12-09)"
    - "Publish or tag the release: the user runs `cargo publish` and the tag"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions:
    - tokens_total: 154096723
      estimated_usd: 75.05
      recorded_at: 2026-12-16
      notes: "Opus 5.5 orchestrator session, 2026-12-10 to 2026-12-16: the same transcript as STAGE-002's and STAGE-003's entries, messages 1167 to 1968 in order (each message.id once at its largest output), after STAGE-003's boundary at message 1166 (running total 287,519,684). Covers the STAGE-004 frame, SPEC-021 to SPEC-027 design, consolidate and ship, PATCH-001's orchestration, the v0.1 cut checks and this close. A floor: taken during the close. Priced per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok): input 1,808, output 608,608, cache write 5m 0 / 1h 4,125,304, cache read 149,361,003."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-004: GPU, performance and release

## What This Stage Is

The crate becomes a release. A 3D table exports to the GPU as RGBA `f32` or binary16 bits, with overflow an error unless the caller asks to saturate, and the addressing and parity tolerance a shader needs are documented. The apply paths are measured by a benchmark suite in CI with a relative regression gate, and made as fast as the exactness and safety rules allow: every digest stays bit-identical and `forbid(unsafe_code)` holds. Every fuzz target runs 24 hours clean. The release spec checks every project success criterion, prepares v0.1.0 and its docs, and stops at a verified `cargo publish --dry-run` for the user to publish.

## Why Now

STAGE-003 finished the evaluation and apply paths, so the export has its CPU reference and the benchmarks have their subject. This is the last stage of PROJ-001: v0.1's scope is otherwise complete, and the throughput target (`throughput-target`, DEC-010 confidence 0.7) is the one success signal never measured.

A framing probe (2026-12-09, Apple M4 Pro, one core, 4 MP, 33-cubed table, the code at `a404f74`) measured tetrahedral `u16` RGB at 33.3 MP/s, trilinear `u16` at 39.5 MP/s, and `f32` about 14% faster than `u16`. That is below the 50 MP/s target before any optimisation; x86-64 is unmeasured.

## Success Criteria

- `Lut3d::to_rgba_f32`, `to_rgba_f16_bits` (an error on any value outside the binary16 range) and `to_rgba_f16_bits_saturating` (clamps to ±65504) export red fastest with alpha 1.0. The `f32` to binary16 conversion rounds to nearest even, including subnormals, and is checked against IEEE test vectors and an independent reference over every `f32` bit pattern. The texel addressing (`t * (N - 1) / N + 1 / (2N)` for filtered sampling, the integer cell for unfiltered fetches) and the parity tolerance are documented (DEC-008).
- A std-only benchmark suite reports tetrahedral and trilinear `u16`, `u8` and `f32` throughput and a 65-cubed parse, on x86_64 and aarch64 CI runners. Baselines are recorded, and a relative regression gate is shown red against a deliberate slowdown with a passing control.
- An optimisation pass reaches at least 50 MP/s for tetrahedral `u16` RGB on one x86-64 core with every digest unchanged, or DEC-010's target is recalibrated from the measurement with the user's approval (user decision 2026-12-09).
- Every fuzz target (`parse`, `parse_structured`, the round trip, `eval`, `apply`) runs 24 hours clean, in a manually triggered workflow of chained jobs that carry the corpus forward (user decision 2026-12-09). Built by SPEC-025 as five jobs of 17,280 s per target, because a hosted job's 6-hour limit includes setup; the run's summary lines in `docs/fuzzing.md` are the lasting evidence, since GitHub drops the logs after 90 days.
- The release spec walks the pre-flight checklist and every project success criterion. It leaves v0.1.0 ready: crate metadata, README and crate docs led by the numeric contract and the encoding note, a changelog, `cargo publish --dry-run` and `cargo package` contents checked. The user publishes and tags (user decision 2026-12-09).

## Scope

### In scope
- The STAGE-003 carry-overs, as a small patch first.
- GPU export (LUT-009) and its documentation.
- Benchmarks (LUT-010): the harness, the CI jobs, the baselines and the regression gate.
- Throughput optimisation within DEC-003 and DEC-006: loop structure, hoisted per-table invariants, bounds-check elimination by construction, and the integer conversion. The digests are the guard.
- The 24-hour fuzz workflow.
- A raw-video example and a docs section on using the apply paths on video (no library change).
- The v0.1 release spec (`just new-release-spec`).

### Explicitly out of scope
- A WGSL shader, GPU parity tests or a software GPU adapter (v0.3).
- SIMD intrinsics and `unsafe`; any change that moves a digest bit.
- The `lut-cube` and `ocio` reference implementations (v0.2), and so the deny gate's dev-dependency work.
- v0.2 features: `resample`, `compose`, fast integer paths, Hald input, `compare`, canonical bytes.
- Running `cargo publish` or pushing a tag.

## Spec Backlog

Ordered. IDs are assigned by `just frame-stage STAGE-004` once you confirm the list.

- [x] SPEC-021 (shipped on 2026-12-10) [S] STAGE-003 carry-over patch: `FLOOR_HIGH` and `FLOOR_LOW` pinned to 0.0005 and `DIFFERS_MIN_OUTSIDE` exactly in the ffmpeg harness self-test, and a crafted negative-shaper file's slack pinned in `persample_run_golden` (SPEC-017 follow-up)
- [x] SPEC-022 (shipped on 2026-12-10) [M] GPU export (LUT-009): `to_rgba_f32`, `to_rgba_f16_bits` with `F16Overflow` at magnitude 65520 or more and `to_rgba_f16_bits_saturating`; an integer-only round-to-nearest-even binary16 conversion equal to the hardware on every `f32` pattern and checked against IEEE vectors; addressing and the parity tolerance documented (DEC-008), with one pinned binary16 exclusion (`tier2/resolve_shaper_3d_17.cube`) under a derived bound
- [x] SPEC-023 (shipped on 2026-12-11) [M] Benchmarks (LUT-010): a std-only `bench/` crate over the brief's four paths plus `u8`, CI jobs on x86_64 and aarch64, and a same-job A/B regression gate against the base commit (fails over 10% slower or any moved output bit), shown red by three self-test cases; first x86-64 tetrahedral `u16` measurement 20.8 MP/s on a Xeon 6975P-C (14.2 to 24.0 across four runner CPUs) against the 50 MP/s target: not met, reported for SPEC-024
- [x] SPEC-024 (shipped on 2026-12-12) [M] Throughput optimisation: tetrahedral from its four corners with a branch-free case table, every digest unchanged; tetrahedral `u16` 1.7x to 2.0x on CI (27.6 to 43.2 MP/s on four x86_64 runner CPU models, about 94 on the host); 50 MP/s not reached, and DEC-010 recalibrated to record per-CPU figures with no absolute target; `parse_65` code placement recorded as a known gate limit
- [x] SPEC-025 (shipped on 2026-12-13) [M] 24-hour fuzz workflow: `fuzz-long`, run by hand, each of the five targets in five chained jobs of 17,280 s carrying the corpus as an artifact, and a `fuzz-summary` gate shown red on a crash, a broken chain, a missing chunk and too few seconds; the first full run (49021168841 at `5bf01be`) was clean, 86,405 s per target and about 4.3 billion runs in all, recorded in `docs/fuzzing.md`
- [x] SPEC-027 (shipped on 2026-12-15) [S] Raw video example: `examples/raw_video.rs` applies a `.cube` with `apply_u16` to `rgb48le` frames piped from and to ffmpeg, its frame loop unit-tested under `cargo test` (9 tests); `docs/video.md` on when ffmpeg's own `lut3d` is enough, row stride, YUV and video range; an identity cube reproduced the source `framemd5` and non-identity output matched `apply_u16` byte for byte; no change to `src/`
- [x] SPEC-026 (shipped on 2026-12-16) [M] v0.1 release: the pre-flight checklist, every project success criterion checked with evidence, docs led by the numeric contract and the encoding note, changelog, crate metadata, `cargo package` contents and `cargo publish --dry-run`; ends with the commands for the user to publish and tag; cites `docs/fuzzing.md` for the 24-hour fuzz evidence, not the run's logs; published as `lut-rs` 0.1.0 on 2026-12-16, tag `v0.1.0` at `73375c9`, every `[cut]` check passed

**Count:** 7 shipped / 0 active / 0 pending

## Design Notes

- The optimisation spec is L because it pairs each change with the proof it moved no bit: the eval and apply digests on three platforms, the OCIO and ffmpeg oracles, and the fuzz targets. If the design probe finds only one or two worthwhile changes, size it down; if it finds the target needs a different evaluation structure, stop and bring it to the user.
- The benchmark spec decides the harness (a std-only harness is preferred; `criterion` would need its own DEC under DEC-001) and how noisy the shared runners are. The regression gate compares against the base commit, built and run in the same job, never absolute time or a stored number (DEC-010, amended 2026-12-11).
- binary16 conversion is written by hand (zero dependencies). An exhaustive check over all 2^32 `f32` patterns against an independent reference is affordable and is the evidence; IEEE vectors pin the named cases (subnormals, ties to even, ±65504, overflow, NaN).
- The fuzz workflow is the evidence the release spec cites; it runs once the code is final, after the optimisation spec.
- Use the AGENTS.md section 15 design checklist, including items 9 and 10 from the STAGE-003 close: the release spec rewrites claims across the docs, so grep each one.

## Dependencies

### Depends on
- STAGE-003: `eval` and `apply_*` (the export's reference and the benchmarks' subject), the digests and oracles that guard optimisation.
- STAGE-001 and STAGE-002: the CI gates, fuzz crate and corpus.
- User decisions (2026-12-09): optimise then decide on the target; 24-hour fuzz in chained CI jobs; reference implementations deferred to v0.2; the user publishes.
- External: GitHub-hosted x86_64 and aarch64 runners for the benchmarks; crates.io (user action).

### Enables
- PROJ-001 close and the v0.1 release; PROJ-002 (v0.2: resample, compose, fast integer paths, reference implementations).

## Stage-Level Reflection

- **Did we deliver the outcome in "What This Stage Is"?** Yes, and v0.1.0 is published: the user published `lut-rs` 0.1.0 to crates.io on 2026-12-16 and tagged `v0.1.0` at `73375c9`. Each success criterion:
  - **GPU export:** met (SPEC-022). `to_rgba_f32`, `to_rgba_f16_bits` with `F16Overflow` and `to_rgba_f16_bits_saturating`; the integer-only round-to-nearest-even conversion equals the hardware on every `f32` pattern and the IEEE vectors; addressing and the parity tolerance are in `docs/api-contract.md` (DEC-008).
  - **Benchmarks:** met (SPEC-023). A std-only `bench/` crate on x86_64 and aarch64 CI and a same-job A/B regression gate, shown red by its self-test cases with a passing control.
  - **Throughput:** met by the recalibration branch (SPEC-024). Tetrahedral `u16` went 1.7x to 2.0x faster with every digest unchanged, 27.6 to 43.2 MP/s on four x86_64 runner CPU models; 50 MP/s was not reached, and the user recalibrated DEC-010 to per-CPU figures with no absolute target.
  - **24-hour fuzz:** met (SPEC-025). Run 49021168841 at `5bf01be`: five targets, 86,405 s each, about 4.3 billion runs, no crash; `src/` changed only in doc comments after it.
  - **Release:** met (SPEC-026), and the `[cut]` checks passed: the published crate records the tagged commit, its 30 files are byte-identical to the tag, a fresh `cargo add` crate runs the README example, and docs.rs opens with the numeric contract.
- **How many specs did it actually take?** Seven, as planned (six framed, plus the raw-video example that was in scope from the frame). Cost: 247.9M tokens across the specs against 275M estimated, plus about 154.1M of orchestration.
  - Per spec: SPEC-021 31.3M, SPEC-022 34.0M, SPEC-023 54.1M, SPEC-024 37.3M, SPEC-025 32.2M, SPEC-027 17.2M, SPEC-026 41.7M. PATCH-001 (11.4M, closed unmerged) is not counted.
  - No spec changed size at ship. SPEC-024 was framed L in the design notes and sized M at design, as the notes allowed.
  - Verify: five specs were approved in round 1. SPEC-023 and SPEC-024 got a punch list, fixed in PR #119 and PR #125.
  - SPEC-024's build stopped on a measured fact (50 MP/s out of reach without moving a digest bit), and the stop became the user's DEC-010 recalibration.
- **How many outlines survived unchanged?** 5 of 7. SPEC-021, 022, 023, 026 and 027 held their outline's scope. SPEC-024 took its outline's recalibration branch, and SPEC-025 replaced four 6-hour jobs per target with five chunks of 17,280 s, because a hosted job's limit includes setup.
- **What changed between starting and shipping?** The benchmark gate turned out to measure where code sits as well as what it does: `parse_65` failed on x86_64 three times on changes that did not touch the parser (SPEC-024, PATCH-001, SPEC-027), so a red `parse_65` is now checked against the parser's machine code before it is believed.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - None landed at this close: no lesson reached its N=3 bar, and the user approved no rule change.
  - Candidates for the template repository, below bar: a release spec lists every `Cargo.lock` that pins the crate and reads the CHANGELOG preamble as published text (`release-bumps-sibling-lockfiles`, N=1).
- **Signals dispositioned at this close?** Every stage-close signal was walked on 2026-12-16. This is the last stage of PROJ-001, so each moves to the project close, which follows.
  - Watch, carried to project close: `order-mutants-first-round`, `red-case-both-sides`, `runner-cpu-not-pinned`, `signed-zero-in-exactness-claims`, `nan-bits-differ-by-platform` (N=2 each); `fuzz-limits-by-arithmetic`, `grep-tab-bsd-vs-gnu`, `sampled-max-is-lower-bound`, `hosted-job-cap-includes-setup`, `single-target-selftest-misses-cross-target`, `identity-table-misses-layout-mutant`, `disclose-test-edits` (N=1 each).
  - Risk, carried to project close for the user: `bench-placement-false-alarm` (three events; whether `parse_65` becomes report-only is a DEC-010 decision).
  - Deferred with trigger: `deny-gate-dev-dependencies`, when PROJ-002 proposes the `lut-cube` or `ocio` dev-dependency.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - The CI runners are the noisy part of every measurement this stage made: four x86_64 CPU models for one label, and the bench gate's code-placement false alarms. Already `runner-cpu-not-pinned` (N=2) and `bench-placement-false-alarm`.
  - Estimates held at the stage level: 247.9M against 275M (about 10% under), though individual specs ranged from 57% over (SPEC-021) to 43% under (SPEC-024). Already `estimate-low-by-half` (project close).

### Carried to the PROJ-001 close and PROJ-002

- The `bench-placement-false-alarm` decision (DEC-010) and the `bench-selftest-exact-count` fix (the `bench-bit-moved` case requires exactly two failing paths and hides the reason).
- The residue from SPEC-026: the `package` gate cannot see `/README.md` dropped from `include`, and the `docs` gate does not catch repo-relative links in crate docs.
- v0.2 (PROJ-002 candidates): `resample`, `compose`, fast integer paths, Hald input, `compare`, the `lut-cube` and `ocio` reference implementations; a strided `apply_*` and YUV input from SPEC-027.

### Open for the architect (guidance/questions.yaml)

- Still open, for the project close: `resolve-official-docs`, `provenance-adobe-cube-spec-unread`, `provenance-resolve-and-ieee-unread`, `provenance-clf-terms-note`, `corpus-identity-65-not-committed`, `native-oracle-dec` and `corpus-tier3-authorship`.
