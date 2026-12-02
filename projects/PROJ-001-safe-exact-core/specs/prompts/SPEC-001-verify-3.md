Cycle: verify, round 3. The implementer reworked SPEC-001 (Crate skeleton and CI gates) after earlier punch lists. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-004-verify-crate-skeleton-and-ci-gates.md`. Read it first, then the spec, HANDOFF-001 (build, including its handback), the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates-timeline.md` (round 3).

Review PR https://github.com/jysf/lut-rs/pull/10 at head eaa816c (`gh pr diff 10`). Run the checks yourself. Weaken gates on purpose to see whether the self-test notices. Only after finishing your own review, compare against the round-1 punch list as the handoff explains.

Before returning, append your own verify cost session to the spec's `cost.sessions` (real numbers, projects/_templates/prompts/cost-snippet.md) and fill the HANDOFF-004 `handback:` block and `## Handback` section.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-001-ship.md` (based on Prompt 5 in FIRST_SESSION_PROMPTS.md), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason when architect judgment is needed).

Make edits only on the branch `verify/spec-001-r3`, which is checked out. Do not push, do not merge, do not modify the PR branch.
