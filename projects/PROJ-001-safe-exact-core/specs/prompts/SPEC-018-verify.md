Cycle: verify, round 1. The implementer built SPEC-018 (tetrahedral interpolation: `Interp::Tetrahedral` in `src/eval.rs` and `Lut3d`/`Cube::eval`, its tests in `tests/eval_tetra.rs`, the contract text, the fuzz mode, and the oracle's tetrahedral run). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-054-verify-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde.md`. Read it first. Then read:
- the spec, including "User decisions" item 3 (the sign of a zero);
- HANDOFF-053 (the build, including its handback, pinned figures, per-file results, mutants, the survivor and the deviations);
- DEC-006, DEC-009 and `oracle/FINDINGS.md`;
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-018-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/90 at head cb02972 (`gh pr diff 90`). The PR code is on the local branch `verify/spec-018`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-018`). Run the checks yourself, with the native oracle (`oracle/run.sh`); the Docker daemon may not be running, so the CI container job is the container evidence. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`). On macOS use BSD `sed -i ''`. The sandbox rejects shell lines containing the word "eval": put such commands in a script file. Test-before-implementation is checked by building `dcbf61b` itself, in a separate checkout or a detached worktree; return to `verify/spec-018` afterwards.

Run every mutant family in this round, and apply the stop rule; both are in HANDOFF-054, under "How to run this round". A survivor goes on the punch list only if it lets a wrong result pass, or lets two runners differ without failing. Record equivalent and exotic survivors as accepted residue in the handback. Restore every mutation, including any change under `src/` used for the end-to-end faults; `git status` must be clean apart from your handback edits before you commit. Run the long jobs (the full `per_sample.sh`, its self-test and any fuzz run) only after the mutant runs finish, so they do not overlap.

Before returning, fill the HANDOFF-054 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- the real faults you injected, and what found each one;
- your independent reference and re-measurement, and the CI logs you read;
- your judgement of the DEC-006 text and the contract against the code, with exact corrections if needed;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED — merge at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-018-ship.md`, modelled on `SPEC-017-ship.md`. It must:
  - name any DEC-006, DEC-009 or brief wording you judged needs changing, to be edited at ship only with the user's approval, or say that none does;
  - not tell the shipper to re-sum costs (the orchestrator does that in the consolidate PR);
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-018`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify the PR branch on the remote. Do not edit any file under `decisions/` or `docs/brief/`. Give one final report when finished; do not send interim notifications.
