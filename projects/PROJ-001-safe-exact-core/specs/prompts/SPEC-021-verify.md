Cycle: verify, round 1. The implementer built SPEC-021: the `floor_up:<codes>` and `floor_out:<n>` faults in `examples/oracle_image.rs`, six new `per_image.sh --selftest` cases that pin `FLOOR_HIGH`, `FLOOR_LOW` and `DIFFERS_MIN_OUTSIDE`, a crafted negative-shaper file pinned in `persample_run_golden`, and a FINDINGS note. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-060-verify-stage-003-carry-over-patch-a-corpus-case-or-a-doctored-self.md`. Read it first. Then read:
- the spec;
- HANDOFF-059 (the build, including its handback, mutants and deviations);
- HANDOFF-058's residue and HANDOFF-052's `ex_step_*` survivors;
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-021-stage-003-carry-over-patch-a-corpus-case-or-a-doctored-self-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/108. It is already merged into main at `a85d9d3` (head `12a5cbe`); review the change with `git diff 447d812..a85d9d3` or `gh pr diff 108`. That code is on the local branch `verify/spec-021`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-021`).

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval": put such commands in a script file.
- Test-before-implementation is checked by building `6306d6d` itself, in a separate checkout or a detached worktree. Return to `verify/spec-021` afterwards.
- ffmpeg is a black box: measure it, never read its source. Provision the native oracle with `oracle/native.sh provision` if it is missing.

Run every mutant family in this round, and apply the stop rule; both are in HANDOFF-060, under "How to run this round". Restore every mutation. `git status` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-060 `handback:` block and its `## Handback` section with:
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
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-021-ship.md`, modelled on `SPEC-020-ship.md`. It must:
  - say whether any DEC-009 or FINDINGS wording needs changing; decision edits only with the user's approval;
  - not tell the shipper to re-sum costs;
  - remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-021`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify any remote branch. Do not edit any file under `decisions/` or `docs/brief/`. Give one final report when finished; do not send interim notifications.
