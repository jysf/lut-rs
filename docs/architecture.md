# Architecture

`docs/brief/lut-rs-technical-brief.md` is the starting design; where a `DEC-*` or a spec
differs from it, the DEC or spec takes precedence.

## Overview

`lut-rs` is a single, dependency-free Rust library crate for `.cube` colour lookup
tables. It reads and writes the format, builds 1D and 3D tables, evaluates them under a
written numeric contract, applies them to pixel buffers, and exports GPU-ready tables.
It is `no_std + alloc`, never panics on untrusted input, and produces bit-identical
output on every supported platform. Everything is pure computation on caller-supplied
bytes and slices: there is no file I/O, no image decoding and no GPU code.

## Components

```mermaid
graph TD
    Bytes["bytes (.cube text)"] --> Parse["parse (reader)"]
    Parse --> Cube["Cube (model)"]
    Cube --> Write["write (writer)"]
    Write --> Text["bytes (.cube text)"]
    Build["identity / bake / from_table"] --> Lut["Lut1d / Lut3d (validated tables)"]
    Lut --> Cube
    Cube --> Eval["eval (trilinear, tetrahedral)"]
    Eval --> Apply["apply f32 / u16 / u8"]
    Apply --> Pixels["caller pixel buffers"]
    Lut --> Gpu["GPU export (RGBA f32 / f16)"]
    Oracle["oracle harness (CI only)"] -.compares.-> Parse
    Oracle -.compares.-> Eval
    Oracle -.compares.-> Write
```

| Module (planned) | Responsibility | Decisions |
|---|---|---|
| `model/` | `Domain`, `Lut1d`, `Lut3d`, `Cube`, `Body`, `Encoding` | DEC-004, DEC-007 |
| `error.rs` | typed errors and warnings with positions | DEC-003, DEC-005 |
| `parse/` | number grammar, header, dialect detection, size limits, rows | DEC-005 |
| `write.rs` | dialects, `Fixed(6)` and `RoundTrip`, encoding comment | DEC-007 |
| `eval/` | domain mapping, cell selection, trilinear, tetrahedral, 1D | DEC-006 |
| `apply/` | pixel layouts, strength, integer quantisation | DEC-006 |
| `gpu.rs` | table export and addressing helpers | DEC-008 |

The oracle harness (`oracle/`), the test corpus (`tests/corpus/`), the fuzz crate
(`fuzz/`) and the benchmarks (`benches/`) are not part of the shipped library.

## Key Design Principles

- **Small:** empty `[dependencies]`, `no_std + alloc` (DEC-001, DEC-002).
- **Safe:** `forbid(unsafe_code)`, deny-level panic lints, limits before allocation (DEC-003, DEC-005).
- **Exact:** one normative numeric contract, only IEEE basic operations, one path for all integer widths (DEC-006).
- **Provable:** every numeric claim is checked against an independent oracle that has been shown red (DEC-009).
- **Extendable:** public types expose construction, tables and `Send + Sync` so downstream crates never depend on internals (DEC-004, DEC-011).

## Boundaries and Interfaces

- **Input boundary:** `parse(&[u8], &ParseOptions)` is the only entry that takes untrusted text. Size checks run when a size keyword is read, before allocation.
- **Pixel boundary:** `apply_*` take mutable slices and a `Layout`; alpha is never touched.
- **Output boundary:** `write` returns an owned `String`; GPU export returns owned vectors.
- **No conversion:** colour encoding is metadata only; the crate never converts between encodings.

## Data Flow

A file is parsed into a `Cube` (table plus metadata and warnings). Evaluation maps each
input channel through the domain, picks a cell, and interpolates; applying a LUT does
that per pixel and blends by strength. Output depends only on each pixel, so callers can
split work across threads or row bands and get bit-identical results.

## Deployment Topology

A library published to crates.io. It is built for desktop, mobile, server and
`wasm32-unknown-unknown` targets by the consuming application. CI builds on the MSRV
compiler, with `no_std`, and for wasm32, and runs the oracle harness in a pinned
container.

## References

- Data model: `./data-model.md`
- API contract: `./api-contract.md`
- Decisions: `/decisions/`
