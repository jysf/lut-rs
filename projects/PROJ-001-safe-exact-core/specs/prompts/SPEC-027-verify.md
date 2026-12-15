Cycle: verify, round 1. The implementer built SPEC-027: `examples/raw_video.rs`, a std-only example that reads `rgb48le` frames from stdin, applies a `.cube` with `apply_u16` (`Layout::Rgb`) and writes them to stdout, so it can sit between two ffmpeg processes; its frame loop is unit-tested under `cargo test` through an `[[example]] test = true` entry. It also wrote `docs/video.md` (when ffmpeg's own `lut3d` is enough, the example, row stride, YUV, video range) and one README line. No library code changed. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-071-verify-raw-video-example-apply-a-cube-to-frames-piped-from-and-to-f.md`. Read it first. Then read:
- the spec;
- HANDOFF-070 (the build, including its handback, mutants, host runs and deviations);
- DEC-001, DEC-006, DEC-009 and DEC-011;
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md` and `docs/video.md`.

Before reading code, mark the verify line `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-027-raw-video-example-apply-a-cube-to-frames-piped-from-and-to-f-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/133. It is already merged into main at `b957d24` (first parent `1c66686`). Review the change with `git diff 1c66686 b957d24` or `gh pr diff 133`. That code is on the local branch `verify/spec-027`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-027`).

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).
- ffmpeg and ffprobe are installed on the host. Keep clips small (64x48, about 10 frames) except where a claim is about a size. Put every scratch file in a fresh directory outside the repository; the sandbox blocks `rm` with wildcards, so use new directories rather than cleaning old ones.
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval". Put such commands in a script file.
- `gh` may fail to reach api.github.com. Retry with pauses; if it stays down, say what you could not read.
- Do not dispatch any workflow and do not push any branch.

Judge the deviations first, then run every mutant item in this round, and apply the stop rule; all are in HANDOFF-071, under "How to run this round". Restore every mutation. `git status` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-071 `handback:` block and its `## Handback` section with:
- your judgement of each deviation;
- the mutants, the kills, the survivors and the accepted residue;
- the host runs you did yourself and what they showed (commands and numbers);
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

Because the PR is already merged, a punch list becomes a follow-up fix PR; say for each item whether it is a defect in the code, the tests or only in text.

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-027-ship.md`, modelled on `SPEC-025-ship.md`. It must:
  - say whether any README or STAGE-004 wording should change, and whether the spec's text on which test kills the `Rgba` mutant needs a correction at ship;
  - name any signal the round suggests (for example, on the bench gate's x86_64 noise, or on ffmpeg's tv-range expansion);
  - not tell the shipper to re-sum costs;
  - remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-027`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify any remote branch. Do not edit any file under `decisions/` or the brief. Give one final report when finished; do not send interim notifications.
