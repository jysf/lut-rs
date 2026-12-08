Cycle: verify, round 1. The implementer built SPEC-016 (trilinear 3D evaluation, `Interp`, `Lut3d::eval` and `Cube::eval`). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-050-verify-trilinear-3d-and-cube-eval-red-green-blue-order-shaper-then.md`. Read it first. Then read:
- the spec;
- HANDOFF-049 (the build, including its handback, bounds, digests, fuzz stats, mutants, survivors and deviations);
- DEC-006 and `docs/api-contract.md`;
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-016-trilinear-3d-and-cube-eval-red-green-blue-order-shaper-then-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/79 at head b474346 (`gh pr diff 79`). The PR code is on the local branch `verify/spec-016`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-016`). Run the checks yourself. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`). On macOS use BSD `sed -i ''`.

Run every mutant family in this round, and apply the stop rule; both are in HANDOFF-050, under "How to run this round". A survivor goes on the punch list only if it lets a wrong result pass a test, or lets two platforms differ without failing. Record equivalent and exotic survivors as accepted residue in the handback. Restore every mutation. Run the long jobs (fuzz, the gates self-test) only after the mutant runs finish, so they do not overlap.

Before returning, fill the HANDOFF-050 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- the real faults you injected, and what found each one;
- the bounds as you recomputed them, and the digest legs you read;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED — merge at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-016-ship.md`, modelled on `SPEC-015-ship.md`. It must:
  - say that the brief's sentence that affine transforms baked into a 3D LUT are "reproduced exactly" is false, and that changing it is for the user;
  - say that the fuzz job's name no longer covers the `eval` target, and that renaming a required check is for the user;
  - not tell the shipper to re-sum costs (the orchestrator does that in the consolidate PR);
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-016`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify the PR branch on the remote. Do not edit any file under `decisions/`. Give one final report when finished; do not send interim notifications.
