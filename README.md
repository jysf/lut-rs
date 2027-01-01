# lut-rs

A small, pure-Rust library for `.cube` colour lookup tables.

`lut-rs` reads, writes, builds, evaluates and applies 1D and 3D LUTs, and is designed to be
embedded: in desktop and mobile apps, batch and server pipelines, the browser through
WebAssembly, and other crates. It does one thing — `.cube` tables — and aims to do it
small, safe and exact rather than broad.

## Numeric contract

The rules below are the whole promise; the crate does not claim more. The decision record is
[DEC-006](https://github.com/jysf/lut-rs/blob/main/decisions/DEC-006-numeric-contract-and-determinism.md).

- **Same bits everywhere.** Evaluation, applying, writing, the derived tables, `compare` and
  `canonical_bytes` use only IEEE-754 basic operations (`+ - * /`), comparisons and
  conversions. Output is bit-identical on x86_64, aarch64 and wasm32, except the bits of a NaN
  result, which arises only from non-finite input.
- **Domain mapping.** An input is mapped to the table's domain and clamped to [0, 1]; a NaN input
  reads as the domain minimum.
- **Grid nodes.** The result at a grid node is exact only where the scaled coordinate
  `s = t * (N - 1)` computes to an integer; otherwise it is within a bound that the crate's
  tests measure.
- **Integer paths.** `apply_u16` and `apply_u8` equal `apply_f32` on `v / max`, then rounding
  half up and saturating, bit for bit.
- **Strength.** A strength of 0 leaves the pixel untouched, and a strength of 1 writes the LUT's
  output as it is, bit for bit. Strength is clamped to [0, 1], and NaN counts as 0.
- **Derived tables.** `resample` to another size and `compose` are a bake of evaluation at the
  new nodes: each entry equals evaluation at its node, bit for bit (for `compose`, of the two
  cubes in turn). At the table's own size `resample` returns a copy. `lut_from_hald` keeps every
  pixel's bits.

## Encoding note

A `.cube` file has no field for the colour encoding of the data it expects. The crate records
one, in a versioned header comment (`# lut-rs v1: input=<space> output=<space>`), and never
converts between encodings. It is metadata only.

A table applied to data in another encoding gives wrong colours, even when every number is
right: a look made for display-encoded sRGB or Rec.709 input is not a look for scene-linear or
camera-log data. The input domain and the encoding are different things. The domain says which
numeric range the table covers, and the encoding says what those numbers mean.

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
- **Derive tables** from what you have:
  - `Lut3d::resample` gives the same look at a new size; at `size = k (N - 1) + 1` with `k` from
    2 to 4, up to 129, the result matches the source within `128 * f32::EPSILON * max|entry|`.
  - `compose` bakes two cubes in sequence into one 3D table; OpenColorIO's chained bake agrees
    at the nodes within 1e-6 on 11 pairs, and between nodes the difference depends on the looks
    (measured from under 4e-7 for affine pairs to 0.97 for a wide-range shaper).
  - `lut_from_hald` builds a table from a decoded Hald CLUT image (errors: `HaldError`); on
    16-bit images, results agree with ffmpeg's `haldclut` within one code at the levels tested.
- **Evaluate** a 1D table, a 3D table with `Interp::Trilinear` or `Interp::Tetrahedral`, or
  a whole `Cube` (shaper, then 3D table).
- **Apply** a cube to an interleaved pixel buffer in place with `Cube::apply_f32`, `apply_u16`
  and `apply_u8` (RGB, RGBA or BGRA, alpha untouched), or a buffer with padded rows with the
  `_strided` forms (with `Rows`), with a uniform or per-pixel `Strength` blend. The integer paths
  equal the `f32` path, then rounding.
- **Faster integer paths.** `apply_u8` reads tables built once per call, and `apply_u16` does the
  same for some tables on large buffers, with the same output bits. `apply_u16` with a 1D table
  measured 1.8 to 7.0 times faster on an Apple M4 Pro, an AMD EPYC and a Neoverse-N2
  ([`docs/benchmarks.md`](docs/benchmarks.md)).
- **Export for the GPU** with `Lut3d::to_rgba_f32`, `to_rgba_f16_bits` and
  `to_rgba_f16_bits_saturating`, with the addressing formulas and the parity tolerance
  documented.
- **Encoding metadata.** A cube can record the colour encoding it expects and produces
  (`Encoding`, `Space`) in a versioned header comment,
  `# lut-rs v1: input=<space> output=<space>`. This is metadata only: the crate never
  converts between colour encodings.
- **Hash a look** with `Cube::canonical_bytes`: one versioned byte string per look (the table,
  the encoding and the video-range flags; not the title, comments, unknown keywords or dialect),
  so a cache or asset pipeline can key LUTs by content. The caller hashes the bytes; the format is
  versioned (`Cube::CANONICAL_VERSION`) and fixed by
  [DEC-016](decisions/DEC-016-canonical-bytes-format-v1.md).
- **Compare two LUTs** with `compare` (`CompareOptions`, `Comparison`, `CompareError`): the
  maximum and p99 difference, per channel and combined, over a dense grid (68 samples per axis by
  default, chosen so the grid does not land on the nodes of common table sizes), in the tables'
  own encoding, the same bits on every target. The maximum also covers every node of each cube's
  first table. It is zero for a cube against itself and the same in either order, so a resampled,
  composed or re-exported table can be gated on it; the
  [contract](docs/api-contract.md#compare-spec-038) says where the maximum is exact and where it
  is sampled. To check that two tables are identical, compare `canonical_bytes`.
- **Checked.** All eight fuzz targets ran 24 hours clean
  ([`docs/fuzzing.md`](docs/fuzzing.md)); results agree with OpenColorIO and ffmpeg on the test
  corpus; benchmarks run in CI, with throughput recorded per CPU
  ([`docs/benchmarks.md`](docs/benchmarks.md)).
- **An example** grades video between two ffmpeg commands
  ([`examples/raw_video.rs`](examples/raw_video.rs), [`docs/video.md`](docs/video.md), which
  also says when ffmpeg alone is enough).
- **Thread-friendly.** Public types are `Send + Sync`, and output depends only on each
  input, so callers can split work across threads and get identical results.


## Install

```toml
[dependencies]
lut-rs = "0.2"
```

The crate is `no_std + alloc` and has no dependencies. `default-features` is empty; the optional
`std` feature only adds `extern crate std`:

```toml
lut-rs = { version = "0.2", default-features = false }  # no_std + alloc, the default
lut-rs = { version = "0.2", features = ["std"] }        # also links std
```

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
