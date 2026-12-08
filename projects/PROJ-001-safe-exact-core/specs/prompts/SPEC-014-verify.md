Cycle: verify, round 1. The implementer built SPEC-014 (the STAGE-002 carry-over patch). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-045-verify-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac.md`. Read it first. Then read the spec, HANDOFF-044 (the build, including its handback, its per-item evidence, its mutants and its unreadable-source list), STAGE-002's carried items, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-014-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/71 at head 2e8a5a9 (`gh pr diff 71`). The PR code is on the local branch `verify/spec-014`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-014`). Run the checks yourself. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`). On macOS use BSD `sed -i ''`.

This round runs every item's edges as one mutant family, in this round, and applies the stop rule (both in HANDOFF-045, "How to run this round"). A survivor goes on the punch list only if it lets a test, a self-test, a gate or the ledger check pass on a real fault it is meant to catch. Record equivalent and exotic survivors as accepted residue in the handback. Restore every mutation.

Before returning, fill the HANDOFF-045 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- the real faults you injected, and what found each one;
- the provenance checks you made;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED — merge at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-014-ship.md` (model it on `SPEC-013-ship.md`). It must say that the Adobe licence citation and the still-unreadable provenance sources are for the user;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.
Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-014`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify the PR branch on the remote. Give one final report when finished; do not send interim notifications.
