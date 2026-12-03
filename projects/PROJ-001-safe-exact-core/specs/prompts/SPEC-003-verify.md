Cycle: verify, round 1. The implementer built SPEC-003 (Table types and construction). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-010-verify-table-types-and-construction.md`. Read it first, then the spec, HANDOFF-009 (build, including its handback), the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-003-table-types-and-construction-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/19 at head 9d83af4 (`gh pr diff 19`). Run the checks yourself and mutate the code on purpose to see whether each test notices. Put the toolchain's own bin first in PATH (guidance/toolchain-brief.md).

Before returning, fill the HANDOFF-010 `handback:` block and `## Handback` section with a real `tokens_total` (sum after your last commit, or label it a floor). Do not append to `cost.sessions`.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-003-ship.md` (model it on `SPEC-002-ship.md`), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason when architect judgment is needed).

Make edits only on the branch `verify/spec-003`, which is checked out. Do not push, do not merge, do not modify the PR branch.
