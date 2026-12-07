# Test corpus

Files the reader, writer and evaluators are checked against (DEC-009, SPEC-005). The reader
(`parse`) is checked against tiers 1 to 3 by `tests/corpus.rs` (SPEC-008, SPEC-009): every
tier-1 file, the Resolve ones included, in both modes against the manifest's `lenient` and
`strict` columns and against a pinned outcome. No writer exists yet;
STAGE-002 adds the tests that use one. The suite passes with tiers 1 to 3 only; tier 4 is never
needed.

| Tier | Where | Made by | Committed | Checked by |
|---|---|---|---|---|
| 1 synthetic | `tier1/` | `tests/corpus.rs` | yes | `cargo test --test corpus` (bytes, manifest, per-row properties) |
| 2 tool-generated | `tier2/` | `regen_tier2.sh` (`ociobakelut`) | yes, with a `.cmd` sidecar each | `regen_tier2.sh --check` (oracle job) |
| 3 third-party | `tier3/` | copied from sources with a confirmed licence | yes, each listed in `NOTICE` | `cargo test --test corpus` (`NOTICE` and checksums) |
| 4 fetched | `cache/` (ignored) | `fetch_tier4.sh` from `tier4.list` | never | `fetch_selftest.sh` |

The whole committed corpus is held to 4 MiB (`corpus_size_budget`).

## Tier 1

`tests/corpus.rs` generates every file in memory and compares it byte for byte with the committed
copy; `LUT_RS_CORPUS_BLESS=1 cargo test --test corpus tier1_files_match_generator` rewrites the
files and the generated manifest columns. The generator is test code (a `write_cube` helper over
`Lut1d::identity`, `Lut3d::identity` and `Lut3d::bake`), not the crate's writer. Row text is Rust's
shortest round-trip `f32` formatting, `\n` line ends and a trailing newline. The transforms use only
basic `f32` operations (no `powf`, `exp`, `ln` or `mul_add`), so the bytes do not depend on the
platform.

- Identities: 3D at 2, 17 and 33, 1D at 2 and 17. The 65-point identity (about 7 MB of text) is
  produced in memory by `identity_65_in_memory` and not committed; the open question is
  `corpus-identity-65-not-committed` in `guidance/questions.yaml`.
- Analytic transforms at size 17: channel swap, invert, gamma 2 and a saturation matrix.
- One minimal file per row of the brief's reader-behaviour table, plus variants and the DEC-005
  number-grammar, text-field and Resolve-dialect cases (the shaper in both keyword orders, with
  both input ranges and one row short; a 1D input range; an inverted and an unused range; the
  video-range flags; `DOMAIN_*` with a shaper). A reader file is the smallest valid `.cube` (a 2-point 3D
  table, eight rows) that shows only that row's condition.
- `tier1/MANIFEST.tsv`: `file`, `row` (the brief's row name, or `<row> / <variant>`, or
  `DEC-005 / ...` or `DEC-015 / ...`, the encoding comment), `lenient` and `strict` (`accept`, `accept+warn` or `error`), `ocio` (what
  OpenColorIO 2.6.0 did, from `observe_ocio.sh --update`) and `note`. A note records every place OCIO
  disagrees with the expected outcome and is never edited to make them agree. Where the brief's
  table and DEC-005 differ (a mix of `DOMAIN_*` and `*_INPUT_RANGE`, keyword case), the columns
  record DEC-005; both rows were decided for DEC-005 on 2026-12-04 and their notes say so.
- `tier1_property_checks` holds one byte-level predicate per reader file (the BOM bytes, CRLF
  everywhere, a line of exactly 251 bytes, and so on), so a file cannot drift away from its row.
  Line length counts the bytes before the line terminator; the brief does not say whether the
  terminator counts (`long_line_250.cube` is the at-the-bound control).

`tests/corpus.rs` reads files, which the wasmtime run of DEC-012 does not allow, so it is gated
off on `wasm32-wasip1` (`#![cfg(not(target_os = "wasi"))]`); the host and MSRV runs cover it.

## Tier 2

`regen_tier2.sh` bakes each case with `ociobakelut` through `oracle/run.sh exec` (the pinned
container; `ORACLE_HOST=1` uses the host's tools for development) and `OCIO=ocio://default`, the
configuration built into the OpenColorIO wheel. Each `<name>.cmd` records the exact command, the
environment variable, the configuration, the tool version, the file's sha256 and what produced it.
`regen_tier2.sh --check` re-runs each sidecar command in a temporary directory and compares bytes;
`--selftest` shows that red.

What the tool writes, as measured on 2026-12-03 (OpenColorIO 2.6.0):

- `iridas_cube` always writes a 3D file: `LUT_3D_SIZE N` and the rows, no other keyword.
- `resolve_cube` without `--shaperspace` writes **no shaper and no range keyword**. For a
  transform with channel crosstalk it writes a 3D-only file that is byte-identical to the
  `iridas_cube` file for the same transform (the two sha256 values match), so the Resolve dialect
  cannot be told from the Adobe dialect by that file. For a transform with no crosstalk it writes a
  1D file (`LUT_1D_SIZE N`) instead of a 3D one.
- With `--shaperspace` it writes `LUT_1D_SIZE`, `LUT_1D_INPUT_RANGE lo hi` (a range such as
  `-0.006917 222.860901`, not 0 to 1), `LUT_3D_SIZE`, the shaper rows and then the 3D rows.
  `ociobakelut` refuses a shaper when the conversion from the input space to the shaper space has
  channel crosstalk (it did for `srgb_tx` to `ACEScct`).
- `iridas_acescg_to_srgb_17.cube` and the 3D-only Resolve file hold values below 0 and above 1 for
  out-of-gamut input (the "never clamp" row).

The committed bytes are the pinned container's (a CI run on linux x86_64, ffmpeg 9.0.2 and
OpenColorIO 2.6.0 as in `oracle/PINS`). The macOS arm64 host tools, same OpenColorIO version, print
other digits in the last place for the three files that involve the ACES conversion: 204 of the
4,913 rows of `iridas_acescg_to_srgb_17.cube` (and the identical Resolve 3D-only file) and 848 rows
of `resolve_shaper_3d_17.cube` differ, each by 1e-6 in one number as far as the first rows show; the
two files that hold only the sRGB and gamma 2.2 curves are byte-identical on both. The host
`regen_tier2.sh --check` first checks every committed cube against the sha256 in its sidecar (any
mismatch fails), then compares a fresh bake: a byte difference prints `INFO` and passes only for
those three named files (the sidecars that say `host_differs: yes`) and only when the run's mode
(`oracle/run.sh --mode`) is `native` or `host`; in any other file, or in the container mode (the
oracle workflow's container job, strict for every file), it fails. No variable is needed for the
default native run on macOS; `CORPUS_ASSUME_HOST=1` or `0` overrides the mode. Every sidecar must
say `host_differs: yes` or `host_differs: no`, and `--check` refuses one that does not before it
runs a tool. `tests/corpus.rs` (`tier2_host_differs_pinned`) holds the three names as literals, so
the list lives in two files. The workflow keeps the
freshly baked files as an artifact. After a change to a tier-2 command, or if a new container build
prints other digits, download that artifact and run `regen_tier2.sh --adopt <dir>` to commit the
container's bytes.

`regen_tier2.sh --selftest` runs on a host and in the container: its controls use the host-stable
files, and it shows both the container-strict and the host-lenient path red (a changed file, a stale
sidecar checksum, a wrong tool version, a command that is not `ociobakelut`, an output name that
could leave the temporary directory).

## Tier 3

Two files, each from a repository whose root `LICENSE` is the CC0 1.0 Universal text; the commit,
licence file checksum and file checksum are in `NOTICE`. They are real-world files that differ from
the synthetic ones: a 3D file with header comments, blank lines and `DOMAIN_*` lines, and a 1D file
with negative values.

## Tier 4

`fetch_tier4.sh` reads `tier4.list` (empty for now), downloads into `cache/` (or
`$LUT_RS_CORPUS_CACHE`), verifies each sha256, deletes a file whose checksum differs and refuses a
name that could leave the cache. With an empty or absent list, or with no network, it exits 0 after
saying so. `fetch_selftest.sh` shows each of those rules red next to a control, with `file://` URLs
(no network). `cargo test` never runs the script.

## Written files

`written/random9_roundtrip.cube` is not an input: it is the output of the writer (SPEC-011), a
9x9x9 Adobe file written with `RoundTrip`, from values the test `golden_bytes_match` generates
(`tests/support/golden.rs`: a fixed xorshift, with `-0.0`, the smallest subnormal,
`f32::MIN_POSITIVE` and plus and minus `1e37` mixed in). The test writes the same cube and
compares bytes, on the host, the MSRV toolchain, the CI test job and wasmtime, so a difference in
the bytes on any platform fails. It is created only by `LUT_RS_BLESS=1 cargo test --test write
golden_bytes_match`, read by eye, and committed; an empty or missing file fails the test.

## Public-friendly

Everything here is public (DEC-011). `public_friendly_text` fails on a home-directory path or a user
name in `NOTICE`, a `README.md`, a sidecar, the manifest, a script or the tier-4 list.
