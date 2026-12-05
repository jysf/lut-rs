Cycle: verify, round 1. The implementer built SPEC-010 (error taxonomy, security fixtures, `parse` fuzz target). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-034-verify-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md`. Read it first, then the spec, HANDOFF-033 (build, including its handback and mutant list) and DEC-014, the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-010-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/52 at head f60edce (`gh pr diff 52`); the PR code is already checked out on branch `verify/spec-010` (with the verify handoff and this prompt committed on top). Run the checks yourself. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).

This round runs every rule's edges as one mutant family, in this round, and applies the stop rule (both in HANDOFF-034, "How to run this round"). A survivor goes on the punch list only if it changes the output for input a real `.cube` file could contain; record equivalent and exotic survivors as accepted residue in the handback. Restore every mutation.

Before returning, fill the HANDOFF-034 `handback:` block and `## Handback` section (the mutant families you ran, kills, survivors, accepted residue) with a real `tokens_total` (sum after your last commit, or label it a floor). Do not append to `cost.sessions`.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific, each with the input that shows it; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-010-ship.md` (model it on `SPEC-009-ship.md`), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-010`, and commit them there. Do not push, do not merge, do not modify the PR branch on the remote. Give one final report when finished; do not send interim notifications.
