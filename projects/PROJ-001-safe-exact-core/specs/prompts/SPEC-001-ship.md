Cycle: ship. PR https://github.com/jysf/lut-rs/pull/10 for SPEC-001 (Crate skeleton and CI gates) is approved by verify round 4 at commit 3b5bfb76370b1424d25dcb558cd5d860330e15db. Merge that commit and nothing newer; if the PR head has moved, stop and ask for a re-verify.

Before starting, mark ship `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates-timeline.md

Pre-ship checklist:
[ ] CI passing on 3b5bfb7? Run 46944735650 (workflow_dispatch, all 11 jobs green, self-test 21 passed, 0 skipped). The PR itself shows no check for this head because the run was dispatched rather than triggered by the PR; if branch protection requires PR checks, re-run CI on the PR before merging.
[ ] Deployment steps known? None: a library with `publish = false` until the release spec. Merging is the ship.
[ ] Rollback plan? Revert the merge commit; nothing downstream depends on it yet.
[ ] CHANGELOG or release note? Add a CHANGELOG.md line for the crate skeleton and CI gates if the project keeps one per spec.

After merge, help me answer three reflection questions.
Append as a "## Reflection" block at the bottom of the spec:

1. What would I do differently next time?
   [REPLACE: your answer]

2. Does any template, constraint, or decision need updating?
   [REPLACE: your answer — call out specifically so I can update now]

3. Is there a follow-up spec I should write before I forget?
   [REPLACE: your answer — if yes, one-line summary]

After I paste answers:
- Format as ## Reflection block in the spec.
- Run `just handback-sync SPEC-001` for HANDOFF-005 (and check HANDOFF-001), then confirm each metered cycle (build, verify) has a real tokens_total and a basis. Note from verify round 4: the fourth build session (1,406,575) was summed before the builder's final commit and is a floor; the same transcript gives 2,616,326 for that round to its last message (18:53:18 UTC). Decide whether to correct it to the full figure (and say so in its notes) before computing totals.
- estimated_usd is priced per component at the list rates of the model that actually ran, cache reads at 0.10× input and cache writes at 1.25× (5-minute) or 2× (1-hour); see docs/cost-tracking.md "Pricing". Not tokens_total × one rate. If no rates are available, leave it null and say so.
- Append a ship cost session entry to `cost.sessions` (`cycle: ship`, numerics null, "main-loop, not separately metered").
- Compute `cost.totals`: tokens_total = sum of non-null sessions (0, not null, if none), estimated_usd = sum skipping nulls, session_count = number of sessions.
- `just cost-audit` must pass.
- Mark ship `[x]` in the timeline with merge date + total cost.
- Run: just advance-cycle SPEC-001 ship
- Run: just archive-spec SPEC-001  (also moves the timeline into done/)
- If I mentioned a template/constraint/decision update but it is NOT made now, record it in /guidance/signals.yaml (type: lesson with its N-count for a recurring coding pattern; type: process-debt for tooling friction). If made now, propose the specific edit.
- If I mentioned a follow-up spec, add it to STAGE-001's backlog.
- Update STAGE-001's backlog (mark SPEC-001 shipped).

If this was the LAST spec in STAGE-001's backlog, remind me to run Prompt 1d (Stage Ship) next.
