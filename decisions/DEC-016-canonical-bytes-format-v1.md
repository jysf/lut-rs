---
insight:
  id: DEC-016
  type: decision
  confidence: 0.8
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-002
repo:
  id: lut-rs

created_at: 2026-12-27
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/canonical.rs"
  - "tests/canonical.rs"
tags:
  - canonical-bytes
  - hashing
  - compatibility
---

# DEC-016: Canonical bytes, format version 1: the content, the layout and the change policy

## Decision

`Cube::canonical_bytes(&self) -> Vec<u8>` returns one byte string per cube content. Equal content
gives equal bytes, and different content gives different bytes, on every target. The caller hashes
the bytes with whatever hash it likes; the crate has no hash.

**Content.** The look, not the file (user decision, 2026-12-27):

- In: the body (its kind, each table's size, domain and entries), DEC-015's encoding (both sides),
  and the two video-range flags.
- Out: `TITLE`, the comments, the unknown keywords the lenient reader keeps, and the dialect.

The video-range flags are in because, like the encoding, they say what the table expects and
produces; the crate does not act on them, but a consumer that does would treat two tables that
differ in them as different looks. The dialect is out because it only decides which keywords the
text uses: an Adobe and a Resolve file with the same table, encoding and flags are the same look.

**Entries are kept bit for bit.** Every entry and domain bound is written as its IEEE-754 bit
pattern. Two spellings of one value in the text (`1`, `1.0`, `1e0`) give one `f32` and so one byte
string. `-0.0` is kept and differs from `0.0`: the SPEC-037 design probe found that a table whose
zero entries are `-0.0` gives `apply_f32` outputs that differ in their sign bit (up to about 5% of
outputs at strength 1, both interpolations, `D1`, `D3` and `Shaped`), so the two are not the same
look. NaN and infinity cannot occur: every table entry and domain bound is finite by construction
(`TableError::NonFinite`, `DomainError`).

**Layout, version 1.** All integers and floats are little-endian. In order:

| Bytes | Field |
|---|---|
| 4 | The magic `LRCB` (`4C 52 43 42`). |
| 1 | The format version, `1` (`Cube::CANONICAL_VERSION`). |
| 1 | The body kind: `1` = `D1`, `2` = `D3`, `3` = `Shaped`. |
| 1 + n | The input space's DEC-015 token text (`unknown`, `display/srgb/srgb`, ...): its length `n` as one byte, then its `n` ASCII bytes. |
| 1 + n | The output space's token, the same way. |
| 1 | The video-range flags: bit 0 = input, bit 1 = output, the other bits 0. |
| table | `D1` and `D3`: the one table. `Shaped`: the shaper, then the 3D table. |

Each table is its size as a `u32` (4 bytes), its domain as six `f32` bit patterns (the lower bound's
red, green and blue, then the upper bound's), and its entries in the table's own order (red fastest),
each entry's red, green and blue as `f32` bit patterns. A table of size `N` has `N` entries in 1D
and `N * N * N` in 3D.

So a cube's byte count is `9 + len(input token) + len(output token)` plus, for each table,
`28 + 12 * entries`. A 33-point 3D table with no encoding gives 431,295 bytes; the largest table the
crate accepts (256 points in 3D) gives 201,326,643. The bytes are built in one `Vec` reserved at
that length, as `to_rgba_f32` does for its output.

**Change policy.**

- The bytes for a given content never change while the version is `1`, in any release.
- Changing the layout, the content split or a rule (for example, canonicalising `-0.0`, or a new
  `Cube` field that is content) needs a new version number, a decision that supersedes this one,
  and a release note that says hashes change. Before 1.0 that release is a minor version, after 1.0
  a major one.
- DEC-015 may add tokens within its v1. That is not a change here: a new token only gives bytes that
  no earlier cube could produce.
- `canonical_bytes` always writes the crate's current version. A caller that stores hashes can read
  byte 4 to tell which version made them.

## Context

The project brief (PROJ-002) promises a versioned `canonical_bytes` for hashing, so caches and asset
pipelines can key LUTs by content. Its risk list says the format becomes a compatibility promise
the moment it is published. STAGE-008 fixed the content split with the user before the design
(2026-12-27): the numbers and the encoding are the look; the title, comments, unknown keywords and
dialect are the file. The design was left to decide the video-range flags.

The SPEC-037 design probe (2026-12-27) read every accepted corpus table (58):

- One table (`tier1/number_negative_zero.cube`) has `-0.0` entries; no domain bound is `-0.0`.
- One table (`tier1/video_range.cube`) sets both video-range flags; three carry an encoding comment.
- Every table written with `Precision::RoundTrip` in its own dialect and read back gives the same
  bytes (58 of 58, with comments cleared). `Precision::Fixed(6)` changes 3 of them, as it should:
  it rounds values.
- `-0.0` entries change `apply_f32` output bits (above).

## Alternatives Considered

- **Canonicalise `-0.0` to `0.0`.**
  - Why rejected: two cubes with equal bytes would then give different `apply_f32` bits, and the
    bytes would no longer describe what `Lut3d::table`, `write` and the GPU export see.
- **Text as the canonical form** (the writer at `RoundTrip`).
  - Why rejected: it ties the hash to the writer's number formatting and dialect rules, which are
    free to change, and it is about twice as large (2.83 MB of `RoundTrip` text against 1.42 MB of
    bytes over the corpus).
- **Include the title, comments and dialect.**
  - Why rejected: by user decision; a renamed or re-commented file is the same look.
- **Leave out the video-range flags.**
  - Why rejected: they say what the table expects, as the encoding does (above).
- **A built-in hash** (FNV, SHA-256).
  - Why rejected: the crate has no dependencies, and the caller's choice of hash is not ours.
- **Encode the encoding as numeric codes, not token text.**
  - Why rejected: DEC-015's tokens are already a published, append-only vocabulary; reusing them
    needs no second table to keep in step.
- **Chosen:** the bit-exact little-endian layout above, with the version in byte 4.

## Consequences

- **Positive:**
  - Equal bytes mean the same table bits, encoding and flags, so equal `apply_*` output.
  - The layout can be decoded, so the different-content property is shown by a decoder, not argued.
  - It is pure byte copying: no float arithmetic, so no platform can disagree.
- **Negative:**
  - A file with `-0.0` where another has `0.0` hashes differently, although most uses would not see
    the difference.
  - The output is about the size of the table (up to 201 MB); a caller hashing the largest tables
    holds a second copy for the moment.
- **Neutral:** the body kind byte is redundant with the sizes for telling bodies apart; it is kept so
  the layout reads without arithmetic.

## Validation

- SPEC-037's tests: the exact bytes of one cube, an independent decoder over the corpus and built
  cubes, the file-text and round-trip invariance, each kind of content change, and a digest of the
  corpus pinned for x86_64, aarch64 and wasm32.
- The `parse_write_parse` fuzz target checks the bytes on every cube it builds.
- Revisit if users ask for `-0.0` to hash as `0.0`, or for a streaming form that does not allocate.

## References

- Related decisions: DEC-015 (the encoding tokens), DEC-004 (`Cube` and its fields), DEC-006
  (bit-exact determinism), DEC-003 (no panics, allocation).
- Related specs: SPEC-037 (this format), SPEC-038 (`compare`), SPEC-039 (the release).
