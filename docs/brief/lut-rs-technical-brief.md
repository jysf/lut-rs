# lut-rs: technical brief

**Status:** proposed, for the first project in this repository.
**Scope of this document:** what `lut-rs` is, what it guarantees, and what each release
contains. It describes the crate only.
**Precedence:** this brief is the starting point and is not kept in sync after
2026-12-02. Where a decision record (`decisions/DEC-*`) or a spec differs from it, the
DEC or spec takes precedence.

## Summary

`lut-rs` is a small, pure-Rust library for colour lookup tables in the `.cube` format.
It reads, writes, builds and applies 1D and 3D LUTs, and it is designed to be embedded:
in desktop and mobile apps, batch and server pipelines, the browser through WebAssembly,
and other crates that build on it.

It doesn't try to beat larger colour toolkits on breadth. It competes on five properties:

| Property | What it means here |
|---|---|
| **Small** | Zero runtime dependencies, `no_std + alloc`, a few thousand lines |
| **Safe** | `#![forbid(unsafe_code)]`, never panics on hostile input, size limits checked before allocating, fuzzed |
| **Exact** | Documented numerics, bit-identical output on every supported platform, byte-stable writer |
| **Fast** | Benchmarked against stated throughput targets from the first release |
| **GPU-ready** | A specified table layout and interpolation that a shader can reproduce within a published tolerance |

## Goals

1. Parse `.cube` files in both common dialects (Adobe/IRIDAS and Resolve), strictly or
   leniently, with precise errors and no panics.
2. Write `.cube` files byte-for-byte deterministically.
3. Evaluate 1D and 3D LUTs with trilinear and tetrahedral interpolation, exactly as
   documented.
4. Apply LUTs to `f32`, `u16` and `u8` RGB buffers, with a strength blend and an
   optional per-pixel mask.
5. Build LUTs from closures or raw tables, and combine, resample and compare them.
6. Export tables in GPU-ready layouts, with an interpolation specification that shaders
   can match.
7. Be easy to build on: public types expose what downstream crates need, so they never
   depend on internals.

## Non-goals

- Colour-space conversion. `lut-rs` records what encoding a LUT expects and produces, as
  metadata, and never converts.
- Image decoding or encoding, file I/O, or GPU code.
- An expression language, perceptual image metrics, or look authoring and fitting.
  These belong to downstream tools built on top of `lut-rs`.
- Formats beyond `.cube` in the first releases. Hald CLUT input is supported from
  already-decoded pixels; CLF and `.3dl` are later candidates.

## Design rules

- **Zero runtime dependencies.** `[dependencies]` stays empty. Dev-dependencies are fine.
- **`no_std + alloc`.** An optional `std` feature may add `io::Read`/`io::Write`
  helpers. The core takes `&[u8]` and returns owned values.
- **`#![forbid(unsafe_code)]`**, with deny-level lints against panicking paths
  (`unwrap_used`, `expect_used`, `indexing_slicing`, `panic`, and arithmetic overflow).
- **No panics on untrusted input.** Typed errors with line and column; size limits
  enforced before any allocation; fuzz targets from the first release.
- **Licence:** MIT OR Apache-2.0.
- **Toolchain:** Rust edition 2024, MSRV 1.90 (`rust-version = "1.90"`), checked by a CI
  job that builds and tests on exactly that compiler. Raising it is a deliberate,
  changelogged decision.
- **Provenance:** every algorithm cites a published, non-copyleft source in a provenance
  ledger. No copyleft implementation is read for anything that ships. External tools may
  be *run* as test oracles but never linked or read.
- **Oracles are shown red:** every oracle comparison ships with a deliberate fault that
  must fail and a control that must pass.
- **Thread-friendly:** all LUT types are `Send + Sync`. Output depends only on each
  pixel, so callers can split work across threads or row bands and get bit-identical
  results.

## Releases

### v0.1: safe and exact

- `.cube` reader: 1D, 3D, Resolve 1D shaper + 3D; both dialects; strict and lenient
  modes; size limits.
- `.cube` writer: Adobe or Resolve dialect, byte-stable.
- Trilinear (1D and 3D) and tetrahedral (3D) evaluation.
- Apply paths for `f32`, `u16` and `u8`; RGB, RGBA and BGRA layouts with alpha
  untouched; uniform or per-pixel strength.
- `identity`, `bake` from a closure, and construction from a raw table.
- Encoding metadata comment (read and write).
- GPU table export (RGBA `f32` and RGBA `f16` bits) and the interpolation specification.
- Oracle harness, test corpus, fuzz targets and benchmarks with throughput targets.

### v0.2: fast and flexible

- `resample` to a new 3D size.
- `compose`: shaper + 3D into one 3D, or one 3D after another.
- Precomputed fast paths for `u8` and `u16` input, bit-identical to the general path.
- Hald CLUT input from already-decoded pixels (no image dependency).
- LUT comparison: maximum and p99 numeric difference, per channel and combined, over a
  dense sample, measured in the LUTs' own encoding. Perceptual colour differences need a
  colour-space conversion and are left to downstream code.
- Canonical bytes for hashing (versioned).

### v0.3 and later

- A reference WGSL shader for 3D evaluation, with CPU/GPU parity tests run on a software
  GPU adapter in CI.
- Inversion where possible, flagged where not.
- CLF and `.3dl`, if there is demand.

## The format

### Facts from the specification

The format is defined by Adobe's *Cube LUT Specification* version 1.0 (2013). This crate
relies on the facts it states and does not reproduce its text or sample code.

- Keywords each sit on their own line, at most once, all before table data.
  `TITLE` is quoted text. `DOMAIN_MIN` defaults to `0 0 0` and `DOMAIN_MAX` to `1 1 1`;
  each lower bound must be below its upper bound.
- `LUT_1D_SIZE` is in [2, 65536]; `LUT_3D_SIZE` is in [2, 256].
- Table data is in red-fastest order: index = r + N·g + N²·b.
- Numbers are signed decimals with an optional exponent; `.75` is valid; magnitudes up
  to 1e37.
- Comment lines start with `#`, have no leading whitespace, and may appear anywhere.
  Spaces and tabs separate fields; keyword and data lines may have leading and trailing
  whitespace.
- Lines are separated by LF (files using CR are not valid), are at most 250 bytes, and use
  printable ASCII plus tab. A final newline is recommended but not required.
- The specification recommends tetrahedral interpolation for 3D LUTs and linear for 1D.
- It leaves undefined: out-of-domain input, blank lines, trailing data, keyword case,
  and whether 1D and 3D tables can coexist.

### Dialects

| | Adobe/IRIDAS | Resolve |
|---|---|---|
| Input range | `DOMAIN_MIN` / `DOMAIN_MAX`, per channel | `LUT_1D_INPUT_RANGE` / `LUT_3D_INPUT_RANGE`, one min/max pair |
| 1D and 3D in one file | Not allowed | 1D shaper applied before the 3D |
| Comments | Whole lines, anywhere in the file | Before the header |
| Video-range flags | None | `LUT_IN_VIDEO_RANGE`, `LUT_OUT_VIDEO_RANGE` |

Both dialects parse into one model that records which dialect was read. The writer
always emits one dialect explicitly.

**Dialect detection.** The dialect is decided from the keywords present, before any
dialect-dependent rule applies:

- Any `LUT_1D_INPUT_RANGE`, `LUT_3D_INPUT_RANGE`, `LUT_IN_VIDEO_RANGE` or
  `LUT_OUT_VIDEO_RANGE` keyword, or both `LUT_1D_SIZE` and `LUT_3D_SIZE` in one file,
  means Resolve.
- Otherwise, a `DOMAIN_MIN` or `DOMAIN_MAX` keyword, or no dialect-specific keyword at
  all, means Adobe.
- A file that mixes the two key sets is a lenient warning (the Resolve keywords win) and a
  strict error.

An Adobe-dialect file with both size keywords therefore cannot occur: by this rule it is
a Resolve file with a shaper.

### Reader behaviour

The default reader is lenient and returns warnings; `strict` turns warnings into errors.

| Case | Lenient | Strict |
|---|---|---|
| `DOMAIN_*` and `*_INPUT_RANGE` | Accept both with a warning; normalise to a per-channel domain | Error (DEC-005) |
| min ≥ max in a domain | Error | Error |
| 1D shaper + 3D | Accept as `shaper` | Accept as `shaper` (the Resolve dialect) |
| Size outside the spec range or above `max_*_size` | Error, before allocating | Error |
| Whole-line comments, including between data rows | Accept; keep header comments, drop data comments | Accept (the spec allows comment lines anywhere) |
| Indented comment (leading space or tab before `#`) | Accept, warn | Error (the spec says a comment line has no leading space) |
| Trailing comment after data on the same line | Accept, strip, warn | Error (not a keyword, comment or data line) |
| Blank lines | Accept | Accept, warn (the spec excludes them only by implication) |
| Leading or trailing spaces/tabs on keyword and data lines | Accept | Accept (the spec allows them) |
| Repeated keyword | Error | Error |
| Unknown keywords | Keep as `(key, rest)`, warn, round-trip | Error |
| Unquoted `TITLE` | Accept, warn | Error |
| CRLF or lone CR | Accept, warn | Error (the spec is LF-only) |
| Leading UTF-8 BOM | Strip, warn | Error |
| Non-ASCII outside comments and `TITLE` | Error | Error |
| Line longer than 250 bytes | Accept, warn | Error |
| Row count ≠ N or N³ | Error with expected and found; no partial LUT | Error |
| Keyword after data | Warning | Error |
| No trailing newline | Accept | Accept |
| Out-of-range table values (HDR, negative) | Keep; never clamp table entries | Keep |
| Keyword case | Accept any case, warn (DEC-005) | Upper case only; otherwise error (DEC-005) |

**Line length.** The 250-byte limit does not count the line terminator (LF or CRLF); decided 2026-12-04.

**Number grammar.** Numbers are parsed by this crate's own grammar, not passed directly
to `str::parse::<f32>`, which accepts `nan`, `inf`, `infinity`, a leading `+`, `5.` and
`007`, and rejects surrounding whitespace. Accepted: an optional `-` (and `+` in lenient
mode), digits with an optional fraction or a leading `.`, and an optional `e`/`E`
exponent. Rejected: NaN, infinity, hexadecimal, and magnitudes above 1e37. Each token is
validated, then converted with the standard correctly rounded conversion.

**Size limits.** `ParseOptions` defaults to `max_3d_size = 65` (about 3.3 MB of `f32`
RGB) and `max_1d_size = 65536`. Callers that need larger tables raise the limit up to the
spec maximum of 256 (about 200 MB). The limit is checked when the size keyword is read,
before any allocation, and the declared row count is checked against the data present.

## API sketch

Signatures show the shape, not final code.

```rust
#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;

pub struct Cube {
    pub title: Option<String>,
    pub comments: Vec<String>,          // header comments, round-tripped
    pub body: Body,                     // a shaper can only exist together with a 3D table
    pub encoding: Encoding,             // metadata only
    pub dialect: Dialect,               // as read
    pub video_range: VideoRange,        // LUT_IN_VIDEO_RANGE / LUT_OUT_VIDEO_RANGE; metadata only,
                                        // read and written, never used by evaluation
    pub extra: Vec<(String, String)>,   // unknown keywords, round-tripped
}
pub enum Body {
    D1(Lut1d),
    D3(Lut3d),
    Shaped { shaper: Lut1d, lut: Lut3d }, // Resolve: 1D shaper applied before the 3D table
}

impl Lut3d {
    pub fn identity(size: u16) -> Result<Self, SizeError>;
    pub fn bake(size: u16, domain: Domain, f: impl FnMut([f32; 3]) -> [f32; 3]) -> Result<Self, SizeError>;
    pub fn from_table(size: u16, domain: Domain, rgb: Box<[[f32; 3]]>) -> Result<Self, TableError>; // red fastest
    pub fn size(&self) -> u16;
    pub fn domain(&self) -> Domain;
    pub fn table(&self) -> &[[f32; 3]];                       // red fastest
    pub fn eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3];
    pub fn to_rgba_f32(&self) -> Vec<f32>;                    // GPU layout, alpha = 1.0
    pub fn to_rgba_f16_bits(&self) -> Result<Vec<u16>, F16Overflow>;           // IEEE binary16, round to nearest even;
                                                                              // errors if any value exceeds the f16 range
    pub fn to_rgba_f16_bits_saturating(&self) -> Vec<u16>;                    // explicit variant: clamps to ±65504
}

pub fn parse(src: &[u8], opts: &ParseOptions) -> Result<Parsed, ParseError>;
pub struct Parsed { pub cube: Cube, pub warnings: Vec<Warning> }
pub struct ParseOptions { pub strict: bool, pub max_3d_size: u16, pub max_1d_size: u32 } // defaults: false, 65, 65536

pub fn write(cube: &Cube, opts: &WriteOptions) -> Result<String, WriteError>;
pub struct WriteOptions { pub dialect: Dialect, pub precision: Precision } // Fixed(6) | RoundTrip

impl Cube {
    pub fn eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3];           // shaper, then main
    pub fn apply_f32(&self, px: &mut [f32], layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
    pub fn apply_u16(&self, px: &mut [u16], layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
    pub fn apply_u8 (&self, px: &mut [u8],  layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
}
pub enum Interp { Trilinear, Tetrahedral }
pub enum Layout { Rgb, Rgba, Bgra }                                          // alpha untouched
pub struct Apply<'m> { pub interp: Interp, pub strength: Strength<'m> }
pub enum Strength<'m> { Uniform(f32), PerPixel(&'m [f32]) }

// v0.2
impl Lut3d { pub fn resample(&self, size: u16, interp: Interp) -> Result<Lut3d, TableError>; }  // (SPEC-031)
pub fn compose(first: &Cube, then: &Cube, size: u16, interp: Interp) -> Result<Lut3d, TableError>;  // (SPEC-032)
pub fn compare(a: &Cube, b: &Cube, opts: &CompareOptions) -> Comparison;     // max, p99
pub fn lut_from_hald(level: u16, rgb: &[[f32; 3]]) -> Result<Lut3d, HaldError>;  // (SPEC-033)
impl Cube { pub fn canonical_bytes(&self) -> Vec<u8>; }                     // versioned, for hashing
```

**Errors.** `ParseError { line, column, kind }` with a `#[non_exhaustive]` `kind`:
`BadKeyword`, `BadNumber`, `SizeOutOfRange`, `TooLarge`, `RowCount { expected, found }`,
`DomainInverted`, `ConflictingSize`, `LineTooLong`, `NonAscii`. `Display` gives one line
suitable for a CLI. Warnings carry the same position and a `WarningKind`.

## Numeric contract

This section is normative. Implementations, the reference shader and the tests all follow
it.

**Domain mapping (per channel).** `t = (x − lo) / (hi − lo)`, then clamp `t` to [0, 1].
NaN input maps to `t = 0` (the domain minimum). Clamping means input outside the domain
is clipped. That is correct for display-referred looks fed with [0, 1] input, but it
discards highlight and wide-gamut information if a LUT is applied at the wrong stage of a
pipeline. Choosing the stage, and a domain wide enough for the data, is the caller's
responsibility; the documentation says so.

**Output range.** The `f32` path never clamps its output: values below 0 or above 1 that
the table produces are returned as they are. Only the `u8` and `u16` paths saturate, when
they quantise.

**Cell selection.** For a table of size N: `s = t · (N − 1)`, `i = min(floor(s), N − 2)`,
`f = s − i`. Input at the top of the domain therefore lands in the last cell with
`f = 1`. Float-to-integer conversion saturates, so index arithmetic can't panic.
`f32::floor`, `round`, `trunc` and `mul_add` are not available in `core`, so the code
computes `floor(s)` with a saturating `as u32` cast (valid because `s ≥ 0` after the
clamp) and implements rounding by an explicit add-and-cast, with the tie rule fixed in
the apply-paths spec.

**Node exactness.** `s = t · (N − 1)` is a rounded product, so an input that is a grid
node in exact arithmetic does not always give an integer `s` in `f32`. With domain
[0, 1], `fl(fl(k/(N−1)) · (N−1)) ≠ k` for 127 of the (N, k) pairs with N ≤ 65, for
example N = 14, k = 7 gives `s = 7.0000005`. Exactness at grid nodes is therefore
guaranteed only when `s` computes to an integer; otherwise the result is within a bound
that the evaluation specs measure and state.

**Trilinear.** Linear interpolation along red, then green, then blue, in that order. The
order is part of the contract because it affects the last bit.

**Tetrahedral.** The cell is split into six tetrahedra along its main diagonal; the
ordering of the fractions `fr`, `fg`, `fb` picks one, and the result is a weighted sum of
four corners. The exact case table and operation order are fixed in the tetrahedral spec,
citing the ACES CLF specification (Appendix A). On the neutral axis (r = g = b) only the
two diagonal corners carry weight.

**1D.** Linear interpolation per channel with the same domain mapping and cell selection.

**Strength.** `out = in + s · (lut(in) − in)`, computed in the LUT's input encoding, with
`s` clamped to [0, 1] and NaN treated as 0. A per-pixel strength slice must match the
pixel count, or the call returns `ApplyError`.

**Integer paths.** `u8` and `u16` values convert to `f32` by `v / max`, evaluate, blend,
then round to nearest and saturate. The result must equal `apply_f32` followed by the same
quantisation, bit for bit, so there is one numeric path to verify. The v0.2 fast paths
must reproduce it exactly.

**Determinism.** Only IEEE-754 basic operations (`+ − × ÷`), comparisons and conversions
are used on evaluation, writing and conversion paths. No `powf`, `exp`, `ln` or other
transcendental functions, and no `mul_add`, unless a spec adopts it everywhere (it is
correctly rounded, but must be used consistently). NaN payloads are never relied on.
Output is bit-identical on x86_64 and aarch64. wasm32 is a goal and is tested in CI.

**Writer.** `Fixed(6)` emits six decimals by default; `RoundTrip` emits enough
significant digits for exact `f32` round-trip. LF line endings only. Output bytes are
identical across platforms.

## Colour-encoding metadata

`.cube` has no field for colour encoding. `lut-rs` reads and writes one structured,
versioned header comment, which other tools ignore:

```text
# lut-rs v1: input=display/srgb/srgb output=display/srgb/srgb
```

It maps to `Encoding { input: Space, output: Space }`, where `Space` is `Unknown`,
`Display { primaries, transfer }`, `Log(curve)` or `SceneLinear { primaries }`. A missing
or malformed comment means `Unknown` plus a warning, never an error. The crate never
converts between encodings. Most creative looks expect display-encoded sRGB/Rec.709
input, and the documentation says so prominently.

The input domain and the encoding are different things: the domain says which numeric
range the table covers, and the encoding says what those numbers mean. A LUT can be
numerically correct and still look wrong if it is applied to data in another encoding or
at another stage of a pipeline (scene-linear, camera log and display-referred LUTs are
not interchangeable). Tone mapping, transfer functions and gamut mapping are separate
operations that belong before or after a LUT, outside this crate.

## GPU parity

Parity means the GPU reproduces the CPU evaluation of the same LUT. It says nothing about
whether the LUT is being applied in the right place in a colour pipeline.

Hardware texture filtering is too coarse to match the CPU path: trilinear filtering
quantises interpolation weights to about 8 bits on common GPUs, and only 16-bit float
RGBA textures are guaranteed to be filterable. So the recommended GPU approach is to
fetch texels **unfiltered** and interpolate in the shader, following the numeric
contract above.

`lut-rs` supports that by:

- exporting the 3D table as RGBA `f32` or RGBA `f16` bits, red fastest, alpha set to 1.0
  (there is no three-channel float texture format);
- documenting texel addressing. For hardware-filtered sampling, coordinates need the
  texel-centre correction `coord = t · (N − 1)/N + 1/(2N)`; for unfiltered fetches, use
  the integer cell index directly;
- publishing the parity tolerance used in tests: `|a − b| / max(|b|, 0.1) ≤ 0.002` (the
  ACES CLF metric), with no NaN or infinity allowed;
- from v0.3, shipping a reference WGSL shader tested against the CPU path.

## Performance

**Targets (to recalibrate after the first benchmark):**

| Path | Target |
|---|---|
| Tetrahedral, `u16` RGB, single core, recent x86-64 desktop | ≥ 50 megapixels/s |
| Same, aarch64 (Apple silicon class) | Reported, target set after the first run |
| `f32` path | Reported, within 2× of `u16` |
| Parse a 65³ file | Reported |

Benchmarks are part of v0.1 and run in CI to catch regressions. SIMD intrinsics are out
of scope while `forbid(unsafe_code)` holds; code is written so the compiler can
vectorise it.

## Security

Failures found in other LUT parsers are almost all one class: a declared size overflows,
then a bad allocation or an out-of-bounds access follows. The tests and fuzz seeds cover:

- huge or overflowing sizes (for example `LUT_3D_SIZE 1024` and `4194304`);
- overflow of size³ × 3 in any integer width;
- more or fewer rows than declared;
- repeated or conflicting size keywords;
- NaN, infinity and out-of-range numbers;
- pixel values outside the expected range feeding an index;
- overlong lines, non-ASCII bytes and truncated files.

**Fuzz targets (cargo-fuzz):** `parse` on arbitrary bytes in both modes, which must not
panic or allocate beyond the configured limit; parse → write → parse equality; `eval` on
arbitrary `f32` triples (NaN, ±inf, subnormals) with small arbitrary LUTs and domains;
`apply_*` with arbitrary buffer lengths, layouts and strength slices; and in v0.2,
`resample`, `compose` and `lut_from_hald`. A structure-aware generator complements raw
bytes, and both are seeded from the corpus.

## Verification

**External oracles,** run in a pinned CI container and never at `cargo test` time:

- **ffmpeg `lut3d` / `lut1d`** (run only, never read): whole-image comparisons on 16-bit
  and float pixel formats, trilinear and tetrahedral selected explicitly.
- **OpenColorIO** (`ociochecklut`, `ocioconvert`, Python bindings): per-sample values at
  grid nodes, cell centres, domain edges and out-of-domain points, and accept/reject
  behaviour for both dialects.

**Rust reference implementations, as dev-dependencies only** (never runtime
dependencies; each audited for licence before use):

- **`lut-cube`** (MIT, parser only): differential fuzzing of accept/reject decisions and
  parsed values. Disagreements are triaged, not assumed to be our bugs.
- **`ocio`** (BSD-3-Clause, a pure-Rust OpenColorIO port that also generates WGSL):
  a second per-sample oracle and a reference point for GPU shader output. Its numerical
  equivalence to C++ OpenColorIO is checked on a sample set before it is relied on.

**Optional, macOS only:** Core Image's `CIColorCubeWithColorSpace` as an informal
comparison, once its interpolation, working-space conversion and extrapolation behaviour
are understood. It is not a release gate.

**Tolerances** (to tighten after the first CI run):

| Comparison | Tolerance |
|---|---|
| vs OCIO, same interpolation, `f32` | ≤ 1×10⁻⁶ relative above magnitude 1 (absolute below), per sample; a file with a 1D shaper also gets a 2 ULP slack on the shaper's output (DEC-009) |
| vs ffmpeg, same interpolation, `u16` | ffmpeg rounds down: lut-rs's `f32` output × 65535 minus ffmpeg's code within [−0.05, 1.05], and `apply_u16` within 1 code; samples whose output × 65535 is non-finite or at least 2^31 in magnitude are skipped and counted (DEC-009) |
| Any interpolation at grid nodes | Exact when `s` computes to an integer; otherwise within the bound measured in the evaluation specs |
| `u16` path vs `f32` then quantise | Bit-equal |
| CPU vs GPU reference shader | CLF metric ≤ 0.002 |

**Property tests (in-crate):** identity LUTs return their input within a bound measured
in the trilinear spec and then stated (1 ULP is expected at sizes where N − 1 is a power
of two, and is not assumed elsewhere); `parse(write(c)) == c` with `RoundTrip`; tetrahedral is exact on the neutral axis
for neutral-preserving LUTs; strength 0 is the identity and strength 1 equals the LUT;
affine transforms baked into a 3D LUT are reproduced within a stated bound, exactly on a
dyadic subset.

**Corpus:**

1. **Synthetic, committed:** identities at 2, 17, 33 and 65; analytic transforms baked by
   the crate (channel swap, invert, gamma, a saturation matrix); one minimal file per
   reader-behaviour row.
2. **Tool-generated, committed:** LUTs baked with OCIO tools in both dialects, with and
   without a shaper; each with a sidecar recording the command.
3. **Permissive third-party, committed:** only files with a confirmed per-file
   redistribution licence, with attribution in `tests/corpus/NOTICE`.
4. **Fetched, never committed:** freely downloadable but non-redistributable LUTs, pulled
   by a script and run only where a local cache exists. The suite must pass without them.

## Provenance

The maintained copy is `docs/provenance.md`; this table is the starting point it was built from.

| Algorithm or fact | Source | Terms |
|---|---|---|
| `.cube` format facts | Adobe *Cube LUT Specification* 1.0 (2013) | CC BY-NC-SA 3.0 document; facts only; its text, illustrations and Annex B sample code are not used |
| Resolve extensions (`*_INPUT_RANGE`, shaper, video-range flags) | Resolve developer documentation (via a secondary copy until the official text is checked) | Facts only |
| Trilinear and tetrahedral interpolation | ACES *Common LUT Format* specification, Appendix A | CC BY 4.0 |
| Tetrahedral background | Luxen, arXiv:2610.00203 (2026), *Implementation Note 2: Approximating a Smooth Three-Dimensional Function on a Coarse Lattice* | Cited as background |
| Interpolation size trade-offs | Vandenberg & Andriani, SMPTE Motion Imaging Journal 129(2), 2020, *A Review of 3D-LUT Performance in 10-bit and 12-bit HDR BT.2100 PQ* (conference version: *A survey on 3D-LUT performance in 10-bit and 12-bit HDR BT.2100 PQ*, SMPTE 2018) | Cited as background |
| Hald CLUT layout | Hald CLUT description by Eskil Steenberg | Facts only |
| binary16 conversion | IEEE 754-2019 | Standard |

## Spec list

IDs are working labels; the template assigns final numbers. Build order: crate skeleton,
then table types and construction, then the oracle harness (the corpus needs
`identity`, `bake` and `from_table`), so every later spec lands against it.

**v0.1**

| ID | Spec | Acceptance | Oracle |
|---|---|---|---|
| LUT-S | Crate skeleton and CI gates | `Cargo.toml` (`MIT OR Apache-2.0`, MSRV, empty `[dependencies]`), lints, `just` recipes, jobs for MSRV, `no_std`, `wasm32-unknown-unknown` and licence policy | CI green on an empty crate; each job shown red against a deliberate violation |
| LUT-008a | Table types and construction | `Domain`, `Lut1d`, `Lut3d`: `identity`, `bake`, `from_table`, table access, `Send + Sync` | Baked gamma matches the analytic curve within the interpolation bound |
| LUT-000 | Oracle harness and corpus | Pinned container with ffmpeg and OCIO tools; comparison scripts print max/p99 error; corpus tiers 1–3 with NOTICE; tier 4 fetch script; record ffmpeg's default `lut3d` interpolation | Identity LUT at zero error in both tools; deliberate fault fails |
| LUT-001 | Model and Adobe parser | All Adobe rows of the reader table, own number grammar, strict and lenient; size limits enforced before any allocation | OCIO accepts/rejects the same fixtures; values equal at grid nodes |
| LUT-002 | Resolve dialect and shaper | `*_INPUT_RANGE`, shaper + 3D, video-range flags, dialect detection rule, dialect recorded | OCIO per-sample agreement ≤ 1×10⁻⁶ relative above magnitude 1 (absolute below), with the 2 ULP shaper slack (DEC-009); measured on the 4 accepted shaped files |
| LUT-003 | Error taxonomy, security fixtures and fuzzing | Full error and warning taxonomy with line/column on every error, security fixtures, panic lints | Fuzz 10 min clean in CI, 24 h before release |
| LUT-004 | Writer | Both dialects, `Fixed(6)` and `RoundTrip`, LF only, byte-identical across platforms | `parse(write(c)) == c`; OCIO and ffmpeg load every written file |
| LUT-008b | Encoding metadata | `# lut-rs v1:` comment, read and write | Round-trip keeps encoding |
| LUT-005 | Trilinear | 1D and 3D, numeric contract | OCIO ≤ 1×10⁻⁶ (relative above magnitude 1, absolute below; shaped files with the 2 ULP shaper slack) on 512 samples per accepted file, measured on 50 files; exact at nodes where `s` is an integer; affine bound measured and stated, exact on the dyadic subset |
| LUT-006 | Tetrahedral | 3D, numeric contract, case table from CLF | ffmpeg ≤ 1 code value at `u16`; affine bound measured and stated; neutral-axis exactness |
| LUT-007 | Apply paths and strength | `f32`/`u16`/`u8`; RGB/RGBA/BGRA; uniform and per-pixel strength; `ApplyError` on length mismatch | `u16` bit-equal to `f32` then quantise; strength 0 and 1 properties |
| LUT-009 | GPU export and parity documentation | RGBA `f32` and `f16` export (error on f16 overflow, plus an explicit saturating variant); addressing and tolerance documented | `f16` conversion exact against IEEE test vectors |
| LUT-010 | Benchmarks | Throughput suite in CI; targets recorded | Regression gate |

The `eval` and `apply_*` fuzz targets ship with the specs that add that code (LUT-005 to
LUT-007); LUT-003 owns the parser targets.

**Release gate for v0.1:** `no_std` and `wasm32-unknown-unknown` builds in CI, zero
runtime dependencies in `cargo tree`, MSRV stated, the numeric contract and the encoding
note at the top of the docs.

**v0.2:** resample, compose, fast integer paths, Hald from pixels, compare, canonical
bytes (one spec each).

## Open questions

| Question | Proposed default |
|---|---|
| Keyword case: accept lowercase keywords? | Lenient accepts any case with a warning; strict requires upper case |
| Resolve's current official documentation (shipped with Resolve) | Check the installed developer docs before the Resolve-dialect spec; until then, rely on the secondary copy for facts only |
| Does `+` belong in the strict number grammar? | No; lenient only |
| ffmpeg's default `lut3d` interpolation | Answered: `ffmpeg -h filter=lut3d` on ffmpeg 9.0.2 reports `interp` with default tetrahedral (modes: nearest, trilinear, tetrahedral, pyramid, prism). The harness still selects interpolation explicitly; record the finding in LUT-000 |
| What OCIO's `INTERP_DEFAULT` and `INTERP_BEST` resolve to | Select interpolation explicitly; record findings in LUT-000 |
| wasm32 bit-identity evidence | Test in CI from v0.1; treat any mismatch as a bug |
| Use `mul_add` anywhere? | No, for simplicity of matching shaders |
| Offer linear extrapolation beyond the domain as an alternative to clamping (some tools expose this) | Clamp only in v0.1; consider an opt-in `Extrapolation` setting in v0.2 if a real use appears |
| Rounding rule for integer output (half away from zero vs half to even) | Fix in LUT-007; document it |

## References

- Adobe, *Cube LUT Specification*, version 1.0, 2013.
- Academy Software Foundation, *ACES Common LUT Format (CLF) Specification* and guides,
  docs.acescentral.com/clf.
- J. Vandenberg and S. Andriani, "A Review of 3D-LUT Performance in 10-bit and 12-bit
  HDR BT.2100 PQ," *SMPTE Motion Imaging Journal* 129(2), 2020.
- arXiv:2610.00203 (2026), tetrahedral interpolation for 3D LUTs.
- FFmpeg filters documentation (`lut3d`, `lut1d`, `haldclut`), ffmpeg.org.
- OpenColorIO documentation and tool overview, opencolorio.readthedocs.io.
- wgpu `Features` documentation (`FLOAT32_FILTERABLE`), docs.rs/wgpu.
- N. Reed, "Texture Gathers and Coordinate Precision," 2022.
- Rust `f32` documentation and RFC 3514 (float semantics).
