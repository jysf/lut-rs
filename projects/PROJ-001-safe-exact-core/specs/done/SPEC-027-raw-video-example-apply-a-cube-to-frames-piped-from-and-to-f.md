---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-027
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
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
  tokens_estimate: 25000000
  sessions:
    - cycle: build
      handoff: HANDOFF-070
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 12614712
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-15
      notes: "tokens_total re-summed by the orchestrator from the builder transcript (93 messages, deduped by message id; input 192, cache creation 343,090, cache read 12,220,190, output 51,240); the builder reported a 1,500,000 estimate. No spec or library change; two added tests beyond the spec (see Handback)."
    - cycle: verify
      handoff: HANDOFF-071
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4590025
      estimated_usd: null
      duration_minutes: 9
      recorded_at: 2026-12-15
      notes: "tokens_total re-summed by the orchestrator from the verifier transcript after its final report (43 messages, all claude-opus-5-5), replacing the verifier's pre-commit floor of 4038734. duration_minutes from the harness (528 s). Verdict APPROVED at b957d24. Not priced."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-15
      notes: "orchestrator ship session, main-loop, not separately metered."
  totals:
    tokens_total: 17204737
    estimated_usd: null
    session_count: 3
shipped_at: 2026-12-15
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

Add `examples/raw_video.rs`, a std-only example that reads raw `rgb48le` frames from stdin (as `ffmpeg -f rawvideo -pix_fmt rgb48le -` writes them), applies a `.cube` with `apply_u16`, and writes each frame to stdout for a second `ffmpeg` to encode. Add `docs/video.md`, which says when ffmpeg's own filter is enough and covers row stride, YUV and video range. The example's frame loop is unit-tested under `cargo test`, and an end-to-end ffmpeg run with an identity cube is shown bit-exact on the host.

## Verified at design time

On the host (ffmpeg 9.0.2), a 64x48, 10-frame `testsrc2` clip decoded to `rgb48le` gave exactly 64 x 48 x 6 x 10 = 184,320 bytes on the pipe. Piped through `cat` and re-encoded as `-f rawvideo -pix_fmt rgb48le -s 64x48 -r 10 -i - -c:v ffv1`, its `framemd5` (decoded to `rgb48le`) matched the source frame for frame. So ffv1 preserves `rgb48le` exactly, and an identity cube through the example must give the same `framemd5`. The clip was tagged `color_range=tv`, the video-range case the docs must name.

`ParseOptions::default()` is lenient (`strict: false`, 3D size up to 65). `Cube::apply_u16` takes one contiguous interleaved buffer, a `Layout` (`Rgb`, `Rgba`, `Bgra`) and `Apply { interp, strength }`.

## Inputs

- `src/apply.rs` (`apply_u16` and its quantisation rule), `src/parse/` (`parse`, `ParseOptions`), `examples/oracle_image.rs` (how an example reads a cube and `rgb48le`, its exit-code convention and lint allowances).
- DEC-006 (output bit-identical across platforms), DEC-009 (ffmpeg as the oracle; `oracle/per_image.sh` already compares `apply_u16` with ffmpeg's `lut3d` on whole images), `guidance/toolchain-brief.md` (ffmpeg's `.cube` support: `lut3d` rejects Resolve-format 3D files).

## Outputs

- **`examples/raw_video.rs`** (new):
  - Usage: `raw_video <cube> <width> <height> [--interp tetrahedral|trilinear] [--strict]`. `--interp` defaults to `tetrahedral` (ffmpeg's `lut3d` default); `--strict` selects strict parsing, default lenient (`ParseOptions::default()`).
  - Frame size in bytes is `width * height * 6`, computed with checked arithmetic; `width` or `height` of 0, a non-number, or an overflow is a usage error.
  - A public-in-file `fn process<R: Read, W: Write>(cube: &Cube, opts: &Apply, frame_bytes: usize, input: R, output: W) -> Result<u64, VideoError>` that reads whole frames, converts each from little-endian bytes to `u16`, applies `apply_u16` with `Layout::Rgb`, writes little-endian bytes, and returns the frame count. It reuses one byte buffer and one `u16` buffer for every frame.
  - End of input exactly on a frame boundary (including zero frames) is success. A partial last frame is an error naming the bytes received and expected; nothing of that partial frame is written.
  - `main` maps errors to exit code 2 with a message on stderr (as `oracle_image.rs` does); a successful run prints the frame count to stderr, never stdout, since stdout carries the video.
  - Its module doc shows the full pipeline:
    `ffmpeg -i in.mov -f rawvideo -pix_fmt rgb48le - | cargo run --release --example raw_video -- grade.cube 1920 1080 | ffmpeg -f rawvideo -pix_fmt rgb48le -s 1920x1080 -r <rate> -i - -c:v <codec> out.mov`, with a note that the size and rate must be copied from the source (`ffprobe`) and that audio is not carried.
- **`Cargo.toml`:** an `[[example]] name = "raw_video"` entry with `test = true`, so `cargo test` runs the example's unit tests. No dependency, no feature.
- **`docs/video.md`** (new), linked from `README.md` (one line) and from the crate docs only if they already link other docs:
  - **When ffmpeg alone is enough:** to grade a file, `ffmpeg -i in.mov -vf lut3d=grade.cube out.mov` (or `lut1d`) does it in one command. lut-rs is for a program that applies the table itself: the size-limited parser on untrusted `.cube` input, output bit-identical across x86_64, aarch64 and wasm32 (DEC-006), a per-pixel strength mask, or the GPU export.
  - **The example:** the pipeline above and what each part does.
  - **Row stride:** `apply_*` takes one contiguous buffer; a decoder that pads rows is applied row by row over each row's `width * channels` samples. The `rawvideo` pipe has no padding.
  - **YUV:** most video decodes to YUV (NV12, I420, P010); `Layout` is RGB, RGBA and BGRA only, so convert to RGB first (the example lets ffmpeg do it with `-pix_fmt rgb48le`). Name which matrix ffmpeg uses when it converts, as ffmpeg's behaviour, not lut-rs's.
  - **Video range:** `LUT_IN_VIDEO_RANGE` and `LUT_OUT_VIDEO_RANGE` are parsed as metadata only; lut-rs does not rescale 16-235 codes, so a caller whose table expects full range converts first. Say what ffmpeg's `rgb48le` conversion does with a `tv`-range source (verified at build on the host, with the command).
  - **Precision:** `rgb48le` keeps 16 bits per channel through the pipe; `apply_u16`'s rounding is the documented rule in `docs/api-contract.md`.
- **No change** to `src/`, `tests/`, `fuzz/`, `bench/`, `ci/`, the workflows or any decision.

## Acceptance Criteria

- [ ] `cargo test --locked` runs the example's unit tests (and they pass); `cargo clippy --all-targets -- -D warnings` is clean for the example.
- [ ] Every test in "Failing Tests" is written first and red against a stub `process` that returns `Ok(0)` without writing.
- [ ] On the host, an identity cube through the full pipeline gives the source's `framemd5` exactly (ffv1, `rgb48le`); a non-identity cube gives frames equal to `apply_u16` on the same decoded bytes (compare with the example's own output, not ffmpeg's `lut3d`, whose tolerance the oracle already covers). Both commands and their results go in the handback.
- [ ] `docs/video.md` exists with the five sections above; every ffmpeg command in it was run on the host and its ffmpeg version is named.
- [ ] No `src/` change; `just gates`, `just validate` and `just decisions-index --check` pass; CI green.

## Failing Tests

In `examples/raw_video.rs`, `#[cfg(test)] mod tests`, written first:

- **`identity_frames_unchanged`**: three frames of 4x3 pixels through an identity 2-point 3D cube come out byte for byte the same, and `process` returns 3.
- **`matches_apply_u16_per_frame`**: two frames through a non-identity cube (for example `Lut3d` with one corner moved) equal `apply_u16` applied to each frame's samples directly. Use sample values whose two bytes differ (for example `0x0102`, `0xFE01`) so a big-endian read or write is caught.
- **`frames_are_independent`**: frame 2's output does not depend on frame 1 (process frame 2 alone and in sequence; equal), which catches a buffer not refilled or a short read leaving old bytes.
- **`zero_frames_ok`**: empty input returns `Ok(0)` and writes nothing.
- **`partial_frame_is_error`**: one whole frame plus 5 bytes returns an error naming 5 and the frame size, after writing exactly one frame.
- **`short_reads`**: a reader that returns at most 7 bytes per `read` call gives the same output as a whole-buffer reader.
- **`frame_size_arguments`**: `0`, a non-number, and a width and height whose product times 6 overflows `usize` are rejected by the argument parser with a usage error (test the parser function, not `main`).

## Nearest wrong behaviour

1. **Byte order:** big-endian read or write, or bytes swapped on one side only. Killed by `matches_apply_u16_per_frame` with asymmetric byte values.
2. **Framing:** `read` instead of `read_exact` (a short read treated as a frame), a partial final frame silently dropped or padded, a buffer reused without being fully refilled. Killed by `short_reads`, `partial_frame_is_error`, `frames_are_independent`.
3. **Layout:** `Rgba` or `Bgra` instead of `Rgb`, or the frame size computed with 4 or 8 bytes per pixel. Killed by `matches_apply_u16_per_frame`, `frames_are_independent`, `partial_frame_is_error` and `short_reads` (each kills both `Rgba` and `Bgra`); the wrong bytes per pixel by `frame_size_arguments` and `argument_parser`. Corrected at ship: the design credited `identity_frames_unchanged`, which cannot kill a layout mutant, because its 4x3 frame's 36 samples divide by 4 and an identity table changes nothing under any layout.
4. **Stdout pollution:** the frame count or any message printed to stdout, corrupting the video stream. Checked by reading, and by the host pipeline's `framemd5` match.
5. **Arguments:** width and height swapped in the frame size (harmless to size but wrong in the docs' command), an unchecked multiply, a zero accepted. Killed by `frame_size_arguments`; the swap by reading the docs command against the run.

## Non-Goals

- No change to the library's API or `src/`: no strided apply, no YUV layouts, no video-range handling. A strided `apply_*` is a candidate for PROJ-002, alongside the fast integer paths.
- No decoding, encoding or process spawning inside the crate or the example, and no new dependency of any kind (DEC-001); ffmpeg runs outside the example, in the user's shell.
- No real-time or throughput claim for video beyond the per-CPU figures DEC-010 already records.
- No CI job that runs ffmpeg for this example; the host run is the end-to-end evidence, and `oracle/per_image.sh` already compares `apply_u16` with ffmpeg on images.
- No companion crate, GStreamer element or ffmpeg filter.

## Notes for the Implementer

- Follow `examples/oracle_image.rs` for the lint allowances (with a `reason`), the exit code 2 and the message style. Prefer `chunks_exact` and `u16::from_le_bytes` over indexing where it reads as clearly.
- Write to a `BufWriter` around stdout and flush before exit; a write error (for example a closed pipe) is an error with exit code 2, not a panic.
- Keep test data tiny (a few pixels); no fixture files.
- Public-friendly (DEC-011): the docs use generic file names (`in.mov`, `grade.cube`), no host paths.
- **STOP and report** if: the example cannot be unit-tested without a dependency or a `src/` change; the identity pipeline does not reproduce the source `framemd5`; or ffmpeg's behaviour on a `tv`-range source cannot be stated from a run on the host.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-070) and the verify round (HANDOFF-071); edit if you disagree.*

1. **What would I do differently next time?**
   — Check which test kills each "nearest wrong behaviour" item against the test's actual inputs before writing it into the spec: the design credited `identity_frames_unchanged` with the `Rgba` mutant, but an identity table on a frame whose sample count divides by both 3 and 4 cannot see a layout change; four other tests kill it. The host pipeline runs were the right proof for the parts no unit test reaches (`main`'s stdout and the strength argument). The spec came in at 17.20M against a 25M estimate, with one verify round, approved.

2. **Does any template, constraint, or decision need updating?**
   — No decision. Text corrected at ship: "Nearest wrong behaviour" item 3 now names the tests that kill the layout mutants, and `docs/video.md` says the black and white test frames are untagged, which ffmpeg treats as `tv`. `guidance/toolchain-brief.md` records ffmpeg's `tv` to `rgb48le` expansion. **Signals** in `guidance/signals.yaml`:
   - New lesson `identity-table-misses-layout-mutant`, N=1.
   - `bench-placement-false-alarm` gains SPEC-027 evidence: `parse_65` at 0.897 on x86_64 with no library or bench change at all, green on re-run.
   - `estimate-low-by-half` gains SPEC-027 evidence (25M estimated, 17.20M actual).

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. If the example is touched again: a frame size that passes the checked multiply but cannot be allocated (`2147483648 1048576`) aborts with exit 134, not 2, with nothing on stdout. A strided `apply_*` and YUV input stay PROJ-002 candidates.

4. **Where was the worst defect caught?** — verify

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, the docs did not say how to use lut-rs on video; now an example grades a video by sitting between two ffmpeg commands, and a docs page says when ffmpeg alone is enough.
     Technical: `examples/raw_video.rs` applies `apply_u16` (`Layout::Rgb`) to `rgb48le` frames on a pipe, count on stderr, exit 2 on a usage, input or output error; 9 unit tests run under `cargo test`. An identity cube reproduces the source `framemd5` exactly (ffv1, 64x48, 10 frames, ffmpeg 9.0.2, macOS arm64), and non-identity output is byte-equal to `apply_u16` on the same decoded bytes for four cubes under both interpolations. No row stride, YUV or video-range handling in the crate; ffmpeg's default `tv` to `rgb48le` conversion gives white 65021, not 65535.
