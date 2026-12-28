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
        dialect: Dialect
        video_range: VideoRange
        encoding: Encoding
    }
    class Body {
        <<enum>>
        D1(Lut1d)
        D3(Lut3d)
        Shaped(shaper Lut1d, lut Lut3d)
    }
    class Dialect {
        <<enum>>
        Adobe
        Resolve
    }
    class VideoRange { input bool; output bool }
    class Encoding { input Space; output Space }
    class Lut1d { size u32; domain; table }
    class Lut3d { size u16; domain; table }
    class Domain { lo [f32;3]; hi [f32;3] }
    Cube --> Body
    Cube --> Dialect
    Cube --> VideoRange
    Cube --> Encoding
    Body --> Lut1d
    Body --> Lut3d
    Lut1d --> Domain
    Lut3d --> Domain
```

What shipped: `Cube { title, comments, body, extra }` and `Body::{D1, D3}` (SPEC-008), then
`dialect`, `video_range` and `Body::Shaped` (SPEC-009), then `encoding` (SPEC-012). `Cube` is
`#[non_exhaustive]` so a new field adds no break, and `Body` is deliberately not (a downstream
`match` is checked by the compiler).

## Invariants

| Type | Invariant | Enforced by |
|---|---|---|
| `Domain` | every bound finite; `lo < hi` per channel (equal bounds rejected); `hi - lo` finite | `Domain::new` |
| `Lut3d` | size in [2, 256]; table length is `size^3`; every entry finite; red fastest | `identity`, `bake`, `from_table` |
| `Lut1d` | size in [2, 65536] (`u32`); table length equals size; every entry finite | `identity`, `bake`, `from_table` |
| `Body::Shaped` | a shaper only exists together with a 3D table; the shaper is applied first | the enum |
| `Cube` | metadata (`title`, `comments`, `extra`, `dialect`, `video_range`, `encoding`) never affects evaluation | evaluation code |

Table values may lie outside [0, 1] (HDR, negative); they are never clamped, and `-0.0`
and subnormals are stored bit for bit.

The table types' fields are private. `Cube`'s are public, because no invariant crosses them
(metadata only); `Cube::new(body)` builds one with no title, no comments and no extra keywords,
`dialect` `Resolve` for a `Shaped` body and `Adobe` otherwise, `video_range` both false and `encoding` `Encoding::UNKNOWN`.
`Lut1d` and `Lut3d` expose `size()`, `domain()`, `table()` and `into_table()`; `Domain` exposes `lo()` and `hi()`.
`bake` node coordinates follow DEC-006 with the first and last nodes pinned to `lo` and `hi`.

## What `parse` stores

`title` holds the `TITLE` value without its quotes (an unquoted or unterminated one is kept as
text, with a warning). `comments` holds the text after the `#` of every comment line before the
first data row, verbatim and in file order, except the first well-formed `# lut-rs v1:` encoding
comment, which sets `encoding` and is not stored (a malformed one and a second one are stored and
warn `EncodingComment`; a missing one is silent and leaves `encoding` unknown; DEC-015). A comment
after the first row, and a trailing comment on a data or keyword line, are not stored. `extra` holds every unknown keyword as
`(key as spelled, rest of the line with leading spaces and tabs removed)`, repeats included, in
file order; lenient mode only, strict mode refuses unknown keywords. Keyword lines after the
first data row are ignored and not stored. The domain defaults to `[0,0,0]` and `[1,1,1]`.

## What `write` does with a `Cube` (SPEC-011)

`write` reads every field of the cube except the table's evaluation: `comments`, `title`,
`extra`, `video_range`, `encoding`, the body and its domains. It never reads `Cube::dialect`: the dialect to
write is `WriteOptions::dialect`, and `parse(write(c))` equals `c` bitwise (with `dialect` set to
the dialect written) for every cube `write` accepts with `RoundTrip`. The writer adds no field and
no `Cube` invariant. Because the fields are public, a caller can build a cube the reader could not
produce (a title with a quote, a key such as `TITLE`, a value above `1e37`, a Resolve domain that
differs by channel); the writer refuses each with a named `WriteError` instead of writing a file
that reads back differently. The refusals are listed in `docs/api-contract.md` ("Writing").

## Table layout

Red varies fastest: `index = r + N*g + N*N*b`. The same order is used for the in-memory
table, the written file and the GPU export.

## Schema Evolution

Public enums and error kinds are `#[non_exhaustive]`. The encoding comment carries a
version (`# lut-rs v1:`) and canonical bytes (v0.2, `Cube::canonical_bytes`) carry a version in
byte 4; DEC-016 records the layout, what counts as content and the change policy.

## Data Lifecycle

Values are created by `parse`, `identity`, `bake` or `from_table`, are immutable once
built, and are dropped by the caller. Nothing is stored or cached.
