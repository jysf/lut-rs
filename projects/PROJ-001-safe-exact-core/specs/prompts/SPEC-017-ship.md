Cycle: ship. Verify round 1 (HANDOFF-052) APPROVED PR https://github.com/jysf/lut-rs/pull/85 for SPEC-017 at head 56f9d1a. SPEC-017 adds the OCIO per-sample oracle:
- `examples/oracle_samples.rs`;
- `oracle/per_sample.sh` and its `--selftest`;
- `oracle.py compare --max-rel --slack`, and the fixed header reader;
- the "Per-sample agreement (SPEC-017)" section of `oracle/FINDINGS.md`.

Merge PR 85 at that commit once `gate fuzz` is green. It was the one check still pending when verify finished; every other check, and all four oracle jobs, were green.

**What the verifier found:**
- **Mutants.** The verifier wrote 79 mutants of its own (single and two-fault), plus 2 against a crafted file. They cover:
  - every "Nearest wrong behaviour" item;
  - each comparison in `compare`'s new path (`<=`, the floor and its side, the 0/1/4 ULP and `ulp(a)` forms, the non-finite rules);
  - the class counts and order, the seed and the FNV hash, the 50-file constant and the manifest filters;
  - each slack step, axis, sign and stage, and the `base == Cube::eval` assertion;
  - the driver's `--slack` gating, both halves of the header-reader fix, and the fault hooks.
- **Kills and survivors.** 66 were killed, and 12 survived; all 12 are accepted residue (one was a no-op edit). The two sign mutants of the ULP step (`ex_step_sign`, `ex_step_neg_rebuild`) are unreachable on the corpus, because no shaper output is negative. On a crafted negative-shaper file the shipped slack matches an independent one bit for bit, and either mutant inflates it to 1000. A pinned checksum for such a file is a follow-up.
- **Real faults in `src/`.** Six turned `oracle/per_sample.sh` red on real files:
  - the top cell off by one;
  - NaN mapped to the domain's top;
  - no clamp above 1;
  - the lerp weights swapped;
  - the textbook lerp, caught on `number_1e37` alone;
  - the shaper skipped, caught by the example's assertion.

  Green-before-red is not caught. That is expected: the change is rounding only, and SPEC-016's digests pin the order.
- **Re-measurement.** The verifier used its own slack (`next_up`/`next_down` over the public `Lut1d`/`Lut3d::eval`) and its own e/p99/exact script, on 8 files. Every figure equals the CI lines, and the FINDINGS table equals the container job at `56f9d1a` row for row.
- **CI PERSAMPLE lines** (oracle run 48180456763):
  - container `worst=8.55112e-05 slack_used=71`;
  - ubuntu-24.04 the same;
  - macos-15 `slack_used=70`;
  - ubuntu-24.04-arm `worst=8.52942e-05 slack_used=70`.

  All are `files=50 pass=50`, with the same bound everywhere.

**For the user (not for ship to decide), the tolerance wording.** DEC-009 line 44's OCIO clause, and the brief (`docs/brief/lut-rs-technical-brief.md`) lines 435 and 492, are edited at ship, and only with the user's approval. Use HANDOFF-051's proposed wording with HANDOFF-052's corrections:
- **DEC-009 line 44.** Replace the slack sentence with:

  > For a file with a 1D shaper, a component also passes if `|a - o| <= s + 2 ulp(o)`, where `s` is the largest change in lut-rs's 3D-table output when the shaper's output is moved by 1 or 2 ULP up or down on one axis at a time; it allows for the two implementations' shaper outputs differing in the last bits, which a steep 3D table magnifies.

  Also write "against OpenColorIO 2.6.0" after "checked per sample", and "(4.2e-7 on `ubuntu-24.04-arm`)" for "(4.2e-7 on one runner)".
- **Brief lines 435 and 492:** as HANDOFF-051 proposes.
- **Brief line 488** (LUT-002, Resolve dialect and shaper). The spec missed it, and it also says `≤ 1×10⁻⁵`. Change `OCIO per-sample agreement ≤ 1×10⁻⁵` to:

  > OCIO per-sample agreement ≤ 1×10⁻⁶ relative above magnitude 1 (absolute below), with the 2 ULP shaper slack (DEC-009); measured on the 4 accepted shaped files

  This one also needs the user's approval.

If the user does not approve, leave DEC-009 and the brief unchanged and say so in the reflection.

**Optional, for the user:** the PERSAMPLE summary's `worst` (8.55e-5) is the shaper file's raw e, above the 1e-6 bound on a passing run. FINDINGS explains why that file passes, but a sentence or a separate field would stop the line being misread.

**Cost.** The orchestrator re-sums the build and verify transcripts in the consolidate PR and syncs them into `cost.sessions`. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Merge PR 85 at 56f9d1a once `gate fuzz` is green.
- With the user's approval only, make the DEC-009 and brief edits above, in their own commit.
- Append the "## Reflection" block to the spec. Draft it from HANDOFF-051's and HANDOFF-052's handbacks. Include:
  - **What a user can now do:** check `Cube::eval` against OpenColorIO 2.6.0 sample by sample on all 50 accepted corpus files. Every file without a shaper is within 2.4e-7 (4.2e-7 on arm); the steep Resolve shaper file passes only with the 2 ULP shaper slack (4.6% of its components).
  - **Worst defect caught:** `build`. About a third of the builder's first mutant survivors were seed, class and fault-arithmetic changes that agreement with OCIO cannot see, and the checksum cases fixed them.
- Run `just advance-cycle SPEC-017 ship --verdict approved` and `just archive-spec SPEC-017`. `verify_rounds` should record one round, approved.
- Record lessons in `guidance/signals.yaml`. Candidates:
  - `commutative-mutant-not-a-kill`: it also applies to end-to-end faults. Green before red passes the OCIO oracle, because only the rounding moves.
  - `equivalence-needs-two-faults`: applied to `ex_assert_removed` and `drv_slack_always`; both claims held.
  - A spec's "brief lines to edit" fact should come from a grep for the figure, not a reading (fact 11 named two lines; there are three).
- Update STAGE-003's backlog to mark SPEC-017 shipped. Add the follow-up: a crafted negative-shaper file pinned in `persample_run_golden`.
