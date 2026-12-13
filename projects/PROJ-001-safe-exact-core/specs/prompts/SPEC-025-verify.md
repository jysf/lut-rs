Cycle: verify, round 1. The implementer built SPEC-025: an optional `FUZZ_STATS` record in `ci/gates.sh fuzz`, a new `ci/gates.sh fuzz-summary` gate with one line per target, four self-test cases (`fuzz-long-crash`, `fuzz-long-chain-broken`, `fuzz-long-missing-chunk`, `fuzz-long-short`), and `.github/workflows/fuzz-long.yml`, which runs each of the five fuzz targets as five chained jobs of 17,280 s carrying the corpus as an artifact. The full 24-hour run on main passed (every target clean at 86,405 s). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-069-verify-24-hour-fuzz-workflow-manually-triggered-each-target-in-four.md`. Read it first. Then read:
- the spec;
- HANDOFF-068 (the build, including its handback, mutants, trials and deviations);
- DEC-010, DEC-012 and DEC-014;
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md` and `docs/fuzzing.md`.

Before reading code, mark the verify line `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-025-24-hour-fuzz-workflow-manually-triggered-each-target-in-four-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/129. It is already merged into main at `86ed709` (first parent `68502ff`). Review the change with `git diff 68502ff 86ed709` or `gh pr diff 129`. That code, plus the full run's evidence in `docs/fuzzing.md`, is on the local branch `verify/spec-025`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-025`).

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`). The pinned fuzz toolchain `nightly-2026-07-11` and cargo-fuzz 0.13.2 are installed on the host.
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval", including the `eval` fuzz target's name. Put such commands in a script file.
- Keep fuzz runs short (10 to 20 seconds per chunk). `fuzz/corpus/` and `fuzz/artifacts/` are git-ignored; clear what your runs leave there in your own worktree only.
- `gh` may fail to reach api.github.com. Retry with pauses; if it stays down, say which logs you could not read. Read job logs with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. List a run's jobs with `gh run view <run> --json jobs`.
- Do not dispatch any workflow and do not push any branch.

Judge the deviations first, then run every mutant family in this round, and apply the stop rule; all are in HANDOFF-069, under "How to run this round". Restore every mutation. `git status` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-069 `handback:` block and its `## Handback` section with:
- your judgement of each deviation;
- the mutants, the kills, the survivors and the accepted residue;
- the logs you read and what they showed, including the full run's chain for at least one target;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

Because the PR is already merged, a punch list becomes a follow-up fix PR; say for each item whether it is a defect in the code, the tests or only in text.

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-025-ship.md`, modelled on `SPEC-022-ship.md`. It must:
  - say that `docs/fuzzing.md` holds the v0.1 evidence that SPEC-026 cites, and whether any README or STAGE-004 wording needs to point at it;
  - name any signal the round suggests (for example, on a hosted job's 6-hour cap including setup);
  - not tell the shipper to re-sum costs;
  - remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-025`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify any remote branch. Do not edit any file under `decisions/` or the brief. Give one final report when finished; do not send interim notifications.
