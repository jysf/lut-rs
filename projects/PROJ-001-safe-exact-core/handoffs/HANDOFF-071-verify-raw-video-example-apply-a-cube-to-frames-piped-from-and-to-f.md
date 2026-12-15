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
  id: HANDOFF-071
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4590025          # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 9
  branch: verify/spec-027
  pr: 133
  completed_at: 2026-12-15               # YYYY-MM-DD
  notes: "tokens_total re-summed by the orchestrator from the verifier transcript after its final report (43 messages, all claude-opus-5-5), replacing the verifier's pre-commit floor of 4038734. duration_minutes from the harness (528 s). Verdict APPROVED at b957d24. Not priced."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-15
---

# HANDOFF-071: Verify SPEC-027, the raw video example and docs/video.md

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-027` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-027-raw-video-example-apply-a-cube-to-frames-piped-from-and-to-f.md`. Your checklist: "Outputs", "Acceptance Criteria", "Failing Tests" and "Nearest wrong behaviour" (items 1 to 5).
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-070-build-raw-video-example-apply-a-cube-to-frames-piped-from-and-to-f.md`. Read the handback for the red evidence, the mutants, the host runs and the deviations.
- **Decisions:** DEC-001 (no_std core, std at the edges), DEC-006 (the `apply_*` API and layouts), DEC-009 (the oracle), DEC-011 (gates and zero runtime dependencies).
- **Code:** `examples/raw_video.rs`, the `[[example]]` entry in `Cargo.toml`.
- **Docs:** `docs/video.md`, the README line, `guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-001, DEC-006, DEC-009, DEC-011, all read-only.

### Constraints that apply

- `test-before-implementation`, `zero-runtime-dependencies`, `no-new-top-level-deps-without-decision`, `public-friendly-content`.
- **Signals:** `disclose-test-edits`, `sandbox-rejects-eval-word`, `commutative-mutant-not-a-kill`.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/133, merged into main at `b957d24` (first parent `1c66686`). Review with `git diff 1c66686 b957d24` or `gh pr diff 133`. Its commits:
  - `521a78c`: tests first, red against a stub `process`;
  - `695183a`: the frame loop, the argument parser and the module doc;
  - `ae52a68`: `docs/video.md` and the README line;
  - `ec0d714`: the build handback, the spec to `cycle: verify`;
  - `5cd7500`, `b46336f` (orchestrator): the re-summed build cost.
- **CI:** run 49607291073 on `ec0d714` (one `gate bench` x86_64 failure, `parse_65` at 0.897, re-run green with `gh run rerun --failed`; this PR changes no library or bench code), then green on `5cd7500` and `b46336f`, 20 of 20.

### How to run this round

**1. Judge the deviations first** (harmless, a fair reading, or a weakening):
- two tests beyond the spec's seven (`bad_frame_size_is_error`, `argument_parser`);
- `short_reads` strengthened inside the tests-first commit; confirm with `git diff 521a78c b957d24 -- examples/raw_video.rs` that no test changed after it;
- the spec says `identity_frames_unchanged` kills the `Rgba` layout mutant; the builder found it does not (36 samples divide by 4). Is the spec's claim a text error only, given other tests kill it?
- audio stated as "not carried", with no passthrough recipe;
- the spec file changed by 65 lines in the PR: confirm it is only `cycle`, the build reflection and the like, and that no acceptance criterion, failing test or "Nearest wrong behaviour" item was weakened.

**2. Mutants, all in this round,** with your own patches against a scratch copy outside the repository, each restored after:
- items 1, 2, 3 and 5 of "Nearest wrong behaviour", run against `cargo test --locked --example raw_video`; include at least one the builder did not try (for example a byte swap on one side only, a buffer not cleared between frames when a read fails midway, `Layout::Bgra`, width and height swapped);
- re-run at least 4 of the builder's kills;
- item 4 (stdout pollution) by reading `main` and by your own pipeline run.
Stop rule: a survivor is on the punch list only if it lets wrong output bytes, a silently dropped or padded frame, a non-video byte on stdout, or an accepted bad frame size pass the tests and the host runs; otherwise record it as accepted residue, one line each.

**3. Re-measure independently** (ffmpeg is installed on the host; scratch files outside the repository):
- Check out `521a78c` in a detached worktree and confirm each test is red against the stub for its own reason, and `zero_frames_ok` green.
- The identity run: the `framemd5` of source and output, both decoded `-pix_fmt rgb48le`, equal.
- The non-identity run: the example's output equals `apply_u16` on the same decoded bytes (the `oracle_image` route the builder used, or your own).
- The tv-range claims in `docs/video.md`: re-run at least the black (Y 16), white (Y 235) and the `bt709` versus untagged matrix lines, and confirm the numbers.
- Run every command in `docs/video.md` that a reader would copy, as written apart from sizes and file names, and confirm each runs.
- Error paths: a partial last frame, width 0, an overflowing width times height, a missing cube; exit code 2, nothing on stdout.

**4. Also check:**
- `git diff 1c66686 b957d24 -- src/ tests/ fuzz/ bench/ ci/ decisions/ .github/` is empty; `[dependencies]` still empty; `examples/raw_video.rs` uses only `std` and the crate.
- `cargo test --locked --example raw_video` runs under plain `cargo test --locked`; `cargo clippy --locked --all-targets -- -D warnings`; `cargo fmt --check`. If the MSRV toolchain (1.90.0) is installed, also build the example with it; otherwise say so.
- `docs/video.md` makes no claim it did not measure, and says what it does not cover (row stride, YUV, video range).
- Run `just validate`, `just gates` (or say where it stops and why) and `just decisions-index --check`.
- **Cost:** the orchestrator re-summed the builder (12,614,712). Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, run `just decisions-audit --changed`, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing any decision or the brief.
- A strided `apply_*`, YUV input, or any library change (PROJ-002 candidates).
- Dispatching any workflow or pushing any branch.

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

### Execution notes

- **Branch / PR:** `verify/spec-027` (local, not pushed); reviewed PR https://github.com/jysf/lut-rs/pull/133, merged at `b957d24`.
- **Completed at:** 2026-12-15
- **All acceptance criteria met?** yes. CI on PR 133: `gh pr checks 133` shows 20 of 20 pass.
- **For `verify`:** ✅ APPROVED at commit `b957d24`.

**Deviations, judged:**
- Two extra tests (`bad_frame_size_is_error`, `argument_parser`): harmless, a strengthening. They pin `process`'s own frame-size guard and the flag parser (both kill mutants no spec test kills: default `Trilinear`, `trilinear` mapped to `Tetrahedral`).
- `short_reads` strengthened inside the tests-first commit: confirmed. `git diff 521a78c b957d24 -- examples/raw_video.rs` touches the test module in one line only, the import `use lut_rs::{Body, Layout, Lut3d}` becoming `{Body, Lut3d}` (`Layout` now comes from `super::*`). No assertion changed after `521a78c`.
- `identity_frames_unchanged` does not kill the `Rgba` mutant: a text error in the spec only. Re-run: `Rgba` is killed by `matches_apply_u16_per_frame`, `frames_are_independent`, `partial_frame_is_error` and `short_reads` (`Bgra` by the same four). The 4x3 identity frame has 36 samples, divisible by 3 and 4, and an identity table leaves every sample as it is under any layout. Correct the "Nearest wrong behaviour" item 3 text at ship.
- Audio "not carried", no passthrough recipe: a fair reading. The spec asks only for "a note that ... audio is not carried", and the docs make no claim they did not run.
- The spec in the PR: the "65 lines" are HANDOFF-070's handback (41+/24-). The spec file itself changed by one line, `cycle: design` to `cycle: verify` (`git diff --numstat 1c66686 b957d24`). No acceptance criterion, failing test or "Nearest wrong behaviour" item changed.

**Red at `521a78c`** (detached worktree, `cargo test --locked --example raw_video`): 1 passed, 8 failed, each for its own reason. `zero_frames_ok` green. `identity_frames_unchanged` 0 frames, want 3; `matches_apply_u16_per_frame` 0, want 2; `frames_are_independent` `None` vs `Some([])` (nothing written); `partial_frame_is_error` `unwrap_err` on `Ok`; `short_reads` reference count 0, want 2; `bad_frame_size_is_error` no `FrameSize` error; `frame_size_arguments` and `argument_parser` the stub rejects the valid 4x3 case.

**Mutants** (patched in a detached worktree outside the repository, `cargo test --locked --example raw_video`, restored after each; 23 run).
- Builder's kills re-run, all 8 killed again: big-endian read (`identity_frames_unchanged`, `matches_apply_u16_per_frame`); big-endian write (same two); partial frame dropped as success (`partial_frame_is_error`); one `read` instead of `fill` (`short_reads`); `Layout::Rgba` (four tests, not `identity_frames_unchanged`); 4 bytes per pixel (`frame_size_arguments`, `argument_parser`); unchecked `wrapping_mul` (`frame_size_arguments`); zero accepted (`frame_size_arguments`).
- New, killed (10): big-endian on both sides, read and write (`matches_apply_u16_per_frame` only; the identity test cannot see a symmetric swap); `Layout::Bgra` (four tests); partial frame zero-padded and written (`partial_frame_is_error`); partial frame processed with stale bytes (`partial_frame_is_error`); `fill` overwriting instead of accumulating (`short_reads`); `got == 0` check removed (`zero_frames_ok` and three more); default `--interp` `Trilinear` (`argument_parser`); `trilinear` flag mapped to `Tetrahedral` (`argument_parser`); `u16` buffer half size (`matches_apply_u16_per_frame`); loop stopping after one frame (five tests).
- `main`-level mutants, killed by host runs (no unit test reaches `main`): frame count `println!` to stdout: identity pipe gave 184,341 bytes, not 184,320, and differs from the input; strength 0.5: identity run equal, `gamma2_17` run differs from `apply_u16`.
- Survivors, accepted residue (none lets wrong bytes, a dropped or padded frame, a non-video stdout byte or an accepted bad frame size through):
  - width and height swapped in `frame_size`: equivalent (the product commutes; `commutative-mutant-not-a-kill`). The docs command reads `-s 1920x1080` for `raw_video ... 1920 1080`, same order; checked by reading.
  - `Interrupted` treated as an error: the run stops with exit 2, loudly; no wrong bytes.
  - `is_multiple_of(6)` weakened to `(2)` in `process`: the parser only ever passes multiples of 6, and a frame of 2 or 4 samples is refused by `apply_u16` (`ApplyError::Length`), so no bad frame is accepted.
- Observed, not a mutant: a size that passes checked arithmetic but cannot be allocated (`2147483648 1048576`) aborts with "memory allocation of 13510798882111488 bytes failed", exit 134, not 2, nothing on stdout. Outside the spec's usage-error list (0, non-number, overflow); recorded only.

**Host runs** (ffmpeg 9.0.2, macOS arm64; release build at `b957d24`; scratch outside the repository):
- Identity (`identity_17.cube`), `testsrc2` 64x48, 10 frames, two sources: a `yuv420p` ffv1 clip (`ffprobe`: `64,48,yuv420p,tv,10/1`) and an `rgb48le` ffv1 clip. `ffmpeg -i src.mkv -f rawvideo -pix_fmt rgb48le - | raw_video identity_17.cube 64 48 | ffmpeg -f rawvideo -pix_fmt rgb48le -s 64x48 -r 10 -i - -c:v ffv1 id.mkv`. Pipe 184,320 bytes, stderr `raw_video: 10 frames`; `framemd5` (`-pix_fmt rgb48le`, `#` lines dropped) of source and result: 10 lines each, `cmp` equal, both sources.
- Non-identity: four cubes, the example's output re-decoded from ffv1 to `rgb48le`, `cmp` against `oracle_image <cube> dec.raw ... <interp>` (`apply_u16`) on the same 184,320 decoded bytes. Equal for `gamma2_17` tetrahedral, `saturation_half_17` tetrahedral, `swap_rb_17` trilinear `--strict`, `invert_17` trilinear `--strict`; each differs from the input. The comparison discriminates: `saturation_half_17` run trilinear against the tetrahedral reference differs in 60 bytes.
- `tv` range (the `docs/video.md` commands as written): black 0 0 0, white 65021 65021 65021; the source Y bytes are 16 and 235. `setrange=tv` gives the same 65021; `-sws_flags accurate_rnd+full_chroma_int` gives 65283; `setrange=pc` black gives 4112. All as the doc says.
- Matrix: `color=c=red`, `yuv420p` (Y 81, U 90, V 240): untagged 64764 0 0, `setparams=colorspace=bt709` 65535 5911 0, `bt470bg` 64764 0 0; same at 16x16 and 1280x720. As the doc says.
- Every copyable command in `docs/video.md`, at 64x48 and 10 frames (`in.mov` an x264 `testsrc2` clip): `lut3d=grade.cube` and `lut1d=grade.cube` exit 0; the `ffprobe` line prints `64,48,10/1`; the `cargo run --release --example raw_video` pipeline exits 0 with `10 frames`; the two `framemd5` lines give 10 lines each; the `tv` lines as above.
- Error paths: a 64x48 frame plus 5 bytes: exit 2, stdout exactly the one whole frame (18,432 bytes), none of the partial one, stderr "got 5 bytes of 18432"; 100 bytes only: exit 2, stdout 0; width `0`: exit 2, stdout 0; `18446744073709551615 2` and `4294967296 4294967296`: exit 2 "frames are too large", stdout 0; missing cube: exit 2, stdout 0; a cube that does not parse: exit 2, stdout 0; empty input: exit 0, `0 frames`; stdout closed early (`| head -c 10`): "i/o error: Broken pipe", no panic.

**Checks:** `git diff 1c66686 b957d24 -- src/ tests/ fuzz/ bench/ ci/ decisions/ .github/` empty; `[dependencies]` empty; the example imports only `std` and `lut_rs`. Plain `cargo test --locked` runs the example's 9 tests (all pass). `cargo clippy --locked --all-targets -- -D warnings` clean; `cargo fmt --check` clean; with 1.90.0 (MSRV), the example builds and its 9 tests pass. `just gates` (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps) exit 0 in 3 m 01 s; `just validate`, `just decisions-index --check` pass; `just decisions-audit --changed 1c66686`: no active decision's scope matches.

**Text notes for ship** (no punch-list item): `docs/video.md` says "a flat `yuv420p` frame tagged `tv`", but its commands do not tag the range; ffmpeg treats the untagged frame as limited range, and `setrange=tv` gives the same numbers. Optional wording fix.

### Cost self-report

- **Tokens (total):** 4,590,025, re-summed by the orchestrator from the verifier transcript after its final report (the verifier recorded a pre-commit floor of 4,038,734)
- **Estimated USD:** null (not priced)
- **Duration (minutes):** 9 (harness: 528 s)
- **Source of the number:** harness transcript (this subagent's JSONL, `message.id` deduplicated, max `output_tokens`, per docs/cost-tracking.md)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none in the review; the build's deviations are judged above.
- **Follow-up work identified:**
  - Spec text: "Nearest wrong behaviour" item 3 should credit `matches_apply_u16_per_frame` (and three others), not `identity_frames_unchanged`, for the `Rgba` mutant.
  - Optional: map an allocation failure for a huge but non-overflowing frame size to exit 2 (today exit 134). Not required by the spec.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff said a partial last frame should leave "nothing on stdout", while the spec says earlier whole frames are written and only the partial one is not. The code follows the spec.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write the host-run commands into an `sh` script from the start: zsh does not split an unquoted `$q` of ffmpeg options, which cost one wasted run.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — fidelity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
