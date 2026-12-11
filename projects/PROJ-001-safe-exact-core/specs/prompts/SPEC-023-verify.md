Cycle: verify, round 1. The implementer built SPEC-023: a separate std-only `bench/` crate (`lut-rs-bench`) with a fixed workload over the brief's paths plus `u8`, a pure A/B decision (`compare.rs`), the `ci/gates.sh bench` gate that builds `BENCH_BASE` and the head on the same machine and runs 5 interleaved rounds, two gate self-test cases, CI `bench` jobs on x86_64 and aarch64, and `docs/benchmarks.md` with the first measurements. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-064-verify-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths.md`. Read it first. Then read:
- the spec;
- HANDOFF-063 (the build, including its handback, mutants and deviations);
- DEC-010 as amended (the same-job A/B gate);
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-023-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/116. It is already merged into main at `71cf0da` (head `b5623d4`). Another PR merged into main between the design and this one, so review the change with `git diff 71cf0da^1 71cf0da` or `gh pr diff 116`. That code is on the local branch `verify/spec-023`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-023`).

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval": put such commands in a script file.
- Test-before-implementation is checked by building `c32e2e4` itself, in a separate checkout or a detached worktree. Return to `verify/spec-023` afterwards.
- The bench gate creates its own temporary `git worktree`. After any run, check `git worktree list` and remove only the ones the gate or you created.
- Benchmark timings on a laptop are noisy. Close nothing of the user's; if a host ratio falls outside [0.95, 1.05] on identical code, rerun once and report both.
- `gh` may fail to reach api.github.com. Retry with pauses; if it stays down, say which CI logs you could not read.

Judge the deviations first, then run every mutant family in this round, and apply the stop rule; all three are in HANDOFF-064, under "How to run this round". The gate-order deviation needs a clear judgement: the right reading of a conflict in the spec, or a weakening. Restore every mutation. `git status` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-064 `handback:` block and its `## Handback` section with:
- your judgement of each deviation;
- the mutants, the kills, the survivors and the accepted residue;
- your independent measurements, your host ratios, and the CI logs you read;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

Because the PR is already merged, a punch list becomes a follow-up fix PR; say for each item whether it is a defect in the gate, the harness or only in text. If the gate-order deviation should change the spec's wording rather than the code, say so as a text item.

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-023-ship.md`, modelled on `SPEC-022-ship.md`. It must:
  - say whether any DEC-010 or brief wording needs changing; decision edits only with the user's approval;
  - say whether the spec's gate-order text should be amended at ship to match what was built;
  - not tell the shipper to re-sum costs;
  - remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-023`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify any remote branch. Do not edit any file under `decisions/` or `docs/brief/`. Give one final report when finished; do not send interim notifications.
