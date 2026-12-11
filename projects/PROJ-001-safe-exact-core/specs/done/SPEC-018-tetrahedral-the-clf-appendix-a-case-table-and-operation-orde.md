---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-018
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-003
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-006, DEC-009, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, numeric-contract-operations, oracles-shown-red, public-friendly-content, provenance-and-clean-room]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-015, SPEC-016, SPEC-017, SPEC-019, SPEC-020]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-016, SPEC-017]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-003's <capability>". Optional; null is acceptable.
value_link: "the second interpolation mode, tetrahedral, with bit-exact ties and neutral axis and per-sample OCIO agreement, completing STAGE-003's 3D evaluation"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 55000000
  sessions:
    - cycle: build
      handoff: HANDOFF-053
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 39146000
      estimated_usd: 7.57
      duration_minutes: null
      recorded_at: 2026-12-08
      notes: "Re-summed by the orchestrator after the merge from the full build transcript (subagent file agent-ab5680b2757f756bc, 148 messages, each message.id once with its largest output_tokens): 39,146,000. It covers both build sessions (stopped at the sign-of-zero STOP line, resumed after the user chose option A) and the round-2 wording fix at da422c5. The builder reported a floor of 30,794,635. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-ab5680b2757f756bc (each message.id once): input 304, output 151,904, cache write 5m 894,320 / 1h 0, cache read 38,099,472."
    - cycle: verify
      handoff: HANDOFF-054
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 27755996
      estimated_usd: 10.08
      duration_minutes: 120
      recorded_at: 2026-12-08
      notes: "Re-summed by the orchestrator after the merge from the full verify transcript (subagent file agent-a61eb5307f24fca4c, 131 messages, each message.id once with its largest output_tokens): 27,755,996, both rounds. The verifier reported a floor of 26,839,592. Round 1: punch list of 3 wording items (rustdoc and test comments missing the sign-of-zero exception) at cb02972. Round 2: APPROVED at da422c5. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a61eb5307f24fca4c (each message.id once): input 266, output 92,307, cache write 5m 561,965 / 1h 0, cache read 27,101,458."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-09
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 66901996
    estimated_usd: 17.65
    session_count: 3
shipped_at: 2026-12-09
---

# SPEC-018: Tetrahedral: the CLF Appendix A case table and operation order, one tie rule shown to give the same result on every tie, neutral-axis and affine exactness, OCIO per-sample agreement through the harness

## Context

Part of STAGE-003 (Evaluation) in PROJ-001. Tetrahedral is the second `Interp` mode. It reuses SPEC-015's `map` and `cell` steps and SPEC-016's corner fetch, and it is checked against OpenColorIO through SPEC-017's per-sample harness.

## Goal

`Interp::Tetrahedral` evaluates a 3D table with the six tetrahedra of ACES CLF Appendix A, using the weighted-sum form and the tie rule the user chose on 2026-12-08:
- a tie gives the same result whichever adjacent tetrahedron is picked, bit for bit except the sign of a zero result;
- the neutral axis equals DEC-006's linear step between the two diagonal corners, bit for bit except the sign of a zero result;
- the identity and affine bounds are measured and stated;
- the output is bit-identical on x86_64, aarch64 and wasm32;
- the result agrees with OCIO 2.6.0 tetrahedral within DEC-009's per-sample rule on every accepted corpus file.

## User decisions (2026-12-08)

1. **The weighted-sum form, with DEC-006 amended.** Let `a >= b >= c` be the three cell fractions in the chosen order, and `c000`, `c1`, `c2`, `c111` the corners along that path (`c1` steps the first axis, `c2` the first two axes). Each output channel is `(((1 - a) * c000) + ((a - b) * c1)) + ((b - c) * c2)) + (c * c111)`. The four weights are formed first, as `1 - a`, `a - b`, `b - c` and `c`. The products are summed left to right, never fused and never reordered.
   - CLF Appendix A writes each case as a matrix product, `Δtᵀ · Tᵢ · V`. That fixes the tetrahedra but not a floating-point form.
   - The difference expansion `c000 + Δ·(c1 - c000) + …` was rejected; facts 4 and 5 say why.
   - DEC-006's tetrahedral line is amended in this design PR, with the user's approval (see "Decision edit").
2. **Non-strict comparisons, with red, then green, then blue, taking precedence at a tie.**
   - CLF lists all six tests as strict (`>`), in the order t1 to t5, and then "else" t6.
   - Read literally, any tie therefore falls to t6. t6 is green, then red, then blue, which lies outside the point's tetrahedron for, for example, `fr = fb > fg`.
   - The case table here is the same six tetrahedra, chosen as follows:
     ```
     if fr >= fg {
         if fg >= fb      { (r, g, b) }   // CLF t5
         else if fr >= fb { (r, b, g) }   // CLF t4
         else             { (b, r, g) }   // CLF t1
     } else if fr >= fb   { (g, r, b) }   // CLF t6
     else if fg >= fb     { (g, b, r) }   // CLF t3
     else                 { (b, g, r) }   // CLF t2
     ```

3. **The sign of a zero (2026-12-08, after the build's STOP).** On tables with `-0.0` entries, a tie pair, or the neutral axis against `lerp`, can differ in the sign of a zero result, and in nothing else. The builder's exhaustive check (N = 2, every corner in {-0, +0, -1, +1}, f in {0, 0.25, 0.5, 1}; 262,144 cases) found 18,432 such differences and none in value. The user kept the branch-free form and the claims read "bit for bit except the sign of a zero result". The tie and neutral-axis tests compare with zeros normalised, and a separate test pins which sign the rule gives on the builder's examples.

## Verified at design time (AGENTS.md section 15 probe)

Each fact was checked on `main` at `d79a228`, on macOS arm64 with the native oracle (OCIO 2.6.0). The probe crate is not committed. It reimplements `map`, `cell` and the corner fetch from the public API. Its points are SPEC-017's `oracle_samples points` sets (512 per file), which are dense in ties: every `node`, `centre` and `corner` point has equal fractions on at least two axes. STOP if any fact has moved or differs.

1. **CLF Appendix A** (`docs.acescentral.com/clf/specification`, 10 Sep 2025, "Distributed under CC BY 4.0", provenance row P-04):
   - The corners are `V` in the order 000, 010, 100, 110, 001, 011, 101, 111 (red, green, blue), and `Δt = [1 Δb Δr Δg]`.
   - The six tests are strict, and anything else goes to t6.
   - There is no tie rule and no precision remark beyond "all processing shall be performed using 32-bit floating-point values".
   - The page's text has two slips: every case bullet says "use the first tetrahedron", and the closing display is introduced as "Trilinear interpolation shall be done according to".
2. **The weighted-sum form agrees with OCIO tetrahedral.** On the 44 accepted files that OCIO evaluates with tetrahedral (fact 7 covers the other 6), with `e = |a - o| / max(1, |o|)`:
   - Each of the 43 files without a shaper is within 1.79e-7. The worst is `tier1/out_of_range` (1.79e-7); the rest are 1.19e-7 or lower.
   - On average 97.6% of components are bit-identical to OCIO.
   - `tier2/resolve_shaper_3d_17`: max e is 1.27e-4 raw, p99 4.93e-6. With SPEC-017's slack recomputed for tetrahedral (the shaper's output moved by ±1 and ±2 ULP on one axis at a time, through the tetrahedral table), it passes, using the slack on 51 of 1,536 components (3.3%).
   - Two other weighted orders, summed right to left and summed in pairs, have worst 1.19e-7 but fewer exact components (95.6% and 95.9%). Left to right is chosen because it matches OCIO most often.
3. **CLF's literal ties are wrong.** The same weighted form with CLF's strict tests (ties to t6) fails 9 of the 44 files. The largest errors are e = 17.6 on `resolve_shaper_3d_17`, 4.0 on `out_of_range`, 1.0 on `number_1e37` and `number_negative_zero`, 0.86 on `number_leading_zeros`, and 0.056 on `iridas_acescg_to_srgb_17`.
4. **The difference expansion fails the OCIO bound.** Both difference forms (summed along the path, and in CLF's term order b, r, g) give e = 1 on `tier1/number_1e37`, which the weighted form passes at 1.19e-7 or below. Without the slack, every form also fails the shaper file.
5. **Ties and the neutral axis, with the weighted form:**
   - **Ties.** For every pair of equal fractions, and for both admissible orders, the two results are bit-identical: 600,000 ties per size at N = 2, 3, 5, 17, 33 and 65, on two non-separable tables (one with negative entries and `-0.0` entries). The zero weight makes the extra corner's term `±0`.
   - **Neutral axis.** For `r = g = b`, the output equals `(c000 * (1 - f)) + (c111 * f)`, DEC-006's `lerp`, bit for bit, on 200,000 inputs per size. With a neutral-preserving table, all three channels are equal.
6. **Identity and affine:**
   - The identity table gives back its input exactly (max error 0) on 300,000 random inputs at N = 2, 3, 5, 9, 17, 33, 65 and 129. At N = 8 and N = 14 the max is 1.19e-7. Trilinear's figures are 5.96e-8 and 1.79e-7.
   - On an affine table (a fixed non-dyadic 3×3 matrix plus an offset), the max error against the exact `f64` value is between 1.30e-7 and 1.78e-7 for N = 2 to 129. Trilinear's is between 1.65e-7 and 2.19e-7.
7. **Files OCIO cannot run as tetrahedral:**
   - **Five 1D-only files.** These are `identity_1d_2`, `identity_1d_17`, `input_range_1d`, `resolve_1d_srgb_to_g22_17` and `gyroflow_legal_to_full`. `ocio-eval` refuses tetrahedral for them, which is correct: `Cube::eval` ignores `interp` for `Body::D1`.
   - **`tier1/shaper_3d_reversed`.** It is refused wrongly. `read_cube_header` (`oracle/oracle.py`) keeps the last size keyword it sees, and that file has `LUT_3D_SIZE` before `LUT_1D_SIZE`, so it reports a 1D file. This is fixed here (see "The header reader"). The probe did not measure this file; STOP if it exceeds the bound.
8. **Where things live:**
   - `Interp` is `src/eval.rs` line 35 (`#[non_exhaustive]`, `Trilinear` only), and `eval::trilinear` follows `lerp` (line 84).
   - `Lut3d::eval` matches on `Interp` with no wildcard (`src/model/lut3d.rs` line 114). `Lut3d::corners` gives `corners[dr + 2*dg + 4*db]`.
   - `Cube::eval` passes `interp` to the 3D table and ignores it for `D1` (`src/model/cube.rs` line 103).
   - The `eval` fuzz target (`fuzz/fuzz_targets/eval.rs` line 138) calls only `Interp::Trilinear`.
   - `examples/oracle_samples.rs` hard-codes `Interp::Trilinear` in `run` and in the slack (lines 318 to 352).
   - `oracle/per_sample.sh` accepts only `--interp trilinear`.
   - The compile-fail doctest in `src/eval.rs` (lines 11 to 30) shows that a match outside the crate needs a wildcard.

## Decision edit (in this PR, approved by the user)

DEC-006's tetrahedral bullet becomes:

> - **Tetrahedral.** The six tetrahedra of ACES CLF Appendix A, picked by ordering the cell fractions with non-strict comparisons, red before green before blue at a tie. With `a >= b >= c` the fractions in that order and `c000`, `c1`, `c2`, `c111` the corners along that path, each channel is `(((1 - a) * c000) + ((a - b) * c1)) + ((b - c) * c2)) + (c * c111)`, evaluated left to right and never fused (decided 2026-12-08, SPEC-018). CLF writes each case as a matrix product, which fixes no floating-point form. Its strict comparisons would send a tie to its last case, outside the point's tetrahedron, so they are not followed literally. At a tie, both adjacent tetrahedra give the same result, and on the neutral axis the result is the linear step between `c000` and `c111`; both hold bit for bit except the sign of a zero result, because a zero weight times a negative corner is `-0.0` and `-0.0 + +0.0` is `+0.0` (decided 2026-12-08: the form stays branch-free).

The "Neutral" consequence line ("the tetrahedral case table and the node-bound values are filled in by their specs") stays as it is.

## Inputs

- **Files to read:**
  - `src/eval.rs`, `src/model/lut3d.rs` and `src/model/cube.rs`;
  - `tests/eval_3d.rs` (its independent reference, bound and digest style);
  - `fuzz/fuzz_targets/eval.rs`;
  - `examples/oracle_samples.rs`, `oracle/per_sample.sh`, `oracle/oracle.py` and `oracle/selftest.sh`;
  - `.github/workflows/oracle.yml`, `oracle/FINDINGS.md` and `docs/api-contract.md`;
  - DEC-006 (as amended here) and DEC-009.
- **External tools:** OCIO 2.6.0 through `oracle/run.sh`, run and never read (`provenance-and-clean-room`). The CLF page may be read; it is CC BY 4.0.

## Outputs

- **Files modified:**
  - `src/eval.rs`:
    - `Interp::Tetrahedral`;
    - `eval::tetrahedral(corners, f)` and the case selection;
    - the doc comments, and both doctests, which gain the new variant.
  - `src/model/lut3d.rs`: `Lut3d::eval` gains the `Interp::Tetrahedral` arm, still with no wildcard.
  - `src/model/cube.rs`: doc text only.
  - `src/lib.rs`: the crate docs.
  - `docs/api-contract.md`: the tetrahedral row, its bounds and the tie and neutral-axis statements.
  - `tests/eval_3d.rs`, or a new `tests/eval_tetra.rs`: the tests below.
  - `fuzz/fuzz_targets/eval.rs`: one input byte picks the interpolation, so both are fuzzed.
  - `examples/oracle_samples.rs`:
    - `run` takes the interpolation as a required argument: `run <cube> <points> <out> <slack> <trilinear|tetrahedral>`;
    - the slack uses the same interpolation;
    - the `base == cube.eval(point, interp)` assertion stays.
  - `oracle/per_sample.sh`:
    - `--interp tetrahedral` is accepted;
    - OCIO is asked for `tetrahedral` on files with a 3D table and for `linear` on `Body::D1` files (from the example's `body=` line);
    - the summary line gains `interp=<name>`.
  - `oracle/oracle.py`: `read_cube_header` reports 3D when any `LUT_3D_SIZE` is present, whatever the keyword order.
  - `oracle/selftest.sh`: a header-reader case for keyword order.
  - `.github/workflows/oracle.yml`: every job runs the driver for both interpolations. No job is renamed.
  - `oracle/FINDINGS.md`: a "Per-sample agreement, tetrahedral (SPEC-018)" table from the container job.
- **No new dependency.** Nothing is added to DEC-009 or the brief here; the build proposes wording if a figure there changes.

## Behaviour

- **`Interp::Tetrahedral`.** Mapping, cell selection and the corner fetch are those of trilinear: `map`, then `cell`, then `corners`. Only the reduction differs.
- **The case table, weights and sum.** These are exactly as in "User decisions". The weights are formed before any product.
- **No clamp, no panic.** The result is never clamped. The unreachable `None` arm returns the input, as trilinear's does.
- **`Cube::eval`.**
  - `Body::Shaped` applies the shaper (1D, linear), then the table with the given `interp`.
  - `Body::D1` ignores `interp`.
- **Trilinear is unchanged.** Its digest constant must not move.

## Results the tests pin

- **Ties.** Inputs with two or three equal fractions are evaluated through both admissible tetrahedra, by calling the reduction with each order, and the results are bit-identical except the sign of a zero result (compare with zeros normalised). This covers every pair (`fr = fg`, `fg = fb`, `fr = fb`), each with the third fraction above and below, plus all three equal. It runs on the probe's two table kinds, including one with negative and `-0.0` entries.
  - Sign-of-zero differences occur on `-0.0` tables (see "User decisions" item 3). A separate test pins which sign the rule gives on the builder's examples, and the contract text says so. A difference in value is still a STOP.
- **Neutral axis.** For `r = g = b` on any table, the output equals `lerp(c000, c111, f)` bit for bit except the sign of a zero result. On a neutral-preserving table, the three channels are equal.
- **The case table.** One input strictly inside each of the six tetrahedra, on a table whose corners are distinct powers of two, so each corner's weight is readable from the output. The expected values come from an independent reference written in the test from this spec's formula. That reference must not call the library's steps.
- **The CLF-literal tie case.** For `fr = fb > fg` (for example `[0.5, 0.25, 0.5]` on a cell), the result differs from what CLF's strict tests would give. The test computes both and asserts the library returns the one inside the tetrahedron, whose weights are all non-negative.
- **Identity bound.**
  - Measured on a stated sample, as in SPEC-016, for N = 2, 3, 5, 8, 9, 14, 17, 33, 65, 129 and 256.
  - The constants are pinned per class: exact (0) where N − 1 is a power of two, if that holds on the sample; otherwise the measured maximum.
  - The probe's figures are 0 and 1.19e-7.
- **Affine bound.**
  - Measured per size for N = 2, 17, 33 and 65 with the same affine tables as SPEC-016's test.
  - The exactness subset is checked: dyadic tables on the 2^-10 grid, as SPEC-016 proved for trilinear.
  - The contract text states only what was tested.
- **Digest.** A third digest, over tetrahedral outputs on the same tables and inputs as SPEC-016's 3D digest, plus the tie, neutral and `-0.0` inputs, is pinned as one constant. It must be bit-identical on x86_64, aarch64 and wasm32, with no per-platform constant. Both existing digests stay unchanged.
- **OCIO.**
  - `oracle/per_sample.sh --interp tetrahedral` passes on all 50 accepted files, at `max_rel 1e-6`, with the slack on shaped files only.
  - `oracle/per_sample.sh` (trilinear) still passes, with the same figures as SPEC-017.

STOP and ask the architect if:
- any file without a shaper exceeds 1e-6 with tetrahedral, on any runner;
- the shaper file needs the slack on more than 10% of its components;
- `shaper_3d_reversed` fails once it is reachable;
- any tie pair differs in value (not only a zero's sign);
- the neutral axis differs from `lerp` in value (not only a zero's sign) on any input.

## Nearest wrong behaviour

Each item must be built as a mutant or a fault, and must fail.

1. **CLF's literal strict tests (ties to t6).** The tie test and the CLF-literal case fail. In the oracle, `per_sample.sh --interp tetrahedral` fails on `out_of_range` (fact 3).
2. **The difference expansion**, in either term order. The tie test, the neutral-axis test and the digest fail. In the oracle, `number_1e37` fails (fact 4).
3. **A different summation order** (right to left, or in pairs). The digest fails. The neutral-axis test does not see it, because two non-zero terms commute; record that.
4. **A wrong corner in one case**, for example t4's `c2` taken as t5's. The case-table test for that tetrahedron fails.
5. **A weight with its sign flipped** (`b - a`), or a weight formed after its product. The case-table test and the digest fail.
6. **A different precedence at ties** (green before red). It is equivalent, because ties give the same bits, which is the claim itself. Prove it equivalent with `equivalence-needs-two-faults`: paired with the difference form, it must fail the tie test.
7. **`mul_add`, or a fused sum.** The digest fails. If `no_std` cannot build it, use the `f64` emulation, as HANDOFF-048 did.
8. **Tetrahedral returns trilinear.**
   - The case-table test and the digest fail.
   - In the oracle, `per_sample.sh --interp tetrahedral` fails on `iridas_acescg_to_srgb_17`.
9. **`Cube::eval` drops `interp` for `Body::Shaped`** (always trilinear). A shaped-file test with tetrahedral fails.
10. **The oracle side:**
    - the slack computed with trilinear during a tetrahedral run;
    - OCIO asked for tetrahedral on a `D1` file (exit 2, `reason` from `ocio-eval`);
    - the header-reader fix reverted (`shaper_3d_reversed` is refused);
    - `--interp tetrahedral` running lut-rs trilinear.

    Each is a self-test case that fails with its own reason.

## Acceptance Criteria

- [ ] `Interp::Tetrahedral` exists. `Lut3d::eval` and `Cube::eval` handle it, with no wildcard arm in the crate, and the `compile_fail` doctest still shows that a match outside the crate needs one.
- [ ] Every "Results the tests pin" item is a test. The independent reference covers at least 100,000 inputs.
- [ ] The tetrahedral digest is pinned, and the debug and release runs agree on all three platforms. The 1D and trilinear digests are unchanged.
- [ ] `docs/api-contract.md` states:
  - the case table and tie rule;
  - the weighted form;
  - tie and neutral-axis exactness;
  - the identity and affine figures, as sample maxima.
- [ ] Oracle:
  - `oracle/per_sample.sh --interp tetrahedral` passes, and prints a `PERSAMPLE ... interp=tetrahedral` line, in all four oracle jobs;
  - trilinear still passes;
  - `oracle/FINDINGS.md` has the tetrahedral table from the container job.
- [ ] Every "Nearest wrong behaviour" item is shown red, either by `cargo test` or by `oracle/per_sample.sh --selftest`, each case next to a control.
- [ ] The fuzz target covers both interpolations and runs clean for its gate time. A `LUT_RS_FUZZ_FAULT=panic` run goes red.
- [ ] Gates:
  - `cargo test --locked`, `just gates`, `just validate` and `just decisions-index --check` pass;
  - MSRV 1.90 and the wasm strategy pass;
  - no new dependency;
  - no edit under `decisions/` beyond the DEC-006 line made in this design PR.

## Failing Tests

Write these first, in their own commit, and push it. Each must fail against stubs (`Interp::Tetrahedral` returning the input), each for its own reason.

- **`tests/eval_3d.rs`, or `tests/eval_tetra.rs`:**
  - `tetra_case_table`: six inputs, one per tetrahedron, against the independent reference.
  - `tetra_ties_same_bits`: every tie kind, both orders, both table kinds.
  - `tetra_clf_literal_tie_is_outside`: `fr = fb > fg`; the library's result has non-negative weights and differs from the t6 result.
  - `tetra_neutral_axis_is_lerp`, and `tetra_neutral_channels_equal` on a neutral-preserving table.
  - `tetra_identity_bound_holds`, `tetra_affine_bound_holds` and `tetra_affine_dyadic_exact`.
  - `tetra_matches_independent_reference`: at least 100,000 inputs.
  - `eval_tetra_digest_is_pinned`.
  - `cube_eval_shaped_passes_interp`: a shaped cube with tetrahedral equals the shaper followed by `Lut3d::eval(…, Tetrahedral)`, and differs from trilinear on that input.
  - `trilinear_digest_unchanged`: the existing test, untouched.
- **`oracle/per_sample.sh --selftest`** (added cases, each with exit code and `reason`):
  - `persample_tetra_control`: whole set, tetrahedral → 0.
  - `persample_tetra_lutrs_trilinear`: lut-rs trilinear against OCIO tetrahedral on `iridas_acescg_to_srgb_17` → 1, `max_rel`.
  - `persample_tetra_slack_wrong_interp`: the slack from trilinear on `resolve_shaper_3d_17` → 1, `max_rel`. If it does not fail, STOP and report the measured figure.
  - `persample_tetra_d1_linear`: a `D1` file in a tetrahedral run reaches OCIO as linear → 0.
  - `persample_header_order`: `shaper_3d_reversed` reaches OCIO with tetrahedral → 0.
  - `persample_interp_in_summary`: the summary names the interpolation.
- **`oracle/selftest.sh`:** `header_reader_order`, where a file with `LUT_3D_SIZE` before `LUT_1D_SIZE` reads as 3D.

All of these run on the host. The oracle cases run in native mode and in the container job. None needs the network after provisioning.

## Verify plan

- **Mutants:**
  - every "Nearest wrong behaviour" item;
  - each of the five comparisons in the case selection (`>=` against `>`, and swapped operands);
  - each weight;
  - each corner index;
  - each `Interp` arm;
  - the fuzz mode byte.
  Apply `red-case-both-sides`, `harness-red-end-to-end`, `equivalence-needs-two-faults` and `commutative-mutant-not-a-kill`.
- **Re-measure independently.** Recompute the identity, affine, tie and neutral results with your own code. Recompute e for at least five files, including the shaper file and `out_of_range`, from the raw `.f32` files.
- **Read** each oracle job's log for both `PERSAMPLE` lines, and each test leg's log for the digest tests (debug and release, three platforms).
- **The DEC-006 text.** Confirm it matches the code, the contract and the tests.

## Non-Goals

- `apply_*`, integer paths and ffmpeg (SPEC-019 and SPEC-020).
- A tetrahedral 1D (it does not exist), and any change to trilinear.
- Editing DEC-009 or the brief, unless a measured figure contradicts them. Then propose the wording in the handback, for the user.
- Performance (the brief's 50 Mpx/s target belongs to the benchmark work).

## Notes for the Implementer

- **Reuse the shared steps.** Reuse `map`, `cell` and `corners`; do not duplicate them.
- **Reading the corners.** `corners[dr + 2*dg + 4*db]`, so the path corner for the order `(x, y, z)` is the index with `x`'s bit set, then `x`'s and `y`'s.
- **The independent reference** in the tests must be written from this spec's formula and case table, not by calling `eval::tetrahedral`.
- **The sandbox rejects shell lines containing the word "eval"** (`sandbox-rejects-eval-word`). Put such commands in a script file.
- **Constraints to tick in the PR:**
  - `no-unsafe-no-panics`;
  - `zero-runtime-dependencies`;
  - `test-before-implementation` (a separate tests-first commit; SPEC-017's verifier could not reproduce an uncommitted stub);
  - `numeric-contract-operations`;
  - `oracles-shown-red`;
  - `public-friendly-content`;
  - `provenance-and-clean-room`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-053) and the verify rounds (HANDOFF-054); edit if you disagree.*

1. **What would I do differently next time?**
   — Probe the claim on signed zeros at design. The design probe's tables gave no zero sums, so "bit for bit at ties and on the neutral axis" looked true until the builder's exhaustive N = 2 check over {-0, +0, -1, +1} found 18,432 differences, all in the sign of a zero; the build stopped and the user chose option A. Then, when the claim's wording changed, grep for the old wording everywhere: the contract and DEC-006 were updated but the rustdoc of `Lut3d::eval`, the doc of `eval::tetrahedral` and two test comments were not, which was verify round 1's whole punch list. The spec came in at 66.90M against a 55M estimate (about 22% over), most of it the build's second session.

2. **Does any template, constraint, or decision need updating?**
   — No decision edit at ship: DEC-006's tetrahedral line (amended in #88 and #89) matches the code and the contract, and no measured figure contradicts DEC-009 or the brief. `docs/api-contract.md` now gives the verifier's larger-sample maxima (identity 1.79e-7, affine 2.44e-7) beside the pinned ones, approved by the user on 2026-12-09. **Signals** in `guidance/signals.yaml`:
   - `tolerance-text-from-grep` gains SPEC-018 evidence (N=2): a changed claim's old wording survived in rustdoc and test comments.
   - `commutative-mutant-not-a-kill` gains SPEC-018 evidence: right-to-left sums, the other tie precedence and a fused multiply-add all pass the OCIO oracle end to end; the digest pins them.
   - `equivalence-needs-two-faults` gains SPEC-018 evidence: the other precedence is not bit-equivalent (the sign of a zero moves), and with the difference expansion as a second fault the tie test fails.
   - `estimate-low-by-half` gains SPEC-018 evidence (55M estimated, 66.90M actual, two build sessions and two verify rounds).
   - New lesson `signed-zero-in-exactness-claims`: an "exact" or "bit for bit" claim is probed on tables with `-0.0` entries before it is written.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. One observation for the oracle work: with CLF's literal strict tests injected, the shaper file reached e = 17.6 and still passed, because its slack is computed through the same faulty table; the fault was caught on 8 other files. A slack computed from a reference interpolation would close that gap.

4. **Where was the worst defect caught?** — build

5. **What can a user do now that they couldn't before?**
   — Evaluate a 3D LUT or a whole cube with `Interp::Tetrahedral`. On all 50 accepted corpus files it agrees with OpenColorIO 2.6.0 tetrahedral within DEC-009's per-sample rule on four CI runners: every file without a shaper is within 1.79e-7, and the steep shaper file uses its slack on 3.3 to 3.5% of components. Ties and the neutral axis are exact except the sign of a zero result.
