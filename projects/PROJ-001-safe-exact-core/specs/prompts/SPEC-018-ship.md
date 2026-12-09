Cycle: ship. Verify round 2 (HANDOFF-054) APPROVED PR https://github.com/jysf/lut-rs/pull/90 for SPEC-018 at head da422c5. SPEC-018 adds tetrahedral interpolation:
- `Interp::Tetrahedral`, `eval::tetrahedral`, and the arm in `Lut3d::eval` (via the shared `eval_with`);
- `tests/eval_tetra.rs`, with the digest `0x8062_2DE1_C8E1_2D0A`;
- the "3D, tetrahedral (SPEC-018)" section of `docs/api-contract.md`;
- the fuzz interpolation bit;
- `oracle/per_sample.sh --interp tetrahedral`, the header-reader fix, and the "Per-sample agreement, tetrahedral (SPEC-018)" section of `oracle/FINDINGS.md`.

Merge PR 90 at that commit once every check is green. When verify finished, these checks at `da422c5` were still pending:
- `gate fuzz`;
- `gates self-test`;
- `oracle container self-test`;
- `oracle native self-test (macos-15)`.

The fuzz job at `cb02972` was cancelled by the push, not failed.

**What the verifier found:**
- **Round 1: punch list, 3 wording items.** The rustdoc of `Lut3d::eval`, the doc comment of `eval::tetrahedral` and two test comments stated tie and neutral-axis exactness without the sign-of-zero exception. `da422c5` fixed all three, changing docs and comments only. Round 2 confirmed that nothing else under `src/` or `tests/` changed.
- **Mutants.** The verifier wrote 56 of its own; 55 were killed and 1 survived. The survivor swaps the first two summands, which is commutative and so equivalent by construction.
  - A strict comparison at a tie is killed only by the bit-exact reference, the digest and `tetra_zero_sign_pinned`, because only the sign of a zero moves.
  - **Fuzz bit:** each interpolation's fault goes red with the real bit and green when the bit is fixed to the other mode.
  - **Oracle hooks:** each is paired with its real fault.
- **Real faults in `src/`, end to end.**

  | Fault | Result |
  |---|---|
  | CLF's literal strict tests | 42/50 pass |
  | Tetrahedral returns trilinear | 41/50 pass |
  | Difference expansion, both term orders | `number_1e37` fails, e = 1 |
  | `Cube::eval` drops `interp` for shaped files | caught by the example's assertion |
  | Right-to-left sum, precedence, fused multiply-add | not caught, as expected; the digest pins them |

- **Independent reference.** The verifier's own implementation (a stable-sort formulation) is bit-identical to the library on 2.88M inputs. Exhaustive N = 2 and 4.2M random ties show zero differences in value; every difference is the sign of a zero.
  - Identity is exact wherever N − 1 is a power of two.
  - On larger samples the "other sizes" identity maximum reaches 1.79e-7 against the pinned 1.19e-7, and affine reaches 2.44e-7 against the pinned 2.26e-7. The contract calls these sample maxima, so it stays correct.
  - Trilinear output is byte-identical to `main`.
- **Per file.** Six files were re-measured from the raw `.f32` files, and every figure matches the ORACLE lines and FINDINGS.
- **CI PERSAMPLE lines** (oracle run 48224457321, at `cb02972`; `src` is identical at `da422c5`). All are `files=50 pass=50` on both interpolations.

  | Runner | trilinear (worst, slack_used) | tetrahedral (worst, slack_used) |
  |---|---|---|
  | container | 8.55112e-05, 71 | 1.26958e-4, 54 |
  | ubuntu-24.04 | 8.55112e-05, 71 | 1.26958e-4, 54 |
  | macos-15 | 8.55112e-05, 70 | 1.26898e-4, 51 |
  | ubuntu-24.04-arm | 8.52942e-05, 70 | 1.26898e-4, 51 |

  The trilinear lines equal SPEC-017's.

**DEC-006, DEC-009 and the brief: no wording needs changing.**
- DEC-006 line 44 matches the spec's approved edit character for character, and matches the code and the contract on the form, the case table and the sign-of-zero exception.
- No measured figure contradicts DEC-009 or the brief. Brief line 443, "tetrahedral is exact on the neutral axis", holds as values, since `-0.0 == +0.0`.
- Do not edit any decision or the brief at ship.

**Optional, for the user only** (a contract note, not a decision edit): `docs/api-contract.md` could add that a larger sample reaches 1.79e-7 for the identity at other sizes and 2.44e-7 for the affine tables. The current text already says "maxima on that sample, not proofs".

**Cost.** The orchestrator re-sums the build and verify transcripts in the consolidate PR and syncs them into `cost.sessions`. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Merge PR 90 at da422c5 once every check is green.
- Append the "## Reflection" block to the spec. Draft it from HANDOFF-053's and HANDOFF-054's handbacks. Include:
  - **What a user can now do:** evaluate a 3D LUT or cube with `Interp::Tetrahedral`. On all 50 accepted corpus files it agrees with OpenColorIO 2.6.0 tetrahedral within DEC-009's per-sample rule: every file without a shaper is within 1.79e-7, and the shaper file needs its slack on 3.3 to 3.5% of components. Ties and the neutral axis are exact except the sign of a zero.
  - **Worst defect caught:** `build`. The sign-of-zero STOP showed that the design's "bit for bit" claim was false on `-0.0` tables. Verify round 1 then found the stale claim still in the rustdoc.
- Run `just advance-cycle SPEC-018 ship --verdict approved` and `just archive-spec SPEC-018`. `verify_rounds` should record two rounds: punch-list, then approved.
- Record lessons in `guidance/signals.yaml`. Candidates:
  - `commutative-mutant-not-a-kill`: it applies to end-to-end faults again. Right-to-left sums, precedence and fused multiply-add all pass the OCIO oracle.
  - `equivalence-needs-two-faults`: precedence alone is not bit-equivalent (the sign of a zero), so no equivalence claim was needed.
  - New candidate: when the user changes a claim's wording, grep for the old wording in rustdoc and test comments too, not only the contract and the decision.
  - Pre-existing observation: the shaper slack, worked out through the same faulty table, absorbed a gross fault (CLF literal, e = 17.6) on `resolve_shaper_3d_17`. It was still caught on 8 other files.
- Update STAGE-003's backlog to mark SPEC-018 shipped.
