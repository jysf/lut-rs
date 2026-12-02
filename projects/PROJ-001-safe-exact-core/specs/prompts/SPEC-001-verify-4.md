Cycle: verify, round 4 (narrow). Review PR https://github.com/jysf/lut-rs/pull/10 at head 3b5bfb7 for SPEC-001.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-005-verify-crate-skeleton-and-ci-gates.md`. Read it, then the spec and HANDOFF-001. This round is narrow: confirm the two items round 3 raised, run the regression check, and check CI on the head.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates-timeline.md` (round 4).

Before returning, append your own verify cost session to the spec's `cost.sessions` (real numbers, projects/_templates/prompts/cost-snippet.md) and fill the HANDOFF-005 `handback:` block and `## Handback` section.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-001-ship.md` (based on Prompt 5 in FIRST_SESSION_PROMPTS.md), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]`.

Make edits only on the branch `verify/spec-001-r4`, which is checked out. Do not push, do not merge, do not modify the PR branch.
