---
insight:
  id: DEC-004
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
  - "src/model/domain.rs"
  - "src/model/lut1d.rs"
  - "src/model/lut3d.rs"
  - "src/model/cube.rs"
  - "src/error.rs"
tags:
  - api
  - data-model
  - invariants
  - downstream
---

# DEC-004: Public data model: validated tables, Cube body enum, private fields, construction for downstream crates

## Decision

`Domain`, `Lut1d` and `Lut3d` have private fields and are built only through validating constructors (`identity`, `bake`, `from_table`) that reject non-finite entries, inverted or non-finite domains and out-of-range sizes with typed errors. `Cube` holds a `Body` enum (`D1`, `D3`, `Shaped { shaper, lut }`), so a shaper cannot exist without a 3D table, plus separate `video_range` metadata, `dialect`, `encoding` and round-tripped `extra` keywords. All types are `Send + Sync`, expose their table and domain by accessor, and error and kind enums are `#[non_exhaustive]`.

## Context

Downstream crates (desktop apps with GPU previews, batch pipelines, wasm builds, other crates) must build on the public types without depending on internals. The numeric contract assumes finite tables and domains; `eval` can only stay panic-free and bit-exact if construction guarantees that. The brief's first sketch let `shaper: Some(_)` combine with a 1D `main`, and had no home for the Resolve video-range flags.

## Alternatives Considered

- **Public fields everywhere**
  - Why rejected: any invariant could be broken by a caller, and every later fix would be a breaking change.
- **Unvalidated `from_table`, with `eval` defending itself**
  - Why rejected: it pushes NaN handling into every inner loop and weakens the exactness argument.
- **Keep `shaper: Option<Lut1d>` beside `main: Table`**
  - Why rejected: it represents an invalid combination and invites a runtime check.
- **Chosen: private fields, validating constructors, `Body` enum**

## Consequences

- **Positive:** a `Lut3d` that exists is valid; `eval` needs no defensive branches; downstream crates get stable accessors.
- **Negative:** callers who want to mutate a table build a new one (a `with_table` style helper may follow in a spec).
- **Neutral:** `Cube` fields stay public where no invariant crosses them (metadata); the exact visibility is settled in the table-types spec.

## Validation

The table-types spec asserts that every invalid input to a constructor returns the documented error, and that `Lut3d` and `Cube` are `Send + Sync` by a compile-time assertion. Revisit if a downstream user needs in-place mutation that a rebuild makes too slow.

## References

- Related decisions: DEC-003, DEC-005, DEC-006, DEC-008
- Related docs: `docs/data-model.md`, `docs/api-contract.md`
