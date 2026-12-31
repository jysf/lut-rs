---
project:
  id: PROJ-002
  status: shipped
  activity: design
  priority: high
  target_ship: null

repo:
  id: lut-rs

created_at: 2026-12-16
shipped_at: 2026-12-31
closed_reason: shipped

value:
  thesis: >-
    lut-rs can add table-deriving operations (resample, compose, Hald input), table
    comparison, canonical bytes and fast integer paths without giving up any v0.1
    guarantee: the fast paths are bit-identical to the general path, every new
    operation has a written numeric rule, is fuzzed and is measured against an
    independent tool or a stated property, output stays bit-identical on x86_64,
    aarch64 and wasm32, and `[dependencies]` stays empty.
  beneficiaries:
    - Developers of batch and server pipelines that apply LUTs to large 8- and 16-bit buffers and need speed without a second numeric path to trust
    - Developers of grading and preview apps that bake a shaper and a 3D table, or a chain of looks, into one table for a GPU
    - Developers of asset pipelines and caches that need to tell whether two LUTs are the same, or how far apart they are
    - Developers whose looks arrive as Hald CLUT images, decoded by their own image code
  success_signals:
    - "`apply_u8` and `apply_u16` fast paths agree bit for bit with the general path: exhaustively over every `u8` RGB input for each corpus table, and over a stated `u16` sample with a written argument for coverage, and the benchmark suite shows them faster per CPU"
    - "`resample`, `compose` and `lut_from_hald` each have a numeric rule in DEC-006, a fuzz target that runs clean (10 minutes in CI, 24 hours before release), and an agreement check against an independent tool or a stated property that has been shown red against a deliberate fault"
    - "`canonical_bytes` and `compare` output is bit-identical on x86_64, aarch64 and wasm32, and the canonical format is versioned in a DEC"
    - "lut-rs 0.2.0 is published with an empty `[dependencies]`, `no_std + alloc`, MSRV 1.90 and the v0.1 release gate still green"
  risks_to_thesis:
    - "A fast `u16` path may need a table too large to precompute, so the speed-up may be small or limited to `u8`; the bit-identity rule wins over speed"
    - "Composing or resampling loses precision against applying the tables in sequence; the error has to be measured and stated per case, and may need a size or interpolation recommendation rather than one bound"
    - "No independent tool may compute `compose` or `resample` the same way, so their checks may rest on stated properties (identity at nodes, agreement with sequential application within a measured bound) rather than an oracle"
    - "The canonical byte format becomes a compatibility promise the moment it is published; getting the versioning wrong is expensive to undo"

value_realized:
  thesis_held: yes
  signals_observed:
    - "Fast paths: apply_u8 equals the general path on all 2^24 RGB inputs for the 58 accepted corpus tables, both interpolations; apply_u16 on every table entry and 580 whole-pixel cases. u8 is 1.05 to 1.74 times faster by CPU and interpolation; u16 with a 1D table 5.9 to 7.0 times in CI"
    - "Derived tables: resample, compose and lut_from_hald each have a DEC-006 rule, a fuzz target and an independent oracle (ociobakelut for the first two, ffmpeg haldclut for the third), each shown red against a deliberate fault with a passing control"
    - "compare and canonical_bytes digests bit-identical on x86_64, aarch64 and wasm32; canonical format v1 and its change policy in DEC-016"
    - "Safety: all eight fuzz targets 24 hours clean on the released code (run 52653359955 at 6620b27; src/ changed only in doc comments after it); no new unsafe, panic path or runtime dependency"
    - "lut-rs 0.2.0 published 2026-12-31, tag v0.2.0 at bcbaf0c, zero dependencies, no_std + alloc, MSRV 1.90, no breaking change against 0.1.0"
  evidence: "SPEC-039's Success Criteria Evidence table and Cut Record (specs/done/), docs/fuzzing.md, docs/benchmarks.md, DEC-006, DEC-016, and the STAGE-005 to STAGE-008 reflections"
  notes: "Held with recorded limits: the 3D and shaped u16 tables run on Apple only, because they were slower or mixed on the CI CPUs (user decision 2026-12-26); two kinds of compose pair have no oracle check; the apply fuzz target did far fewer runs than in v0.1 (docs/fuzzing.md)."

roadmap:
  - item: "First patch of the next project: CI bench paths for u16 apply with a 1D table and for the strided forms; the apply fuzz target's tiled inputs made rarer or given their own target; the small tidies listed in the Project-Level Reflection"
    kind: goal
    horizon: next
    resume_when: "the next project is framed, or a patch touches the apply loops first"
  - item: "v0.3: reference WGSL shader with CPU/GPU parity tests, inversion, CLF and .3dl"
    kind: goal
    horizon: later
    resume_when: "after downstream feedback on 0.2.0 and a look at the demo, which decide the next scope (user decision 2026-12-31); CLF and .3dl only if there is demand"
  - item: "Opt-in linear extrapolation beyond the domain (question extrapolation-setting)"
    kind: goal
    horizon: later
    resume_when: "a real use appears"
  - item: "YUV input (raised by SPEC-027's raw-video example). Not in the core crate: it needs colour-matrix conversion, which the crate leaves out. Options when it returns: a separate add-on crate, or keep the ffmpeg RGB round trip the example already uses"
    kind: goal
    horizon: later
    resume_when: "a user request or a concrete use appears; decide then between an add-on crate and staying out"
---

# PROJ-002: fast-and-flexible (lut-rs v0.2)

## What This Project Is

Build and release v0.2 of `lut-rs`. v0.2 derives new tables from existing ones
(`Lut3d::resample` to a new size; `compose` a shaper and a 3D table into one 3D table,
or one 3D table after another; `lut_from_hald` from already-decoded Hald CLUT pixels),
compares two LUTs numerically (`compare`: maximum and p99 difference, per channel and
combined, over a dense sample), gives every `Cube` a versioned `canonical_bytes` for
hashing, adds precomputed fast paths for `u8` and `u16` input that are bit-identical to
the general path, and adds strided `apply_*` for buffers with row padding. It keeps
v0.1's guarantees: zero runtime dependencies, `no_std + alloc`, no panics on hostile
input, and bit-identical output on x86_64, aarch64 and wasm32. The working design is
the v0.2 section of `docs/brief/lut-rs-technical-brief.md` and `docs/api-contract.md`;
decisions and specs written during this project take precedence where they differ.

## Why Now

v0.1 shipped on 2026-12-16 with its scope complete, and the PROJ-001 close recommended
a new project for v0.2 rather than a second phase. The harnesses that made v0.1 cheap
to finish (the native oracles, the corpus, five fuzz targets, the benchmark suite and
its slowdown gate) are in place now and cost nothing extra to extend; every v0.2 feature
lands against them. The fast integer paths in particular were deferred from v0.1 on
purpose so that the one general path could be verified first; it now is.

## Success Criteria

- **Fast paths:** `apply_u8` and `apply_u16` use precomputed fast paths that equal the general path (`apply_f32` then quantise) bit for bit: exhaustively over all 2^24 `u8` RGB inputs for every accepted corpus table, both interpolations, and over a stated `u16` sample with a written coverage argument. The benchmark suite records the speed-up per CPU, and the same-job slowdown gate passes.
- **Derived tables:** `resample`, `compose` and `lut_from_hald` each have a numeric rule added to DEC-006, a fuzz target, and an agreement check that has been shown red against a deliberate fault with a passing control: ffmpeg's `haldclut` for Hald input, and for `compose` and `resample` an independent oracle where one computes the same thing, otherwise stated properties (exact at nodes where the rule promises it, agreement with sequential application within a measured, recorded bound).
- **Compare and canonical bytes:** `compare` and `canonical_bytes` give bit-identical output on x86_64, aarch64 and wasm32. The canonical format, its version tag and its change policy are recorded in a DEC.
- **Safety held:** every fuzz target, old and new, runs 10 minutes in CI on every change and 24 hours clean before release; every new error is typed; no new `unsafe`, panic path or runtime dependency.
- **Release:** lut-rs 0.2.0 is published on crates.io under `MIT OR Apache-2.0` with an empty `[dependencies]`, MSRV 1.90, `no_std` and wasm32 builds green, and the docs updated for every new function.
- **Carry-over closed:** the `bench-bit-moved` self-test no longer depends on an exact path count, the `package` and `docs` gate gaps found in SPEC-026 are closed, and the deny gate checks dev-dependencies before any lands.

## Scope

### In scope
- **Carry-over from PROJ-001:** the bench self-test patch and a DEC-010 amendment on `parse_65` (signals `bench-placement-false-alarm`, `bench-selftest-exact-count`); the `package` gate seeing `/README.md` dropped from `include`; the `docs` gate catching repo-relative links in crate docs; a dev-dependency check in the deny gate (`deny-gate-dev-dependencies`); a decision on DEC-013 (`native-oracle-dec`); and a sub-template extraction or stack gotchas companion to cut cold-read cost (`context-coldread-cost`).
- `Lut3d::resample` and `compose`, with their error types.
- `lut_from_hald` from decoded `f32` RGB pixels (no image dependency).
- Fast `u8` and `u16` paths, bit-identical to the general path.
- Strided `apply_*` (a row stride for padded buffers), from SPEC-027.
- `compare` with `CompareOptions` and `Comparison` (max and p99, per channel and combined, in the tables' own encoding).
- `Cube::canonical_bytes`, versioned.
- New fuzz targets for `resample`, `compose` and `lut_from_hald`; oracle and property checks; benchmarks for the fast paths.
- The v0.2 release (a release spec).

### Explicitly out of scope
- YUV or other non-RGB input (it needs colour-matrix conversion, and colour-space conversion is out of scope for the crate). Recorded on the roadmap above, to decide how to handle it if a request or use appears.
- Opt-in linear extrapolation beyond the domain; clamping stays the only rule until a real use appears (question `extrapolation-setting`).
- Perceptual colour differences in `compare` (they need a colour space; left to downstream code).
- Image decoding or encoding, including for Hald CLUTs.
- The reference WGSL shader, inversion, CLF and `.3dl` (v0.3 and later).
- The `lut-cube` and `ocio` crates as dev-dependencies, unless a spec shows it needs one; the native OCIO oracle already covers per-sample agreement. If one is proposed, the deny-gate dev-dependency check lands first.

## Stage Plan

- [x] STAGE-005 (shipped 2026-12-19) Carry-over and groundwork: PATCH-002 (bench self-test and `parse_65` DEC-010 amendment), release-gate gaps, deny-gate dev-dependency check, cold-read context cut, DEC-013 decision
- [x] STAGE-006 (shipped 2026-12-24) Derived tables: `resample`, `compose`, `lut_from_hald`, their numeric rules, fuzz targets and agreement checks
- [x] STAGE-007 (shipped 2026-12-27) Fast integer paths: precomputed `u8` and `u16` paths bit-identical to the general path, strided `apply_*`, benchmarks
- [x] STAGE-008 (shipped 2026-12-31) Compare, canonical bytes and release: `compare`, versioned `canonical_bytes` with its DEC, the 24-hour fuzz run, v0.2 release

**Count:** 4 shipped / 0 active / 0 pending

Proposed spec backlog, to be confirmed when each stage is framed:

| Stage | Specs |
|---|---|
| STAGE-005 | bench self-test patch (PATCH); release-gate gaps (`package`, `docs`); deny-gate dev-dependency check; DEC-013 decision; context-cost companion |
| STAGE-006 | `resample`; `compose`; `lut_from_hald` |
| STAGE-007 | fast `u8` path; fast `u16` path; strided `apply_*` |
| STAGE-008 | `compare`; `canonical_bytes`; v0.2 release spec |

STAGE-006 and STAGE-007 do not depend on each other and can run in either order once
STAGE-005 has landed. STAGE-006 carries the most estimate risk: PROJ-001's overruns were
in its new-numerics stages (STAGE-001 and STAGE-002), and `compose` and `resample` add
new numerics without a direct oracle.

## Dependencies

### Depends on
- Previous projects: PROJ-001 (lut-rs 0.1.0: the public types, the numeric contract DEC-006, the oracle harness and corpus, the fuzz crate, the benchmark suite and its slowdown gate).
- External: the Hald CLUT layout description (provenance P-07, facts only); ffmpeg `haldclut` and OpenColorIO tools, run natively or in the pinned container, never read or linked.

### Enables
- Future projects: v0.3 (the reference WGSL shader, inversion, CLF and `.3dl`), which can use `compose` to bake chains and `compare` to state CPU/GPU parity.
- Downstream caches and asset pipelines that key LUTs by `canonical_bytes`.

## Project-Level Reflection

*Written at the project close, 2026-12-31.*

- **Did the project deliver its success criteria?** Yes, all six. `lut-rs` 0.2.0 is on crates.io with everything the brief scoped: `resample`, `compose`, `lut_from_hald`, `compare`, `canonical_bytes`, the fast integer paths and strided `apply_*`. The carry-over from v0.1 is closed.
- **Did the thesis hold?** Yes: v0.2 added features and speed without giving up a v0.1 guarantee. How the brief's four risks turned out:
  - **Fast `u16` limited:** came true in part. With a 1D table it is 5.9 to 7.0 times faster in CI; the 3D and shaped tables helped only on Apple, so they run only there.
  - **Precision lost in `compose` and `resample`:** true, measured and stated per case rather than as one bound.
  - **No independent oracle:** did not happen. `ociobakelut` covers both, except two kinds of `compose` pair.
  - **Canonical format:** versioned from the first byte, with a change policy (DEC-016). Only time will test it.
- **How many stages did it actually take?** Four, as planned, with 12 specs and four patches, in 15 days (2026-12-16 to 2026-12-31).
- **What changed between starting and shipping?** The scope held. The 3D `u16` tables became Apple-only, and the first 24-hour fuzz run found a `compare` bug that build and verify had missed, which added PATCH-005 and a second run.
- **Summary.**
  - **Smooth:** STAGE-008's features. SPEC-037 and SPEC-038 were each approved in one round at about half their estimates, after their designs were prototyped and their mutants run first.
  - **Painful:** the figures, not the code. STAGE-006's rework was about bounds and oracle figures stated beyond what was measured, and STAGE-007's was about speed measured on too few CPUs. Both became design checklist lines (12 and 14).
  - **Decisions:** DEC-016 is new and DEC-013 was accepted. DEC-006 gained the derived-table rules, and DEC-001 and DEC-010 were amended. None was superseded.
- **Cost.** 12 specs, 338.9M tokens and $108.97; the ten with an estimate took 298.7M against 286M. Four patches, 66.5M and $19.17. Orchestration, 393.4M and $182.39. In all about 798.8M tokens and $310.53, this close not counted.
- **What did we defer to the next project?**
  - **Its first patch (user decision 2026-12-31):**
    - CI bench paths for `u16` apply with a 1D table and for the strided forms, so the gate notices a slowdown. The Apple-only tables cannot be measured on the Linux runners.
    - `apply-fuzz-tiled-share`: tiled inputs made rarer or given their own target, before the next 24-hour run.
    - Tidies: C3 per cube and one unneeded `clone` in `fuzz/fuzz_targets/compose.rs`; an exhaustive `Cube` destructure in `src/canonical.rs`; `src/compare.rs` in DEC-006's `affected_scope`; the old model names in `.repo-context.yaml`'s `tier_map`.
  - **v0.3 stays on the roadmap:** the reference WGSL shader, inversion, CLF and `.3dl`.
  - **Open questions:** six in `guidance/questions.yaml` stay open: the Resolve, Adobe and IEEE 754 documents, the CLF terms, tier-3 authorship, and `compose-chosen-domain`. None blocked v0.2.
  - **For the user, not blocking:** `gate fuzz (derived tables, 10 minutes each, then the memory bound)` and `gate agents (build and verify cold reads)` in the `main` ruleset's required checks (neither was there on 2026-12-31); Apple bench runs on two more Macs.
- **Recommendation.** Mark PROJ-002 shipped, and explore before framing the next project (user decision 2026-12-31): ask downstream users for feedback on 0.2.0, look at how the demo could improve, and choose the next scope from the roadmap on what they say.
- **Signals dispositioned at this close.** All 18 still open were walked on 2026-12-31.
  - **Accepted:** `apply-fuzz-tiled-share`.
  - **Rejected:** `disclose-test-edits` (the handoff already asks); `patch-ids-in-handback-sync-pr-body` and `template-per-cycle-read-files` (template-level, sent as feedback).
  - **Dropped, covered elsewhere or never repeated:** `runner-cpu-not-pinned`, `fuzz-limits-by-arithmetic`, `sampled-max-is-lower-bound`, `hosted-job-cap-includes-setup`, `single-target-selftest-misses-cross-target` and `grep-tab-bsd-vs-gnu`.
  - **Deferred with a trigger:** `order-mutants-first-round`, `spec-test-names-mode` and `char-class-complement` (the next parser spec); `nan-bits-differ-by-platform` (the first CPU/GPU parity spec); `compose-oracle-pairs` (the next change to that oracle).
  - **Watch:** `red-case-both-sides` and `identity-table-misses-layout-mutant` (the next project's first stage close); `solo-discipline-erosion` (its close).
- **Lessons that should update AGENTS.md, templates, or constraints?** Nothing new at this close. Five design checklist lines (11 to 15), the per-cycle read files and the release template's cut steps landed during the project. Template feedback is in `feedback/2026-12-31-template-feedback-proj-002.md`.
