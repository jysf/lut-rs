# API Contract

The public surface of the crate. The signatures in `docs/brief/lut-rs-technical-brief.md`
("API sketch") show the shape; this file records where decisions changed them and is the
place to keep the surface current as specs ship. It is not generated: update it in the
spec that changes the API.

## Overview

A Rust library. Versioned with semver (DEC-002). `no_std + alloc`; the optional `std`
feature adds `io::Read`/`io::Write` helpers only. Public enums and error kinds are
`#[non_exhaustive]`.

## Surface (v0.1)

| Area | Items | Decision |
|---|---|---|
| Construction | `Domain::new`, `Lut3d::identity`, `bake`, `from_table`; `Lut1d` equivalents; `size`, `domain`, `table`, `into_table` accessors | DEC-004, DEC-006 |
| Model | `Cube`, `Body`, `Encoding`, `Dialect`, `VideoRange` | DEC-004, DEC-007 |
| Reading | `parse(&[u8], &ParseOptions) -> Result<Parsed, ParseError>`; `ParseOptions { strict, max_3d_size, max_1d_size }` | DEC-005 |
| Writing | `write(&Cube, &WriteOptions) -> Result<String, WriteError>`; `Precision::{Fixed(6), RoundTrip}` | DEC-007 |
| Evaluation | `Lut3d::eval`, `Cube::eval(rgb, Interp)`; `Interp::{Trilinear, Tetrahedral}` | DEC-006 |
| Apply | `Cube::apply_f32/u16/u8`, `Layout::{Rgb, Rgba, Bgra}`, `Apply`, `Strength::{Uniform, PerPixel}` | DEC-006 |
| GPU | `to_rgba_f32`, `to_rgba_f16_bits` (errors on overflow), `to_rgba_f16_bits_saturating` | DEC-008 |

## Table types (shipped by SPEC-003)

- `Domain` (`Clone, Copy, Debug, PartialEq`; `Default` is `UNIT`): `const UNIT`,
  `new(lo, hi) -> Result<Domain, DomainError>`, `lo()`, `hi()`.
- `Lut3d` and `Lut1d` (`Clone, Debug, PartialEq`): `MIN_SIZE`, `MAX_SIZE`
  (`u16` 2 and 256 for 3D, `u32` 2 and 65 536 for 1D), `identity(size) -> Result<_, SizeError>`
  (domain `UNIT`), `bake(size, domain, f) -> Result<_, TableError>`,
  `from_table(size, domain, Box<[[f32; 3]]>) -> Result<_, TableError>`, `size()`,
  `domain()`, `table()`, `into_table()`. `bake` calls `f` once per node in table order
  (red fastest for 3D) and never after an error. A 1D entry holds the three channel values of one node.
- Errors (`#[non_exhaustive]`, `Debug, Clone, PartialEq, Eq`, `Display`, `core::error::Error`):
  `DomainError::{NonFinite, Inverted, SpanNotFinite} { channel }`,
  `SizeError::OutOfRange { size, min, max }`,
  `TableError::{Size, Length { expected, found }, NonFinite { index, channel } }`.
- Order of checks: `Domain::new` goes channel by channel (non-finite, then `lo >= hi`, then a
  non-finite span); `from_table` checks size, then length, then the first non-finite entry;
  `bake` checks size, then each result in table order.

Deviations from the brief's API sketch: `bake` returns `TableError` (the closure can produce a
non-finite value); `Domain` is built by `Domain::new`, not a struct literal; `Lut1d` sizes are
`u32` because 65 536 does not fit `u16`; `into_table` and the size constants are added.

## Errors

`ParseError { line, column, kind }` with a `#[non_exhaustive]` `kind`; warnings carry the
same position and a `WarningKind`. `Display` is one line suitable for a CLI. Constructors
return `SizeError` / `TableError`; `apply_*` returns `ApplyError` on a length mismatch;
`write` returns `WriteError`. No public function panics on any input (DEC-003).

## Guarantees

- Every `Lut1d`, `Lut3d` and `Cube` is `Send + Sync`.
- Output depends only on each pixel; splitting work across threads or row bands gives bit-identical results.
- Evaluation, writing and conversion are bit-identical on x86_64, aarch64 and wasm32 (DEC-006).

## v0.2 additions (PROJ-002)

`Lut3d::resample`, `compose`, `compare`, `lut_from_hald`, `Cube::canonical_bytes`, and
fast integer paths that reproduce the general path exactly.
