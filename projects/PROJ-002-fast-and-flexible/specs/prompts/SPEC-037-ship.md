# SPEC-037 ship prompt

Verify approved `feat/spec-037-canonical-bytes` at `44b4fea` (round 1, 2026-12-27). Based on
Prompt 5 (SHIP) in `FIRST_SESSION_PROMPTS.md`.

```
Cycle: ship. PR for SPEC-037 (`Cube::canonical_bytes` and its DEC) is approved at 44b4fea.

Before starting, mark ship `[~]` in
  projects/PROJ-002-fast-and-flexible/specs/SPEC-037-canonical-bytes-timeline.md

Pre-ship checklist:
[ ] PR open from feat/spec-037-canonical-bytes, titled
    `build(SPEC-037): Cube::canonical_bytes and its DEC`, body from
    `just pr-body SPEC-037 build`.
[ ] CI passing, including the x86_64 `test` job (the T5 digest 0xD956A0C26BDDB988 on
    x86_64 is the one target the host runs do not cover), the `wasm-test` job (its release
    line now has `--test canonical`) and the `fuzz` job (parse_write_parse runs K1 to K4).
    Read each job log through `gh api repos/<owner>/<repo>/actions/jobs/<id>/logs` before
    claiming it ran, and confirm `T5 digest = 0xD956A0C26BDDB988` appears in the x86_64 log.
[ ] The build cost session is already synced (HANDOFF-107, tokens_total re-summed); re-sum
    the verify session's tokens_total from its transcript.
[ ] Deployment steps: none (a library; nothing is published by this spec; SPEC-039 releases).
[ ] Rollback plan: revert the merge commit. No release carries the format yet, so no stored
    hash depends on it.
[ ] CHANGELOG: Unreleased, Added, `canonical_bytes` (already on the branch).

After merge, help me answer the reflection questions in the spec's ## Reflection block
(projects/PROJ-002-fast-and-flexible/specs/SPEC-037-canonical-bytes.md), including Q4
(where the worst defect was caught: no defect was found in verify; the build's only
surprises were `ci/package-files.txt`, missing from the spec's Outputs, and how the wasm run
gets the corpus) and Q5 (before/after for users).

Then:
- Format the answers as the ## Reflection block in the spec.
- Append a ship cost session entry to `cost.sessions` (cycle: ship).
- Compute `cost.totals` from the sessions (sum tokens_total and estimated_usd skipping
  nulls; session_count = number of sessions).
- Mark ship `[x]` in the timeline with the merge date and total cost.
- Run: just advance-cycle SPEC-037 ship
- Run: just archive-spec SPEC-037
- If a template, constraint or decision update came up but is not made now, record it in
  /guidance/signals.yaml. Candidates: (1) a spec that adds a `src/` file lists
  `ci/package-files.txt` in its Outputs (the build's reflection Q2); (2) a spec whose tests
  read the corpus and must run under wasmtime says they embed it with `include_bytes!`.
- Optional follow-up for a later spec, not this one: destructure `Cube` exhaustively in
  `src/canonical.rs`, so a new `Cube` field fails to compile there until someone decides
  whether it is content (DEC-016's change policy names that case).
- Update STAGE-008's backlog (projects/PROJ-002-fast-and-flexible/stages/
  STAGE-008-compare-canonical-bytes-and-release.md): mark SPEC-037 shipped.

Next in STAGE-008's backlog: SPEC-038 (`compare`).
```
