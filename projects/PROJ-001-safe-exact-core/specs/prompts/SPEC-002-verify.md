Cycle: verify, round 1. The implementer built SPEC-002 (Provenance ledger). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-007-verify-provenance-ledger.md`. Read it first, then the spec, HANDOFF-006 (build, including its handback), the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-002-provenance-ledger-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/15 at head 7e034dd (`gh pr diff 15`). Run the checks yourself and break the checker on purpose to see whether each red case notices. Put the toolchain's own bin first in PATH (guidance/toolchain-brief.md).

Before returning, append your own verify cost session to the spec's `cost.sessions` (real numbers, projects/_templates/prompts/cost-snippet.md; sum after your last commit or label it a floor) and fill the HANDOFF-007 `handback:` block and `## Handback` section.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-002-ship.md` (model it on `SPEC-001-ship.md`), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason when architect judgment is needed).

Make edits only on the branch `verify/spec-002`, which is checked out. Do not push, do not merge, do not modify the PR branch.
