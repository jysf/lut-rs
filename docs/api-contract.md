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
| Model | `Cube`, `Body` (SPEC-008); `Dialect`, `VideoRange`, `Body::Shaped` (SPEC-009); `Encoding` to come | DEC-004, DEC-007 |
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
  String)>, dialect: Dialect, video_range: VideoRange }` (`#[non_exhaustive]`, `Clone, Debug,
  PartialEq`, `Send + Sync`) with `Cube::new(body) -> Cube` (no title, no comments, no extra;
  `dialect` is `Resolve` for a `Shaped` body and `Adobe` otherwise; `video_range` is both flags
  false). The fields are public.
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
