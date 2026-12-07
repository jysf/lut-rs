---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-002                     # stable, zero-padded, continuous across the repo
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-03
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >-
    Makes .cube files safe and exact to read and write: untrusted files cannot crash or exhaust
    memory, every reader-behaviour row is decided and tested, and what is written reads back
    bit for bit.
  delivers:
    - "`parse` reads Adobe and Resolve .cube files (1D, 3D, shaper plus 3D) in lenient and strict modes, with size limits enforced before any allocation"
    - "Every error and warning carries a line and column; security fixtures and a fuzz target show the parser cannot panic or over-allocate"
    - "`write` emits both dialects with Fixed(6) and RoundTrip precision, LF only, byte-identical on every platform, and `parse(write(c)) == c`"
    - "The encoding comment is read and written, and a missing or malformed one gives Unknown plus a warning"
  explicitly_does_not:
    - "Evaluate or apply a LUT (STAGE-003) or export to the GPU (STAGE-004)"
    - "Convert between colour encodings, read CLF or .3dl, or read Hald images (v0.2 and later)"
    - "Settle the oracle identity baseline or DEC-009 tolerances (architect decisions, tracked in guidance/questions.yaml)"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-002: Cube I/O

## What This Stage Is

The crate learns to read and write `.cube` files. By the end, `parse` turns untrusted bytes into a validated `Cube` (Adobe and Resolve dialects, 1D, 3D and shaper plus 3D bodies) under the behaviour table and DEC-005's rules, with a line and column on every error, and `write` turns a `Cube` back into bytes that read back identically. The test corpus from STAGE-001 is the oracle: every file in it has an expected lenient and strict outcome, and OCIO and ffmpeg load what the writer emits.

## Why Now

STAGE-003 (evaluation) and STAGE-004 (GPU export) both start from a `Cube`, and nothing else can produce one from a file yet. STAGE-001 shipped the table types, the provenance ledger, the oracle and the corpus, so every parser decision can be checked the day it is made.

## Success Criteria

- Every row of the brief's reader-behaviour table, and every DEC-005 extra, has a corpus file whose lenient and strict outcome matches the manifest; the two rows where the brief and DEC-005 differ are settled first.
- No input makes `parse` panic or allocate more than the configured limits allow: the security fixtures pass, and the `parse` fuzz target runs 10 minutes clean in CI.
- `parse(write(c)) == c` for every cube the corpus produces (bitwise float equality), `write` output is byte-identical on host, MSRV and wasm32, and OCIO and ffmpeg load every file the writer emits, through the pinned oracle, except where a tool does not support a feature the file uses: those rejections are pinned per file (OCIO: unknown keywords, the video-range flags, `TITLE` in the Resolve dialect; ffmpeg: unknown keywords, the video-range flags, and the Resolve 3D input range and shaper in `lut3d`).
- Resolve `*_INPUT_RANGE` and shaper plus 3D are read as OpenColorIO reads them (its accept or reject decision for every fixture, and its input-range and table structure for every accepted one); the video-range flags, which OCIO does not read, are recorded as metadata. Per-sample agreement with OCIO moves to STAGE-003's evaluation specs, within the bound the architect sets in `identity-baseline`.
- `cargo tree` still shows zero runtime dependencies, and the existing gates (MSRV 1.90, no_std, wasm32, licence, panic lints) stay green.

## Scope

### In scope
- The reader: tokenizer, number grammar, size limits, error and warning types, Adobe 1D and 3D, Resolve dialect and shaper, strict and lenient modes.
- The error taxonomy with line and column, security fixtures, and the `parse` fuzz target (DEC-010).
- The writer for both dialects, with the parse-write-parse fuzz target.
- Encoding metadata (`# lut-rs v1:` comment), read and write (DEC-007).
- The carried STAGE-001 follow-ups that touch the corpus and oracle scripts (as one small patch, below).

### Explicitly out of scope
- `eval`, `apply_*`, interpolation (STAGE-003); GPU export, benchmarks and release (STAGE-004).
- Optional `std` helpers beyond `io::Read`/`io::Write`, if STAGE-004 can take them.
- Any colour-space conversion or image decoding.

## Spec Backlog

Ordered. IDs are assigned by `just frame-stage STAGE-002` once you confirm the list.

- [x] SPEC-007 (shipped on 2026-12-04) [L] Reader core: tokenizer, own number grammar, `ParseOptions` and size limits checked before allocation, `ParseError` and `Warning` types with line and column
- [x] SPEC-008 (shipped on 2026-12-04) [L] Adobe parser: 1D and 3D bodies, keywords, strict and lenient rows, `Cube` construction, corpus manifest check (needs the reader core)
- [x] SPEC-009 (shipped on 2026-12-04) [L] Resolve dialect and shaper: dialect detection rule, `*_INPUT_RANGE`, shaper plus 3D, video-range flags, dialect recorded, OCIO per-sample agreement
- [x] SPEC-010 (shipped on 2026-12-04) [XL] Error taxonomy, security fixtures and the `parse` fuzz target (DEC-010)
- [x] SPEC-011 (shipped on 2026-12-05) [XL] Writer: both dialects, `Fixed(6)` and `RoundTrip`, LF only, `parse(write(c)) == c`, OCIO and ffmpeg load every written file, parse-write-parse fuzz target
- [x] SPEC-012 (shipped on 2026-12-06) [L] Encoding metadata: `# lut-rs v1:` comment read and write, `Unknown` plus warning on a missing or malformed comment
- [x] SPEC-013 (shipped on 2026-12-07) [M] Corpus and oracle hardening patch: the carried STAGE-001 follow-ups (pin `HOST_DIFFERS`, container red case for the sidecar checksum, OCIO guard in `observe_ocio.sh --update`, `nested()` message check, `regen_tier2.sh` keyed to native mode)

**Count:** 7 shipped / 0 active / 0 pending

## Design Notes

- The brief's LUT-001 would be L, so it is split into the reader core and the Adobe parser. The Resolve dialect builds on both.
- Each spec uses STAGE-001's design checklist: for every rule, ask whether a check can tell the right call from the nearest wrong one with the same output; name any test-only hook and its exit code; say which cases need the network or only the container can show.
- Corpus rows, not the spec text, are the arbiter: a parser spec adds no behaviour without a manifest row, and every manifest row is shown red once.
- Fuzz targets live in a separate `fuzz/` crate so the main crate's dependency list stays empty (DEC-010). `cargo-fuzz` is a dev tool, not a dependency, but needs its own licence check before CI uses it.

## Dependencies

### Depends on
- STAGE-001: the table types, `Lut1d`/`Lut3d::bake`/`identity`, the oracle (native and container) and the corpus with its manifest.
- Architect decisions before the first parser spec is designed: `corpus-brief-vs-dec005-rows` (the `DOMAIN_*` and `*_INPUT_RANGE` mix; keyword case), `corpus-line-length-terminator`, and, before the Resolve and writer specs claim OCIO agreement, `identity-baseline`.
- External: Adobe *Cube LUT Specification* 1.0 and the Resolve documentation (facts only; provenance rows P-01 and P-02 are still unverified).

### Enables
- STAGE-003 (evaluation) and STAGE-004 (GPU, performance and release).

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m — only if this stage was
  framed with `just frame-stage`. Counts outlines whose scope held from frame to
  ship. A low number means framing ran ahead of what was knowable; a high one
  means it's paying for itself.>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** (Prompt 1d step 7) Every
  `type: lesson` signal in `/guidance/signals.yaml` owned by this stage close
  was walked — codified (at its bar), left `watch`, or dropped. No silent carry.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items — record below-bar ones as `watch` signals; don't codify yet>
