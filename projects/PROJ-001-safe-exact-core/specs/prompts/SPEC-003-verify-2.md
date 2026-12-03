Cycle: verify, round 2 (narrow). Round 1 returned a PUNCH LIST for SPEC-003; the builder fixed it in PR #19 at head e3cb1c4. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-011-verify-table-types-and-construction.md`. Read it first, then the spec and HANDOFF-009.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-003-table-types-and-construction-timeline.md`.

Review `git diff 9d83af4 e3cb1c4` and re-run the checks yourself. Put the toolchain's own bin first in PATH.

Before returning, fill the HANDOFF-011 `handback:` block and `## Handback` section with a real `tokens_total` (sum after your last commit, or label it a floor). Do not append to `cost.sessions`.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-003-ship.md` (model it on `SPEC-002-ship.md`), mark verify `[x]` with the approved SHA and add the ship line. Otherwise leave verify `[~]`.

Make edits only on the branch `verify/spec-003-r2`, which is checked out. Do not push, do not merge, do not modify the PR branch.
