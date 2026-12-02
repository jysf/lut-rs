---
insight:
  id: DEC-005
  type: decision
  confidence: 0.75
  audience:
    - developer
    - agent

agent:
  id: claude-sonnet-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: lut-rs

created_at: 2026-12-02
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "src/parse/**"
tags:
  - reader
  - parser
  - dialects
  - number-grammar
  - limits
---

# DEC-005: Reader: dialect detection, behaviour table, number grammar and size limits

## Decision

The reader follows the behaviour table in the technical brief, with these decisions added.

- **Dialect detection.** Any `LUT_1D_INPUT_RANGE`, `LUT_3D_INPUT_RANGE`, `LUT_IN_VIDEO_RANGE` or `LUT_OUT_VIDEO_RANGE`, or both size keywords, means Resolve; otherwise `DOMAIN_MIN`/`DOMAIN_MAX` or no dialect keyword means Adobe. A mix is a lenient warning (Resolve keywords win) and a strict error.
- **Keyword case.** Lenient accepts any case with a warning; strict requires upper case.
- **Text fields.** Invalid UTF-8 in a comment or `TITLE` is an error in both modes. Valid non-ASCII there is a lenient warning and a strict error. Non-ASCII elsewhere is an error.
- **Keyword after data.** The keyword line is ignored with a warning in lenient mode and is an error in strict mode; it is never applied.
- **Number grammar.** The crate's own grammar: optional `-` (and `+` in lenient mode only), digits with an optional fraction or a leading `.`, optional `e`/`E` exponent. `5.` is a lenient warning and a strict error. Leading zeros (`007`) are accepted. `-0` keeps its sign. NaN, infinity, hexadecimal and magnitudes above 1e37 are rejected. Magnitudes too small for `f32` convert to a signed zero or a subnormal by the standard correctly rounded conversion, without error. Each token is validated before conversion.
- **Size limits.** `ParseOptions` defaults to `max_3d_size = 65` and `max_1d_size = 65536`, raisable to the specification maximums of 256 and 65536. The limit is checked when the size keyword is read, before any allocation, with checked arithmetic for `size^3 * 3`, and the declared row count is checked against the data present.

## Context

The brief's behaviour table leaves the dialect rule circular, and has no row for invalid text bytes, keywords after data, or edge cases of the number grammar. Standard `str::parse::<f32>` accepts `nan`, `inf`, `infinity`, a leading `+`, `5.` and `007` and rejects surrounding whitespace, so it cannot define the format. The Adobe specification leaves keyword case, blank lines, trailing data and whether 1D and 3D tables can coexist undefined; the Resolve extensions are known only from a secondary copy of its developer documentation.

## Alternatives Considered

- **Delegate number parsing to `str::parse::<f32>`**
  - Why rejected: it accepts tokens the format forbids and its edge cases are not under this crate's control.
- **Detect the dialect from the file name or caller option**
  - Why rejected: the keywords already carry the information, and a wrong caller option would silently change behaviour.
- **Treat unknown or misplaced keywords as errors in lenient mode**
  - Why rejected: lenient mode exists to read real-world files; round-tripping unknown keywords is the useful behaviour.
- **Chosen: keyword-based detection and the table above**

## Consequences

- **Positive:** every reader decision has one rule and an oracle fixture; hostile sizes cannot allocate.
- **Negative:** the Resolve rows rest on a secondary copy until the documentation shipped with Resolve is checked; `lut-cube` and OCIO may disagree on some lenient cases, and disagreements are triaged, not assumed to be our bugs.
- **Neutral:** `5.` and keyword-after-data handling are judgement calls recorded here so they can change in one place.

## Validation

The Adobe and Resolve parser specs add a fixture per row and compare accept/reject decisions with OCIO and `lut-cube`. Confidence is below the usual bar for the Resolve rows and the number-grammar edge cases; an entry in `guidance/questions.yaml` tracks it until the official Resolve documentation is checked.

## References

- Related specs: Adobe parser, Resolve dialect, error taxonomy (STAGE-002)
- Related decisions: DEC-003, DEC-004, DEC-009
- External docs: Adobe *Cube LUT Specification* 1.0 (facts only)
