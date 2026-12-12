---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-027
  type: story                      # epic | story | task | bug | chore
  cycle: frame                     # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: null             # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: []                # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-004
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-001, DEC-006, DEC-009, DEC-011]  # [DEC-NNN, DEC-MMM]
  constraints: [zero-runtime-dependencies, public-friendly-content, provenance-and-clean-room]
  related_specs: [SPEC-019, SPEC-020, SPEC-026]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-004's <capability>". Optional; null is acceptable.
value_link: "Shows the shipped `apply_*` paths in a video pipeline, so the v0.1 docs answer how to use lut-rs on video without adding decoding to the crate."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: null
  sessions: []
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-027: Raw video example: apply a cube to frames piped from and to ffmpeg, and a video notes section in the docs

> **OUTLINE — `cycle: frame`.** This spec exists so its ID is stable and
> siblings can declare `depends_on: [SPEC-027]`. Capture **scope** (Context /
> Goal / Non-Goals) and **dependencies** only — the *approach* is designed
> just-in-time when this moves to `design`. Do not pre-design it here.

## Context

Users ask whether lut-rs supports video. A decoded video frame is a pixel buffer, so the shipped `apply_u16`, `apply_f32` and `apply_u8` paths (SPEC-019, SPEC-020) already grade video. The crate does no decoding or file I/O by design (PROJ-001 brief, out of scope), and nothing in the docs or examples shows how to use it on video.

ffmpeg's own `lut3d` and `lut1d` filters already apply a `.cube` file to a whole video in one command, and lut-rs uses them as an oracle (DEC-009). So for someone who only wants to grade a file, ffmpeg alone is the answer, and the docs should say so. lut-rs is for a program that applies the table itself: one that wants the strict, size-limited parser on untrusted `.cube` input, output bit-identical across x86_64, aarch64 and wasm32 (DEC-006), a per-pixel strength mask, or the GPU export for real-time playback.

Three things a video caller meets that an image caller does not, which the docs should name:
- Row stride: decoders often pad each row, while `apply_*` takes one contiguous buffer, so today the caller applies row by row.
- YUV: most video decodes to YUV (NV12, I420, P010). `Layout` is RGB, RGBA and BGRA only, and colour-space conversion stays out of scope; the caller converts to RGB first.
- Video range: `LUT_IN_VIDEO_RANGE` and `LUT_OUT_VIDEO_RANGE` are parsed as metadata only; nothing rescales 16-235 codes.

Place in STAGE-004: a docs-and-example spec before the release (SPEC-026), so the v0.1 docs carry it. Raised in conversation with the user on 2026-12-12.

## Goal

A std-only example reads raw `rgb48le` frames from stdin (as `ffmpeg -f rawvideo -pix_fmt rgb48le -` writes them), applies a `.cube` with `apply_u16`, and writes the frames to stdout for a second `ffmpeg` to encode. A short video section in the docs says when to use ffmpeg's own filter instead, and covers stride, YUV and video range.

## Inputs

What the implementer will read or consume.

- **Files to read:** `path/to/file.ext` — why
- **External APIs:** <name, docs link, auth requirements>
- **Related code paths:** `src/some/module/`

## Outputs

What the implementer will produce.

- **Files created:** `path/to/new.ext` — purpose
- **Files modified:** `path/to/existing.ext` — what changes
- **New endpoints / functions / components:** <names and signatures>
- **New flags / options:** each flag's accepted values **and its default** — an
  unstated default makes the implementer guess.
- **Database changes:** <migrations, if any>

## Acceptance Criteria

Testable outcomes. Each must map to at least one test. Cover happy
path, error cases, edge cases.

- [ ] Criterion 1 (testable)
- [ ] Criterion 2 (testable)
- [ ] Criterion 3 (testable)

## Failing Tests

Written during the **design** cycle, BEFORE handoff. The implementer's
job in **build** is to make these pass.

- **`path/to/test.file`**
  - `"test description 1"` — asserts: ...
  - `"test description 2"` — asserts: ...

Before the handoff, walk the design checklist in AGENTS.md §15 ("During
design"). In this section that means: each rule's nearest wrong behaviour has
a test that tells them apart; a token rule names its start, end delimiter and
owning layer; a new checker or gate lists its own red cases, each with its own
named cause; and each case says whether only the container, CI or the network
can show it.

## Non-Goals

- No change to the library's API or `src/`: no strided apply, no YUV layouts, no video-range handling. A strided `apply_*` is a candidate for PROJ-002, alongside the fast integer paths.
- No decoding, encoding or process spawning inside the crate, and no new dependency of any kind (DEC-001); ffmpeg runs outside the example, in the user's shell or the oracle container.
- No real-time or throughput claim for video beyond the per-CPU figures DEC-010 already records.
- No companion crate, GStreamer element or ffmpeg filter; those live outside this repository if ever.

## Notes for the Implementer

Gotchas, style preferences, reuse opportunities. Keep short — the full
context graph lives in the handoff file.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`: `type: lesson` (with its N-count) for a recurring
   coding pattern, `type: process-debt` for tooling/process friction. A close
   then forces the decision. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience. The first is one plain sentence, before → after, that a
   non-expert understands: no jargon, and a number only if it reads plainly.
   Write `none` if this spec has no user-visible outcome — that is a real,
   greppable result, not a blank. The first line is what release notes and a
   downstream work-log's `impact` field are transcribed from. The `Technical:`
   line is for an agent or expert: the confirming figures, tolerances,
   platforms and caveats; it becomes the work-log's `description`. Both halves
   are already written above (## Context is the before, ## Goal is the after):
   confirm the prediction, don't reconstruct it from memory.
   — <answer | none>
     Technical: <figures, tolerances, platforms, caveats | none>
