# Data Model

The crate has no persistent data. This document describes the in-memory types and their
invariants (DEC-004). Signatures live in `./api-contract.md`.

## Types

```mermaid
classDiagram
    class Cube {
        title: Option~String~
        comments: Vec~String~
        body: Body
        encoding: Encoding
        dialect: Dialect
        video_range: VideoRange
        extra: Vec~(String, String)~
    }
    class Body {
        <<enum>>
        D1(Lut1d)
        D3(Lut3d)
        Shaped(shaper Lut1d, lut Lut3d)
    }
    class Lut1d { size u32; domain; table }
    class Lut3d { size u16; domain; table }
    class Domain { lo [f32;3]; hi [f32;3] }
    Cube --> Body
    Body --> Lut1d
    Body --> Lut3d
    Lut1d --> Domain
    Lut3d --> Domain
```

## Invariants

| Type | Invariant | Enforced by |
|---|---|---|
| `Domain` | every bound finite; `lo < hi` per channel (equal bounds rejected); `hi - lo` finite | `Domain::new` |
| `Lut3d` | size in [2, 256]; table length is `size^3`; every entry finite; red fastest | `identity`, `bake`, `from_table` |
| `Lut1d` | size in [2, 65536] (`u32`); table length equals size; every entry finite | `identity`, `bake`, `from_table` |
| `Body::Shaped` | a shaper only exists together with a 3D table | the enum |
| `Cube` | metadata (`title`, `comments`, `extra`, `video_range`, `encoding`) never affects evaluation | evaluation code |

Table values may lie outside [0, 1] (HDR, negative); they are never clamped, and `-0.0`
and subnormals are stored bit for bit.

Fields are private. `Lut1d` and `Lut3d` expose `size()`, `domain()`, `table()` and `into_table()`; `Domain` exposes `lo()` and `hi()`.
`bake` node coordinates follow DEC-006 with the first and last nodes pinned to `lo` and `hi`.

## Table layout

Red varies fastest: `index = r + N*g + N*N*b`. The same order is used for the in-memory
table, the written file and the GPU export.

## Schema Evolution

Public enums and error kinds are `#[non_exhaustive]`. The encoding comment carries a
version (`# lut-rs v1:`) and canonical bytes (v0.2) are versioned for hashing.

## Data Lifecycle

Values are created by `parse`, `identity`, `bake` or `from_table`, are immutable once
built, and are dropped by the caller. Nothing is stored or cached.
