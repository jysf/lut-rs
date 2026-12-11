---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-002                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-03
shipped_at: 2026-12-07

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
  sessions:
    - tokens_total: 153166618
      estimated_usd: 68.27
      recorded_at: 2026-12-07
      notes: "Opus 5.5 orchestrator session, 2026-12-04 to 2026-12-07, measured from its transcript (each message.id once at its largest output). Covers SPEC-008 design to this close, including the design and ship sessions the specs record as null. A floor: taken during the close. The earlier session (stage framing, SPEC-007) is not in this transcript and is not counted. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript 54e06e60-15f2-4ace-8963-db9f2c96e0cb, messages 1 to 443 in order (each message.id once), where the running total reaches this entry's tokens_total exactly: input 1,001, output 495,598, cache write 5m 0 / 1h 3,566,761, cache read 149,103,258."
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

- **Did we deliver the outcome in "What This Stage Is"?** Yes. `parse` reads Adobe and Resolve files (1D, 3D, shaper plus 3D) in both modes with limits checked before allocation, every manifest row matches, the fuzz gate runs 10 minutes per target in CI with a memory bound, and `write` round-trips every corpus cube bit for bit, byte-identical on host, MSRV and wasm32. Three statements changed on the way, each by a recorded decision: OCIO per-sample agreement moved to STAGE-003 (SPEC-009, criterion reworded); the tool-loading criterion now pins each feature OCIO or ffmpeg does not support (SPEC-011, #55); and a missing encoding comment is silent, not a warning (DEC-015), so the fourth `delivers` line holds only for a malformed comment.
- **How many specs did it actually take?** Seven, as planned. Cost: 463.8M tokens across the specs (SPEC-007 44.5M, SPEC-008 51.3M, SPEC-009 44.6M, SPEC-010 95.3M, SPEC-011 108.8M, SPEC-012 67.3M, SPEC-013 52.2M) against 290M estimated, plus at least 153.2M of orchestration. Four of seven grew a size (SPEC-007 M to L, SPEC-010 and SPEC-011 L to XL, SPEC-012 M to L). Verify rounds: SPEC-007 five; SPEC-008, 010, 011 and 012 punch list then approved; SPEC-009 and SPEC-013 approved in round 1.
- **How many outlines survived unchanged?** 4 of 7. SPEC-007, 008, 010 and 013 held their outline's scope; SPEC-009 (per-sample agreement moved out), SPEC-011 (tool-loading exceptions) and SPEC-012 (missing comment silent) changed at design, each after a design probe.
- **What changed between starting and shipping?** Design probes against the corpus and the real tools, not review, decided the hard calls: the reader's 1e37 limit set what the writer must refuse, OCIO and ffmpeg set which written files can load, and the empty corpus of encoding comments set DEC-015; once SPEC-008 brought in whole mutant families and a stop rule, verify settled at one or two rounds.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - Landed in this close: an eight-item design checklist and four mutation-pass rules in AGENTS.md section 15, a pointer in the spec template's Failing Tests, and the cost rules (handback-sync is the only writer of `cost.sessions`; a figure before the last commit is a floor; an unpriced total is null, not 0.00).
  - The STAGE-001 close accepted eleven lessons but landed none of them in AGENTS.md or the templates; they lived only in per-spec prompts. This close lands them. A close that accepts a lesson lands it in the same PR.
- **Signals dispositioned at this close?** Every stage-close signal was walked on 2026-12-07. Codified: `mutant-family-first-round`, `verify-stop-rule`, `spec-token-end-delimiter`, `design-probe-corpus` (N=4), `harness-red-end-to-end` (N=4), and the seven STAGE-001 lessons (`value-independent-checks-limits`, `selftest-host-cannot-show-strict-red`, `pinned-list-same-file`, `probe-network-claims`, `test-hook-exit-code`, `gh-run-log-drops-steps`, `harness-mutant-needs-pair`); `flag-default-explicitness` was already in the spec template. Done: `cost-sum-after-final-commit`, `build-prompt-cost-writer`, `estimated-usd-zero-looks-free`, `corpus-spec-wording-conflicts`, `verifier-own-worktree`. Watch: `orchestrator-tier` (at bar; the model choice stays the user's), `order-mutants-first-round` (N=2), `red-case-both-sides`, `spec-test-names-mode`, `fuzz-limits-by-arithmetic`, `equivalence-needs-two-faults`, `char-class-complement` (N=1 each), and the risks `deny-gate-dev-dependencies` and `dec-012-confidence` with triggers. Carried to project close: `estimate-low-by-half`.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - The design estimate runs low on specs that add oracle scripts, fuzz targets or gate cases: the three such specs (SPEC-010, 011, 012) were 1.3 to 2.7 times their estimate. Already the `estimate-low-by-half` signal.
  - A red case proves its own cause, not just its exit code (SPEC-013's container checksum case passed for the wrong reason at first). Folded into design checklist item 4.

### Carried to STAGE-003's first patch

- Run Linux aarch64 native mode once (wheel hashes are pinned; it has never run).
- Pin the corpus expected outcomes to the brief's cells and DEC-005 (SPEC-005 verify item 10).
- Provenance rows P-01, P-02, P-08 and P-09 are still unverified.
- Optional SPEC-013 tidy-ups: `observe_ocio.sh`'s self-test strings hold literal tabs and newlines; nothing stops a second literal `-malloc_limit_mb` from coming back; the checksum case labels come from the same variable as their mode.

### Open for the architect (guidance/questions.yaml)

- Answered at this close: `corpus-ocio-accept-reject`, `corpus-resolve-3d-only-identical`.
- Still open: `identity-baseline` and `oracle-identity-baseline` (needed before STAGE-003 claims per-sample agreement), `native-oracle-dec`, `corpus-tier3-authorship`, `corpus-identity-65-not-committed`, and the STAGE-003 evaluation questions (`ocio-default-interp`, `tetrahedral-tie-rule`, `node-exactness-bound`, `extrapolation-setting`, `throughput-target`).
