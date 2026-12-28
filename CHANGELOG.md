# Changelog

All notable changes to lut-rs, newest first. Versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- `compare(a, b, &CompareOptions)`: how far two cubes differ, for gating a resampled, composed or re-exported table. It evaluates both over a grid of `samples` per axis (2 to 129, default 68, tetrahedral, over the union of the two input domains unless one is given) and returns the maximum and p99 difference per channel and combined (the largest channel difference), the sample of the worst one, and the sample count, in the tables' own encoding, with the same bits on x86_64, aarch64 and wasm32 (a digest over the 57 neighbouring corpus pairs is pinned for all three). A cube against itself gives 0 even where evaluation gives `inf`, and `compare(a, b)` equals `compare(b, a)` bit for bit. The default is 68 because a grid that lands on table nodes sees nothing between them: a look baked at 17 and at 33 points agrees exactly over 17, 33, 65 and 129 samples and differs by 0.0445 over 38, 68 or 97. It takes 6 ms at the default and 40 ms at 129 samples for two 3D tables (Apple M4 Pro), and 16 bytes a sample. It returns a `Result` (the new `CompareError`: `samples` out of range, or a union of domains too wide) where the brief said `Comparison`. The `compose` fuzz target checks its properties (SPEC-038).
- `Cube::canonical_bytes()` and `Cube::CANONICAL_VERSION`: one versioned byte string per look, for hashing and cache keys. Equal content gives equal bytes and different content different bytes, bit for bit on x86_64, aarch64 and wasm32 (a digest of the 58 corpus tables is pinned for all three). The content is the body (kind, sizes, domains, entries), the encoding and the two video-range flags; the title, comments, unknown keywords and dialect are not, so a table written with `RoundTrip` and read back keeps its bytes. Entries are kept bit for bit, so `-0.0` differs from `0.0` (it changes `apply_f32` output bits). The format, its version byte and its change policy are in DEC-016; the bytes for a given content never change while the version is 1. The output is about the size of the table (431,295 bytes for a 33-point table, 201 MB for a 256-point one). The `parse_write_parse` fuzz target checks it on every cube (SPEC-037).
- `Cube::apply_f32_strided`, `apply_u16_strided` and `apply_u8_strided`, with the new `Rows { width, height, stride }` (the stride in samples): a buffer whose rows are padded, such as a decoder's frame, applied in one call. Each equals the contiguous `apply_*` on each row's samples in turn, bit for bit, and never reads or writes the padding or anything after the last row. A stride shorter than a row, a buffer too short for its rows, and a per-pixel slice that is not one value per pixel of the image are typed errors before any write (the new `ApplyError::Stride` and `ApplyError::RowsLength`, and `StrengthLength`). The tables of the fast paths are built once per call and the `u16` threshold counts the whole image, so a padded 1920 x 1080 `Rgb` frame took 2.7 to 3.0 ms (`u16`, 1,024-entry 1D table) and 1.2 to 1.3 ms (`u8`) on an Apple M4 Pro, where a loop of contiguous calls took 15 ms and 2.8 to 3.0 ms; strided was at most 1.071 times the contiguous call on every cell measured (ranges over 20 runs, `docs/benchmarks.md`); the contiguous paths did not slow (host bench gate, every path at or above 0.97). `docs/video.md` shows it, and the `apply` fuzz target has a strided mode (SPEC-036).
- `lut_from_hald(level, rgb)`: a 3D table from the pixels of a Hald CLUT image the caller has decoded, for looks that ship as images. Level `L` (2 to 16) gives a table of size `L^2` over the unit domain from `L^6` pixels, red fastest, and every entry is its pixel bit for bit. Errors are the new `HaldError` (level out of range, wrong pixel count, non-finite value), checked in that order, the first two before anything is allocated. A table written out as a Hald image and read back is exact, and whole-image results agree with ffmpeg's `haldclut` on 16-bit images within one code at levels 2, 3, 4, 6, 8 and 16 (120 comparisons on 10 looks; [0, 1] only). A `lut_from_hald` fuzz target runs in CI (SPEC-033).
- `compose(first, then, size, interp)`: two cubes in sequence (1D, 3D or shaped) baked into one 3D table over the first one's input domain, for a grading or preview app that wants a single table. Each entry equals applying the two cubes in turn at its node, bit for bit; between nodes the result differs by an amount that depends on the looks (under 4e-7 for affine pairs, 0.06 to 0.32 for the corpus's ACEScg pairs, and 0.83 to 0.97 when the first cube's shaper spans a much wider range than the inputs), measured and pinned in the tests and written up in `docs/api-contract.md`. OpenColorIO's chained `ociobakelut` bakes the same table at the nodes within 1e-6 on 11 pairs. Errors are `TableError`. A `compose` fuzz target runs in CI.
- `Lut3d::resample(size, interp)`: the same look at a new 3D size, for a texture budget or to match another tool. At the table's own size it returns a copy; otherwise it samples the source at the new size's nodes over the same domain (DEC-006). When `size = k (N - 1) + 1` with `k` from 2 to 4 and `size <= 129`, the result matches the source within `128 * f32::EPSILON * max|entry|`. Refinements to larger sizes were measured above the bound (C up to about 180 at size 256) and are not bounded. A `resample` fuzz target runs in its own CI job, and the result is checked against `ociobakelut --cubesize` within 1e-6 (SPEC-031).

### Changed

- `apply_u16` is faster on large buffers with the same output bits: for a buffer of at least 262,144 pixels with a 1D table (and on Apple targets also a shaped 3D table, or a plain 3D table under tetrahedral interpolation) it tables the shaper, domain mapping and cell (or the 1D table's whole result) per channel once per call on the heap (at most 960 KiB, freed before it returns, the general path if the allocation fails) and looks them up per pixel; everything else allocates nothing and runs as before. In same-job benches 1D tables were 1.8x to 7.0x faster on an Apple M4 Pro, an AMD EPYC and a Neoverse-N2; shaped tables 1.4x to 1.6x on the M4 Pro and the EPYC but 0.8x on the Neoverse-N2, so the 3D cases are used on Apple targets only. Every output digest is unchanged. Every table entry equals the general step on all 65,536 values for every accepted corpus table, and whole pixels equal the definition on 1,114,112 pixels per case (SPEC-035).
- `apply_u8` is faster with the same output bits: the conversion, shaper, domain mapping and cell are tabled per channel once per call (about 7 KiB on the stack, no allocation) and looked up per pixel. On the Apple M4 Pro host the bench's `tetrahedral_u8_rgb` went from about 92 to 137 MP/s and `trilinear_u8_rgb` from about 38 to 45 MP/s; every output digest is unchanged, and `apply_u8` equals the definition on all 2^24 RGB inputs for every accepted corpus table (SPEC-034).
- Build and verify sessions now start from a short per-cycle read file (`guidance/cycles/build.md`, `verify.md`) and the `AGENTS.md` sections it names, instead of all of `AGENTS.md`: about 16,300 tokens per cycle, down from 36,529. A new `agents` gate checks the read files and keeps each read under 38,000 bytes (DEC-004, SPEC-030).
### Fixed

- The resample, compose and Hald oracles now check their lists by content, not only by count: a hash of each list and the exact sizes or levels that ran are pinned in `oracle/LIST_PINS`, so a repeated or swapped row fails. The ffmpeg-side fault hook is now checked on native runs too. `compose` is tested at size 256 (its fuzz target cannot reach that size under the 2 MiB fuzz allocation limit, DEC-014). CI uninstalls a half-updated stable toolchain before installing it. Evaluation output is documented as finite for tables whose entries are at most `1e37` in magnitude, which covers every parsed table; a built table with larger entries can give `inf` under tetrahedral interpolation, and the eval fuzz target no longer asserts otherwise (PATCH-004).
- The agents check now fails when a cycle file has a second `just agents-section` line, names a sections file other than the one its line writes, or has lost the rules moved into it. Its budget is 42,000 bytes, about 19,000 tokens, which leaves room for the next brief or constraint entry. A self-test case now shows the `package` check leaves the checkout's `Cargo.toml` unchanged (PATCH-003).
- The licence check now covers dev-dependencies too: cargo-deny skips them, so the gate also checks a copy of the manifest with them renamed to build-dependencies, and it refuses manifests it cannot rename safely (DEC-001, SPEC-029).
- The release checks now fail when a published file is packaged only because cargo adds it on its own (`readme`, `license-file`) rather than because `include` names it, and when crate docs link to a repository-relative path that would break on docs.rs (SPEC-028).
- The benchmark gate no longer fails when `parse_65` runs slower only because unchanged code moved in the binary: its speed is now reported, not gated, and its output is still checked (DEC-010, PATCH-002).
- The benchmark gate's self-test no longer fails when a third path happens to run slower, and it now shows the comparison table when it fails (PATCH-002).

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
