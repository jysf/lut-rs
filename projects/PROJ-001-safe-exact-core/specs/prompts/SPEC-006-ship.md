Cycle: ship. PR https://github.com/jysf/lut-rs/pull/33 for SPEC-006 (Native oracle mode) was APPROVED by verify round 3 (HANDOFF-021) at head f1b671d; merge PR 33 at that commit. Verify round 1 (HANDOFF-019) returned a PUNCH LIST of six items (unshown red rules), fixed in ea9d7cb. Round 2 (HANDOFF-020) returned a PUNCH LIST of two items: `provision` repairing a failing venv was not shown red (N08, N09), and the self-test stop hook could end a real run early with exit 0. Both were fixed in 3c26fca, which also merged the duplicate `native-oracle-dec` question. Round 3 re-ran every round-2 survivor (all now red for the stated reason) and 13 new mutants and pairs. The only survivors were equivalent (N12, N16), test-code-only (H02 and its pair with F01; the shipped `nested()` is exact) or contrived (H08). All checks on PR 33 are green at f1b671d: oracle `native` on `ubuntu-24.04` and `macos-15` (14 of 14 native cases, no SKIP), `container`, and every CI gate.

Before shipping, settle the build cost entries. The first build turn recorded 35,418,350 tokens (transcript, a floor) in HANDOFF-016's front matter. The two rework turns recorded 6,476,429 and 4,210,332 (both floors), which are in the builder's rework sections of HANDOFF-016, not in the front matter. Record each rework turn as its own session; do not re-sum them in the verify cycle. Verify rounds: HANDOFF-019 (11,530,113), HANDOFF-020 (6,449,733) and HANDOFF-021 (its `handback.tokens_total`), all floors.

Ship steps for this cycle (coordinator, main loop):
- Merge PR 33 at f1b671d.
- Append the "## Reflection" block to the spec. Draft it from the build handback (HANDOFF-016, with both rework sections) and the three verify rounds (HANDOFF-019, HANDOFF-020, HANDOFF-021).
- Record the verify sessions with `just handback-sync SPEC-006`. Then add a `cycle: ship` cost session (numerics null, main-loop, not separately metered) and set cost.totals to the sum of the metered sessions. Stamp `task.complexity_actual`.
- `just cost-audit` must pass; `just advance-cycle SPEC-006 ship --verdict approved`; `just archive-spec SPEC-006`.
- Record template and process lessons in guidance/signals.yaml. Candidates:
  - A builder's claim that a red case "needs the network" should be probed with a copy of a provisioned cache. Round 2 showed the kept wheel installs offline.
  - A test-only hook that stops a script early should exit with a code no real run produces, and the hook should be shown red when a caller sets it.
  - `gh run view --log` can drop whole step logs. Read `gh api repos/<owner>/<repo>/actions/jobs/<id>/logs` before claiming that a step ran or was not skipped.
  - A harness mutant (such as `nested()` accepting any non-zero exit) shows nothing alone. Pair it with a real-code fault that only that harness reaches.
- Update STAGE-001's backlog to mark SPEC-006 shipped.
- Non-blocking follow-ups from verify (a later spec or STAGE-002):
  - `nested()` in `oracle/selftest.sh` accepts exit 77 for a passing case without checking the hook's message. Red cases require exactly 1, so a real failure that exits 77 is caught (H05). Grepping "stopped after pins_match" in the passing cases would harden it.
  - `tests/corpus/regen_tier2.sh` keys its host leniency to `ORACLE_HOST`, so the default (native) developer run on macOS needs `CORPUS_ASSUME_HOST=1` for three files.
  - Linux aarch64 native mode has pinned wheel hashes but has never run anywhere.
  - N07 (round 2: `-f` instead of `-x` for the venv python) ends with the same exit code; no action.
- Open questions for the architect stay in guidance/questions.yaml: `native-oracle-dec` (whether the container job stays a required check). DEC-013 stays `proposed` until the architect accepts it.

SPEC-006 is the last spec in STAGE-001's backlog (SPEC-001 to SPEC-005 have shipped). After archiving it, run the Stage Ship prompt (Prompt 1d in `FIRST_SESSION_PROMPTS.md`) for STAGE-001 (Foundations):
- Set the stage `status: shipped` and fill its "Stage ship" section: what the stage delivered against its value contribution, the cost totals across SPEC-001 to SPEC-006, and the verify-round counts per spec.
- Carry the open follow-ups above, and any earlier ones still open (for example SPEC-005's `HOST_DIFFERS` pin, the sidecar checksum's container-mode red case and `observe_ocio.sh --update`'s OCIO guard), into the next stage's backlog or the project brief.
- Resolve or explicitly defer `native-oracle-dec` and DEC-013's status.
- Write the stage-close brag here, not per spec (lut-rs quality bar: delivered value, one sentence of impact; show the user the draft first).
