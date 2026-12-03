# Provenance ledger

This ledger records the published source and terms behind every algorithm and format fact the crate relies on (DEC-009, constraint `provenance-and-clean-room`). Rows are never renumbered; later specs cite them by ID.

## Rules

- **Facts only.** Facts, names and terms are recorded. No text, illustration or sample code is copied from any source.
- **No copyleft implementation is read** for anything that ships.
- **External tools are run, never read or linked.** They act as oracles in a pinned container (DEC-009).
- **Terms** quote the licence name or the document's own notice.
- `tests/provenance_ledger.rs` checks the structure and these rules on every `cargo test`.

## Status vocabulary

- `verified`: the primary source was read on the date given in `Checked`.
- `secondary`: facts taken from a copy or summary; primary not yet read.
- `unverified`: named but not read (the `Source` cell says what was tried).
- `planned`: a source for a later spec, not yet used (`Checked` is `-`).

## Ledger

| ID | Fact or algorithm | Used by | Source | Terms | Status | Checked |
|---|---|---|---|---|---|---|
| P-01 | `.cube` format facts (Adobe dialect) | STAGE-002 reader and writer | Adobe *Cube LUT Specification* 1.0 (2013); the Adobe-hosted PDF returned HTTP 404 and the web archive could not be fetched | Not read; the brief states CC BY-NC-SA 3.0, to be confirmed from the document | unverified | 2026-12-02, PDF unreachable (404), terms not confirmed |
| P-02 | Resolve extensions (`*_INPUT_RANGE`, shaper, video-range flags) | STAGE-002 Resolve dialect | Blackmagic user forum thread "LUT documentation (to create from another program)", viewtopic.php?p=232958 (HTTP 403 when fetched; seen only in a search summary); Resolve's shipped documentation not read | Not read | unverified | 2026-12-02, forum page returned 403, not read |
| P-03 | Trilinear interpolation | STAGE-003 evaluation | ACES *Common LUT Format* v3.0 (docs.acescentral.com/clf/specification, 10 Sep 2025), Appendix A, Trilinear Interpolation; SMPTE ST 2136-1:2026, Annex A (informative), A.4 | CLF page footer: "Distributed under CC BY 4.0"; ST 2136-1 page footer: "© SMPTE 2026 – All Rights Reserved" (facts only) | verified | 2026-12-02, read the CLF page and the ST 2136-1 PDF text |
| P-04 | Tetrahedral interpolation and its case table | STAGE-003 evaluation | ACES *Common LUT Format* v3.0 (docs.acescentral.com/clf/specification, 10 Sep 2025), Appendix A, Tetrahedral Interpolation; SMPTE ST 2136-1:2026, Annex A (informative), A.5 | CLF page footer: "Distributed under CC BY 4.0"; ST 2136-1 page footer: "© SMPTE 2026 – All Rights Reserved" (facts only) | verified | 2026-12-02, read the CLF page and the ST 2136-1 PDF text |
| P-05 | Tetrahedral interpolation, background only | STAGE-003 evaluation | Dennis Luxen, arXiv:2610.00203, Implementation Note 2: Approximating a Smooth Three-Dimensional Function on a Coarse Lattice (v1, 20 Sep 2026) | Page links the arXiv non-exclusive distribution licence; cited as background only | verified | 2026-12-02, read the arXiv abstract page |
| P-06 | Interpolation size trade-offs, background only | STAGE-003 evaluation | Vandenberg and Andriani, SMPTE Motion Imaging Journal, 129(2), March 2020, "A Review of 3D-LUT Performance in 10-bit and 12-bit HDR BT.2100 PQ" (DOI 10.5594/JMI.2020.2965022); conference version SMPTE 2018, "A survey on 3D-LUT performance in 10-bit and 12-bit HDR BT.2100 PQ" | Journal page notice: "SMPTE, all rights reserved"; cited as background only | verified | 2026-12-02, read the journal and conference listing pages (abstract not the full paper) |
| P-07 | Hald CLUT layout | v0.2 Hald input (PROJ-002) | Eskil Steenberg, Hald CLUT description, www.quelsolaar.com/technology/clut.html | No terms notice on the page; facts only | verified | 2026-12-02, read the page |
| P-08 | binary16 conversion | STAGE-004 GPU export | IEEE 754-2019, IEEE Standard for Floating-Point Arithmetic (standards.ieee.org/ieee/754/6210/) | Standard; paid text, not read | unverified | 2026-12-02, only the catalogue page read (title and date), standard text not read |
| P-09 | Basic operation rounding (IEEE 754-2019); half-up integer rounding of the numeric contract (defined by DEC-006, no external source) | all evaluation specs | IEEE 754-2019 for operation rounding (text not read); DEC-006 for half-up rounding | Standard; paid text, not read; DEC-006 is this repository's own decision | unverified | 2026-12-02, IEEE text not read |
| P-10 | ffmpeg `lut3d` and `lut1d` as an oracle | oracle spec (SPEC-004) | ffmpeg 9.0.2, built from the release tarball (sha256 in `oracle/PINS`, detached signature checked against the FFmpeg release signing key) and run in the pinned container, never read or linked; the tool's own `ffmpeg -h filter=lut3d`, `ffmpeg -h filter=lut1d` and `ffmpeg -L` output | The tool's own `-L` output states the Lesser General Public License, version 2.1 or later, for the build used; run only, nothing is linked or copied | verified | 2026-12-03, ran `ffmpeg -h filter=lut3d`, `-h filter=lut1d` and `-L` in the container; no source read |
| P-11 | OpenColorIO as an oracle | oracle spec (SPEC-004) | OpenColorIO 2.6.0 from the `opencolorio` PyPI wheel (hash in `oracle/PINS`), used through its Python bindings in the pinned container, never read or linked; the Python docstrings of the bindings | The wheel's licence file is a BSD-style notice ("Copyright Contributors to the OpenColorIO Project", redistribution and use in source and binary forms); run only, nothing is linked or copied | verified | 2026-12-03, read the bindings' docstring (`FileTransform.setInterpolation`) and the wheel's licence file in the container; no source read |
| P-12 | `lut-cube` and `ocio` crates as dev-dependencies | oracle spec (SPEC-004) | The two crates; each needs its own licence audit and DEC before use; not read | Not assessed; audit and DEC required first (DEC-001, DEC-009) | planned | - |
