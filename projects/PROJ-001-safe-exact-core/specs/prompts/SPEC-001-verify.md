Cycle: verify. The implementer completed SPEC-001 (Crate skeleton and CI gates). You are not the agent that built it; review it cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-002-verify-crate-skeleton-and-ci-gates.md`. Read it first, then the spec, HANDOFF-001 (build) including its handback, the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/10 (`gh pr diff 10`; the PR branch is `feat/spec-001-crate-skeleton-and-ci-gates`). Run the checks yourself rather than trusting the handback.

Flag: untested acceptance criteria; decision drift without supersession; constraint violations; non-trivial choices missing a DEC; a mailed-in reflection; decisions referenced at confidence below 0.6; follow-up specs the PR implies; missing cost data (flag, do not block).

Before returning, append your own verify cost session to the spec's `cost.sessions` (real numbers, see projects/_templates/prompts/cost-snippet.md) and fill the HANDOFF-002 `handback:` block and `## Handback` section.

Output exactly ONE of:

APPROVED — merge at commit <SHA>. No changes needed.
PUNCH LIST: numbered, specific items. (Do not rewrite the code yourself.)
REJECTED because [fundamental reason]. Recommended: [revise spec | split | revisit design].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-001-ship.md` (based on Prompt 5 in FIRST_SESSION_PROMPTS.md), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. If PUNCH LIST or REJECTED, leave verify `[~]` (or `[?]` with a one-line reason when architect judgment is needed).

Make your edits only on the branch `verify/spec-001`, which is checked out. Do not push, do not merge, and do not modify the PR branch.
