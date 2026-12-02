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
| Construction | `Lut3d::identity`, `bake`, `from_table`; `Lut1d` equivalents; `size`, `domain`, `table` accessors | DEC-004 |
| Model | `Cube`, `Body`, `Encoding`, `Dialect`, `VideoRange` | DEC-004, DEC-007 |
| Reading | `parse(&[u8], &ParseOptions) -> Result<Parsed, ParseError>`; `ParseOptions { strict, max_3d_size, max_1d_size }` | DEC-005 |
| Writing | `write(&Cube, &WriteOptions) -> Result<String, WriteError>`; `Precision::{Fixed(6), RoundTrip}` | DEC-007 |
| Evaluation | `Lut3d::eval`, `Cube::eval(rgb, Interp)`; `Interp::{Trilinear, Tetrahedral}` | DEC-006 |
| Apply | `Cube::apply_f32/u16/u8`, `Layout::{Rgb, Rgba, Bgra}`, `Apply`, `Strength::{Uniform, PerPixel}` | DEC-006 |
| GPU | `to_rgba_f32`, `to_rgba_f16_bits` (errors on overflow), `to_rgba_f16_bits_saturating` | DEC-008 |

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
