Cycle: ship. Verify round 1 (HANDOFF-071) APPROVED SPEC-027 at commit b957d24 (the merge of PR https://github.com/jysf/lut-rs/pull/133; tests first at `521a78c`, implementation `695183a`, docs `ae52a68`, handback `ec0d714`, cost `5cd7500` and `b46336f`). The verifier's record is on `verify/spec-027`. PR 133 is already merged, so there is nothing to merge for the code. SPEC-027 adds:
- `examples/raw_video.rs`: reads `rgb48le` frames on stdin, applies a `.cube` with `apply_u16` (`Layout::Rgb`), writes the frames to stdout; the count goes to stderr; exit 2 on a usage, input or output error;
- an `[[example]] name = "raw_video"`, `test = true` entry in `Cargo.toml`, so plain `cargo test` runs its 9 unit tests;
- `docs/video.md` (when ffmpeg's `lut3d` is enough, the example, row stride, YUV, video range, precision) and one README line.

No change under `src/`, `tests/`, `fuzz/`, `bench/`, `ci/`, `decisions/` or `.github/`; no dependency.

**What the verifier found:**
- **Deviations:** all harmless or a fair reading. The two extra tests are a strengthening. `short_reads` was strengthened inside the tests-first commit; after `521a78c` the test module changed in one import line only. Audio "not carried" with no recipe matches the spec. The spec file changed in the PR by one line (`cycle`); the "65 lines" were HANDOFF-070's handback.
- **Mutants: 23 run.** The builder's 8 kills re-run and killed. 10 new ones killed, among them big-endian on both sides (only `matches_apply_u16_per_frame` sees it), `Layout::Bgra`, a padded partial frame, a `fill` that overwrites instead of accumulating, and a half-size `u16` buffer. Two `main`-level mutants were killed by host runs: the count on stdout (184,341 bytes instead of 184,320) and strength 0.5. The 3 survivors are accepted residue: width and height swapped (equivalent, the product commutes); `Interrupted` treated as an error (loud exit 2); `process`'s guard weakened to multiples of 2 (`apply_u16` still refuses such a buffer, and the parser only passes multiples of 6).
- **Independent host runs** (ffmpeg 9.0.2, macOS arm64):
  - Each test is red at `521a78c` for its own reason, and `zero_frames_ok` is green.
  - The identity `framemd5` matched for a `yuv420p` tv-range ffv1 source and an `rgb48le` ffv1 source: 10 of 10 lines each, 184,320 bytes on the pipe.
  - Four non-identity cubes were each `cmp`-equal to `apply_u16` via `oracle_image`: `gamma2_17` and `saturation_half_17` tetrahedral, `swap_rb_17` and `invert_17` trilinear `--strict`.
  - The tv-range and matrix numbers in `docs/video.md` were all reproduced: 0, 65021, 65283 with `accurate_rnd`, 4112, 64764/0/0 and 65535/5911/0.
  - Every copyable command in the doc ran.
  - The error paths exit 2 with nothing of the partial frame on stdout.
  - `just gates`, `just validate` and `just decisions-index --check` pass; the MSRV 1.90.0 test run passes; CI 20 of 20.

**Wording to update (text only, at ship):**
- **The spec:** "Nearest wrong behaviour" item 3 says `identity_frames_unchanged` kills the `Rgba` mutant. It does not: the 4x3 frame's 36 samples divide by 4, and an identity table changes nothing under any layout. Correct it to name `matches_apply_u16_per_frame`, `frames_are_independent`, `partial_frame_is_error` and `short_reads`, which kill both `Rgba` and `Bgra`.
- **STAGE-004:** the backlog line still reads `SPEC-027 (design)`. Mark it shipped. The stage's goal line ("A raw-video example and a docs section ...") needs no change.
- **README:** the new line is accurate; no change.
- **`docs/video.md` (optional):** "a flat `yuv420p` frame tagged `tv`" is loose, because the commands shown do not tag the range. ffmpeg treats the untagged frame as limited range, and `setrange=tv` gives the same 65021. Either say "untagged, which ffmpeg treats as `tv`", or leave it.

**Signals to record in `guidance/signals.yaml` (candidates):**
- **bench gate x86_64 noise:** CI run 49607291073 failed `gate bench` on x86_64 (`parse_65` at 0.897) on a PR that changes no library or bench code; a re-run was green. If it recurs, record it as `process-debt`.
- **ffmpeg tv-range expansion:** ffmpeg 9.0.2's default `swscale` path maps 8-bit `tv` white (Y 235) to 65021 in `rgb48le`, not 65535; `accurate_rnd+full_chroma_int` gives 65283. Note it in `guidance/toolchain-brief.md` (it is in `docs/video.md`) for any future oracle that decodes `tv` sources.
- **A lesson (N=1):** an identity-table test cannot kill a layout mutant when the sample count divides by both channel counts. Pick a pixel count whose sample count is not a multiple of 4 (or use a non-identity table).
- **Residue to note, not fix now:** a frame size that passes the checked multiply but cannot be allocated (for example `2147483648 1048576`) aborts with exit 134, not 2. A candidate for a one-line fix if the example is touched again.

**Cost.** The orchestrator re-sums the transcripts. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Append the "## Reflection" block to the spec, drafted from HANDOFF-070's and HANDOFF-071's handbacks. Question 5 takes two lines: a plain one, then a `Technical:` one.
  - **Plain line:** before, the docs did not say how to use lut-rs on video. Now an example grades a video by sitting between two ffmpeg commands, and a docs page says when ffmpeg alone is enough.
  - **`Technical:` line:** `examples/raw_video.rs` applies `apply_u16` (`Layout::Rgb`) to `rgb48le` frames on a pipe; 9 unit tests run under `cargo test`. An identity cube reproduces the source `framemd5` exactly (ffv1, 64x48, 10 frames, ffmpeg 9.0.2, macOS arm64), and non-identity output is byte-equal to `apply_u16` on the same decoded bytes. No row stride, YUV or video-range handling in the crate; ffmpeg's `tv` to `rgb48le` conversion gives white 65021.
  - **Worst defect caught:** `verify` (a text error only: the spec credited the wrong test with killing the `Rgba` mutant; no code defect was found).
- Run `just advance-cycle SPEC-027 ship --verdict approved` and `just archive-spec SPEC-027`. `verify_rounds` should record one round: approved.
