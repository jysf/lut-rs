Cycle: verify, round 1. The implementer built SPEC-015 (domain mapping, cell selection and 1D evaluation, `Lut1d::eval`). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-048-verify-domain-mapping-cell-selection-and-1d-evaluation-lut1d-eval-u.md`. Read it first. Then read the spec, HANDOFF-047 (the build, including its handback, measured bound, digest, mutants, equivalence claims and deviations), DEC-006, `docs/api-contract.md`, the constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-015-domain-mapping-cell-selection-and-1d-evaluation-lut1d-eval-u-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/75 at head d991e1a (`gh pr diff 75`). The PR code is on the local branch `verify/spec-015`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-015`). Run the checks yourself. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`). On macOS use BSD `sed -i ''`.

This round runs every mutant family in this round and applies the stop rule (both in HANDOFF-048, "How to run this round"). A survivor goes on the punch list only if it lets a wrong result pass a test, or lets two platforms differ without failing. Record equivalent and exotic survivors as accepted residue in the handback. Restore every mutation.

Before returning, fill the HANDOFF-048 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- the real faults you injected, and what found each one;
- the bound as you recomputed it, and the digest legs you read;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED — merge at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-015-ship.md` (model it on `SPEC-014-ship.md`). It must say that the new required-check name for the aarch64 test leg is for the user (branch protection), and must not tell the shipper to re-sum costs (the orchestrator does that in the consolidate PR);
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.
Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-015`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify the PR branch on the remote. Do not edit any file under `decisions/`. Give one final report when finished; do not send interim notifications.
