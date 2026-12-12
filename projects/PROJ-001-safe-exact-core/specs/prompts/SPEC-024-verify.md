Cycle: verify, round 1. The implementer built SPEC-024: `Lut3d::eval`'s tetrahedral arm now reads only the four corners of the path (one base index and the strides 1, `N` and `N * N`) and picks the tetrahedron from a const 8-entry case table indexed by the three fraction comparisons, with every output bit unchanged. `eval::tetrahedral` stays as a `#[cfg(test)]` reference. Tetrahedral `u16` roughly doubled on CI (27.6 to 33.8 MP/s on the x86_64 runners), the 50 MP/s STOP fired, and the user recalibrated DEC-010: no absolute target. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-067-verify-throughput-optimisation-reach-50-mp-s-tetrahedral-u16-rgb-on.md`. Read it first. Then read:
- the spec, including its amendment at build;
- HANDOFF-065 (the build, including its handback, mutants and deviations);
- DEC-006 and DEC-010 as amended;
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, add a verify line marked `[~]` to `projects/PROJ-001-safe-exact-core/specs/SPEC-024-throughput-optimisation-reach-50-mp-s-tetrahedral-u16-rgb-on-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/122. It is already merged into main at `5d76b76` (first parent `03d8dbd`). Review the change with `git diff 5d76b76^1 5d76b76` or `gh pr diff 122`. That code is on the local branch `verify/spec-024`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-024`).

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval", including `cargo test` filters and file paths such as `src/eval.rs`. Put such commands in a script file.
- The `x86_64-unknown-linux-gnu` target is installed for the `--emit=asm` check; there is no Linux linker, so do not try to link.
- Test-before-implementation is checked by building `246bf45` itself, in a detached worktree. Return to `verify/spec-024` afterwards.
- The bench gate creates its own temporary `git worktree`. After any run, check `git worktree list` and remove only the ones the gate or you created.
- Benchmark timings on a laptop are noisy. Close nothing of the user's; if a host ratio on code the change does not touch falls outside [0.95, 1.05], rerun once and report both.
- `gh` may fail to reach api.github.com. Retry with pauses; if it stays down, say which CI logs you could not read. Read job logs with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`.

Judge the deviations first, then run every mutant family in this round, and apply the stop rule; all are in HANDOFF-067, under "How to run this round". Restore every mutation. `git status` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-067 `handback:` block and its `## Handback` section with:
- your judgement of each deviation;
- the mutants, the kills, the survivors and the accepted residue;
- your independent measurements, your host ratios, and the CI logs you read;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

Because the PR is already merged, a punch list becomes a follow-up fix PR; say for each item whether it is a defect in the code, the tests or only in text.

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-024-ship.md`, modelled on `SPEC-023-ship.md` if it exists, otherwise on `SPEC-022-ship.md`. It must:
  - say whether any DEC-010 or brief wording still needs changing; decision edits only with the user's approval;
  - remind the shipper to record a signal on the bench gate's placement limits: `parse_65` on the EPYC 9V45, and the `bench-bit-moved` self-test case's exact path count and 60-line log excerpt;
  - remind the shipper that PATCH-001's builder cost (11,419,874 tokens, closed unmerged) is recorded in that signal's evidence, not in SPEC-024's cost;
  - not tell the shipper to re-sum costs;
  - remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-024`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify any remote branch. Do not edit any file under `decisions/` or the brief. Give one final report when finished; do not send interim notifications.
