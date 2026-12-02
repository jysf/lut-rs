Cycle: verify, round 2 (narrow). The implementer reworked SPEC-002 (Provenance ledger) after a first punch list. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-008-verify-provenance-ledger.md`. Read it first, then the spec, HANDOFF-006 (build, including its handback) and the round-1 punch list it points to.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-002-provenance-ledger-timeline.md` (round 2).

Review PR https://github.com/jysf/lut-rs/pull/15 at head 32b4305 (`gh pr diff 15`). Run the checks yourself (toolchain bin first in PATH). Only after your own review, compare against the round-1 punch list.

Before returning, append your own verify cost session to the spec's `cost.sessions` (real numbers, projects/_templates/prompts/cost-snippet.md; sum after your last commit or label it a floor) and fill the HANDOFF-008 `handback:` block and `## Handback` section.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-002-ship.md` (model it on `SPEC-001-ship.md`; note the open questions in `guidance/questions.yaml` and the DEC-009 wording follow-ups), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]`.

Make edits only on the branch `verify/spec-002-r2`, which is checked out. Do not push, do not merge, do not modify the PR branch.
