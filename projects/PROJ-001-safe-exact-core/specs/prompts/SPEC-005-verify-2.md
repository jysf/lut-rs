Cycle: verify, round 2. The implementer built SPEC-005 (Test corpus). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-018-verify-test-corpus.md`. Read it first, then the spec, HANDOFF-015 (build, including its handback), the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` (round 2) in `projects/PROJ-001-safe-exact-core/specs/SPEC-005-test-corpus-timeline.md`.

Review the rework PR https://github.com/jysf/lut-rs/pull/30 at head 241a252 (checked out on branch `verify/spec-005-r2`, with the round-1 verify records cherry-picked on top). Run the checks yourself (`ORACLE_HOST=1` for oracle scripts; do not start Docker; put the toolchain's own bin first in PATH for any cargo command) and mutate the corpus checks on purpose to see whether each test case notices.

Before returning, fill the HANDOFF-018 `handback:` block and `## Handback` section with a real `tokens_total` (sum after your last commit, or label it a floor). Do not append to `cost.sessions`.

Output exactly ONE of: APPROVED — at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason]. Approval means the user may merge PR 30 and then ship; a punch list becomes a second rework.

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-005-ship.md` (model it on `SPEC-004-ship.md`), mark verify `[x]` in the timeline with the SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-005-r2`. Do not push, do not merge, restore every mutation before finishing.
