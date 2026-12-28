# SPEC-038 ship prompt

Verify approved `feat/spec-038-compare` at `36c4438` (round 1, 2026-12-28). Based on
Prompt 5 (SHIP) in `FIRST_SESSION_PROMPTS.md`.

```
Cycle: ship. PR for SPEC-038 (`compare`) is approved at 36c4438.

Before starting, mark ship `[~]` in
  projects/PROJ-002-fast-and-flexible/specs/SPEC-038-compare-timeline.md

Pre-ship checklist:
[ ] PR open from feat/spec-038-compare, titled
    `build(SPEC-038): compare`, body from `just pr-body SPEC-038 build`.
[ ] CI passing, including the x86_64 `test` job (the T7 digest 0x313D070725260EE3 on
    x86_64 is the one target the host runs do not cover), the `wasm-test` job (its release
    line now has `--test compare`) and the `fuzz` job (compose runs C1 to C5).
    Read each job log through `gh api repos/<owner>/<repo>/actions/jobs/<id>/logs` before
    claiming it ran, and confirm `COMPARE digest = 0x313D070725260EE3` appears in the x86_64 log.
[ ] The build cost session is already synced (HANDOFF-108, tokens_total re-summed); re-sum
    the verify session's tokens_total from its transcript (it is null with
    "orchestrator re-sums from transcript").
[ ] Deployment steps: none (a library; nothing is published by this spec; SPEC-039 releases).
[ ] Rollback plan: revert the merge commit. `compare` is additive and no existing output bit
    moved, so nothing else depends on it.
[ ] CHANGELOG: Unreleased, Added, `compare` (already on the branch).

After merge, help me answer the reflection questions in the spec's ## Reflection block
(projects/PROJ-002-fast-and-flexible/specs/SPEC-038-compare.md), including Q4
(where the worst defect was caught: no defect was found in verify; the build reported no
surprise, every count and the digest came out as designed on the first run) and Q5
(before/after for users).

Then:
- Format the answers as the ## Reflection block in the spec.
- Append a ship cost session entry to `cost.sessions` (cycle: ship).
- Compute `cost.totals` from the sessions (sum tokens_total and estimated_usd skipping
  nulls; session_count = number of sessions).
- Mark ship `[x]` in the timeline with the merge date and total cost.
- Run: just advance-cycle SPEC-038 ship
- Run: just archive-spec SPEC-038
- If a template, constraint or decision update came up but is not made now, record it in
  /guidance/signals.yaml. Candidate: the spec's API section says `CompareError` implements
  `std::error::Error` under the `std` feature; the code (like every error in src/error.rs)
  implements `core::error::Error` unconditionally. A spec that adds an error type could name
  the crate's actual pattern.
- Optional follow-ups for a later spec, not this one: (1) in fuzz/fuzz_targets/compose.rs,
  C3 is skipped when the union of the two domains is a Domain error; it could run on each
  cube on its own regardless; (2) the `figures.clone()` there is unneeded.
- Update STAGE-008's backlog (projects/PROJ-002-fast-and-flexible/stages/
  STAGE-008-compare-canonical-bytes-and-release.md): mark SPEC-038 shipped (its line
  still says "(design)").

Next in STAGE-008's backlog: SPEC-039 (the v0.2 release, including the 24-hour run of every
fuzz target; compose now also runs compare's C1 to C5).
```
