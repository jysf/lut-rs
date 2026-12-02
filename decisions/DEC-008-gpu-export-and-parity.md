---
insight:
  id: DEC-008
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
  - "src/gpu.rs"
tags:
  - gpu
  - f16
  - parity
  - wgsl
---

# DEC-008: GPU table export, f16 overflow handling and parity tolerance

## Decision

A 3D table exports as RGBA `f32` (`to_rgba_f32`) or RGBA binary16 bits, red fastest, alpha 1.0. `to_rgba_f16_bits` returns an error if any value falls outside the binary16 range; `to_rgba_f16_bits_saturating` is the explicit variant that clamps to plus or minus 65504. The recommended GPU approach fetches texels unfiltered and interpolates in the shader following DEC-006. For hardware-filtered sampling the documented coordinate is `t * (N - 1) / N + 1 / (2N)`. The published CPU/GPU parity tolerance is `|a - b| / max(|b|, 0.1) <= 0.002` with no NaN or infinity allowed.

## Context

Hardware trilinear filtering quantises weights to about 8 bits on common GPUs and only 16-bit float RGBA textures are guaranteed filterable, so filtered sampling cannot match the CPU path. The parser admits table values up to 1e37 while binary16 tops out at 65504, so an export that silently produced infinity would break the parity rule.

## Alternatives Considered

- **Always saturate**
  - Why rejected: it hides data loss; callers who accept it can say so.
- **Always return infinity for overflow**
  - Why rejected: it violates the no-infinity parity rule.
- **Chosen: error by default, explicit saturating variant**

## Consequences

- **Positive:** failure is visible; parity is checked with a published metric.
- **Negative:** callers handle a `Result` for the common f16 path.
- **Neutral:** the reference WGSL shader and the software-GPU parity test are v0.3 work.

## Validation

The GPU export spec checks f16 conversion against IEEE test vectors, both overflow behaviours, and the addressing formulas by test. Revisit when the v0.3 shader exposes a mismatch.

## References

- Related specs: GPU export (STAGE-004)
- Related decisions: DEC-004, DEC-006
- External docs: ACES CLF metric; wgpu `Features` (`FLOAT32_FILTERABLE`)
