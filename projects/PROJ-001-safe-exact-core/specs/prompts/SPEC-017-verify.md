Cycle: verify, round 1. The implementer built SPEC-017 (the OCIO per-sample oracle: `examples/oracle_samples.rs`, `oracle/per_sample.sh`, and `oracle.py compare --max-rel --slack`). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-052-verify-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr.md`. Read it first. Then read:
- the spec;
- HANDOFF-051 (the build, including its handback, per-file results, mutants, survivors, deviations and the proposed DEC-009 and brief wording);
- DEC-009, DEC-006 and `oracle/FINDINGS.md`;
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-017-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/85 at head 56f9d1a (`gh pr diff 85`). The PR code is on the local branch `verify/spec-017`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-017`). Run the checks yourself, with the native oracle (`oracle/run.sh`); the Docker daemon may not be running, so the CI container job is the container evidence. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`). On macOS use BSD `sed -i ''`. The sandbox rejects shell lines containing the word "eval": put such commands in a script file.

Run every mutant family in this round, and apply the stop rule; both are in HANDOFF-052, under "How to run this round". A survivor goes on the punch list only if it lets a wrong result pass, or lets two runners differ without failing. Record equivalent and exotic survivors as accepted residue in the handback. Restore every mutation, including any change under `src/` used for the end-to-end faults; `git status` must be clean apart from your handback edits before you commit. Run the long jobs (the full `per_sample.sh` and its self-test) only after the mutant runs finish, so they do not overlap.

Before returning, fill the HANDOFF-052 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- the real faults you injected, and what found each one;
- your independent re-measurement, and the CI oracle logs you read;
- your judgement of the proposed DEC-009 and brief wording, with exact corrections if needed;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED — merge at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-017-ship.md`, modelled on `SPEC-016-ship.md` (under `specs/done/` or `specs/prompts/`). It must:
  - say that DEC-009 line 44's OCIO clause and the brief's lines 435 and 492 (`docs/brief/lut-rs-technical-brief.md`) are edited at ship, from the wording you judged, and only with the user's approval;
  - not tell the shipper to re-sum costs (the orchestrator does that in the consolidate PR);
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-017`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify the PR branch on the remote. Do not edit any file under `decisions/` or `docs/brief/`. Give one final report when finished; do not send interim notifications.
