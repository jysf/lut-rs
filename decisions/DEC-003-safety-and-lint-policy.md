---
insight:
  id: DEC-003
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
  - "clippy.*"
  - "src/lib.rs"
tags:
  - safety
  - lints
  - untrusted-input
---

# DEC-003: Safety policy: forbid unsafe, deny panicking paths, no panics on untrusted input

## Decision

The crate root carries `#![forbid(unsafe_code)]` and deny-level lints against panicking paths (`unwrap_used`, `expect_used`, `indexing_slicing`, `panic`, `arithmetic_side_effects`, `cast_possible_truncation` where it can hide an overflow). Public functions that take untrusted input return typed errors and never panic; size limits are enforced before any allocation. Hot loops are written with iterators and `chunks_exact`, not indexing, so the compiler can vectorise without `unsafe`.

## Context

Failures in other LUT parsers are almost all one class: a declared size overflows, followed by a bad allocation or an out-of-bounds access. The crate takes `.cube` files and pixel buffers from callers who may be processing hostile data, in servers and browsers where a panic is a denial of service. SIMD intrinsics need `unsafe` and are out of scope while this rule holds.

## Alternatives Considered

- **Allow targeted `unsafe` in hot loops**
  - Why rejected: a safe, auto-vectorisable layout is expected to meet the throughput target; `unsafe` is reconsidered only with benchmark evidence and a superseding DEC.
- **Lints as warnings**
  - Why rejected: a panic path that compiles is the failure this policy exists to prevent.
- **Chosen: forbid unsafe, deny panic lints, iterator-style hot loops**

## Consequences

- **Positive:** the property "no panic on untrusted input" is checked by the compiler as well as by fuzzing.
- **Negative:** some code is more verbose (`get`, `checked_*`, `chunks_exact`); throughput may fall short of a target, which is measured, not assumed (DEC-010). It did: see Validation.
- **Neutral:** test code may relax the lints with a scoped `#[allow]` that names the reason.

## Validation

CI runs clippy with these lints denied. If the 50 megapixels/s target proves unreachable under them, record the measurement and revisit, rather than weakening a lint silently. Revisited 2026-12-12: SPEC-024 reached 27.6 to 43.2 MP/s for tetrahedral `u16` on hosted x86_64 runners with every lint kept, and the user dropped the absolute target from DEC-010 instead of weakening a lint.

## References

- Related decisions: DEC-002, DEC-005, DEC-010
- Related constraints: `no-panics-or-unsafe`
