Cycle: ship. PR https://github.com/jysf/lut-rs/pull/19 for SPEC-003 (Table types and construction) was APPROVED by verify round 2 (HANDOFF-011) at head e3cb1c4; merge at that commit. Verify round 1 (HANDOFF-010, local branch `verify/spec-003`) returned a PUNCH LIST of five items, all fixed in e3cb1c4 and confirmed by mutation in round 2. The verify records live on the local branches `verify/spec-003` and `verify/spec-003-r2`; merge them separately (as PR 16 did for SPEC-002).

Before shipping, correct the rework cost entry (round 2 finding): the second `cycle: build` session in the spec records 320,622 tokens as a floor, but the builder transcript (`subagents/agent-aa6f33b60597a31c8.jsonl`, messages 43 to 61) re-sums to 3,181,158 tokens over 19 unique message ids, about 2.5 minutes. With that, cost.totals.tokens_total becomes 8,704,202 before the verify entries; update the timeline's build line to match. Add `handoff:` to that entry if the cost tooling expects it.

Ship steps for this cycle (coordinator, main loop):
- Append the "## Reflection" block to the spec, drafted from the build handback (HANDOFF-009) and both verify rounds (HANDOFF-010, HANDOFF-011).
- Record the verify sessions with `just handback-sync SPEC-003` once both verify branches are merged, then add a `cycle: ship` cost session (numerics null, main-loop, not separately metered); cost.totals = sum of metered sessions.
- `just cost-audit` must pass; `just advance-cycle SPEC-003 ship --verdict approved`; `just archive-spec SPEC-003`.
- Record template and process lessons in guidance/signals.yaml (a rework turn recorded live as a floor came out about 10x low; re-sum after the turn ends); update STAGE-001's backlog (mark SPEC-003 shipped).
- Open questions for the architect stay in guidance/questions.yaml.
