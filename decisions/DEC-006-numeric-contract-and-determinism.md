---
insight:
  id: DEC-006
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
  - "src/eval/**"
  - "src/apply/**"
tags:
  - numerics
  - determinism
  - interpolation
  - tetrahedral
  - integer-paths
---

# DEC-006: Numeric contract: domain mapping, interpolation, integer paths and determinism

## Decision

Evaluation, apply and bake paths follow the numeric contract in the technical brief, with these decisions added.

- **Domain mapping.** `t = (x - lo) / (hi - lo)`, clamped to [0, 1]; NaN maps to 0.
- **Cell selection.** `s = t * (N - 1)`; `i = min(s as u32, N - 2)` (the saturating cast is the floor because `s >= 0`); `f = s - i as f32`.
- **Trilinear.** Linear along red, then green, then blue. Each linear step, here and in 1D, is `a * (1 - f) + b * f`, evaluated as `(a * (1 - f)) + (b * f)` (decided 2026-12-07, SPEC-015).
- **Tetrahedral.** The six tetrahedra of ACES CLF Appendix A, picked by ordering the cell fractions with non-strict comparisons, red before green before blue at a tie. With `a >= b >= c` the fractions in that order and `c000`, `c1`, `c2`, `c111` the corners along that path, each channel is `(((1 - a) * c000) + ((a - b) * c1)) + ((b - c) * c2)) + (c * c111)`, evaluated left to right and never fused (decided 2026-12-08, SPEC-018). CLF writes each case as a matrix product, which fixes no floating-point form. Its strict comparisons would send a tie to its last case, outside the point's tetrahedron, so they are not followed literally. At a tie, both adjacent tetrahedra give the same result, and on the neutral axis the result is the linear step between `c000` and `c111`; both hold bit for bit except the sign of a zero result, because a zero weight times a negative corner is `-0.0` and `-0.0 + +0.0` is `+0.0` (decided 2026-12-08: the form stays branch-free).
- **Strength.** `out = in + s * (lut(in) - in)`, evaluated as `in + (s * (lut(in) - in))` and never fused, with `s` clamped to [0, 1] and NaN treated as 0. At `s = 0` the pixel is left untouched and the LUT is not evaluated; at `s = 1` the LUT's output is written as it is. The formula alone misses both ends: at `s = 1` on wide-range input, and at `s = 0` on non-finite input and on a `-0.0` sample. With the exact ends, strength 0 is the identity and strength 1 equals the LUT, bit for bit (decided 2026-12-09, SPEC-019).
- **Integer paths.** `v / max` to `f32`, evaluate, blend, clamp to [0, max], then round half up (`(x + 0.5) as u32` on a non-negative value, which equals half away from zero except that the `f32` just below 0.5 gives 1, because the addition is in `f32`). The `u8` and `u16` results equal `apply_f32` followed by the same quantisation, bit for bit. (2026-12-25, SPEC-034) `apply_u8` computes the per-channel steps once per call for the 256 sample values and looks them up per pixel; the result is unchanged and is checked on all 2^24 RGB inputs. (2026-12-26, SPEC-035) `apply_u16` does the same for buffers of at least 262,144 pixels, with its tables on the heap, for the bodies and targets where they were measured faster (1D tables everywhere; shaped and tetrahedral plain 3D tables on Apple targets); the bits do not depend on that choice; each table is checked against the general step on all 65,536 values for every accepted corpus table, which, with the shared per-pixel code, covers every input.
- **`bake` node coordinates.** Node `k` of `N` is `lo + (hi - lo) * (k as f32 / (N - 1) as f32)`, with the first and last nodes set exactly to `lo` and `hi`.
- **Resample.** (2026-12-20, SPEC-031) `Lut3d::resample(size, interp)` checks the size, returns a copy at the table's own size, and otherwise is `bake(size, domain, |c| eval(c, interp))` over the same domain. At its own size the result equals the source bit for bit. When `size = k (N - 1) + 1` with `k` from 2 to 4 and `size <= 129`, the result evaluates to the source's value within `128 * f32::EPSILON * max|entry|` (measured at most 3.53 on the corpus, and up to about 120 on random tables; SPEC-031). Refinements to larger sizes were measured above the bound (C up to about 180 at size 256) and are not bounded. At other sizes the difference depends on the look and is recorded, not bounded.
- **Compose.** (2026-12-20, SPEC-032) `compose(first, then, size, interp)` checks the size, then is `bake(size, d, |c| then.eval(first.eval(c, interp), interp))` over `first`'s input domain `d` (the shaper's for a shaped body), with no copy branch. Each entry equals sequential application at its node bit for bit. Between nodes the difference depends on the looks and is measured, not bounded: on the corpus pairs, from under 4e-7 (affine pairs) to 0.32 (a 1D legal-to-full table then an ACEScg table, size 17; sampled on T4's points, so a lower bound on the true worst), and 0.83 to 0.97 for a shaped `first` whose shaper spans [-0.0069, 222.86] (SPEC-032). OCIO's chained bake agrees with the tetrahedral result at the nodes within 1e-6 on 11 pairs.
- **Hald.** (2026-12-23, SPEC-033) `lut_from_hald(level, rgb)` checks the level (2 to 16), then the pixel count (`level^6`), both before allocating, then the first non-finite value in pixel order. The result is a size `level^2` table over the unit domain whose entry `r + N g + N^2 b` is pixel `r + N g + N^2 b` of the image read row-major (P-07: red fastest), bit for bit, with no scaling, clamping or rounding. Agreement with ffmpeg's `haldclut` is checked on 16-bit images within one code and DEC-009's round-down floor, at levels 2, 3, 4, 6, 8 and 16 (SPEC-033).
- **Node exactness.** Results at exact grid nodes are exact only when `s` computes to an integer; otherwise they are within a bound measured by the evaluation specs.
- **Determinism.** Only IEEE-754 basic operations (`+ - * /`), comparisons and conversions on evaluation, writing and conversion paths. No transcendental functions, no `mul_add`, no reliance on NaN payloads, and no `f32::floor`/`round`/`trunc` (unavailable in `core`). Output is bit-identical on x86_64, aarch64 and wasm32, except the bits of a NaN result. A NaN result arises only from non-finite input, for example `inf - inf` in a strength blend, and which NaN the hardware produces is not specified (decided 2026-12-09, SPEC-019).

## Context

The crate's main promise is exact, reproducible numerics that a shader can match. `s = t * (N - 1)` is a rounded product: with domain [0, 1], `fl(fl(k / (N - 1)) * (N - 1)) != k` for 127 of the (N, k) pairs with N <= 65 (for example N = 14, k = 7 gives 7.0000005), so unqualified claims of exactness at nodes or an identity within 1 ULP at every size are not supportable. The rounding rule and the `bake` coordinate formula are open items in the brief.

## Alternatives Considered

- **Use `mul_add` for the interpolation**
  - Why rejected: it is correctly rounded but changes the last bit and complicates matching a shader; it stays off unless a spec adopts it everywhere.
- **Round half to even for integer outputs**
  - Why rejected: no benefit for pixel data, and it needs more code on `no_std`.
- **Promise exactness at every grid node**
  - Why rejected: shown false above; a measured bound is honest.
- **Chosen: the contract above**

## Consequences

- **Positive:** one numeric path to verify; the contract is implementable without `std`; GPU and CPU references can follow the same steps.
- **Negative:** no `mul_add` and no FMA-friendly rewriting; the node bound has to be measured first; half-up rounding is not the IEEE default.
- **Neutral:** the tetrahedral case table and the node-bound values are filled in by their specs.

## Validation

Oracle agreement within the tolerances in DEC-009, `u16` bit-equal to `f32` then quantise, and bit-identical output across x86_64, aarch64 and wasm32 in CI. Revisit if any platform differs by even one bit, which is treated as a bug.

## References

- Related specs: trilinear, tetrahedral, apply paths (STAGE-003); table types (STAGE-001)
- Related decisions: DEC-002, DEC-004, DEC-008, DEC-009
- External docs: ACES Common LUT Format specification, Appendix A
