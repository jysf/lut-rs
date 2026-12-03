Cycle: ship. PR https://github.com/jysf/lut-rs/pull/30 for SPEC-005 (Test corpus) is the rework of PR 29 (merged at fea208f). It was APPROVED by verify round 2 (HANDOFF-018) at head 241a252; merge PR 30 at that commit. Verify round 1 (HANDOFF-017) returned a PUNCH LIST of eleven items; items 1 to 9 and 11 were fixed in 241a252 and item 10 was deferred by the architect. Round 2 re-ran every round-1 survivor (all now red for the stated reason) and 23 new mutants, on host tools and in a simulated container mode (host tools behind a wrapper `oracle/run.sh`, `ORACLE_HOST` unset). All checks on PR 30 are green at 241a252, including the oracle container job (`regen_tier2.sh --check` 5 of 5 `ok`, the reworked `--selftest` 18 of 18 `ok`).

Before shipping, settle the build cost entries: the first build turn recorded 39,852,271 tokens (transcript, a small floor) and the rework turn 9,475,626 (a floor, in the builder's rework report in HANDOFF-015, not in the handoff front matter). Record the rework as its own session; do not re-sum it in the verify cycle.

Ship steps for this cycle (coordinator, main loop):
- Merge PR 30 at 241a252.
- Append the "## Reflection" block to the spec, drafted from the build handback (HANDOFF-015, with its rework section) and both verify rounds (HANDOFF-017, HANDOFF-018).
- Record the verify sessions with `just handback-sync SPEC-005`, then add a `cycle: ship` cost session (numerics null, main-loop, not separately metered); cost.totals = sum of metered sessions.
- `just cost-audit` must pass; `just advance-cycle SPEC-005 ship --verdict approved`; `just archive-spec SPEC-005`.
- Record template and process lessons in guidance/signals.yaml (for example: a self-test that runs on a host where some outputs really differ cannot show the strict path red for those files, because the case is red with or without the damage; a host-tools wrapper with `ORACLE_HOST` unset gives a cheap container-mode run for mutation testing; pinning a list with a literal in the same test file closes removal mutants but not a consistent edit of list and pin). Update STAGE-001's backlog (mark SPEC-005 shipped).
- Non-blocking follow-ups from verify round 2 (a later spec or STAGE-002):
  - `HOST_DIFFERS` is not pinned: adding the host-stable `resolve_1d_srgb_to_g22_17` survives `--selftest` and host `--check` (the self-test shows only `iridas_srgb_to_g22_17` strict in host mode). CI stays strict and the sidecar checksum stays strict, so the effect is host-only. Loop the host-mode red case over both host-stable files, or pin the list to the three names.
  - The sidecar checksum check has no container-mode red case: making it host-only survives `--selftest`. `cargo test` (`notice_matches_files`) still catches a stale sidecar on every platform.
  - Item 10 (pin expected outcomes to the brief's cells and DEC-005): R4b still survives, as expected.
  - `observe_ocio.sh --update` has no OCIO version guard in host mode (from round 1).
  - Public-friendly text outside PR 30: `HANDOFF-014` line 77 (on main since 27b74c2) holds an absolute scratchpad path with the local account name. Replace it with a relative description.
- Open questions for the architect stay in guidance/questions.yaml.
