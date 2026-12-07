---
insight:
  id: DEC-015
  type: decision
  confidence: 0.75
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: lut-rs

created_at: 2026-12-05
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/encoding.rs"
  - "src/parse/**"
  - "src/write.rs"
tags:
  - encoding
  - metadata
  - grammar
---

# DEC-015: The `# lut-rs v1:` encoding comment: exact grammar, v1 vocabulary, and no warning when it is absent

## Decision

**The comment line.** The encoding comment is one header comment line whose text is exactly:

`# lut-rs v1: input=<space> output=<space>`

The rules for its form:
- One `#` and one space start the line.
- Single spaces separate the parts.
- Nothing follows the output space.
- Indentation and the LF are governed by the reader's ordinary comment rules.

**The spaces.** `<space>` is one of:
- `unknown`;
- `display/<primaries>/<transfer>`;
- `log/<curve>`;
- `scene-linear/<primaries>`.

**The v1 tokens:**

| Kind | Token | Meaning |
|---|---|---|
| primaries | `srgb` | ITU-R BT.709 primaries, D65 (shared by sRGB) |
| | `rec2020` | ITU-R BT.2020 primaries, D65 |
| | `p3-d65` | P3 primaries (SMPTE EG 432-1), D65 |
| | `p3-dci` | P3 primaries, DCI white (SMPTE RP 431-2) |
| | `aces-ap0` | ACES AP0 (SMPTE ST 2065-1) |
| | `aces-ap1` | ACES AP1 |
| transfer | `srgb` | IEC 61966-2-1 piecewise sRGB |
| | `bt1886` | ITU-R BT.1886 reference EOTF |
| | `gamma22`, `gamma26` | pure power 2.2, 2.6 |
| | `pq` | SMPTE ST 2084 |
| | `hlg` | ITU-R BT.2100 HLG |
| log curve | `acescc`, `acescct` | ACEScc, ACEScct |
| | `arri-logc3`, `arri-logc4` | ARRI LogC3 (EI 800), LogC4 |
| | `sony-slog3` | Sony S-Log3 |
| | `red-log3g10` | RED Log3G10 |
| | `panasonic-vlog` | Panasonic V-Log |
| | `canon-clog3` | Canon Log 3 |
| | `davinci-intermediate` | DaVinci Intermediate |
| | `fujifilm-flog2` | Fujifilm F-Log2 |

The tokens are names only. The crate never evaluates or converts them (DEC-007). New tokens may be added within v1: a reader that does not know a token treats the comment as malformed, as below. Removing or renaming a token needs v2.

**Reading.**
- **Which comments are encoding comments.** A header comment whose text, after any spaces and tabs, starts with `lut-rs v` is treated as an encoding comment. Any other comment is ordinary.
- **A well-formed comment** sets `Cube::encoding` and is not added to `Cube::comments`.
- **A malformed comment** is kept in `comments`, leaves `encoding` unknown, and gives the warning `EncodingComment`, in both modes. Malformed covers:
  - any departure from the exact form;
  - another version;
  - an unknown token;
  - a second well-formed comment.
  The warning's position is the first byte at which the text can no longer match the grammar. A second well-formed comment is reported at its `l`.
- **The encoding comment is never an error,** in either mode.
- **A missing comment** gives `Encoding::UNKNOWN` with no warning.
- A comment after the first data row is dropped, as every data comment is.

**Writing.**
- When either side is known, the writer emits the comment as the first line of the file, in the exact form. An unknown side is written `unknown`.
- When both sides are unknown, the writer emits no comment.
- An ordinary comment whose text, after spaces and tabs, starts with `lut-rs v` is refused (`TextError::EncodingMarker`), because the reader would take it as the encoding.

## Context

DEC-007 fixes the comment's existence and its version. It says "a missing or malformed comment yields `Unknown` plus a warning, never an error". The brief gives one example (`display/srgb/srgb`) and the four `Space` shapes, but no vocabulary and no exact grammar. Both are needed before the reader and the writer can agree byte for byte.

The SPEC-012 design probe read DEC-007's "missing ... plus a warning" against the corpus:
- None of the 62 tier-1 files carries the comment, and no file written by another tool ever will.
- A warning on a missing comment would therefore change every `accept` row of the manifest to `accept+warn`.
- It would also break property P2 from SPEC-010 ("strict acceptance implies a silent lenient result") for every input.

So this decision narrows DEC-007 on one point: a missing comment is silent, and a malformed one warns. `Cube::encoding` already tells a caller that the encoding is unknown.

OCIO 2.6.0 and ffmpeg 9.0.2 load files with the comment exactly as they load the same files without it. Probed on 2026-12-05.

## Alternatives Considered

- **Warn on a missing comment, as DEC-007's sentence reads.**
  - Why rejected: every third-party file would warn, and in strict mode it could not be an error. It is noise that no caller can act on, and it breaks P2 and the manifest.
- **Open string tokens (`Other(String)`).**
  - Why rejected: typos would round-trip silently as valid encodings. A closed list keeps the comment meaningful, and an unknown token degrades to a warning, not an error.
- **A tolerant grammar** (any whitespace, any case).
  - Why rejected: it adds edges for no reader that exists. The writer is the only producer, and it writes one exact form.
- **Refuse in the writer only well-formed lookalike comments, not all lookalikes.**
  - Why rejected: the writer would need the reader's grammar to decide, for no gain. Refusing the marker prefix is one rule.
- **Chosen:** the exact form and the closed v1 list. A missing comment is silent, and a malformed one warns in both modes.

## Consequences

- **Positive:**
  - The manifest's existing rows are unchanged.
  - The round trip covers the encoding.
  - Tools that ignore comments are unaffected.
- **Negative:**
  - A file with a comment from a future version (`v2`) warns, and cannot be written back until it is fixed.
  - The token list is hand-maintained.
- **Neutral:** `EncodingComment` is the first warning kind that warns in strict mode too, without becoming `Strict(_)`.

## Validation

- SPEC-012's tests pin every token, both modes for each malformation, and the warning column.
- The `parse` and `parse_write_parse` fuzz targets carry the comment.
- Revisit if a v2 grammar is needed, or if users ask for tokens outside the list often.

## References

- Related decisions: DEC-007 (narrowed here on the missing comment), DEC-005 (the rule table), DEC-004 (`Cube`).
- Related specs: SPEC-010 (P2), SPEC-011 (the writer), SPEC-012.
