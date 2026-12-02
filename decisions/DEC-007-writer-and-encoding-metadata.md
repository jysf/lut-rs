---
insight:
  id: DEC-007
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
  - "src/write.rs"
  - "src/model/encoding.rs"
tags:
  - writer
  - encoding
  - round-trip
  - byte-stable
---

# DEC-007: Writer format, dialect limits and the encoding metadata comment

## Decision

The writer emits one explicit dialect, LF line endings only, and bytes that are identical on every platform. `Fixed(6)` emits six decimals; `RoundTrip` emits the digits needed to recover the same `f32` exactly, so `parse(write(c)) == c` holds when the write dialect equals `c.dialect`, with equality comparing floats bitwise (so `-0.0` is preserved). Writing a Resolve file with different per-channel domains, or a `TITLE` containing a quote or line break, returns a `WriteError`. The encoding is stored as one versioned header comment, `# lut-rs v1: input=<space> output=<space>`; a missing or malformed comment yields `Unknown` plus a warning, never an error, and the crate never converts between encodings.

## Context

`.cube` has no field for colour encoding, yet a numerically correct LUT can look wrong in the wrong encoding or pipeline stage. A single ignorable comment records the intent without breaking other tools. Resolve's single input range per table cannot represent a per-channel domain, and a quote or newline in `TITLE` would corrupt the file.

## Alternatives Considered

- **Write per-channel domains by lossy collapse in the Resolve dialect**
  - Why rejected: silent data loss; an error is correct.
- **Store encoding in a custom keyword**
  - Why rejected: other tools reject unknown keywords; a comment is ignored everywhere.
- **Chosen: explicit errors and the versioned comment**

## Consequences

- **Positive:** deterministic, diff-friendly output; encoding survives a round trip through the crate.
- **Negative:** shortest round-trip digits must be produced without `std` formatting assumptions (checked in the writer spec).
- **Neutral:** other tools drop the comment when they rewrite the file.

## Validation

The writer spec checks byte identity across platforms, that OCIO and ffmpeg load every written file, and that round trips preserve encoding. Revisit if the comment grammar needs a second version.

## References

- Related specs: writer, encoding metadata (STAGE-002)
- Related decisions: DEC-004, DEC-005, DEC-006
