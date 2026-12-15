# lut-rs

A small, pure-Rust library for `.cube` colour lookup tables.

`lut-rs` reads, writes, builds and evaluates 1D and 3D LUTs, and is designed to be
embedded: in desktop and mobile apps, batch and server pipelines, the browser through
WebAssembly, and other crates. It does one thing — `.cube` tables — and aims to do it
small, safe and exact rather than broad.

> **Status: pre-release.** The crate is not yet on crates.io. The reader, writer, table
> types, evaluation, applying LUTs to pixel buffers and GPU table export are in place, and
> the benchmarks run in CI, with throughput recorded per CPU
> ([`docs/benchmarks.md`](docs/benchmarks.md)). The API may change until v0.1.

## Why lut-rs

| | What it means here |
|---|---|
| **Small** | Zero runtime dependencies. `no_std + alloc`; the optional `std` feature only adds `extern crate std`. |
| **Safe** | `#![forbid(unsafe_code)]`. Never panics on untrusted input: `unwrap`, indexing, `panic!` and unchecked arithmetic are denied by lint. Size limits are checked before anything is allocated. The parser is fuzzed. |
| **Exact** | One written numeric contract, using only IEEE basic operations, so evaluation is bit-identical on every supported platform. The writer is byte-stable, and `RoundTrip` precision reads back bit for bit. |
| **Checked** | Numeric claims are tested against independent oracles (ffmpeg and OpenColorIO), and each CI gate has been shown to fail on a deliberate violation. |

## Features

- **Read `.cube` files** with `parse`, in the Adobe/IRIDAS and the DaVinci Resolve
  dialects: 1D tables, 3D tables, and a 1D shaper followed by a 3D table. Lenient mode
  tolerates common defects and reports each one as a `Warning` with its line and column;
  strict mode turns them into errors. Every failure is a typed `ParseError` with a position.
- **Write `.cube` files** with `write`, in either dialect, with `Fixed(n)` decimals (default
  6) or `RoundTrip` digits. LF line endings and the same bytes on every platform.
- **Build tables** with `Lut1d` / `Lut3d`: `identity`, `bake` (sample a closure over a
  `Domain`) and `from_table` (take ownership of an existing table). Construction validates
  size, length and finiteness.
- **Evaluate** a 1D table, a 3D table with `Interp::Trilinear` or `Interp::Tetrahedral`, or
  a whole `Cube` (shaper, then 3D table).
- **Encoding metadata.** A cube can record the colour encoding it expects and produces
  (`Encoding`, `Space`) in a versioned header comment,
  `# lut-rs v1: input=<space> output=<space>`. This is metadata only: the crate never
  converts between colour encodings.
- **Thread-friendly.** Public types are `Send + Sync`, and output depends only on each
  input, so callers can split work across threads and get identical results.

Planned for v0.1: the release. Done: a 24-hour clean run of every fuzz target
([docs/fuzzing.md](docs/fuzzing.md)), benchmarks (a slowdown gate,
throughput recorded per CPU), `apply_*` over `f32`, `u16`
and `u8` pixel buffers (RGB, RGBA and BGRA, with a strength blend), and GPU table export
(`Lut3d::to_rgba_f32`, `to_rgba_f16_bits`, `to_rgba_f16_bits_saturating`) with the addressing
formulas and the parity tolerance documented.

## Usage

`lut-rs` works on bytes and values you supply; it does no file I/O and no image decoding.

```rust
use lut_rs::{
    Body, Cube, Dialect, Domain, Interp, Lut3d, ParseOptions, Precision, WriteOptions, parse,
    write,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Build a 17³ table that inverts each channel.
    let lut = Lut3d::bake(17, Domain::UNIT, |[r, g, b]| [1.0 - r, 1.0 - g, 1.0 - b])?;
    let mut cube = Cube::new(Body::D3(lut));
    cube.title = Some("invert".into());

    // Write it as Resolve-dialect text, with digits that read back exactly.
    let text = write(
        &cube,
        &WriteOptions { dialect: Dialect::Resolve, precision: Precision::RoundTrip },
    )?;

    // Read it back. Lenient mode reports tolerated defects as warnings.
    let parsed = parse(text.as_bytes(), &ParseOptions::default())?;
    for warning in &parsed.warnings {
        eprintln!("{warning:?}");
    }

    // Evaluate one colour.
    let out = parsed.cube.eval([0.25, 0.5, 0.75], Interp::Tetrahedral);
    assert_eq!(out, [0.75, 0.5, 0.25]);
    Ok(())
}
```

`ParseOptions` also sets `strict` and the largest accepted table sizes (`max_3d_size`,
`max_1d_size`), so a hostile file is rejected before it can allocate.

## Platforms

- Rust **1.90** or later (edition 2024).
- Desktop, mobile and server targets, `no_std` targets with an allocator, and
  `wasm32-unknown-unknown`. CI builds on the MSRV compiler, without `std`, and for wasm32.

## Documentation

- [`docs/architecture.md`](docs/architecture.md) — components, boundaries and data flow
- [`docs/api-contract.md`](docs/api-contract.md) — the public API and its guarantees
- [`docs/data-model.md`](docs/data-model.md) — tables, domains and the `Cube` model
- [`docs/video.md`](docs/video.md) — grading video: when ffmpeg alone is enough, and the raw-pipe example
- [`docs/brief/lut-rs-technical-brief.md`](docs/brief/lut-rs-technical-brief.md) — the original design brief
- [`decisions/`](decisions/) — design decisions (the numeric contract is DEC-006)
- [`docs/versioning.md`](docs/versioning.md), [`SECURITY.md`](SECURITY.md), [`CHANGELOG.md`](CHANGELOG.md)

Where a decision record or spec differs from the brief, the decision or spec takes precedence.

## Development

```bash
cargo test           # or: just test
just lint            # rustfmt and clippy with the deny-level panic lints
just gates           # every CI gate (MSRV, no_std, wasm32, licences, ...)
just fuzz            # fuzz the parser (needs the pinned nightly and cargo-fuzz)
```

This crate is built with a spec-driven, multi-agent workflow: projects, stages, specs and
handoffs live under `projects/`, and agents follow [`AGENTS.md`](AGENTS.md). See
[`docs/development-process.md`](docs/development-process.md) for how that works and the
commands that drive it.

## License

Licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](LICENSE-MIT))

at your option.
