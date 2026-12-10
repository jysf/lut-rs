---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-003                     # stable, zero-padded, continuous across the repo
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-07
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >-
    Makes evaluation exact and demonstrated: every LUT evaluates under the written numeric
    contract (DEC-006), bit for bit the same on x86_64, aarch64 and wasm32, and agrees with
    OpenColorIO per sample and with ffmpeg per image within bounds the architect sets from
    measurement.
  delivers:
    - "`Lut1d::eval`, `Lut3d::eval` and `Cube::eval` (shaper, then main) with trilinear and tetrahedral interpolation, NaN and out-of-domain input handled by the contract"
    - "`apply_f32`, `apply_u16` and `apply_u8` on RGB, RGBA and BGRA buffers, with uniform or per-pixel strength and `ApplyError` on a length mismatch"
    - "A stated bound at grid nodes and for identity LUTs, measured, not assumed"
    - "`eval` and `apply_*` fuzz targets that run clean in CI"
  explicitly_does_not:
    - "GPU export, benchmarks or the release (STAGE-004)"
    - "Fast integer paths, resample, compose or compare (v0.2)"
    - "Extrapolation beyond the domain: input is clamped in v0.1"
    - "Use `mul_add`, transcendental functions or SIMD intrinsics (DEC-006, DEC-003)"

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
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-003: Evaluation

## What This Stage Is

The crate learns to evaluate a LUT. By the end, `eval` maps a colour through a 1D, 3D or shaper plus 3D table with trilinear or tetrahedral interpolation exactly as DEC-006 writes it, and the `apply_*` paths run it over `f32`, `u16` and `u8` pixel buffers with a strength blend, where the integer paths equal `apply_f32` followed by quantisation bit for bit. Every claim is measured: OpenColorIO checks per sample, ffmpeg checks whole images, and a digest of evaluation output is compared across x86_64, aarch64 and wasm32 in CI.

## Why Now

STAGE-002 made a `Cube` from any `.cube` file; nothing yet uses it. STAGE-004 (GPU export, benchmarks, release) needs the evaluation path as its CPU reference and its benchmark subject. The per-sample OCIO agreement that STAGE-002 deferred (SPEC-009) lands here.

## Success Criteria

- `eval` follows DEC-006 for every table kind and both interpolations: domain mapping with clamp and NaN to the minimum, cell selection by saturating cast, trilinear in red, green, blue order, tetrahedral by the CLF Appendix A case table with one documented tie rule. Affine transforms baked into a 3D table are reproduced within a bound measured and stated for each interpolation (exact for trilinear only on the dyadic subset in `docs/api-contract.md`), and tetrahedral is exact on the neutral axis for neutral-preserving tables.
- The grid-node and identity bounds are measured and stated (closing `node-exactness-bound`): exact where `s` computes to an integer, within the stated bound elsewhere.
- OCIO agrees per sample (grid nodes, cell centres, domain edges, out-of-domain points; about 500 per file) on every corpus file it accepts, including the Resolve shaper files, and ffmpeg agrees per image at `u16` for both interpolations, each within the bound in DEC-009 as amended from measurement (`identity-baseline`, `oracle-identity-baseline`). Each comparison is shown red against a deliberate fault with a passing control.
- `apply_u16` and `apply_u8` equal `apply_f32` followed by the same quantisation, bit for bit; strength 0 is the identity and strength 1 equals the LUT; a per-pixel strength slice of the wrong length returns `ApplyError`. A digest of `eval` and `apply_*` output over a fixed sample set is identical on x86_64, aarch64 and wasm32 in CI.
- The `eval` and `apply_*` fuzz targets run 10 minutes each clean in CI, and the existing gates stay green (zero runtime dependencies, MSRV 1.90, no_std, wasm32, licence, panic lints).

## Scope

### In scope
- The STAGE-002 carry-overs, as one patch first (below).
- Domain mapping, cell selection and 1D evaluation; trilinear 3D and `Cube::eval` with the shaper; tetrahedral with the case table and tie rule.
- The OCIO per-sample oracle harness and the ffmpeg whole-image comparisons for evaluation.
- `apply_f32`, `apply_u16`, `apply_u8`; RGB, RGBA and BGRA layouts (alpha untouched); uniform and per-pixel strength; the integer rounding rule (DEC-006: half up).
- The `eval` and `apply_*` fuzz targets and a cross-platform output digest.

### Explicitly out of scope
- GPU export, benchmarks and the throughput target (STAGE-004), beyond keeping the code vectorisable.
- Fast integer paths, `resample`, `compose`, `compare` (v0.2); extrapolation beyond the domain.
- Any colour-space conversion: `encoding` stays metadata.

## Spec Backlog

Ordered. IDs are assigned by `just frame-stage STAGE-003` once you confirm the list.

- [x] SPEC-014 (shipped on 2026-12-07) [M] STAGE-002 carry-over patch: run the Linux aarch64 native oracle once, pin the corpus expected outcomes to the brief's cells and DEC-005, verify provenance rows P-01, P-02, P-08 and P-09, and the three SPEC-013 tidy-ups
- [x] SPEC-015 (shipped on 2026-12-07) [M] Domain mapping, cell selection and 1D evaluation: `Lut1d::eval` under DEC-006, NaN and out-of-domain input, the node-exactness bound measured and stated, and the cross-platform output digest (x86_64, aarch64, wasm32)
- [x] SPEC-016 (shipped on 2026-12-08) [L] Trilinear 3D and `Cube::eval`: red, green, blue order, shaper then main, affine exactness and the identity bound, `Interp`, and the `eval` fuzz target
- [x] SPEC-017 (shipped on 2026-12-08) [M] OCIO per-sample oracle: 512 samples per accepted corpus file (50 files) against OCIO 2.6.0, relative above magnitude 1 at 1e-6 with a 2 ULP shaper slack, every rule shown red; DEC-009's OCIO row amended from measurement. Follow-up: pin a negative-shaper file's slack in `persample_run_golden`
- [x] SPEC-018 (shipped on 2026-12-09) [L] Tetrahedral: the weighted-sum form of the CLF Appendix A case table with non-strict, red-first ties; ties and the neutral axis exact except the sign of a zero result; identity and affine bounds pinned; OCIO 2.6.0 tetrahedral per-sample agreement on all 50 accepted files
- [x] SPEC-019 (shipped on 2026-12-09) [M] `apply_f32`: RGB, RGBA and BGRA layouts with alpha never touched, uniform and per-pixel strength clamped with NaN as 0, the literal blend with exact ends (strength 0 bit-identical, strength 1 equals `Cube::eval`), checks before writes, `APPLY_F32_DIGEST` on three platforms except NaN bits
- [x] SPEC-020 (shipped on 2026-12-09) [L] Integer paths and ffmpeg: `apply_u16` and `apply_u8` bit-equal to `apply_f32` then quantise (half up, saturating), `APPLY_INT_DIGEST` on three platforms, ffmpeg within [-0.05, 1.05] and 1 code on 40 files under both interpolations (10 exclusions re-checked, overflow samples skipped and counted), and the `apply` fuzz target

**Count:** 7 shipped / 0 active / 0 pending

## Design Notes

- The brief's three evaluation specs (LUT-005 to LUT-007) are split seven ways because STAGE-002's oracle and fuzz work ran 1.3 to 2.7 times its estimate. Three items stay L: each pairs one rule set with the oracle that checks it, and splitting further would ship code without its check. If a design probe shows one is bigger, split it at design.
- The oracle bounds are settled at the design of the OCIO harness spec and of the integer-paths spec, each from a probe, as a DEC-009 amendment the user approves before build. Until then no spec claims agreement within a bound.
- DEC-006 is the contract. A spec that finds the contract cannot hold (an operation order that differs across platforms, a subnormal case) stops and raises it; it does not change the numerics to make a test pass.
- Use the AGENTS.md section 15 design checklist from SPEC design onward; for evaluation the nearest wrong behaviour is usually a neighbouring cell, a swapped channel order or a different tie, so every rule needs an input where those differ in the last bit.
- The cross-platform digest is the evidence for bit-identity: a hash of `eval` output over a fixed sample set, pinned in the repo and recomputed by each CI target, extended by each later spec.
- `eval` runs on hostile input (NaN, infinities, subnormals, huge domains); the panic lints and the fuzz targets are the guard, as for `parse`.

## Dependencies

### Depends on
- STAGE-002: `parse`, `write` and the corpus produce every `Cube` the evaluation specs check; STAGE-001's oracle (native and container) and table types.
- Architect decisions: `identity-baseline` and `oracle-identity-baseline` (DEC-009 amendments) before the OCIO harness and integer-paths specs are built; `tetrahedral-tie-rule` at the tetrahedral spec's design; `node-exactness-bound` is answered by the 1D evaluation spec.
- External: ACES CLF specification, Appendix A (the tetrahedral case table; facts only).

### Enables
- STAGE-004: GPU export (the CPU reference to match), benchmarks (the paths to measure) and the v0.1 release.

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m — only if this stage was
  framed with `just frame-stage`. Counts outlines whose scope held from frame to
  ship. A low number means framing ran ahead of what was knowable; a high one
  means it's paying for itself.>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** (Prompt 1d step 7) Every
  `type: lesson` signal in `/guidance/signals.yaml` owned by this stage close
  was walked — codified (at its bar), left `watch`, or dropped. No silent carry.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items — record below-bar ones as `watch` signals; don't codify yet>
