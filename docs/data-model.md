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
        extra: Vec~(String, String)~
    }
    class Body {
        <<enum>>
        D1(Lut1d)
        D3(Lut3d)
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

What shipped (SPEC-008): `Cube { title, comments, body, extra }` and `Body::{D1, D3}`. The fields
`encoding`, `dialect` and `video_range` and the variant `Body::Shaped` arrive with the specs that
read or write them (SPEC-009, SPEC-012); `Cube` is `#[non_exhaustive]` so they add no break, and
`Body` is deliberately not (a downstream `match` is checked by the compiler).

## Invariants

| Type | Invariant | Enforced by |
|---|---|---|
| `Domain` | every bound finite; `lo < hi` per channel (equal bounds rejected); `hi - lo` finite | `Domain::new` |
| `Lut3d` | size in [2, 256]; table length is `size^3`; every entry finite; red fastest | `identity`, `bake`, `from_table` |
| `Lut1d` | size in [2, 65536] (`u32`); table length equals size; every entry finite | `identity`, `bake`, `from_table` |
| `Body::Shaped` (SPEC-009) | a shaper only exists together with a 3D table | the enum |
| `Cube` | metadata (`title`, `comments`, `extra`, later `video_range`, `encoding`) never affects evaluation | evaluation code |

Table values may lie outside [0, 1] (HDR, negative); they are never clamped, and `-0.0`
and subnormals are stored bit for bit.

The table types' fields are private. `Cube`'s are public, because no invariant crosses them
(metadata only); `Cube::new(body)` builds one with no title, no comments and no extra keywords.
`Lut1d` and `Lut3d` expose `size()`, `domain()`, `table()` and `into_table()`; `Domain` exposes `lo()` and `hi()`.
`bake` node coordinates follow DEC-006 with the first and last nodes pinned to `lo` and `hi`.

## What `parse` stores

`title` holds the `TITLE` value without its quotes (an unquoted or unterminated one is kept as
text, with a warning). `comments` holds the text after the `#` of every comment line before the
first data row, verbatim and in file order (a comment after the first row, and a trailing
comment on a data or keyword line, are not stored). `extra` holds every unknown keyword as
`(key as spelled, rest of the line with leading spaces and tabs removed)`, repeats included, in
file order; lenient mode only, strict mode refuses unknown keywords. Keyword lines after the
first data row are ignored and not stored. The domain defaults to `[0,0,0]` and `[1,1,1]`.

## Table layout

Red varies fastest: `index = r + N*g + N*N*b`. The same order is used for the in-memory
table, the written file and the GPU export.

## Schema Evolution

Public enums and error kinds are `#[non_exhaustive]`. The encoding comment carries a
version (`# lut-rs v1:`) and canonical bytes (v0.2) are versioned for hashing.

## Data Lifecycle

Values are created by `parse`, `identity`, `bake` or `from_table`, are immutable once
built, and are dropped by the caller. Nothing is stored or cached.
