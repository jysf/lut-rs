# SPEC-036 ship prompt

Verify approved `feat/spec-036-strided-apply` at `12eef39` (round 2, 2026-12-27). Based on
Prompt 5 (SHIP) in `FIRST_SESSION_PROMPTS.md`.

```
Cycle: ship. PR for SPEC-036 (Strided `apply_*`) is approved at 12eef39.

Before starting, mark ship `[~]` in
  projects/PROJ-002-fast-and-flexible/specs/SPEC-036-strided-apply-timeline.md

Pre-ship checklist:
[ ] PR open from feat/spec-036-strided-apply, titled `build(SPEC-036): Strided apply_*`,
    body from `just pr-body SPEC-036 build`.
[ ] CI passing, including the `bench` job on both runner CPUs (the spec's "No slower"
    criterion has a CI half that the host runs do not cover) and the `fuzz` job. Read each
    job log through `gh api repos/<owner>/<repo>/actions/jobs/<id>/logs` before claiming it ran.
[ ] CI's bench figures for the branch recorded in docs/benchmarks.md "After SPEC-036"
    (the section ends "CI's figures ... are recorded at ship").
[ ] The build cost session: `just handback-sync SPEC-036` (HANDOFF-106 handback, tokens_total
    re-summed from the build transcript); the two verify sessions' tokens_total re-summed too.
[ ] Deployment steps: none (a library; nothing is published by this spec).
[ ] Rollback plan: revert the merge commit; no data or format changes.
[ ] CHANGELOG: Unreleased, Added, the strided forms (already on the branch).

After merge, help me answer the reflection questions in the spec's ## Reflection block
(projects/PROJ-002-fast-and-flexible/specs/SPEC-036-strided-apply.md), including Q4
(where the worst defect was caught: verify, the D1 u16 strided figure 1.05 to 1.24x
contiguous, fixed in c3497c5) and Q5 (before/after for users).

Then:
- Format the answers as the ## Reflection block in the spec.
- Append a ship cost session entry to `cost.sessions` (cycle: ship).
- Compute `cost.totals` from the sessions (sum tokens_total and estimated_usd skipping
  nulls; session_count = number of sessions).
- Mark ship `[x]` in the timeline with the merge date and total cost.
- Run: just advance-cycle SPEC-036 ship
- Run: just archive-spec SPEC-036
- If a template, constraint or decision update came up but is not made now, record it in
  /guidance/signals.yaml. Candidate: signal `shared-definition-inlining` gains an
  instance (a closure passed by reference into an out-of-line loop reloaded table pointers
  per lookup; by value with slice captures fixed it).
- Update STAGE-007's backlog (projects/PROJ-002-fast-and-flexible/stages/
  STAGE-007-fast-integer-paths.md): mark SPEC-036 shipped.

SPEC-036 is the LAST spec in STAGE-007's backlog: run Prompt 1d (Stage Ship) next.
```
