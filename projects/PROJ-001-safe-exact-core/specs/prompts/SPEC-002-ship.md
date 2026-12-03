Cycle: ship. PR https://github.com/jysf/lut-rs/pull/15 for SPEC-002 (Provenance ledger) was merged by the user at head 97b23dd (merge commit feb6d58). Verify rounds 1 and 2 both returned PUNCH LIST; the last item (rework cost figure) was fixed in 97b23dd and merged without a third verify, on the user's decision. The verify records were merged separately in PR 16 (94e5ad1).

Ship steps for this cycle (coordinator, main loop):
- Append the "## Reflection" block to the spec, drafted from the build handback and both verify rounds.
- Add a `cycle: ship` cost session (numerics null, main-loop, not separately metered); cost.totals = sum of metered sessions.
- `just cost-audit` must pass; `just advance-cycle SPEC-002 ship --verdict punch-list`; `just archive-spec SPEC-002`.
- Record template and process lessons in guidance/signals.yaml; update STAGE-001's backlog (mark SPEC-002 shipped).
- Open questions for the architect stay in guidance/questions.yaml (P-01, P-02, P-08, P-09 unverified; DEC-009 wording).
