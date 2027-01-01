# Changelog

All notable changes to lut-rs, newest first. Versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- `compare` could report a maximum of 0 for two tables that differ. It looked only at a grid of at most 129 points per axis, so one wrong entry in a table finer than the grid could fall between samples: in 0.2.0, one wrong entry in a 65,536-entry 1D table went unseen at 98 of 100 places. The maximum now also covers every node of each cube's first table (the 1D table, the 3D table or the shaper), so `max` and `max_combined` can be higher than in 0.2.0 and `worst` can move; a pair that passed a limit on `max` may now fail it. The p99 figures and `samples` are bit for bit as before, and no signature, option or error changed. It costs time on large tables: on an Apple M4 Pro, two 33-point tables take 6.2 to 6.6 ms at the default and two 256-point tables 276 to 282 ms (7.2 to 7.5 ms in 0.2.0). [`docs/api-contract.md`](https://github.com/jysf/lut-rs/blob/main/docs/api-contract.md) says where the maximum is exact and where it is still sampled; to check that two tables are identical, compare `canonical_bytes`.
- Documentation: the 0.2.0 notes and docs said a look baked at 17 and at 33 points agrees exactly over 17, 33, 65 and 129 samples. In 0.2.0 that held only at 17; the maximum was 0.0466 at 33, 65 and 129. It is now 0.0466 at each of these counts. The default of 68 samples shares interior sample points with tables of `67 k + 1` points (68, 135, 202, 269 and so on), not only 68, 135 and 202.
- Documentation: a NaN input reads as the domain minimum. The README and crate docs said "NaN maps to 0", which is the position in the domain, not the input value. The behaviour is unchanged.

## [0.2.0] - 2026-12-31

The second release adds derived tables, strided buffers, a numeric comparison of two LUTs and a
content hash form, and makes `apply_u8` and `apply_u16` faster with the same output bits. The new
functions follow the same numeric contract: the same bits on x86_64, aarch64 and wasm32.

### Added

#### Derived tables

- `Lut3d::resample(size, interp)`: the same look at a new 3D size, for a texture budget or to match another tool. At the table's own size it returns a copy; otherwise it samples the source at the new size's nodes over the same domain ([numeric contract](https://github.com/jysf/lut-rs/blob/main/decisions/DEC-006-numeric-contract-and-determinism.md)). When `size = k (N - 1) + 1` with `k` from 2 to 4 and `size <= 129`, the result matches the source within `128 * f32::EPSILON * max|entry|`. Refinements to larger sizes were measured above the bound (C up to about 180 at size 256) and are not bounded. A `resample` fuzz target runs in its own CI job, and the result is checked against `ociobakelut --cubesize` within 1e-6.
- `compose(first, then, size, interp)`: two cubes in sequence (1D, 3D or shaped) baked into one 3D table over the first one's input domain, for a grading or preview app that wants a single table. Each entry equals applying the two cubes in turn at its node, bit for bit; between nodes the result differs by an amount that depends on the looks (under 4e-7 for affine pairs, 0.06 to 0.32 for the corpus's ACEScg pairs, and 0.83 to 0.97 when the first cube's shaper spans a much wider range than the inputs), measured and pinned in the tests and written up in [`docs/api-contract.md`](https://github.com/jysf/lut-rs/blob/main/docs/api-contract.md). OpenColorIO's chained `ociobakelut` bakes the same table at the nodes within 1e-6 on 11 pairs. Errors are `TableError`. A `compose` fuzz target runs in CI.
- `lut_from_hald(level, rgb)`: a 3D table from the pixels of a Hald CLUT image the caller has decoded, for looks that ship as images. Level `L` (2 to 16) gives a table of size `L^2` over the unit domain from `L^6` pixels, red fastest, and every entry is its pixel bit for bit. Errors are the new `HaldError` (level out of range, wrong pixel count, non-finite value), checked in that order, the first two before anything is allocated. A table written out as a Hald image and read back is exact, and whole-image results agree with ffmpeg's `haldclut` on 16-bit images within one code at levels 2, 3, 4, 6, 8 and 16 (120 comparisons on 10 looks; [0, 1] only). A `lut_from_hald` fuzz target runs in CI.

#### Apply

- `Cube::apply_f32_strided`, `apply_u16_strided` and `apply_u8_strided`, with the new `Rows { width, height, stride }` (the stride in samples): a buffer whose rows are padded, such as a decoder's frame, applied in one call. Each equals the contiguous `apply_*` on each row's samples in turn, bit for bit, and never reads or writes the padding or anything after the last row. A stride shorter than a row, a buffer too short for its rows, and a per-pixel slice that is not one value per pixel of the image are typed errors before any write (the new `ApplyError::Stride` and `ApplyError::RowsLength`, and `StrengthLength`). The tables of the fast paths are built once per call and the `u16` threshold counts the whole image, so on an Apple M4 Pro a padded 1920 x 1080 `Rgb` frame took 2.7 to 3.0 ms (`u16`, 1,024-entry 1D table) and 1.2 to 1.3 ms (`u8`), where a loop of contiguous calls took 15 ms and 2.8 to 3.0 ms. On the same Apple M4 Pro, strided was at most 1.071 times the contiguous call on every cell measured (ranges over 20 runs, [`docs/benchmarks.md`](https://github.com/jysf/lut-rs/blob/main/docs/benchmarks.md)), and the contiguous paths did not slow (bench gate, every path at or above 0.97). [`docs/video.md`](https://github.com/jysf/lut-rs/blob/main/docs/video.md) shows it, and the `apply` fuzz target has a strided mode.

#### Compare

- `compare(a, b, &CompareOptions)`: how far two cubes differ, for gating a resampled, composed or re-exported table. It evaluates both over a grid of `samples` per axis (2 to 129, default 68, tetrahedral, over the union of the two input domains unless one is given) and returns the maximum and p99 difference per channel and combined (the largest channel difference), the sample of the worst one, and the sample count, in the tables' own encoding, with the same bits on x86_64, aarch64 and wasm32 (a digest over the 57 neighbouring corpus pairs is pinned for all three). A cube against itself gives 0 even where evaluation gives `inf`, and `compare(a, b)` equals `compare(b, a)` bit for bit. The default is 68 because a grid that lands on table nodes sees nothing between them: a look baked at 17 and at 33 points agrees exactly over 17, 33, 65 and 129 samples and differs by 0.0445 over 38, 68 or 97. On an Apple M4 Pro it takes 6 ms at the default and 40 ms at 129 samples for two 3D tables, and it uses 16 bytes a sample. It returns a `Result`, with the new `CompareError` (`samples` out of range, or a union of domains too wide). The `compose` fuzz target checks its properties.

#### Canonical bytes

- `Cube::canonical_bytes()` and `Cube::CANONICAL_VERSION`: one versioned byte string per look, for hashing and cache keys. Equal content gives equal bytes and different content different bytes, bit for bit on x86_64, aarch64 and wasm32 (a digest of the 58 corpus tables is pinned for all three). The content is the body (kind, sizes, domains, entries), the encoding and the two video-range flags; the title, comments, unknown keywords and dialect are not, so a table written with `RoundTrip` and read back keeps its bytes. Entries are kept bit for bit, so `-0.0` differs from `0.0` (it changes `apply_f32` output bits). The format, its version byte and its change policy are in [its decision record](https://github.com/jysf/lut-rs/blob/main/decisions/DEC-016-canonical-bytes-format-v1.md); the bytes for a given content never change while the version is 1. The output is about the size of the table (431,295 bytes for a 33-point table, 201 MB for a 256-point one). The `parse_write_parse` fuzz target checks it on every cube.

#### Quality

- All eight fuzz targets ran 24 hours clean.

### Changed

- `apply_u16` is faster on large buffers with the same output bits: for a buffer of at least 262,144 pixels with a 1D table (and on Apple targets also a shaped 3D table, or a plain 3D table under tetrahedral interpolation) it tables the shaper, domain mapping and cell (or the 1D table's whole result) per channel once per call on the heap (at most 960 KiB, freed before it returns, the general path if the allocation fails) and looks them up per pixel; everything else allocates nothing and runs as before. In same-job benches 1D tables were 1.8x to 7.0x faster on an Apple M4 Pro, an AMD EPYC and a Neoverse-N2; shaped tables 1.3x to 1.6x on the M4 Pro and the EPYC but 0.8x to 0.9x on the Neoverse-N2, so the 3D cases are used on Apple targets only. Every output digest is unchanged. Every table entry equals the general step on all 65,536 values for every accepted corpus table, and whole pixels equal the definition on 1,114,112 pixels per case.
- `apply_u8` is faster with the same output bits: the conversion, shaper, domain mapping and cell are tabled per channel once per call (about 7 KiB on the stack, no allocation) and looked up per pixel. On an Apple M4 Pro the bench's `tetrahedral_u8_rgb` went from about 92 to 137 MP/s and `trilinear_u8_rgb` from about 38 to 45 MP/s; every output digest is unchanged, and `apply_u8` equals the definition on all 2^24 RGB inputs for every accepted corpus table.

### Fixed

- Evaluation output is documented as finite for tables whose entries are at most `1e37` in magnitude, which covers every parsed table; a built table with larger entries can give `inf` under tetrahedral interpolation.

### Breaking / action required

None in the API (`cargo semver-checks` against 0.1.0: no major check fails). Depend on
`lut-rs = "0.2"` to get this release.

## [0.1.0] - 2026-12-16

The first release: a small, pure-Rust library for `.cube` colour lookup tables. It reads, writes,
builds, evaluates and applies them, and gives the same bits on every supported platform.

### Added

#### Reading

- Read `.cube` files in the Adobe/IRIDAS and DaVinci Resolve dialects (1D, 3D, and a 1D shaper with a 3D table) with `parse`, in lenient or strict mode.
- Each error and warning is typed and gives its line and column, and hostile sizes are refused before any allocation.

#### Writing

- Write either dialect with `write`, with fixed decimals or round-trip digits that read back bit for bit, and the same bytes on every platform.

#### Tables

- Build tables with `Lut1d` and `Lut3d`: `identity`, `bake` and `from_table`, which validate size, length and finiteness.

#### Evaluation

- Evaluate a 1D table, a 3D table with trilinear or tetrahedral interpolation, or a whole `Cube` (shaper, then 3D table).
- The numeric contract uses only IEEE-754 basic operations, so output is bit-identical on x86_64, aarch64 and wasm32 (except the bits of a NaN result, which arises only from non-finite input).

#### Apply

- Apply a cube to `f32`, `u16` and `u8` pixel buffers (RGB, RGBA, BGRA) with a uniform or per-pixel strength, leaving alpha untouched. The integer paths equal the `f32` path, then rounding half up.

#### GPU export

- Export a 3D table for the GPU as RGBA `f32` or binary16 bits, with the sampling rules and the parity tolerance documented.

#### Encoding metadata

- Record the colour encoding a table expects and produces in a versioned header comment, `# lut-rs v1: input=<space> output=<space>`. This is metadata only: the crate never converts between encodings.

#### Example and docs

- An example grades video between two ffmpeg commands, and `docs/video.md` says when ffmpeg alone is enough.
- The crate docs and the README open with the numeric contract and the encoding note.

#### Quality

- Each of the five fuzz targets ran 24 hours clean, and a 10-minute run gates every change.
- Results agree with OpenColorIO and ffmpeg on the test corpus.
- Throughput is benchmarked in CI, and a change that makes any path more than 10% slower, or moves an output bit, is stopped.
- The crate has zero runtime dependencies, is `no_std + alloc`, has `forbid(unsafe_code)`, and its MSRV is 1.90.
- Every CI gate, including the package contents and the docs build, is shown to fail on a deliberate violation.

### Breaking / action required

None; this is the first release.
