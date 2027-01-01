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
| Model | `Cube`, `Body` (SPEC-008); `Dialect`, `VideoRange`, `Body::Shaped` (SPEC-009); `Encoding { input, output }`, `Space`, `Primaries`, `Transfer`, `LogCurve`, `Cube::encoding` (SPEC-012) | DEC-004, DEC-007, DEC-015 |
| Reading | `parse(&[u8], &ParseOptions) -> Result<Parsed, ParseError>`; `ParseOptions { strict, max_3d_size, max_1d_size }` | DEC-005 |
| Writing | `write(&Cube, &WriteOptions) -> Result<String, WriteError>`; `WriteOptions { dialect, precision }`; `Precision::{Fixed(0..=9), RoundTrip}` (default `Fixed(6)`) (SPEC-011) | DEC-007 |
| Evaluation | `Lut1d::eval(rgb) -> [f32; 3]` (SPEC-015); `Lut3d::eval(rgb, Interp)` and `Cube::eval(rgb, Interp)` (SPEC-016); `#[non_exhaustive] Interp`, `Trilinear` and `Tetrahedral` (SPEC-018) | DEC-006 |
| Apply | `Cube::apply_f32` (SPEC-019); `Cube::apply_u16/u8` (SPEC-020); `Layout::{Rgb, Rgba, Bgra}`, `Apply`, `Strength::{Uniform, PerPixel}`, `ApplyError` | DEC-006 |
| GPU | `Lut3d::to_rgba_f32`, `to_rgba_f16_bits` (`Err(F16Overflow)` on overflow), `to_rgba_f16_bits_saturating` (SPEC-022) | DEC-008 |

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

## Reading (shipped by SPEC-008 and SPEC-009)

- `parse(src: &[u8], opts: &ParseOptions) -> Result<Parsed, ParseError>`: turns the bytes of a
  `.cube` file (Adobe or Resolve; 1D, 3D, or a 1D shaper plus a 3D table) into a validated table
  or returns the first error in file order with its line and column. The `DOMAIN_*` pair and the
  unused input ranges are checked when the header ends and the row count at the end of the
  input; any other error anywhere in the file is reported instead. The parser walks
  the input once through `LineScanner` and never holds a vector of lines, and it does not reserve
  the declared row count up front. It never panics.
- `Parsed { cube: Cube, warnings: Vec<Warning> }` (`#[non_exhaustive]`, `Clone, Debug,
  PartialEq`, `Send + Sync`): warnings are in the order first seen, one per kind.
- `Cube { title: Option<String>, comments: Vec<String>, body: Body, extra: Vec<(String,
  String)>, dialect: Dialect, video_range: VideoRange, encoding: Encoding }`
  (`#[non_exhaustive]`, `Clone, Debug, PartialEq`, `Send + Sync`) with `Cube::new(body) -> Cube`
  (no title, no comments, no extra; `dialect` is `Resolve` for a `Shaped` body and `Adobe`
  otherwise; `video_range` is both flags false; `encoding` is `Encoding::UNKNOWN`). The fields
  are public.
- **The encoding (SPEC-012, DEC-015).** `Encoding { input: Space, output: Space }` (not
  `#[non_exhaustive]`, so a struct literal works; `Clone, Copy, Debug, Default, PartialEq, Eq,
  Hash`; `Encoding::UNKNOWN` is its `Default`). `Space` is `#[non_exhaustive]`: `Unknown`,
  `Display { primaries, transfer }`, `Log(LogCurve)`, `SceneLinear { primaries }`; its `Display`
  prints the token text (`unknown`, `display/srgb/srgb`, `log/arri-logc4`,
  `scene-linear/aces-ap1`) and `Space::from_token(&str) -> Option<Space>` is its exact inverse.
  `Primaries`, `Transfer` and `LogCurve` are `#[non_exhaustive]`, one variant per DEC-015 token,
  each with `ALL: &'static [Self]` and `const fn token(self) -> &'static str`. The crate records
  the encoding and never converts between encodings. The tokens are names only.
- `Body { D1(Lut1d), D3(Lut3d), Shaped { shaper: Lut1d, lut: Lut3d } }` (`Clone, Debug,
  PartialEq`, `Send + Sync`), not `#[non_exhaustive]` (DEC-004). A `Shaped` body is a 1D shaper
  applied first, then the 3D table.
- `Dialect { Adobe, Resolve }` (`#[non_exhaustive]`, `Clone, Copy, Debug, PartialEq, Eq`) and
  `VideoRange { input: bool, output: bool }` (`Clone, Copy, Debug, Default, PartialEq, Eq`; not
  `#[non_exhaustive]`, so a struct literal works; `Default` is both false), both `Send + Sync`.
- New `WarningKind`s: `UnknownKeyword`, `UnquotedTitle`, `TitleTrailingText`,
  `KeywordAfterData` (SPEC-008) and `DialectMix`, `UnusedRange` (SPEC-009). New
  `ParseErrorKind`s: `RepeatedKeyword`, `RowCount { expected, found }`,
  `BadDomain { reason: DomainError }`, `MissingSize` and `ValueCount { expected, found }`.
  `ParseErrorKind::Unsupported`, which SPEC-008 returned for the Resolve keywords, is gone.
- Dialect (DEC-005, SPEC-009): a file is `Resolve` if its header holds `LUT_1D_INPUT_RANGE`,
  `LUT_3D_INPUT_RANGE`, `LUT_IN_VIDEO_RANGE` or `LUT_OUT_VIDEO_RANGE`, or both size keywords;
  otherwise it is `Adobe`, with or without `DOMAIN_*` (so a file with no dialect keyword at all is
  `Adobe`). A keyword after the first data row never counts. `LUT_IN_VIDEO_RANGE` and
  `LUT_OUT_VIDEO_RANGE` take no value and set `video_range.input` and `.output` (metadata only).
- Input ranges: `LUT_1D_INPUT_RANGE lo hi` is the domain of the 1D table (the `D1` body or the
  shaper) and `LUT_3D_INPUT_RANGE lo hi` of the 3D table, one pair for all three channels, checked
  on its own line (`BadDomain` at the `hi` token for `lo >= hi`). A Resolve file ignores its
  `DOMAIN_*` values. A range for a table the body does not have warns `UnusedRange` and is
  ignored (strict: error), at the range keyword, when the header ends.
- Mix: a header with a `DOMAIN_*` keyword and a Resolve keyword (or both sizes) warns
  `DialectMix` at the keyword that completes the mix (strict: error); the Resolve keywords win.
- Shaper: with both size keywords, in either order, the first `LUT_1D_SIZE` rows are the shaper's
  and the next `LUT_3D_SIZE^3` the 3D table's. The row count is the sum; too few rows is reported
  at the size value of the table that is incomplete (`LUT_1D_SIZE` if fewer than the shaper's
  rows were found, otherwise `LUT_3D_SIZE`).
- Rules (the rows live in `diag.rs`): an unknown keyword warns and is kept in `extra`, strict
  refuses it; an unquoted `TITLE` and text after the closing quote warn (the text is dropped),
  strict refuses both; a keyword line after the first data row warns and is ignored, strict
  refuses it; a known keyword repeated in the header (any case), a row count that differs from
  the declared one and an inverted domain are errors in both modes. A line that starts with
  `nan`, `inf` or `infinity` (any case) is a data row and is refused as a bad number, not read as
  a keyword. Positions: the repeat at the second keyword; the domain at the offending value on
  the later of the `DOMAIN_MIN` and `DOMAIN_MAX` lines; too many rows at the first extra row,
  too few at the size value; a missing size at the first data row or the end of the input.
- Size tokens are plain digits of any length; the value decides (`00000000017` is 17).
  `declared_3d_rows` and `declared_1d_rows` return the size with the rows.

## Reader core types (shipped by SPEC-007)

SPEC-007 ships the types `parse` returns and takes, and the line, token and number layer
under it.

- `ParseOptions { strict: bool, max_3d_size: u16, max_1d_size: u32 }` (`Clone, Debug,
  PartialEq, Eq`; `Default` is `false, 65, 65536`). Fields are public and the struct is not
  `#[non_exhaustive]`, so a struct literal and `..ParseOptions::default()` both work; adding a
  field later is a major-version change.
- `ParseError { line: u32, column: u32, kind: ParseErrorKind }` and
  `Warning { line: u32, column: u32, kind: WarningKind }` (`Clone, Debug, PartialEq, Eq`,
  `Display`; `ParseError` is also `core::error::Error`, `Send` and `Sync`). `line` and `column`
  are 1-based and never 0; `column` is a byte offset into the line, counted after any byte
  order mark. `Display` is one line with no trailing newline and names the line and column.
- `ParseErrorKind` (`#[non_exhaustive]`): `BadNumber { reason: NumberError }`,
  `SizeOutOfRange { size: u64, min: u32, max: u32 }`, `TooLarge { size: u32, limit: u32 }`,
  `NonAscii`, `InvalidUtf8`, `LineTooLong { len: usize }`, `Strict(WarningKind)`, and
  (SPEC-008) `RepeatedKeyword`, `RowCount`, `BadDomain`, `MissingSize`, `ValueCount`.
- `NumberError` (`#[non_exhaustive]`, `Copy`): `Empty`, `BadCharacter`, `NoDigits`,
  `BadExponent`, `TooLarge`.
- `WarningKind` (`#[non_exhaustive]`, `Copy`): `Bom`, `Crlf`, `LoneCr`, `LineTooLong`,
  `IndentedComment`, `TrailingComment`, `BlankLine`, `KeywordCase`, `NumberTrailingDot`,
  `NonAsciiText`, and (SPEC-008) `UnknownKeyword`, `UnquotedTitle`, `TitleTrailingText`,
  `KeywordAfterData`, and (SPEC-009) `DialectMix`, `UnusedRange`. Each kind is reported once per
  input, at its first occurrence.
- Every lenient-versus-strict decision is one row of the rule table in
  `src/parse/diag.rs` (`outcome`), which mirrors the manifest's lenient and strict columns.
  Strict mode does not simply turn warnings into errors: a blank line warns in strict mode and
  is silent in lenient mode, and `+5` is silent in lenient mode and an error in strict mode.
- **Unstable, not part of the surface:** `lut_rs::__test_support` (`#[doc(hidden)]`)
  re-exports the crate-internal reader items (`scan_lines`, `parse_number`,
  `check_keyword`, `declared_3d_rows`, `declared_1d_rows`, `check_text`, `Sink`, and their
  types) so integration tests can reach them. It changes or disappears without notice; it stays
  for the reader-core tests now that `parse` is public.

## Writing (shipped by SPEC-011)

`write(&Cube, &WriteOptions) -> Result<String, WriteError>` writes one dialect. The dialect is
always explicit: `WriteOptions { dialect, precision }` is a plain struct with no `Default`.
`Precision` is `Fixed(n)` (0 to 9 decimals; `Precision::default()` is `Fixed(6)`) or `RoundTrip`.
The text is built whole and returned, or the first refusal is: there is never partial text.

**The bytes.** Every line ends in LF, including the last. No CR is ever written. Separators are
one space. The same cube and options give the same bytes on every platform (the golden file
`tests/corpus/written/random9_roundtrip.cube` is compared on x86_64, aarch64 and wasm32).
Lines appear in this order, and only the ones that apply:

| # | Adobe | Resolve |
|---|---|---|
| 0 | `# lut-rs v1: input=<space> output=<space>` if `encoding` is not `Encoding::UNKNOWN` (an unknown side is written `unknown`) | same |
| 1 | `#<text>` for each comment, in order, with no space added | same |
| 2 | `TITLE "<text>"` if `title` is `Some` | same |
| 3 | `LUT_1D_SIZE n` or `LUT_3D_SIZE n` | `LUT_1D_SIZE n` (1D or shaper) |
| 4 | `DOMAIN_MIN r g b`, `DOMAIN_MAX r g b`, only if the domain differs from `Domain::UNIT` in any bit | `LUT_1D_INPUT_RANGE lo hi` (1D or shaper), always |
| 5 | | `LUT_3D_SIZE n`, `LUT_3D_INPUT_RANGE lo hi`, always, for a 3D or shaped body |
| 6 | | `LUT_IN_VIDEO_RANGE` and `LUT_OUT_VIDEO_RANGE` if set |
| 7 | `<key>` or `<key> <rest>` for each `extra` entry, in order | same |
| 8 | data rows `r g b`, in table order | shaper rows, then 3D rows |

`Fixed(n)` writes `n` decimals, rounding the exact binary value half to even (`0.0078125` gives
`0.007812` at `Fixed(6)`). `RoundTrip` writes the shortest digits that read back as the same
`f32`, never an exponent (`-0.0` is `-0`). Domains and input ranges always use the `RoundTrip`
digits, so `Fixed` cannot merge `lo` and `hi`. Formatting is `core::fmt`, which uses integer
arithmetic only.

**The round trip.** For every cube `write` accepts with `RoundTrip` in `c.dialect`, `parse` with
`strict: false, max_3d_size: 256, max_1d_size: 65536` returns an equal cube, floats compared by
bits (`-0.0` and `0.0` differ). The warnings are a subset of `NonAsciiText` and `UnknownKeyword`,
and there are none when every text is ASCII and `extra` is empty; strict mode then also accepts.
With `Fixed(n)` the write is accepted exactly when the `RoundTrip` write is, every field except
the table values is equal, and each value is within `0.5 * 10^-n` plus one ulp of the value read back.
Writing the other dialect is a conversion and reads back as that dialect. The Resolve input range
is always written, so a unit-domain Resolve cube reads back as `Resolve`; the cost is that
ffmpeg's `lut3d` rejects every Resolve 3D file, so write Adobe for ffmpeg.

**Refusals.** An error, never a lossy collapse. Checked in this order, the first one returned:

1. `Precision { decimals }`: `Fixed(n)` with `n > 9`.
2. The dialect against the cube: `ShaperNeedsResolve` (Adobe with a shaped body), then
   `VideoRangeNeedsResolve` (Adobe with either flag).
3. Each line in output order: every comment in turn, then the title, then
   `PerChannelDomain { table }` (Resolve only: a table whose `lo` or `hi` channels are not
   bit-identical), then `DomainTooLarge { table }`, then each extra entry (key before rest),
   then, last, `ValueTooLarge { table, index, channel }` for the first table value above the
   reader's limit (the shaper before the 3D table).

The text reasons are `Text { field, reason }` with a `TextField` (`Comment { index }`, `Title`,
`ExtraKey { index }`, `ExtraRest { index }`) and a `TextError`:

| Field | Reason, in the order checked |
|---|---|
| comment | `LineBreak` (LF or CR), `TooLong { len }` (`1 + len` over 250), `EncodingMarker` (the reader would take it for the encoding comment: after spaces and tabs it starts with `lut-rs v`) |
| title | `Quote`, `LineBreak`, `TooLong { len }` (`8 + len` over 250) |
| extra key | `NotUnknownKeyword` (empty; a space, tab, `#`, LF or CR; a first byte that does not start a keyword line; `nan`, `inf` or `infinity` in any case; a known keyword in any case), then `NonAscii` |
| extra rest | `LineBreak`, `Hash`, `Padding` (starts or ends with a space or tab), `NonAscii`, then `TooLong { len }` (the whole line over 250) |

A key is judged by the reader's own functions (its line scanner and its keyword table), so a key
the reader would read as anything but this unknown keyword is refused. A value above `1e37` in
magnitude is refused because the reader refuses it, even though `Lut1d`, `Lut3d` and `Domain`
accept any finite `f32`; `1e37` itself is accepted.

Allowed, and read back exactly: tabs, control bytes and non-ASCII text in comments and the title
(the reader warns `NonAsciiText` for non-ASCII); `#` in the title; `"` and control bytes in extra
keys and rests; an empty title `TITLE ""`; an empty comment `#`. The `WriteError` `Display` is
one line with no trailing newline.

**Size.** `write` returns a `String`. A 256^3 table written with `RoundTrip` can reach about
2.4 GB of text. This is documented, not limited.

**OpenColorIO and ffmpeg.** `just write-oracle` runs both tools on 13 written files and checks
that each loads or rejects as `tests/write_oracle.tsv` says. Measured on OCIO 2.6.0 and ffmpeg
9.0.2: both load Adobe 1D and 3D files with a title, comments and `DOMAIN_*`; both reject any
unknown keyword line; OCIO rejects a Resolve 1D file with a `TITLE` (ffmpeg loads it); ffmpeg
rejects every Resolve 3D file and a shaper plus 3D file (OCIO loads them); both reject the
video-range flags. The writer writes what DEC-007 and the brief say, whatever a tool accepts.

## Evaluation (1D by SPEC-015, trilinear 3D by SPEC-016, tetrahedral 3D by SPEC-018)

`Lut1d::eval(&self, rgb: [f32; 3]) -> [f32; 3]` cannot fail and cannot panic. It follows DEC-006
per channel, with that channel's own domain bounds `lo`, `hi` and `N = size`:

1. **Map.** `t = (x - lo) / (hi - lo)` (one subtraction, one subtraction, one division, in that
   order; no reciprocal). NaN gives `t = 0`, then `t < 0` gives 0, then `t > 1` gives 1. So `NaN`
   and `-inf` give the first node, `+inf` the last, and `-0.0` stays `-0.0` (it is not below 0).
2. **Cell.** `s = t * (N - 1)`, `i = min(s as u32, N - 2)`, `f = s - i`. Input at the top of the
   domain lands in the last cell with `f = 1`.
3. **Interpolate.** `(a * (1 - f)) + (b * f)` with `a = table[i]` and `b = table[i + 1]`: one
   subtraction, two multiplications and one addition, never fused (DEC-006, decided in SPEC-015).
   The result is never clamped. At `f = 0` the result is `a`, and at `f = 1` it is `b`, bit for
   bit, except that a zero product has a sign: `-0.0 + +0.0` is `+0.0`, so a `-0.0` node returns
   `+0.0` when the other term is a positive zero product.

The three steps are the crate-internal `map`, `cell` and `lerp` in `src/eval.rs`; the 3D evaluators
reuse them. The same input gives the same bits on x86_64, aarch64 and wasm32: the test
`eval_digest_is_pinned` holds one 64-bit FNV-1a digest of output bits and runs on all three in CI.

**Finite output.** If every entry of the evaluated tables is at most `1e37` in magnitude, the output is
finite for every input, NaN and infinities included. That is every table a parse can produce (the reader
rejects larger magnitudes) and any built table kept under the same limit. The argument: the fractions and
weights lie in [0, 1], so a tetrahedral channel is a sum of at most four terms, each at most `1e37`, and a
trilinear channel is three levels of linear steps, each at most twice its larger input (at most `8e37`
over three levels), against `f32::MAX` of about `3.4e38`. For a shaped cube the bound is on the 3D table's
entries, since the shaper's output only picks a position. A built table with larger entries can give an
infinite output: the size-2 table with every entry `f32::MAX` gives `inf` in every channel under
tetrahedral interpolation at `(0.2, 0.1, 0)` (the test `eval_tetrahedral_overflow_documented` pins that
input), because the four rounded products can sum past `f32::MAX`. No bound is claimed above `1e37`; the
evaluation is not changed (DEC-006), and `bake`, `resample` and `compose` report the first such entry as
`TableError::NonFinite`. The test `eval_finite_at_reader_limit` holds the bound at `1e37` for every
interpolation.

**Node exactness (measured, SPEC-015).** Output at a grid node is exact only when `s` computes to
an integer. Otherwise the node coordinate (the value `bake` feeds node `k`, `lo + (hi - lo) * (k / (N - 1))`)
lands a distance `d` from the node in cell-position units: `d = f` if the cell is `k`, `1 - f` if it
is `k - 1`. The cell is always one of those two. The largest `d` over every `N` from 2 to 4,097
and for `N = 65,536`, on the domains `[0, 1]`, `[-0.125, 1.25]` and `[0, 1000]` (every channel), is
`0x3B80_0000 = 2^-8 = 32,768 * f32::EPSILON`. By domain:

| Domain | max `d`, `N` in 2..=4,097 | max `d`, `N = 65,536` |
|---|---|---|
| `[0, 1]` | `2^-13` (1,024 ε), at N = 2,052, k = 1,054 | 0 (every node exact) |
| `[-0.125, 1.25]` | `2^-12` (2,048 ε), at N = 2,051, k = 2,049 | `2^-8` (32,768 ε), at k = 47,744 |
| `[0, 1000]` | `1.5 * 2^-12` (3,072 ε), at N = 3,440, k = 1,862 | `2^-8` (32,768 ε), at k = 38,016 |

Pairs `(N, k)` with `d != 0` (the node did not land exactly): 633,998 on `[0, 1]`, 2,057,104 on
`[-0.125, 1.25]` and 795,913 on `[0, 1000]`. The output bound follows: at a node,
`|eval - table[k]| <= d * |table[k +/- 1] - table[k]|` plus the rounding error of one lerp at that
`f`, with `d` as measured above. The `N = 65,536` figure is large because one `f32` step of the
node coordinate is a large share of a cell there; it is a property of `f32` coordinates, not of
the evaluation. The test `node_bound_holds` recomputes every figure and asserts it equal (not `<=`),
so a change in either direction fails and is a contract change to look at.

### 3D, trilinear (SPEC-016)

`Lut3d::eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3]` and
`Cube::eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3]` cannot fail and cannot panic.
`Interp` is `#[non_exhaustive]` with two variants, `Trilinear` (this section) and `Tetrahedral` (the next); it has no `Default`. For each
axis the same `map` and `cell` as the 1D evaluator give `(i, f)` with that channel's own domain
bounds and `N = size`. The eight corners are `table[(i_r + dr) + N * (i_g + dg) + N * N * (i_b + db)]`
(red fastest). Each output channel is then seven linear steps `lerp(a, b, f) = (a * (1 - f)) + (b * f)`,
the low corner always first, in this order and no other:

1. red, four steps with `f_r`: `c00 = lerp(v000, v100)`, `c10 = lerp(v010, v110)`,
   `c01 = lerp(v001, v101)`, `c11 = lerp(v011, v111)`;
2. green, two steps with `f_g`: `c0 = lerp(c00, c10)`, `c1 = lerp(c01, c11)`;
3. blue, one step with `f_b`: `lerp(c0, c1)`.

The order is part of the contract because it changes the last bit. The result is never clamped.
`Cube::eval` applies a `Body::Shaped` shaper first and feeds its output straight into the 3D table,
whose domain clamps it; a `Body::D1` cube is `Lut1d::eval` and ignores `interp`.

**What is exact.** At a node where all three `s` compute to an integer, the result is that entry bit
for bit (tested at N = 2, 3, 5, 17, 33 and 65). Exactness is otherwise not the rule. An affine
table is reproduced exactly only on the subset below (the brief's property-test line says the
same since SPEC-016):

- **Dyadic affine tables, on a dyadic grid.** A table baked from an affine map whose coefficients
  are in {0, 1/8, 1/4, 1/2, 7/8, 1} with every row summing to at most 1 and offset 0, at N = 2, 3,
  5, 17, 33 and 65 over the unit domain, gives exactly the affine result computed in `f32` for
  every input whose channels are multiples of `2^-10` in [0, 1] (test `affine_dyadic_exact`: 24,018
  inputs, bit for bit). On arbitrary inputs it is not exact (a probe saw about 71% exact and
  `1.6e-7` worst).
- **General affine tables.** For the matrix rows `[0.7, 0.2, 0.1]`, `[-0.15, 1.1, 0.05]`,
  `[0.3, -0.4, 1.25]` and offset `[0.05, -0.1, 0.2]` (table entries the `f64` affine of each node,
  rounded once to `f32`), the largest `|eval - affine_f64|` over 50,000 xorshift triples per size
  in the unit cube is `2.65e-7` at N = 2 (`0x348E_6666`), `2.83e-7` at N = 17 (`0x3498_0000`),
  `2.50e-7` at N = 33 (`0x3486_6666`) and `2.80e-7` at N = 65 (`0x3496_6666`). The test
  `affine_bound_holds` asserts each by equality, as `f32` bits of the `f64` maximum. These are
  maxima on that sample, not bounds for all inputs: the SPEC-016 verifier's 500,000 independent
  inputs per size reached `3.07e-7` at N = 2 and `3.31e-7` at N = 8.

**The identity bound (measured, SPEC-016).** An identity table does not return its input exactly,
because `lerp(a, a, f)` is not always `a`: the green and blue steps change the last bit. Measured
over the unit domain for every N from 2 to 65 and for N = 129 and 256, on a fixed set per size
(every node coordinate and every cell midpoint on each axis with the other channels from a
xorshift, plus 20,000 xorshift triples; the generator is seeded with a literal XORed with N), the
largest `|out - in|` over all three channels, and the largest difference in ULPs of the bit
patterns, are:

| Sizes | max `\|out - in\|` | bits | max ULPs |
|---|---|---|---|
| N - 1 a power of two (2, 3, 5, 9, 17, 33, 65, 129) | `2^-24 = 5.96e-8` | `0x3380_0000` | 1 |
| every other size measured | `3 * 2^-24 = 1.79e-7` | `0x3440_0000` | 4 (at N = 8; 3 at most elsewhere) |

This agrees with the brief's expectation: 1 ULP where N - 1 is a power of two and not assumed
elsewhere. The 4 ULP maximum is on small outputs (an absolute error of at most `1.79e-7`), and the
256-point table sets neither maximum. The figures are maxima on that input set, not a proof for
all inputs. The test `identity_bound_holds` recomputes both classes and asserts each equal to its
constant (not `<=`); on wasm32 it skips N = 256 (a 200 MB table), which does not change either
maximum.

The 3D digest `eval_3d_digest_is_pinned` (identity tables at 2, 17 and 33; non-separable tables at
5 and 14; a table of negative, above-1, subnormal and adjacent `-0.0` entries; a per-channel domain
table; one shaped cube; every node and cell centre of the 2, 5 and 14 tables, the specials per
channel crossed, and 10,000 xorshift triples each) holds one literal and runs on x86_64, aarch64
and wasm32 in CI, and in release on the two native legs.

### 3D, tetrahedral (SPEC-018)

`Lut3d::eval` and `Cube::eval` with `Interp::Tetrahedral` use the same `map`, `cell` and corner
fetch as trilinear, and only the reduction differs. The six tetrahedra are those of ACES CLF
Appendix A. Let `(fr, fg, fb)` be the cell fractions. The tetrahedron is picked with non-strict
comparisons, red before green before blue at a tie:

```
if fr >= fg {
    if fg >= fb      { (r, g, b) }   // CLF t5
    else if fr >= fb { (r, b, g) }   // CLF t4
    else             { (b, r, g) }   // CLF t1
} else if fr >= fb   { (g, r, b) }   // CLF t6
else if fg >= fb     { (g, b, r) }   // CLF t3
else                 { (b, g, r) }   // CLF t2
```

CLF writes its six tests strictly, so that any tie falls to its last case, which for some ties
(for example `fr = fb > fg`) lies outside the point's tetrahedron; the comparisons here are not
followed literally. With `a >= b >= c` the fractions in the chosen order and `c000`, `c1`, `c2`,
`c111` the corners along the path (`c1` steps the first axis, `c2` the first two), each output
channel is

    (((1 - a) * c000) + ((a - b) * c1)) + ((b - c) * c2)) + (c * c111)

The four weights `1 - a`, `a - b`, `b - c` and `c` are formed first and the products are summed
left to right, never fused and never reordered (the form is part of the contract because it
changes the last bit; the difference expansion `c000 + a * (c1 - c000) + ...` is not used). The
result is never clamped. The same input gives the same bits on x86_64, aarch64 and wasm32: the
test `eval_tetra_digest_is_pinned` holds one literal (`0x8062_2DE1_C8E1_2D0A`) and runs on all
three in CI, in debug and release on the native legs.

- **Ties.** A point on the face between two tetrahedra gives the same result through either, bit
  for bit except the sign of a zero result: the weight of the extra corner is zero, and a zero
  weight times a negative corner is `-0.0`, which `-0.0 + +0.0` turns into `+0.0`. The rule
  (red, then green, then blue) gives one sign, pinned by `tetra_zero_sign_pinned`. Tested on two
  non-separable tables (one with negative and `-0.0` entries), at N = 2, 3, 5, 17 and 33, with
  more than 100,000 ties, each pair kind with the third fraction above and below.
- **Neutral axis.** For `r = g = b` the weights are `1 - f`, 0, 0 and `f`, so the output is
  `lerp(c000, c111, f)`, bit for bit except the sign of a zero result (an exhaustive check at
  N = 2 over corners in {-0, +0, -1, +1} found differences only in the sign of a zero). On a table
  whose entries have equal channels, the three output channels are equal.
- **Identity.** The identity table gives its input back exactly (maximum error 0) on the stated
  sample for every N where N - 1 is a power of two (2, 3, 5, 9, 17, 33, 65, 129), and at most
  `2^-23 = 1.19e-7` (`0x3400_0000`, 3 ULP) for the other sizes measured (N = 4 to 8, 10 to 16 and
  so on up to 64, and 256), on the same input set as the trilinear measurement. These are maxima
  on that sample, not proofs. Test `tetra_identity_bound_holds`, by equality. The SPEC-018
  verifier's larger independent sample reached `1.79e-7` at the other sizes.
- **Affine.** On the SPEC-016 affine tables and sample (50,000 xorshift triples per size), the
  largest `|eval - affine_f64|` is `1.94e-7` at N = 2 (`0x3450_0000`), `2.26e-7` at N = 17
  (`0x3473_3333`), `2.24e-7` at N = 33 (`0x3470_0000`) and `2.18e-7` at N = 65 (`0x3469_999A`),
  each asserted by equality in `tetra_affine_bound_holds`; maxima on that sample (the SPEC-018
  verifier's larger independent sample reached `2.44e-7`). The dyadic
  subset of the trilinear section (coefficients in {0, 1/8, 1/4, 1/2, 7/8, 1}, rows summing to at
  most 1, inputs multiples of `2^-10`) is exact here too (`tetra_affine_dyadic_exact`).
- **Against OpenColorIO.** Within DEC-009's per-sample rule on all 50 accepted corpus files
  (`oracle/per_sample.sh --interp tetrahedral`; see `oracle/FINDINGS.md`).

## Apply (SPEC-019)

```rust
impl Cube {
    pub fn apply_f32(&self, px: &mut [f32], layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
}
#[non_exhaustive] pub enum Layout { Rgb, Rgba, Bgra }
pub struct Apply<'m> { pub interp: Interp, pub strength: Strength<'m> }
#[non_exhaustive] pub enum Strength<'m> { Uniform(f32), PerPixel(&'m [f32]) }
#[non_exhaustive] pub enum ApplyError {
    Length { len: usize, channels: u8 },
    StrengthLength { pixels: usize, found: usize },
    Stride { stride: usize, row: usize },            // SPEC-036, strided forms only
    RowsLength { len: usize, needed: usize },        // SPEC-036, strided forms only
}
```

`Apply` has public fields and no `Default`, so callers build it with a struct literal.
`apply_f32` evaluates every pixel of an interleaved buffer in place, on `Cube::eval`
(`interp` goes to it unchanged; a 1D table ignores it). It never panics.

- **Layouts.** `Rgb` is three samples per pixel (R, G, B), `Rgba` four (R, G, B, A) and `Bgra`
  four (B, G, R, A). A `Bgra` pixel's colour reaches `Cube::eval` as `[R, G, B]` and each result
  is written back to the sample it came from.
- **Alpha.** The fourth sample is never read or written, so its bits, a NaN payload included,
  are unchanged. It is not blended and not clamped.
- **Strength clamp, per value.** NaN and anything not above 0 (`-0.0` and `-inf` included)
  become 0; anything at or above 1 (`+inf` included) becomes 1; everything else is kept. The
  three channels of a pixel share one strength.
- **The blend**, per colour channel, with `s` the clamped strength, `x` the input sample and `y`
  the cube's output for the pixel:
  - `s == 0`: the pixel is left untouched (not written, and the cube is not evaluated);
  - `s == 1`: `y` is written as it is;
  - otherwise `x + (s * (y - x))`, in that order and never fused. The output is not clamped.

  So strength 0 changes no bit, for any input including `-0.0`, NaN payloads and infinities, and
  strength 1 writes exactly `Cube::eval`'s output. A pixel the cube returns unchanged stays
  unchanged at every strength.
- **Checks, before any write.** `px.len()` not a multiple of the layout's channels is
  `Length { len, channels }`. Then, with `PerPixel(m)`, `m.len()` differing from the pixel count
  is `StrengthLength { pixels, found }`. When both fail, `Length` is returned. On either error
  the buffer is unchanged. An empty buffer is `Ok(())`, with `Uniform` or an empty slice; a
  slice the length of `px` rather than the pixel count is refused. `Display` is one line.
- **Non-finite input inside (0, 1).** The formula is not special-cased. A NaN or infinite
  colour sample gives NaN at a strength inside (0, 1), although the cube maps such a sample to
  a finite value (the identity table maps NaN, `+inf` and `-inf` to 0, 1 and 0), which `s == 1`
  writes. Which NaN is produced is not specified (DEC-006's determinism line excludes the bits of a NaN result); at `s == 0`
  and `s == 1` the result is exact.
- **Overflow of `y - x`.** For finite samples of opposite sign near `f32::MAX` (for example
  `x = 3e38`, `y = -3e38`) `y - x` overflows, and a strength inside (0, 1) gives an infinite
  result. The two ends are still exact.
- **Why the exact ends.** The literal formula alone is not the cube's output at `s = 1` on about
  44% of wide-range inputs, and it changes a non-finite or `-0.0` sample at `s = 0`. The lerp form
  `(x * (1 - s)) + (y * s)` is exact at both ends, but moves a pixel the cube leaves unchanged
  on about 18% of inputs and can overshoot. The chosen form keeps the literal formula's bounds
  inside (0, 1) and is exact at both ends; its branches are on `s` only, which a shader can
  match.
- **Pinned by** `tests/apply_f32.rs`, including `APPLY_F32_DIGEST` (one literal on x86_64,
  aarch64 and wasm32; a NaN colour sample is hashed as one value).

## Integer apply (SPEC-020)

```rust
impl Cube {
    pub fn apply_u16(&self, px: &mut [u16], layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
    pub fn apply_u8(&self, px: &mut [u8], layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
}
```

`Layout`, `Apply`, `Strength` and `ApplyError` are the ones of "Apply (SPEC-019)", unchanged, and
there is no new error variant (the strided forms' are in "Strided apply (SPEC-036)"). Both methods work in place on an interleaved buffer, convert and
quantise one pixel at a time (no copy of the buffer; `apply_u8` tables its per-channel steps once
per call on the stack, SPEC-034, and allocates nothing; `apply_u16` allocates its tables, at most
960 KiB, once per call for buffers of at least 262,144 pixels with a 1D table, and on Apple
targets also with a shaped 3D table or a plain 3D table under tetrahedral interpolation, SPEC-035,
and nothing otherwise; the definition is unchanged) and never panic. They share
the per-pixel step with `apply_f32`: the layouts, the strength clamp, the exact ends and the
literal blend are those of "Apply".

- **The definition.** With `max` = 65535.0 (`u16`) or 255.0 (`u8`), the result is, bit for bit,
  `apply_f32` on the converted buffer followed by the quantiser, for every input:
  1. each colour sample `v` becomes `x = v as f32 / max`, a division, never a multiply by a
     reciprocal;
  2. the three `x` of a pixel go through `apply_f32`'s per-pixel rule, with the same strength,
     interpolation and layout;
  3. each result `y` becomes `q = y * max`: NaN gives 0; `q <= 0` gives 0 (`-0.0` and `-inf`
     included); `q >= max` gives `max` (`+inf` included); anything else gives `(q + 0.5) as u32`.
- **Rounding.** Halves round up (`k + 0.5` gives `k + 1`; the `f32` just below it gives `k`),
  so the quantiser is neither round-half-even nor truncation. ffmpeg rounds down, so the two
  differ by up to one code on real tables (DEC-009's ffmpeg row, "Against ffmpeg" below). The
  `+ 0.5` is an `f32` addition: for `q` below 1 the sum can round up to 1, so the `f32` just below
  0.5 gives 1, not 0; the rule is the one written above, applied as written.
- **Saturation.** Output below 0 or above 1 gives 0 or `max`, never a wrap. A non-finite result
  cannot come from integer input through a table within `1e37` (see "Finite output" under
  Evaluation; the design probe found none, and a built table near `f32::MAX` can overflow under
  tetrahedral interpolation), and the quantiser's rule for one is pinned by a unit test: NaN gives 0, `+inf` gives `max`, `-inf`
  gives 0.
- **The strength ends.** At strength 0 the pixel is not written and the table is not evaluated.
  The round trip `v -> v / max -> * max -> quantise` returns `v` for every `u8` and `u16` value
  (checked exhaustively), so this equals the definition. At strength 1 the quantised table
  output is written, which is the quantised `Cube::eval` of `v / max`. The blend happens on
  `f32` before quantising, never on integers and never after.
- **Alpha.** The fourth sample of `Rgba` and `Bgra` is never read or written.
- **Checks, before any write.** The two checks of `apply_f32`, in the same order: `Length`, then
  `StrengthLength`. The buffer is unchanged on an error, and an empty buffer is `Ok(())`.
- **Pinned by** `tests/apply_int.rs`: the equality with `apply_f32` then the test's own
  quantiser on every `u8` value in every channel position, 200,000 random `u16` pixels and every
  `u16` red value (three layouts, both interpolations, the three bodies, strengths 0, 0.37, 1 and
  per pixel including NaN, -1 and 2); the rounding and saturation cases; strength 0 and 1; alpha;
  BGRA order; the errors; and `APPLY_INT_DIGEST`, one literal on x86_64, aarch64 and wasm32 in
  debug and release (integer output has no NaN, so it has no exception). The quantiser's
  non-finite rule is the unit test `quantise_non_finite` in `src/apply.rs`. The `apply` fuzz
  target checks the same equality, alpha and the error rule on arbitrary tables, buffers and
  strengths.

### Against ffmpeg (SPEC-020)

`oracle/per_image.sh` runs `apply_u16` and ffmpeg 9.0.2 on one 256 by 256 `rgb48le` image
(`oracle.py gen-image --seed 20`), for both interpolations, in both oracle jobs. It covers the 40 of
the 50 accepted corpus files that ffmpeg reads the way lut-rs does: 36 with a 3D table (`lut3d`
with the interpolation written out) and 4 1D files (`lut1d`, linear). Let `x` be lut-rs's `f32`
output times 65535, clamped to [0, 65535], and `b` ffmpeg's code. ffmpeg rounds down and lut-rs
rounds half up, so the exact fraction is about 50% on real tables whatever the interpolation does,
and the bound is not an exact fraction (DEC-009, decided 2026-12-09):

- `x - b` lies in [-0.05, 1.05] on every compared sample (`oracle.py compare-floor`);
- `apply_u16` is within 1 code of `b` on every compared sample (`oracle.py compare --max-codes 1`).

A sample is not compared when lut-rs's unclamped `f32` output times 65535 is non-finite or at least
2^31 in magnitude: there ffmpeg's float-to-integer conversion overflows, differently on x86_64 and
aarch64. Such samples are counted (`skipped=<n>`); the count depends only on lut-rs's output and is
the same on every platform (65535 trilinear and 21882 tetrahedral on the CI image, all from
`tier1/number_1e37.cube`; DEC-009, decided 2026-12-09).

Ten files are excluded, each with a reason in `oracle/ffmpeg_exclusions.tsv` that every run
re-checks (ffmpeg ignores `DOMAIN_*` or `LUT_1D_INPUT_RANGE` in 2 files and the 1D shaper in 2, and
refuses 6 valid files). If ffmpeg starts to read one the way lut-rs does, the run fails with
`reason=exclusion_moved`. The measured figures are in `oracle/FINDINGS.md`. `u8` is not compared
with ffmpeg: it is the same code with another `max`.

## Strided apply (SPEC-036)

```rust
/// The shape of a buffer whose rows may be padded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rows {
    pub width: usize,   // pixels per row
    pub height: usize,  // rows
    pub stride: usize,  // samples from the start of one row to the start of the next
}

impl Cube {
    pub fn apply_f32_strided(&self, px: &mut [f32], rows: Rows, layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
    pub fn apply_u16_strided(&self, px: &mut [u16], rows: Rows, layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
    pub fn apply_u8_strided(&self, px: &mut [u8], rows: Rows, layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
}

#[non_exhaustive] pub enum ApplyError {
    Length { len: usize, channels: u8 },             // never returned by the strided forms
    StrengthLength { pixels: usize, found: usize },
    Stride { stride: usize, row: usize },
    RowsLength { len: usize, needed: usize },
}
```

For a decoder or frame API that pads each row. `Rows` has public fields and no `Default` (callers
build it with a struct literal, as `Apply`); a new field on `Apply` or a stride argument on the
existing methods would break every caller, so the strided forms are separate methods. The stride is
in samples, since the buffer is already typed: a stride in bytes is divided by the sample size
first.

- **The rows.** With `channels` the layout's samples per pixel, `row = width * channels`. Row `r`
  (from 0) is `px[r * stride .. r * stride + row]`. The samples between rows (the padding) and any
  samples after the last row are never read or written. The stride need not be a multiple of the
  channels.
- **The buffer.** `needed = (height - 1) * stride + row` when `height > 0`, else 0: the last row
  need not be padded, and a longer buffer is accepted. The length need not be a multiple of the
  channels (`Length` is never returned).
- **Strength.** `Uniform` as for the contiguous forms. `PerPixel(m)` holds one value per pixel of
  the image, `width * height` values, row-major (pixel `x` of row `r` is `m[r * width + x]`); it is
  not indexed by buffer position.
- **Checks, in this order, before any write.** `Stride { stride, row }` if `width * channels`
  overflows (`row` is then `usize::MAX`) or `stride < row`, for every height, 0 and 1 included.
  Then `RowsLength { len, needed }` if `px.len() < needed` (`needed` saturates at `usize::MAX`,
  and then no buffer is long enough). Then `StrengthLength { pixels, found }` with `pixels = width
  * height` if a per-pixel slice differs from it. `width == 0` or `height == 0` is `Ok(())` once
  the checks pass, and nothing is written. The buffer is unchanged on every error. `Display` is
  one line: `row stride {stride} is shorter than a row of {row} samples` and `pixel buffer length
  {len} is shorter than the {needed} samples its rows need`.
- **Equality.** On `Ok`, the buffer equals calling the contiguous `apply_*` on each row's slice in
  turn, with `PerPixel(&m[r * width .. (r + 1) * width])` for row `r`, bit for bit, for every
  layout, interpolation and strength. No numeric rule changes (DEC-006).
- **The fast paths.** `apply_u8_strided` builds the `u8` tables once per call. `apply_u16_strided`
  decides the table path on the image's `width * height` pixels against the 262,144-pixel
  threshold and the body (SPEC-035), and builds the tables once per call; a row of a few thousand
  pixels, applied on its own, never reaches the threshold. The bits are the same either way; this
  is speed. The strided forms never panic and allocate only what the contiguous forms do.
- **Pinned by** `tests/apply_strided.rs`: equality with the per-row loop on 3,600 cases with
  sentinels in the padding and after the last row, the `u16` table path on a 513 x 512 image, every
  error with its fields and order, and a stride equal to the row against the contiguous call. The
  `apply` fuzz target has a strided mode.

## GPU export (SPEC-022)

```rust
impl Lut3d {
    pub fn to_rgba_f32(&self) -> Vec<f32>;
    pub fn to_rgba_f16_bits(&self) -> Result<Vec<u16>, F16Overflow>;
    pub fn to_rgba_f16_bits_saturating(&self) -> Vec<u16>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct F16Overflow { pub index: usize, pub channel: u8, pub value: f32 }
```

- **Layout.** Each export holds `4 * N^3` values. Entry `i` of `table()` becomes values `4i` to
  `4i + 3`: red, green, blue, then alpha 1.0 (`0x3C00` in binary16). Red varies fastest, so
  texel `(r, g, b)` starts at `4 * (r + N*g + N*N*b)`. The `f32` export copies the bits, so `-0.0`
  and subnormals survive. The domain is not exported. A cube's 1D shaper is not exported either:
  a shader applies it first, and v0.1 has no export for it (a shaped cube exports its 3D table).
- **binary16.** IEEE 754 half precision, rounded to nearest with ties to even, subnormals
  included, by integer operations on `f32::to_bits` only (no `f16` type, no float arithmetic),
  so the bits are the same on every target. It matches the hardware conversion on every `f32`
  bit pattern (FNV-1a 64 digest `0xe063384da55e2325`, checked by `f16_exhaustive`, which
  `ci/gates.sh test` runs in a release build). NaN would become `sign | 0x7E00 | (mantissa >> 13)`;
  table entries are never NaN or infinite.
- **Overflow.** A value of magnitude 65520 or more would round to infinity.
  `to_rgba_f16_bits` returns `F16Overflow { index, channel, value }` for the first such entry in
  table order (lowest index, then lowest channel), with the entry's own value. Values in
  (65504, 65520) round to 65504 and are not an error. `to_rgba_f16_bits_saturating` gives the
  same bits wherever that succeeds and `0x7BFF` or `0xFBFF` (plus or minus 65504) for an entry
  that would overflow. A parsed file can reach this: `tests/corpus/tier1/number_1e37.cube`.
  `F16Overflow` implements `Display` (one line) and `core::error::Error`.
- **Addressing** (DEC-008, DEC-006). With `t = clamp((x - lo) / (hi - lo), 0, 1)` per channel:
  - *unfiltered fetch (recommended):* cell `i = min(floor(t * (N - 1)), N - 2)`, fraction
    `t * (N - 1) - i`, the eight texels by integer index, linear steps red then green then blue;
  - *hardware-filtered sampling:* clamp-to-edge at `coord = t * (N - 1) / N + 1 / (2N)` (the
    texel-centre correction `1/(2N)`). Common GPUs quantise filter weights to about 8 bits, so
    this path cannot meet the tolerance below; the unfiltered path is the one that can.
- **Parity tolerance** (DEC-008): `|a - b| / max(|b|, 0.1) <= 0.002`, with no NaN or infinity.
- **binary16 keeps 11 significant bits.** For a table with large entries, where an output near
  zero comes from cancelling large corners, the rounding of those corners is not scaled down by
  the metric's 0.1 floor, so the tolerance can be exceeded. The 3D table of the Resolve shaper
  corpus file (`tier2/resolve_shaper_3d_17.cube`, entries from -2030 to 12) reaches 1.26e-2 at
  the test's own sample points and at least 1.77e-2 under denser sampling (150,000 random
  points); a maximum over sampled points is a lower bound. Use the `f32` export for such tables.
  Every export that clips no entry meets the derived bound
  `|a - b| <= 2^-11 * max|corner| + 2^-24 + 1e-5 * max(|b|, 0.1)`, with `max|corner|` the largest
  magnitude among the eight corners of the sampled cell. A saturating export that clips an entry
  of magnitude 65520 or more to 65504 is not bounded by it near that entry.
- **Checked by** `tests/gpu_export.rs`, with `f64` CPU models of both sampling methods (not a
  GPU): on the `f32` export both models match `Lut3d::eval` (trilinear) within 1e-5; on the
  binary16 export, within 0.002 on every corpus 3D table that exports, except the one listed
  above, which must keep exceeding it.

## Errors

`ParseError { line, column, kind }` with a `#[non_exhaustive]` `kind`; warnings carry the
same position and a `WarningKind`. `Display` is one line suitable for a CLI. Constructors
return `SizeError` / `TableError`; `apply_*` returns `ApplyError` on a length mismatch (`#[non_exhaustive]`, one-line `Display`; see "Apply");
`write` returns `WriteError` (`#[non_exhaustive]`, `Send + Sync`, one-line `Display`; see "Writing"). No public function panics on any input (DEC-003).

### Position rules, for every kind (SPEC-010)

`line` and `column` are 1-based, and `column` is a byte offset into the line, counted after
any byte order mark. A position lies inside the input (the fuzz target checks it, property
P1): with `n` lines, `line <= n + 1`; on line `n` or before, `column <= len + 1`, where `len`
leaves the terminator out; on line `n + 1` the column is 1. Line `n + 1` is the end of the
input after a final terminator, or the only position of an empty input. The terminators are
LF, CRLF and a lone CR; a final line may have none.

The tables below hold one row per kind. The "Modes" column says what each mode does with the
condition. The text of each kind is pinned in `tests/parse_core.rs` (`display_text_is_pinned`),
and the unit tests `api_contract_lists_every_kind` (`src/parse/diag.rs`) and `api_contract_names_every_write_kind` (`src/write.rs`) fail if a kind has no row or mention here, or a row names no kind.

### Error kinds

| Kind | Condition | Modes | Position |
|---|---|---|---|
| `BadNumber { reason }` | A value token breaks the number grammar (reasons below), a size token is not plain digits, or a line starts with a byte that cannot start a keyword, a number or a comment. A line starting `nan`, `inf` or `infinity` (any case) is a data row, refused here. | Both modes. `+5` is also an error in strict mode only, as `BadCharacter`. | The first offending byte of the token. `TooLarge`: the token's first byte. A bad size token: the offending digit position. |
| `SizeOutOfRange { size, min, max }` | A declared size is outside 2 to 256 (3D) or 2 to 65 536 (1D). `size` is saturated at `u64::MAX`. | Both modes. | The size keyword's value token. |
| `TooLarge { size, limit }` | A size in range but above `max_3d_size` or `max_1d_size`, or whose row count or byte cost does not fit. | Both modes. | The size keyword's value token. |
| `NonAscii` | A byte of 0x80 or above outside a comment or `TITLE` text. | Both modes. | That byte. |
| `InvalidUtf8` | Ill-formed UTF-8 in a comment or `TITLE` text. | Both modes. | The offending byte. |
| `LineTooLong { len }` | A line over 250 bytes, terminator not counted. | Strict mode. Lenient mode warns `LineTooLong`. | Column 251. |
| `Strict(kind)` | Strict mode refuses a condition that lenient mode reports as the warning `kind`. The text names that condition. | Strict mode only. | The warning's position (next table). |
| `RepeatedKeyword` | A known keyword twice in the header, in any case. `TITLE` included. | Both modes. | The second keyword token. |
| `RowCount { expected, found }` | The data rows differ from the declared count: `size` for 1D, `size^3` for 3D, and for a shaper the shaper's size plus the 3D size cubed. `found` counts every data row. | Both modes. | Too many: the first token of the first extra row. Too few, none included: the value token of the size keyword whose table is incomplete (`LUT_1D_SIZE` if fewer than the shaper's rows were found, otherwise `LUT_3D_SIZE`). |
| `BadDomain { reason }` | A domain has a lower bound that is not below its upper bound in some channel (equal bounds included). | Both modes. | `DOMAIN_*`: the channel's token on the later of the `DOMAIN_MIN` and `DOMAIN_MAX` lines. An input range: its `hi` token. |
| `MissingSize` | A data row before any `LUT_1D_SIZE` or `LUT_3D_SIZE`, or no size keyword at all. | Both modes. | The first token of the first data row, or the end-of-input position. |
| `ValueCount { expected, found }` | A keyword line or a data row holds the wrong number of values. | Both modes. | Too many: the first token past the expected count. Too few: just past the end of the line's content. |

### Warning kinds

Each warning kind is reported once per input, at its first occurrence. In strict mode a
warning kind is an error `Strict(kind)` at the same position, with one exception: a blank line
is silent in lenient mode and warns `BlankLine` in strict mode, and `EncodingComment` warns in
both modes.

| Kind | Condition | Modes | Position |
|---|---|---|---|
| `Bom` | A UTF-8 byte order mark at byte 0. | Lenient warns; strict errors. | Line 1, column 1. |
| `Crlf` | A CRLF terminator. | Lenient warns; strict errors. | The end of the line: its length plus one. |
| `LoneCr` | A lone CR terminator. | Lenient warns; strict errors. | The end of the line: its length plus one. |
| `LineTooLong` | A line over 250 bytes, terminator not counted. | Lenient warns; strict is the error `LineTooLong`. | Column 251. |
| `IndentedComment` | A comment line with leading spaces or tabs. | Lenient warns; strict errors. | Column 1 of the line (a text error in the comment comes first). |
| `TrailingComment` | A comment after data on the same line. | Lenient warns; strict errors. | The `#`. |
| `BlankLine` | A blank line. | Lenient is silent; strict warns. | Column 1. |
| `KeywordCase` | A keyword that is not in upper case. | Lenient warns; strict errors. | The keyword token. |
| `NumberTrailingDot` | A number with a trailing dot, such as `5.`. | Lenient warns; strict errors. | The dot. |
| `NonAsciiText` | Valid non-ASCII text in a comment or `TITLE` text. | Lenient warns; strict errors. | The first non-ASCII byte. |
| `UnknownKeyword` | A keyword the reader does not know; kept in `Cube::extra`. | Lenient warns; strict errors. | The keyword token. |
| `UnquotedTitle` | A `TITLE` value that is not a complete quoted string. | Lenient warns; strict errors. | The opening quote if unterminated; otherwise the value's first byte; a bare `TITLE`: just past the end of the content. |
| `TitleTrailingText` | Text after the closing quote of a `TITLE` value; dropped. | Lenient warns; strict errors. | The first byte after the closing quote that is not a space or tab. |
| `KeywordAfterData` | A keyword line after the first data row; ignored. | Lenient warns; strict errors. | The keyword token. |
| `DialectMix` | A `DOMAIN_*` keyword together with a Resolve keyword or both size keywords (a shaper); the Resolve keywords win. | Lenient warns; strict errors. | The keyword that completes the mix. |
| `UnusedRange` | An input range for a table the file does not have; ignored. | Lenient warns; strict errors. | The range keyword. |
| `EncodingComment` | A header comment that starts (after spaces and tabs) with `lut-rs v` but is not exactly `# lut-rs v1: input=<space> output=<space>` with DEC-015's tokens; or a second well-formed one. The comment is kept in `comments` and `encoding` is left as it was. | Lenient warns; strict warns. Never an error, and the one kind that stays a warning in strict mode. | The first byte at which the text can no longer match the form (just past the end of the line's content for a text that stops early); a second well-formed comment: its `l`. |

### Number error reasons

| Reason | Condition | Position |
|---|---|---|
| `Empty` | The token is empty. | The token. |
| `BadCharacter` | A character the grammar does not allow (`nan`, `inf`, `0x10`, a second dot or sign). | That character. |
| `NoDigits` | A sign or dot with no digit. | Where a digit was expected. |
| `BadExponent` | An `e` or `E` with no digits after it and its optional sign. | The `e`. |
| `TooLarge` | The magnitude is above 1e37, or overflows `f32`. | The token's first byte. |

### The brief's names

The brief's kind list maps onto the shipped names:

| Brief | Shipped |
|---|---|
| `BadKeyword` | `UnknownKeyword` (warning), or `Strict(UnknownKeyword)` |
| `DomainInverted` | `BadDomain` |
| `ConflictingSize` | None: two sizes make a shaper, and a repeat is `RepeatedKeyword`. |

### The memory bound (SPEC-010)

`parse` allocates at most 32 bytes per input byte for the header and warnings, plus the table
it builds. The table holds at most `max_3d_size³` (and `max_1d_size`) rows, and never more
than the input has room for. Within 65,536 bytes of input no single allocation exceeds 1.5 MiB (the list of unknown keywords at 32,768 entries); the fuzz gate checks it.

- **Measured.** The fuzz crate's `memory_bound` bin counts the peak heap of `parse` with the
  default options on about 1 MiB of input: comment lines cost 12.0 bytes per input byte,
  unknown keywords in lenient mode 24.5 (the most), blank lines and extra rows 0.0, and a table
  of declared rows 2.0 (`LUT_3D_SIZE 65` then rows) or 0.7 (`LUT_1D_SIZE 65536`, short). Header
  metadata is the only part that grows faster than the table, and it is linear in the input.
- **No limit on comments or unknown keywords.** The cost is linear in the input, so a caller
  that accepts untrusted input already bounds it by bounding the input size. `ParseOptions`
  keeps its three fields.
- **Shaper worst case.** A shaper plus a 3D table has no combined limit: each table is bounded
  by its own limit. The worst case is `max_1d_size + max_3d_size³` rows of 12 bytes: 340 161
  rows, about 4.1 MB at the defaults (65 536 + 65³; the 3D table alone is 3.3 MB). The input
  has to hold those rows for the table to grow that far.

## Guarantees

- Every `Lut1d`, `Lut3d` and `Cube` is `Send + Sync`.
- Output depends only on each pixel; splitting work across threads or row bands gives bit-identical results.
- Evaluation, writing and conversion are bit-identical on x86_64, aarch64 and wasm32 (DEC-006).

## v0.2 additions (PROJ-002)

`Lut3d::resample`, `compose`, `compare`, `lut_from_hald`, `Cube::canonical_bytes`, and
fast integer paths that reproduce the general path exactly.

### `Lut3d::resample` (SPEC-031)

```rust
impl Lut3d { pub fn resample(&self, size: u16, interp: Interp) -> Result<Lut3d, TableError>; }
```

The same look at another size. The rule (DEC-006):

1. `size` outside 2 to 256 returns `TableError::Size(SizeError::OutOfRange { size, min: 2, max: 256 })`
   before anything is allocated or evaluated.
2. `size == self.size()` returns a copy, equal bit for bit (the sign of zero included); `interp` is not
   used. Baking `eval` at the table's own size is not a copy: `s = t * (N - 1)` is not always an integer at
   a node, and many sizes change entries (by up to about 2e-5 on random tables).
3. Otherwise the result is `Lut3d::bake(size, self.domain(), |c| self.eval(c, interp))`: the domain is
   kept, and each entry is `eval` at its bake node. The first non-finite result in table order returns
   `TableError::NonFinite { index, channel }`. Parsed tables cannot reach it (the reader rejects
   magnitudes above 1e37); a table with entries near `f32::MAX` can, because tetrahedral evaluation can
   overflow there.

The error is `TableError`, not the brief's `SizeError`, because of that last case.

**Refinement bound.** When `size = k (N - 1) + 1` with `k` from 2 to 4 and `size <= 129`, the result
evaluates to the source's value within `128 * f32::EPSILON * max|entry|`, for both interpolations. Refinements to larger sizes were measured above the bound (C up to about 180 at size
256) and are not bounded. Tested over a 37 by 37 by 37 grid of the source's domain. Measured: at most 3.53
on the corpus tables (`resolve_shaper_3d_17`'s main table), 61.67 on T3's random tables (sizes 2 to 33),
and up to about 120 on random tables across the whole range (N 2 to 64, `k` 2 to 4; worst N 37 to 73), so
the margin there is small.

**Other sizes** lose or gain detail and the difference depends on the look; it is recorded, not bounded.
Measured as the largest absolute difference between `resample(size).eval(x)` and `eval(x)` over the same
37-point grid, tetrahedral then trilinear, for the corpus 17-point tables:

| table | 9 | 18 | 33 | 65 |
|---|---|---|---|---|
| `identity_17` | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 |
| `gamma2_17` | 3.5e-3, 3.5e-3 | 1.8e-3, 1.8e-3 | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 |
| `invert_17` | 1.2e-7, 1.8e-7 | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 |
| `saturation_half_17` | 1.8e-7, 2.4e-7 | 1.8e-7, 2.4e-7 | 1.8e-7, 2.4e-7 | 1.8e-7, 1.8e-7 |
| `swap_rb_17` | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 |
| `iridas_acescg_to_srgb_17` | 0.477, 0.477 | 0.183, 0.224 | 1.4e-6, 1.9e-6 | 9.5e-7, 1.9e-6 |
| `iridas_srgb_to_g22_17` | 1.7e-2, 1.7e-2 | 1.3e-3, 1.3e-3 | 1.2e-7, 1.2e-7 | 1.2e-7, 1.2e-7 |
| `resolve_3d_acescg_to_srgb_17` | 0.477, 0.477 | 0.183, 0.224 | 1.4e-6, 1.9e-6 | 9.5e-7, 1.9e-6 |
| `resolve_shaper_3d_17` (main table, spans about 2,000) | 424, 423 | 37.3, 57.0 | 2.4e-4, 2.4e-4 | 2.4e-4, 3.7e-4 |

The columns 33 and 65 are refinements (33 is 2 (17 - 1) + 1; 65 is 4 (17 - 1) + 1), so they sit at the
rounding level; 9 and 18 are not.

**OCIO agreement is checked for tetrahedral only.** `ociobakelut --cubesize` resamples tetrahedrally over
[0, 1] and has no interpolation option; `oracle/resample.sh` checks 39 corpus files at sizes 2, 9, 33 and
65 within 1e-6 (worst 6.56e-7 on every platform run; x86_64 runners gave 5.07e-7 or 6.56e-7 depending on the runner; see `oracle/FINDINGS.md`). Trilinear resampling is covered by the
bit-exact node tests and the refinement bound.

### `compose` (SPEC-032)

```rust
pub fn compose(first: &Cube, then: &Cube, size: u16, interp: Interp) -> Result<Lut3d, TableError>;
```

Two cubes in sequence, baked into one 3D table. Any two bodies compose (`D1`, `D3` or `Shaped`). The rule
(DEC-006):

1. `size` outside 2 to 256 returns `TableError::Size(SizeError::OutOfRange { size, min: 2, max: 256 })`
   before anything is allocated or evaluated.
2. The result's domain is `first`'s input domain: the table's domain for a `D1` or `D3` body, the shaper's
   domain for a `Shaped` one. `then`'s domain plays no part (its evaluation clamps).
3. The result is `Lut3d::bake(size, domain, |c| then.eval(first.eval(c, interp), interp))`, with
   `Cube::eval` for both: a `Shaped` body applies its shaper then its table, and a `D1` body ignores
   `interp`. There is no copy branch (composing with an identity is not `resample`: the last bits differ in
   most cases). The first non-finite result in table order returns `TableError::NonFinite { index, channel }`;
   a finite pair can reach it with entries near `f32::MAX`.
4. Neither cube's title, comments, dialect, video-range flags or encoding is read or checked.

The error is `TableError`, as for `resample`: there is no `ComposeError`, because the two failures (size,
non-finite) are the two variants `TableError` already has.

**Exact at the nodes, measured between them.** Each entry equals `then.eval(first.eval(node))` bit for bit.
Between the nodes the result differs from applying the two cubes in turn, by an amount that depends on the
looks and is recorded, not bounded. The figures below are the largest `e = |a - s| / max(1, |s|)` over one
sample of `first`'s input domain (a 41 by 41 by 41 grid and 20,000 pseudo-random points; `tests/compose.rs`
T4 pins each to the bit), where `a` is the composed table's `eval` and `s` the two cubes applied in turn.
Each is a lower bound on the worst point, not a bound: a denser probe found up to 1.27 times these figures.
Trilinear, then tetrahedral:

| first then then | 17 | 33 | 65 |
|---|---|---|---|
| `iridas_acescg_to_srgb_17` then `iridas_srgb_to_g22_17` | 0.188, 0.182 | 0.137, 0.136 | 0.079, 0.071 |
| `resolve_1d_srgb_to_g22_17` then `gamma2_17` | 2.5e-3, 2.5e-3 | 1.3e-3, 1.3e-3 | 5.5e-4, 5.5e-4 |
| `gamma2_17` then `resolve_1d_srgb_to_g22_17` | 2.8e-4, 2.8e-4 | 1.2e-4, 1.2e-4 | 7.5e-5, 7.5e-5 |
| `gyroflow_legal_to_full` (1D) then `resolve_3d_acescg_to_srgb_17` | 0.321, 0.260 | 0.156, 0.125 | 0.069, 0.060 |
| `resolve_shaper_3d_17` then `identity_2`, shaper domain | 0.866, 0.915 | 0.966, 0.883 | 0.933, 0.872 |
| the same, inputs in [lo, 1] | 0.957, 0.957 | 0.915, 0.915 | 0.829, 0.829 |

Smooth and affine pairs lose little (`saturation_half_17` then `swap_rb_17`, `invert_17` then `gamma2_17`:
under 4e-7). The large figures are where the first table's output leaves [0, 1] and the second clamps it, so
the composite has a kink inside a cell that no uniform grid represents.

**A shaped `first` keeps little of its look when its shaper domain is wide.** The nodes are spread over the
shaper's domain. `resolve_shaper_3d_17`'s shaper spans [-0.0069, 222.86]; at size 65 the nodes are 3.48
apart, so every input in [0, 1] falls in the first cell, and the table loses 0.83 to 0.96 over the inputs
in [lo, 1] (up to 0.97 over the whole shaper domain). Baking over [0, 1] instead would help only partly (0.18 at 65, 0.13 at 129, for that file: its
3D table jumps by about 1,000 between neighbouring entries). `compose` has no domain argument; this is
question `compose-chosen-domain`.

**OCIO agreement is checked for tetrahedral only.** `ociobakelut --lut F --lut G --cubesize M` bakes F then G
at each node over [0, 1], tetrahedrally; `oracle/compose.sh` checks 11 pairs at sizes 2, 9, 33 and 65
within 1e-6 (worst 7.15e-7 over every platform run; see `oracle/FINDINGS.md`). Two kinds of pair are not
checked, because OCIO disagrees beyond 1e-6 for a reason that is not a lut-rs fault: a 1D legal-to-full table
then a steep 3D table (1.01e-6 to 1.67e-6) and any pair whose `then` is `resolve_shaper_3d_17` (4.6e-6 to
7.5e-6). Trilinear composition is covered by the bit-exact node tests.

### `lut_from_hald` (SPEC-033)

```rust
pub fn lut_from_hald(level: u16, rgb: &[[f32; 3]]) -> Result<Lut3d, HaldError>;
```

A 3D table from the pixels of a Hald CLUT image the caller has decoded. The crate reads no image file.

**The layout** (P-07). A Hald image of level `L` is `L^3` pixels wide and `L^3` high and holds the `L^6` nodes
of a table of size `N = L^2`, red fastest, then green, then blue, read row-major. Node `(r, g, b)` is at column
`x = r + N * (g % L)` and row `y = g / L + L * b`, so its index in the row-major pixel slice is
`y * L^3 + x`, which is `r + N*g + N*N*b`: the same index as the table entry. Levels 2 to 16 give sizes 4 to
256, the 3D size limit.

**The rule** (DEC-006):

1. `level` outside 2 to 16 returns `HaldError::Level { level, min: 2, max: 16 }`, whatever the pixels are.
2. `rgb.len()` other than `level^6` returns `HaldError::Length { expected: level^6, found: rgb.len() }`. Both
   checks run before anything is allocated.
3. The first non-finite value in pixel order, then channel order, returns `HaldError::NonFinite { index,
   channel }`; `index` counts pixels, not floats.
4. Otherwise the result is a `Lut3d` of size `level^2` over the unit domain whose entry `i` is pixel `i`, bit
   for bit: no scaling, clamping or rounding, so `-0.0` and values outside [0, 1] are kept.

**Errors** (`HaldError`, `#[non_exhaustive]`, `Display` without a trailing newline, no source):

| Variant | Message |
|---|---|
| `Level { level, min, max }` | `Hald level {level} is outside the supported range {min} to {max}` |
| `Length { expected, found }` | `Hald image has {found} pixels but {expected} are required` |
| `NonFinite { index, channel }` | `Hald pixel {index} has a non-finite value in channel {channel}` |

**What the caller decodes.** Pass the image's pixels row-major, as `f32`: an 8-bit image as `v / 255`, a
16-bit one as `v / 65535`. An 8-bit image holds only 256 levels per channel, so it carries less precision than
the table it makes. The values are the table's outputs; no colour encoding is converted or checked. Writing a
table out as a Hald image is not part of the API (a test helper does it to show the round trip is exact).

**Agreement with `haldclut` is checked on 16-bit images, [0, 1] only.** `oracle/hald.sh` has ffmpeg make Hald
images of 10 corpus looks at levels 2, 3, 4, 6, 8 and 16 (`haldclutsrc` in `rgb48le`, then `lut3d`), applies a
seeded 256 by 256 image through ffmpeg's `haldclut` and through lut-rs, for both interpolations, and compares
within one code and DEC-009's round-down floor: 120 comparisons. A 16-bit image holds only [0, 1], so ffmpeg
clips `out_of_range` when it makes its image (`number_1e37` is not in the list: `oracle/FINDINGS.md` says why); `lut_from_hald` itself keeps any finite
value (a float Hald image can hold more), which `tests/hald.rs` checks and the oracle does not. The measured
figures and the faults each comparison catches are in `oracle/FINDINGS.md`.

### Canonical bytes (SPEC-037)

```rust
impl Cube {
    pub const CANONICAL_VERSION: u8 = 1;
    pub fn canonical_bytes(&self) -> Vec<u8>;
}
```

One byte string per cube content, for hashing and cache keys. Equal content gives equal bytes and different
content different bytes, on x86_64, aarch64 and wasm32. The crate has no hash: the caller hashes the bytes with
whatever it likes. The format is DEC-016 (normative); this section says what a caller needs.

**Content.** The look, not the file. In: the body (its kind, each table's size, domain and entries), the
encoding (both sides, by their DEC-015 token texts) and the two video-range flags. Out: the title, the
comments, the unknown keywords and the dialect. A renamed, re-commented or re-dialected file keeps its bytes,
and so does a table written with `Precision::RoundTrip` and read back.

**Layout, version 1** (all integers and floats little-endian): the magic `LRCB`, the version byte `1`, the body
kind (`1` 1D, `2` 3D, `3` shaped), the input and output token texts (a length byte, then ASCII), the
video-range byte (bit 0 input, bit 1 output), then each table (the shaper first) as its size `u32`, six domain
`f32` bit patterns (lower bound's red, green, blue, then the upper bound's) and its entries in stored order,
each as three `f32` bit patterns.

**Length.** `9 + len(input token) + len(output token)`, plus `28 + 12 * entries` for each table. A 33-point 3D
table with no encoding gives 431,295 bytes; a 256-point one gives 201,326,643. The bytes are built in one `Vec`
of exactly that length, so a caller hashing the largest tables holds a second copy of the table for a moment.

**Zero and NaN.** Every entry and domain bound is kept bit for bit, so `-0.0` differs from `0.0` (although
`PartialEq` calls them equal): a table whose zero entries are `-0.0` gives `apply_f32` outputs that differ in
their sign bit (up to about 5% of outputs at strength 1), so the two are not the same look. NaN and infinity
cannot occur, because every entry and domain bound is finite by construction.

**Change policy.** The bytes for a given content never change while `CANONICAL_VERSION` is 1, in any release.
Changing the layout, the content split or a rule needs a new version, a decision that supersedes DEC-016 and a
release note that says hashes change (a minor version before 1.0, a major one after). A new DEC-015 token is
not a change: it only gives bytes no earlier cube could produce. `canonical_bytes` always writes the current
version; a caller that stores hashes can read byte 4 to tell which version made them.

**Not provided.** A decoder, a streaming form that does not allocate, and a hash.

### `compare` (SPEC-038)

```rust
pub struct CompareOptions { pub samples: u16, pub interp: Interp, pub domain: Option<Domain> }
#[non_exhaustive] pub struct Comparison {
    pub max: [f32; 3], pub p99: [f32; 3],
    pub max_combined: f32, pub p99_combined: f32,
    pub worst: [f32; 3], pub samples: u32,
}
#[non_exhaustive] pub enum CompareError {
    Samples { samples: u16, min: u16, max: u16 },
    Domain(DomainError),
}
impl CompareOptions { pub const MIN_SAMPLES: u16 = 2; pub const MAX_SAMPLES: u16 = 129; }
pub fn compare(a: &Cube, b: &Cube, opts: &CompareOptions) -> Result<Comparison, CompareError>;
```

How far two cubes differ: the maximum and the p99 difference, per channel and combined, in the tables' own
encoding. The p99 is taken over a dense grid; the maximum over that grid and over every node of each cube's first
table. It is what a caller gates on when a LUT is resampled, composed or re-exported.
`CompareOptions::default()` is `{ samples: 68, interp: Interp::Tetrahedral, domain: None }`; the struct is
not `#[non_exhaustive]` (as `ParseOptions`), `Comparison` is. `CompareError` implements `Display` and `Error`.
The rule (DEC-006; it adds no numeric rule):

1. `samples` outside 2 to 129 returns `CompareError::Samples { samples, min: 2, max: 129 }`. Then the domain:
   `opts.domain` if given, otherwise the union of the two input domains (per channel the smaller lower bound
   and the larger upper bound, with `-0.0` below `0.0`) through `Domain::new`; an error there returns
   `CompareError::Domain` (only `SpanNotFinite` can occur, and only for built domains: parsed bounds are at
   most 1e37). The input domain is the table's for a `D1` or `D3` and the shaper's for a `Shaped` body, as
   for `compose`. Both checks come before anything is allocated or evaluated.
2. The sample is `samples` values along each channel: the lower bound, the upper bound, and between them
   `lo + (hi - lo) * (k / (samples - 1))` (the bake-node formula), every combination, red fastest, then green,
   then blue.
3. The difference at a point and channel, with `x` from `a` and `y` from `b` (`Cube::eval` with `interp`; a
   `D1` ignores it), is 0 if `x` and `y` have the same bits, otherwise `|x - y|`, and `+inf` if that is NaN.
   A cube against itself is therefore 0 even where evaluation gives `inf`; the NaN case cannot occur with
   today's evaluation and is there so a NaN could never hide from the maximum.
4. The combined difference at a point is the largest of the three channel differences: still in the tables'
   own units, no arithmetic, no overflow. `max_combined` is the largest of `max`, and `p99_combined` is at
   least each channel's `p99`.
5. The maximum is the largest difference over all points, the samples of rule 2 and the nodes of rule 7 (0 if
   all are 0). `worst` is the lowest point, by blue, then green, then red in `total_cmp` order, where the
   combined difference reaches `max_combined`; the domain's lower corner when every difference is 0. It does
   not depend on the order the points are visited in.
6. The p99 is nearest rank over the samples of rule 2: sort the `n` differences with `f32::total_cmp` and take
   the one at 1-based rank `ceil(99 n / 100)`, computed in integers.
7. Both cubes are also evaluated at every node of each cube's first table (the one an input meets first: the 1D
   table, the 3D table, or the shaper), each coordinate clamped to the sampled box. A 1D table's channels are
   independent, so its node `k` is one point, node `k` of all three channels. These points count for `max`,
   `max_combined` and `worst`. They do not count for the p99 figures or `samples`.

**What the maximum guarantees**, for tables whose evaluation does not overflow (a parsed table's never does):

- Two `D1` cubes of any sizes and domains: the difference is piecewise linear with its corners at the nodes, so
  `max` is the true maximum over the sampled box, up to the rounding of the node coordinates to `f32`. Over
  [0, 1] the effect is small: a shortfall of 0.004 was measured for entries that jump from 0 to 1, in tables of
  over 50,000 entries. It can be much larger for a finely divided table over a narrow domain far from 0. For two
  4,096-entry tables over [1000, 1001], one all zeros and the other zeros except three neighbouring entries of
  -0.9, 1 and 0.95 (2184 to 2186), 9 samples give a maximum of 0.952, and the input 1000.5336 shows 0.989.
- Two `D3` cubes with the same size and domain: the difference at any point is a weighted mean of the
  differences at the nodes, so the same holds over the whole input domain. With an explicit box the nodes
  outside it are clamped to its surface, so the maximum inside a cell the box cuts is only sampled.
- `D3` cubes of different sizes or domains, a `D1` against a `D3`, and any shaped cube: a sampled maximum. The
  nodes of a shaped cube's 3D table are not visited, since that needs the shaper's inverse.

A maximum of 0 is not an identity check, and the p99 figures are sampled in every case. To check that two
tables are identical, compare `Cube::canonical_bytes` (which also covers the encoding and the video-range
flags).

The result is bit-identical on x86_64, aarch64 and wasm32 (a digest over the 57 neighbouring corpus pairs is
pinned for all three), is 0 for a cube against itself, and is the same for `compare(a, b)` and
`compare(b, a)`. Neither cube's title, comments, dialect, video-range flags or encoding is read, and the two
encodings are not checked to match: read `Cube::encoding` first if that matters.

**The brief said `-> Comparison`.** `compare` returns a `Result` because `samples` is a public field that can
be out of range, and because two built cubes' domains can have a union too wide for a `Domain`. This is the
same move as `Lut3d::resample` returning `TableError` where the brief said `SizeError`.

**Why 68 samples.** A grid that lands on the nodes of a table sees nothing between them. Take a smooth look
baked at 17 points and the same look baked at 33, which agree at every node of the 17-point table: over 17
samples per axis the p99 is 0, and over 33, 38, 65, 68, 97 and 129 it is 0.0466, 0.0403, 0.0466, 0.0445, 0.0466
and 0.0349. The maximum is 0.0466 (blue) at each of these counts, because rule 7 visits the 33-point table's
nodes. The p99, and the maxima where they are sampled, still need samples between nodes. 68 samples put a
sample every 1/67 of the domain, and as 67 is prime an interior sample coordinate is (in exact arithmetic) a
node coordinate only of tables of `67 k + 1` points (68, 135, 202, 269 and so on).

**The domain rule matters.** The 58 corpus tables have three input domains: [0, 1] (53), [-0.5, 1.5] (4) and
one shaper over [-0.0069, 222.86]; 269 of the 1,653 corpus pairs have different input domains. For
`tier1/domain_only.cube` (over [-0.5, 1.5]) against `tier2/iridas_acescg_to_srgb_17.cube`, the p99 over the
union of the domains is 9.216 (red) and over [0, 1] 7.180, so where the domains differ the figure depends on
the rule. Pass `domain: Some(..)` to compare over a box of your own.

**Infinite differences.** A built table of entries near `f32::MAX` evaluates to `+inf` under tetrahedral
interpolation (PATCH-004), so a difference can be `inf`; it is never NaN.

**Size and time** (release build, Apple M4 Pro). The time includes the node pass of rule 7, which grows with
the table. With default options (68 samples, 314,432 grid points) two `D3` tables of one size took 5.8 to 5.9
ms at 17 points, 6.2 to 6.6 ms at 33, 10.1 to 10.4 ms at 65, 39 to 41 ms at 129 and 276 to 282 ms at 256; two
65,536-entry `D1` tables took 4.7 to 5.0 ms. Two large tables of different sizes cost both node passes. For two
33-point tables, 129 samples (2,146,689) took 38 to 39 ms and 38 samples (54,872) 1.5 to 1.6 ms. The memory is
16 bytes a sample (three channel lists and the combined list), 5.0 MB at 68 and 34.3 MB at 129, and one list of
a table's node coordinates, at most 786 KB.

**Not provided.** Perceptual or colour-space differences, a combined figure other than the largest channel
difference, comparing applied images, and a check that the two cubes share an encoding.
