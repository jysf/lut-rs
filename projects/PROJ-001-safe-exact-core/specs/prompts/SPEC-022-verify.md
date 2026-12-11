Cycle: verify, round 1. The implementer built SPEC-022: `Lut3d::to_rgba_f32`, `to_rgba_f16_bits` and `to_rgba_f16_bits_saturating` with the `F16Overflow` error, a hand-written integer-only binary16 conversion checked against IEEE vectors, an independent reference over every `f32` pattern and a pinned hardware digest, an `f64` sampling model for the documented addressing (with a user-approved pinned exclusion for one shaped table), and the docs. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-062-verify-gpu-export-lut-009-to-rgba-f32-to-rgba-f16-bits-with-an-over.md`. Read it first. Then read:
- the spec;
- HANDOFF-061 (the build, including its handback, mutants and deviations);
- question `f16-shaped-table-parity` in `guidance/questions.yaml` (the user-approved amendment);
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-022-gpu-export-lut-009-to-rgba-f32-to-rgba-f16-bits-with-an-over-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/112. It is already merged into main at `ab997fa` (head `5e7724f`); review the change with `git diff 20cf129..ab997fa` or `gh pr diff 112`. That code is on the local branch `verify/spec-022`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-022`).

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval": put such commands in a script file.
- Test-before-implementation is checked by building `33c772e` itself, in a separate checkout or a detached worktree. Return to `verify/spec-022` afterwards.
- Clean room: do not read a copyleft binary16 implementation. The hardware (clang `_Float16`) is your reference.
- `gh` may fail to reach api.github.com (it did during the build). Retry with pauses; if it stays down, say which CI checks you could not read.

Run every mutant family in this round, and apply the stop rule; both are in HANDOFF-062, under "How to run this round". Restore every mutation. `git status` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-062 `handback:` block and its `## Handback` section with:
- the mutants, the kills, the survivors and the accepted residue;
- your independent measurements and the CI logs you read;
- your judgement of each deviation;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

Because the PR is already merged, a punch list becomes a follow-up fix PR; say for each item whether it is a defect in the harness or only in text.

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-022-ship.md`, modelled on `SPEC-021-ship.md`. It must:
  - say whether any DEC-008 or brief wording needs changing (for example the binary16 caveat); decision edits only with the user's approval;
  - not tell the shipper to re-sum costs;
  - remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-022`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify any remote branch. Do not edit any file under `decisions/` or `docs/brief/`. Give one final report when finished; do not send interim notifications.
