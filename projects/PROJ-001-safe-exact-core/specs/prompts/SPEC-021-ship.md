Cycle: ship. Verify round 1 (HANDOFF-060) APPROVED SPEC-021 at commit a85d9d3 (the merge of PR https://github.com/jysf/lut-rs/pull/108; head `12a5cbe`, last code commit `aeb3058`). PR 108 is already merged, so there is nothing to merge for the code. SPEC-021 adds:
- the `floor_up:<codes>` and `floor_out:<n>` faults in `examples/oracle_image.rs` (self-test only);
- eight `oracle/per_image.sh --selftest` cases: `perimage_floor_control`, `perimage_floor_high_inside`/`_outside`, `perimage_floor_low_inside`/`_outside`, `perimage_differs_none`, `perimage_differs_at_threshold` and `perimage_differs_above_threshold`, which pin `FLOOR_HIGH` and `FLOOR_LOW` to 0.0005 and `DIFFERS_MIN_OUTSIDE` (with its `-gt`) exactly;
- a crafted negative-shaper file written by `oracle/per_sample.sh --selftest`, its checksum and its `out.f32`/`slack.f32` checksums under both interpolations pinned in `persample_run_golden`;
- the "Harness pins (SPEC-021)" note in `oracle/FINDINGS.md`.
No change under `src/`, `tests/corpus/`, `fuzz/`, `decisions/` or `docs/brief/`; no CI job renamed.

Every check at `12a5cbe` was green when verify finished: CI 48491364901, oracle 48491364837 (and the dispatched oracle run 48489907807 on `aeb3058`).

**What the verifier found:**
- **Test-before-implementation.** `6306d6d` built on its own: each of the six cases and the crafted golden lines are red against the stubs for their own reason; the two controls pass. The tests edited afterwards loosen nothing.
- **Mutants.** Every "Nearest wrong behaviour" item (1 to 7) is red, plus four fault mutants. Assertion mutants were paired with the faults they guard: the `min_d`/`max_d`, `outside=` and crafted `check_run` assertions each kill a pair that survives without them. Accepted residue: the constants moved by 0.0004 (inside the spec's 0.001), the fault parser's malformed-input paths (no case passes a malformed string; the shipped parser was measured correct), the `u16 max = 0` guard, and H1 (`SKIP_AT`).
- **Independent checks.** The crafted file, written by the verifier's own Python, has the pinned checksum; an independent slack (its own ULP neighbour function, checked against `next_up`/`next_down`) is byte-identical to `oracle_samples`'s under both interpolations. On the scaled-only table the "drop a 1 ULP step" mutants change 0 slack components; on the offset table 7/5 (trilinear) and 3/8 (tetrahedral), so the builder's offset was needed. The verifier's own constant (`0.0000213`) gives ffmpeg code 1 under both interpolations and `x - b = frac + d` to 1e-6.
- **CI.** All eight oracle jobs print the same `min_d`/`max_d`/`outside` values and pass `persample_run_golden`; the real corpus's `PERIMAGE` lines equal SPEC-020's.

**DEC-009 and FINDINGS: no wording change needed.** DEC-009 does not state `DIFFERS_MIN_OUTSIDE` or the self-test faults, and its bounds are unchanged; the FINDINGS note matches every measurement. Edit a decision or the brief only with the user's approval; none is proposed here.

**Cost.** The orchestrator re-sums the build and verify transcripts in the consolidate PR and syncs them into `cost.sessions`. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Append the "## Reflection" block to the spec. Draft it from HANDOFF-059's and HANDOFF-060's handbacks. Question 5 takes two lines: a plain one, then a `Technical:` one.
  - **Plain line:** before, two of the ffmpeg check's limits and one branch of the OpenColorIO check's allowance had no test that would notice them being changed; now each has a test on both sides that fails if it moves.
  - **`Technical:` line:** `FLOOR_HIGH` 1.05 and `FLOOR_LOW` -0.05 pinned to 0.0005 by a constant table (`c = 1.678e-5`, ffmpeg code 1, `x - b = 0.0997 + d`, identical on `ubuntu-24.04`, the container, `ubuntu-24.04-arm` and `macos-15`); `DIFFERS_MIN_OUTSIDE` 1000 and its `-gt` pinned exactly with `floor_out:1000`/`1001`; a crafted shaped file (shaper over [-1, 1], table 1000 plus 1000 times a quadratic) pins the slack's negative branch and each ±1 and ±2 ULP step; no library change, digests unchanged.
  - **Worst defect caught:** `build`. The spec's "×1000 table" could not make the 1 ULP step mutants red; the builder found it by running them and added the offset.
- Run `just advance-cycle SPEC-021 ship --verdict approved` and `just archive-spec SPEC-021`. `verify_rounds` should record one round: approved.
- Record lessons in `guidance/signals.yaml`. Candidate: `equivalence-needs-two-faults` (another instance): the scaled-only crafted table made the dropped 1 ULP steps look equivalent, and each assertion-removal mutant is invisible until paired with the fault it guards.
- Update STAGE-004's backlog to mark SPEC-021 shipped.
