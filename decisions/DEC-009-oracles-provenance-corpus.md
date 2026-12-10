---
insight:
  id: DEC-009
  type: decision
  confidence: 0.8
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
  - "oracle/**"
  - "tests/corpus/**"
  - "docs/provenance.md"
tags:
  - oracles
  - provenance
  - corpus
  - clean-room
---

# DEC-009: Oracle policy, provenance ledger and test-corpus rules

## Decision

Correctness is checked against independent oracles that are run, never read or linked.

- **External oracles** (ffmpeg `lut3d`/`lut1d`, OpenColorIO tools) run in a pinned container in CI, never at `cargo test` time, with interpolation always selected explicitly.
- **Rust reference implementations** (`lut-cube`, `ocio`) are dev-dependencies only, each added with its own DEC after a licence audit.
- **Shown red.** Every oracle comparison ships with a deliberate fault that must fail and a control that must pass.
- **Tolerances** (to tighten after the first CI run): OCIO, same interpolation (trilinear, checked per sample against OpenColorIO 2.6.0 at 512 points per accepted corpus file by `oracle/per_sample.sh`), `f32`, with `e = |a - o| / max(1, |o|)` at most 1e-6 per component, where `a` is lut-rs and `o` is OpenColorIO (relative above magnitude 1, absolute below). For a file with a 1D shaper, a component also passes if `|a - o| <= s + 2 ulp(o)`, where `s` is the largest change in lut-rs's 3D-table output when the shaper's output is moved by 1 or 2 ULP up or down on one axis at a time; it allows for the two implementations' shaper outputs differing in the last bits, which a steep 3D table magnifies. NaN against NaN and a matching infinity pass; any other non-finite pairing fails. Measured on all 50 accepted files: at most 2.4e-7 (4.2e-7 on `ubuntu-24.04-arm`) for every file without a shaper, and 8.6e-5 raw on the one steep shaped file, which uses the slack on 4.6% of its components; ffmpeg, same interpolation, `u16` (checked per image against ffmpeg 9.0.2 `lut3d` and `lut1d` on a 256 by 256 random `rgb48le` image by `oracle/per_image.sh`): ffmpeg rounds down where lut-rs rounds half up (DEC-006), so an exact fraction is not a bound. With `x` the lut-rs `f32` output times 65535, clamped to [0, 65535], and `b` ffmpeg's code, `x - b` must lie in [-0.05, 1.05], and `apply_u16` is within 1 code of ffmpeg. Samples where lut-rs's unclamped `f32` output times 65535 is non-finite or at least 2^31 in magnitude are not compared and are counted: there ffmpeg's float-to-integer conversion overflows and its result differs by CPU (on `tier1/number_1e37.cube` x86_64 gives codes near 0 where aarch64 saturates to 65535) (decided 2026-12-09, SPEC-020 build). Measured on macOS arm64 over the 40 accepted files whose meaning ffmpeg shares, both interpolations: `x - b` from -0.037 to 1.024, `apply_u16` at most 1 code. The 10 other accepted files are excluded, each with a recorded reason that every run re-checks: ffmpeg ignores the domain or input range (2), ignores the 1D shaper (2), or refuses the file (6) (decided 2026-12-09, SPEC-020); CPU versus GPU reference at most 0.002 on the CLF metric; `u16` path bit-equal to `f32` then quantise.
- **Provenance.** Every algorithm or format fact is recorded in `docs/provenance.md` with its published, non-copyleft source and terms. No copyleft implementation is read for anything that ships. The Resolve extensions stay marked secondary until the documentation shipped with Resolve is checked. The CLF CC BY 4.0 licence and the Vandenberg and Andriani citation (SMPTE Motion Imaging Journal 129(2), 2020) are re-checked when the ledger is written; Luxen (arXiv:2610.00203, "Implementation Note 2: Approximating a Smooth Three-Dimensional Function on a Coarse Lattice") is cited as background only.
- **Corpus tiers.** (1) synthetic, committed; (2) tool-generated, committed, each with a sidecar recording the command; (3) permissive third-party, committed only with a confirmed per-file redistribution licence and attribution in `tests/corpus/NOTICE`; (4) fetched by script, never committed, and the suite must pass without them.

## Context

The crate's claim is exactness that can be demonstrated, and an oracle that cannot fail proves nothing. Reading copyleft implementations would taint the clean-room provenance of an MIT/Apache crate; running them as external tools does not. `ocio` and `lut-cube` are useful second opinions but their agreement with the reference tools is unproven until checked.

## Alternatives Considered

- **Run oracles inside `cargo test`**
  - Why rejected: it ties the suite to installed tools and slows it; a pinned container in CI is reproducible.
- **Commit all freely downloadable LUTs**
  - Why rejected: redistribution rights are per file.
- **Treat oracle disagreement as our bug**
  - Why rejected: ffmpeg, OCIO and the specification differ on edge cases; disagreements are triaged first.
- **Chosen: the policy above**

## Consequences

- **Positive:** every numeric claim has a measurement; the licence story is auditable.
- **Negative:** a container and CI time budget are required before the first parser lands; two ledgers (provenance and corpus NOTICE) need upkeep.
- **Neutral:** ffmpeg's default `lut3d` interpolation is tetrahedral on 9.0.2; the harness records it but does not rely on it.

## Validation

The oracle spec shows an identity LUT at zero error in both tools and a deliberate fault failing. Revisit the tolerances after the first CI run, and revisit the policy if an oracle changes behaviour between pinned versions.

## References

- Related specs: oracle container and scripts, test corpus (STAGE-001)
- Related decisions: DEC-001, DEC-005, DEC-006
- External docs: OpenColorIO documentation; FFmpeg filters documentation
