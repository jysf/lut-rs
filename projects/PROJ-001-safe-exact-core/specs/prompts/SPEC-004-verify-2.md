Cycle: verify, round 2. The implementer built SPEC-004 (Oracle container and comparison scripts). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-014-verify-oracle-container-and-scripts.md`. Read it first, then the spec, HANDOFF-012 (build, including its handback), the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-004-oracle-container-and-scripts-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/24 at head d4fad3f (`gh pr diff 24`); the PR code is already checked out on branch `verify/spec-004-r2`. Run the checks yourself (the container needs Docker Desktop: `open -a Docker` if the daemon is off; `ORACLE_HOST=1` runs on host tools for quick mutation runs, then confirm at least the final run in the container) and mutate the oracle tool on purpose to see whether each self-test case notices. Put the toolchain's own bin first in PATH for any cargo command.

Before returning, fill the HANDOFF-014 `handback:` block and `## Handback` section with a real `tokens_total` (sum after your last commit, or label it a floor). Do not append to `cost.sessions`.

Round 1 returned a PUNCH LIST (see the handoff). Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-004-ship.md` (model it on `SPEC-003-ship.md`; do not mention merging verify branches separately, the orchestrator consolidates them), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason when architect judgment is needed).

Make edits only on the branch `verify/spec-004-r2`, which is checked out in this worktree. Do not push, do not merge, do not modify the PR branch, and restore every mutation before finishing.
