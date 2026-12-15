---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-070
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-15
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-027

project:
  id: PROJ-001
  stage: STAGE-004
repo:
  id: lut-rs

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5          # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 12260344           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-027-raw-video
  pr: 133
  completed_at: 2026-12-15         # YYYY-MM-DD
  notes: "tokens_total re-summed by the orchestrator from the builder transcript (91 messages, deduped by message id; input 184, cache creation 341,675, cache read 11,867,342, output 51,143); the builder reported a 1,500,000 estimate. No spec or library change; two added tests beyond the spec (see Handback)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-070: Raw video example and a video docs page

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-027` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-027-raw-video-example-apply-a-cube-to-frames-piped-from-and-to-f.md`. Read "Verified at design time", "Outputs", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Code:** `src/apply.rs` (`apply_u16`), `src/parse/` (`parse`, `ParseOptions`), `examples/oracle_image.rs` (the model for an example), `Cargo.toml`.
- **Docs:** `docs/api-contract.md` (the `apply_u16` rounding rule), `README.md`, `guidance/toolchain-brief.md` (ffmpeg's `.cube` support).

### Decisions that apply

- DEC-001: no dependency of any kind. DEC-006: output bit-identical across platforms. DEC-009: ffmpeg as the oracle. DEC-011: public-friendly content. All read-only.

### Constraints that apply

- `test-before-implementation`, `zero-runtime-dependencies`, `no-new-top-level-deps-without-decision`, `public-friendly-content`.
- **Signals** (`guidance/signals.yaml`): `disclose-test-edits`, `harness-red-end-to-end`.

### Prior related work

- SPEC-019 and SPEC-020 (the apply paths), SPEC-020's `examples/oracle_image.rs` and `oracle/per_image.sh` (`apply_u16` against ffmpeg's `lut3d` on whole images).

## Expected Deliverables

- The changes in SPEC-027's "Outputs", tests first.
- The two host pipeline runs (identity: `framemd5` equal to the source; a non-identity cube: equal to `apply_u16` on the same bytes) and the `tv`-range observation, with their commands and ffmpeg version, in the handback.
- A PR from `feat/spec-027-raw-video`, with its description from `just pr-body SPEC-027 build`.

## Out of Scope

- Any change to `src/`, `tests/`, `fuzz/`, `bench/`, `ci/`, the workflows, decisions, the brief or templates.
- A CI job that runs ffmpeg; strided, YUV or video-range support in the library.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-027-raw-video`, PR #133
- **Completed at:** 2026-12-15
- **All acceptance criteria met?** yes (CI result is in the PR; see the report).
- **For `verify`:** not applicable (build).

**Commits.** `521a78c` tests first (red); `695183a` implementation; `ae52a68` `docs/video.md` and the README link; this handback.

**Red evidence** (`cargo test --locked --example raw_video` at `521a78c`, against a stub `process` returning `Ok(0)`): 1 passed, 8 failed. `zero_frames_ok` passes against the stub. `identity_frames_unchanged` (0 frames, want 3), `matches_apply_u16_per_frame` (0, want 2), `frames_are_independent` (nothing written), `partial_frame_is_error` (`Ok(0)` where an error is wanted), `short_reads` (reference run counts 0, want 2), `bad_frame_size_is_error`, `argument_parser` (the stub parser rejects valid arguments) and `frame_size_arguments` (the stub returns an error on the valid 4x3 case, so it is red on its first assertion; the rejection cases alone would pass the stub). After the implementation: 9 passed.

**Mutants** (each built, tests run, restored; all killed): 1a big-endian read and 1b big-endian write (`identity_frames_unchanged`, `matches_apply_u16_per_frame`); 2a partial last frame dropped (`partial_frame_is_error`); 2b a single `read` instead of a fill loop (`short_reads`); 2c partial frame processed with stale bytes (`partial_frame_is_error`); 3a `Layout::Rgba` (`matches_apply_u16_per_frame`, `short_reads`, `partial_frame_is_error`, `frames_are_independent`; `identity_frames_unchanged` does NOT catch it, since 36 samples divide by 4 and an identity cube changes nothing); 3b 8 and 3c 4 bytes per pixel (`frame_size_arguments`, `argument_parser`); 5a unchecked multiply and 5b zero accepted (`frame_size_arguments`). Item 4 (stdout pollution): by reading (`main` prints the count with `eprintln!` only; `process` writes only frames) and by the host runs: stdout was exactly 184,320 bytes for 10 frames of 64x48, and the `framemd5` matched.

**Host runs** (ffmpeg 9.0.2, macOS arm64; scratch files outside the repository; release build of the example):
- Identity (17-point identity cube, a `testsrc2` 64x48 10-frame clip): `ffmpeg -i src -f rawvideo -pix_fmt rgb48le - | raw_video identity.cube 64 48 | ffmpeg -f rawvideo -pix_fmt rgb48le -s 64x48 -r 10 -i - -c:v ffv1 id.mkv`; `framemd5` of source and result, both decoded `-pix_fmt rgb48le`, equal line for line (done for an `rgb48le` ffv1 source and for a `yuv420p` tv-range ffv1 source, the design probe's case).
- Non-identity (`tests/corpus/tier1/gamma2_17.cube`): the example's frames, re-decoded from ffv1 to `rgb48le`, are byte-equal (`cmp`) to `oracle_image <cube> dec.raw ... tetrahedral` (`apply_u16`) run on the same decoded bytes (184,320 bytes), and differ from the input.
- `tv` range: a `yuv420p` tv flat frame decoded `-pix_fmt rgb48le`: black (Y 16) gives 0 0 0, white (Y 235) gives 65021 (not 65535: swscale's default path; 65283 with `accurate_rnd+full_chroma_int`). A `pc`-tagged Y 16 gives 4112. So ffmpeg expands the range; the commands are in `docs/video.md`. Matrix: tagged `bt709` gives 65535,5911,0 on a red-ish frame; untagged and `bt470bg` give 64764,0,0 (BT.601), also at 1280x720.
- Every ffmpeg command in `docs/video.md` was run: `lut3d`, `lut1d`, the `ffprobe` line, the `cargo run` pipeline form (at 64x48, 10 frames, 10 frames counted in the output), `--interp trilinear --strict`, and the `framemd5` and `tv` lines. The sizes 1920x1080 and rate 24 in the shown pipeline are illustrative; the run used 64x48 and 10.
- Error exits: a partial frame writes nothing and exits 2; width `0` and a missing cube exit 2.

**Checks:** `just gates` (all nine gates), `just validate`, `just decisions-index --check`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --check`: all pass. No `src/`, `tests/`, `fuzz/`, `bench/`, `ci/`, workflow, decision, brief or template change; no dependency.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 12,260,344, re-summed by the orchestrator from the builder transcript (the builder's own figure was a 1,500,000 estimate)
- **Estimated USD:** null (not priced; the orchestrator re-sums)
- **Duration (minutes):** about 75
- **Source of the number:** transcript

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - Two tests beyond the spec's seven: `bad_frame_size_is_error` (a frame size of 0 or not a multiple of 6 is `VideoError::FrameSize`) and `argument_parser` (the flags). No test was changed after the tests-first commit; `short_reads` was strengthened inside the tests-first commit (it asserts the reference frame count) so it is not vacuous against the stub.
  - `identity_frames_unchanged` does not kill the `Rgba` mutant (see mutants); `matches_apply_u16_per_frame` does.
  - Audio is stated as not carried; no audio option is shown, since none was run.
- **Follow-up work identified:**
  - A strided `apply_*` (PROJ-002 candidate, as the spec says). The `swscale` white of 65021 on `tv` sources may matter to a caller who wants exact full range; `docs/video.md` states it.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The tests-first stub: spec asked for `Ok(0)`, which makes `short_reads` and `frame_size_arguments` vacuous or red for the wrong reason; I strengthened them. The `tv` observation had no stated expected value, so the white of 65021 (not 65535) needed a decision to report as observed.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the host pipeline script earlier, with the scratch directory passed explicitly (my first run used the wrong repo root).

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — none
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
