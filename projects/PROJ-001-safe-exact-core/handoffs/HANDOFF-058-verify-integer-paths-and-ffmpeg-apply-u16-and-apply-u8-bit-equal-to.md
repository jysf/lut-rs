---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-058
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-09
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-020

project:
  id: PROJ-001
  stage: STAGE-003
repo:
  id: lut-rs

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 24209618           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 120
  branch: verify/spec-020
  pr: 101
  completed_at: 2026-12-09         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the full verify transcript (subagent file agent-aef3951800c700798, 109 messages, each message.id once with its largest output_tokens): 24,209,618. The verifier reported a floor of 22,347,881. APPROVED at 7296ae6. The contract correction (skip rule missing from 'Against ffmpeg') is a ship step. estimated_usd is null because the per-model rates were not looked up."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-09
---

# HANDOFF-058: Verify SPEC-020 (integer paths and ffmpeg), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-020` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-020-integer-paths-and-ffmpeg-apply-u16-and-apply-u8-bit-equal-to.md`. Your checklist is:
  - "User decisions (2026-12-09)", "Verified at design time" and "Build-time amendment";
  - "Behaviour (library)", "Behaviour (ffmpeg harness)" and its self-test cases;
  - "Results the tests pin" and "Nearest wrong behaviour" (items 1 to 14);
  - the acceptance criteria, "Failing Tests", "The `apply` fuzz target" and the "Verify plan".
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-057-build-integer-paths-and-ffmpeg-apply-u16-and-apply-u8-bit-equal-to.md`. Read the handback for:
  - the failing-first evidence and the list of tests edited or added after the tests-first commit;
  - the digest `0x30A6_BDDE_8709_5A54`;
  - the mutants (N, Q, C, L, F, H and S families), the equivalents and their exhaustive evidence, the two-fault pairs, and the residue H20;
  - the STOP on `tier1/number_1e37.cube` and the skip rule built after it;
  - the new test hooks `LUT_RS_ORACLE_FAULT=codes_up:<n>` and `PERIMAGE_EXTRA_DIR`.
- **DEC-006** (integer paths, quantiser, strength, alpha) and **DEC-009** (the ffmpeg row, as amended by PR #102: the bound, the 1-code rule, the 10 exclusions, "refuses the file (6)", and the overflow skip).
- `src/apply.rs`, `src/lib.rs`, `tests/apply_int.rs`, `examples/oracle_image.rs`, `oracle/per_image.sh`, `oracle/oracle.py`, `oracle/ffmpeg_exclusions.tsv`, `oracle/FINDINGS.md`, `fuzz/fuzz_targets/apply.rs`, `ci/gates.sh`, `.github/workflows/oracle.yml` and `docs/api-contract.md` ("Integer apply (SPEC-020)").
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-004, DEC-006, DEC-009, DEC-011 and DEC-012, all read-only.

### Constraints that apply

- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations` and `public-friendly-content`.
- **Signals** (in `guidance/signals.yaml`):
  - `red-case-both-sides`, `equivalence-needs-two-faults` and `commutative-mutant-not-a-kill`;
  - `tolerance-text-from-grep`;
  - `sandbox-rejects-eval-word`: put any shell line containing that word in a script file.
- **ffmpeg is a black box.** Do not read its source; measure it.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/101, merged into main at `7296ae6` (head `1b1aeb2`, docs only; last code commit `62670a3`). Its commits:
  - `5d1f437`: tests first, against stubs;
  - `f86b349`: implementation, `compare-floor`, the fuzz target and the contract section;
  - `2dfd3b4`: mutation-driven self-test cases and findings;
  - `615e8f5`, `e1cbff7`, `b26d5ca`: handback, cycle advance, the STOP record;
  - `62670a3`: the overflow skip;
  - `1b1aeb2`: handback and CI results.
- **PR #102** (merged, `812c2d8`): the user's overflow-skip decision in DEC-009 and the spec.
- **CI runs on `62670a3`:** oracle 48444124504 (jobs 148803163385 ubuntu-24.04, 148803163520 container, 148803163560 ubuntu-24.04-arm, 148803163073 macos-15) and a dispatched second oracle run 48444127253; main CI 48444124700 (test legs 148803164305 x86_64, 148803164328 aarch64, 148803164126 wasm32-wasip1; fuzz 148803305811; gates self-test 148803305828). On the head `1b1aeb2`: CI 48451699446 and oracle 48451699337; confirm their final state.

### How to run this round

**1. Mutants, all in this round,** each applied as a patch in your worktree and restored after:
- Every "Nearest wrong behaviour" item (1 to 14), with your own patches.
- Each comparison in the quantiser (NaN, `<= 0`, `>= max`, `+ 0.5`, the cast), each check and the check order, each layout arm and the BGRA mapping.
- Each `compare-floor` comparison, the codes comparison, the skip threshold (both signs, `>=` vs `>`, non-finite), and the exclusion re-check.
- Re-run at least 8 of the builder's kills with your own patches.

**2. Apply the stop rule.** A survivor goes on the punch list only if it lets a wrong result pass. Record the rest as accepted residue, one line each. Judge the builder's equivalence claims (N4a, N4b, Q1, Q2, Q3, Q5, N7, N9, S3b) with `equivalence-needs-two-faults`, and look into the Q5+Q8 pair (7 red against 8): name the test that drops out and say whether it matters. Judge whether H20 is acceptable residue.

**3. Judge the builder's claims and deviations:**
- **Test-before-implementation.** Build `5d1f437` on its own and confirm the listed reds fail against the stubs, each for its own reason, and the controls pass. Check every test changed or added after it against the handback's list, including `apply_int_round_half_up` and the replacement of `compare_floor_nonfinite`.
- **The skip rule.** Confirm it is exactly the amendment's: unclamped output times 65535, at least 2^31 in magnitude or non-finite, counted in `skipped=`, identical counts across platforms, and a self-test pair on both sides of 2^31. Confirm it cannot hide a real disagreement on any of the other 39 files (their counts are 0).
- **The exclusions.** Each of the 10 reasons in `ffmpeg_exclusions.tsv` is re-checked on every run and fails loudly if it stops holding.
- **The test hooks** (`codes_up`, `PERIMAGE_EXTRA_DIR`): confirm they cannot change a normal run's result.
- **`ci/gates.sh` and `oracle.yml`:** the fuzz `apply` target and its three self-test faults; no gate skipped; no CI job renamed.

**4. Re-measure independently.** Write your own `u16` and `u8` quantiser on top of the public `apply_f32` and compare with the library on every `u8` value and every `u16` value, every layout, both interpolations, and uniform and per-pixel strengths including 0 and 1. Then, as the spec's verify plan says, run ffmpeg locally on a different seed and size with your own comparison (not `oracle.py`'s) and confirm the 40-file bound, the 10 exclusions, fact 3's swap results and the `number_1e37` skip counts for your sample set. If ffmpeg is not installed locally, say so and rely on the CI logs.

**5. CI.** Read each test leg's log for the digest tests (debug and release on three platforms), all four oracle jobs' `PERIMAGE` lines for both interpolations, the fuzz `apply` run and the gates self-test.

**6. The text.** Confirm DEC-009's ffmpeg row, DEC-006's integer-path text, `FINDINGS.md`, the contract section, the rustdoc and the test comments agree with the code and the harness, word for word on the bound, the rounding and the skip. Suggest exact corrections if any. Do not edit a decision or the brief.

**7. Also check:**
- **Gates:** `cargo test --locked`, `just gates`, `just validate`, `just decisions-index --check`.
- **No dependency and no unapproved decision edit:** `git diff aa5b2b3..7296ae6 -- Cargo.toml Cargo.lock docs/brief/` is empty, and the only `decisions/` change is PR #102's.
- **The public API:** the exports in `src/lib.rs` and the signatures match the contract.
- **Panics:** none possible, and no indexing that can panic.
- **Cost:** the builder's figure is re-summed by the orchestrator. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing DEC-006, DEC-009, any decision or the brief (the user's).
- Performance, SIMD and the STAGE-003 backlog.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** reviewed PR https://github.com/jysf/lut-rs/pull/101 (merged at `7296ae6`, head `1b1aeb2`, last code commit `62670a3`); this handback is on the local branch `verify/spec-020`, not pushed.
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** yes. One text defect in the contract (the skip rule is missing from "Against ffmpeg"); its exact correction is a ship step (not a decision or brief edit).
- **For `verify`:** ✅ APPROVED at commit `7296ae6`.

Mutants were applied to two scratch copies of the tree at `7296ae6` (`git archive`), not to the worktree, so the gates could run in the worktree at the same time. Both copies were diffed clean against the worktree after the runs. The worktree's only changes are this handback, the timeline and the ship prompt.

#### Test-before-implementation

`5d1f437` was extracted on its own and built.
- `cargo test --test apply_int`: 10 red, 4 green. Each red fails because the stub writes nothing: `round_half_up` (got `[10, 20, 30]`, wanted `[2, 2, 2]`), `table_moves_pixels` (buffer unchanged), `saturates` (`[9, 99, 199]` against `[0, 0, 0]`), `strength_one_equals_eval`, `alpha_untouched` (its colour check fires first, by design), `u8_all_values`, `u16_random`, `bgra_is_rgba_swapped`, `full_red_range`, and `digest_is_pinned` (got `0x7DCE1E35832FFA41`). The controls `errors`, `errors_leave_buffer`, `strength_zero_is_identity` and `digest_reference_agrees` pass.
- `--lib`: `quantise_non_finite` is red against the stub quantiser.
- `per_image.sh --selftest` against the stub `compare-floor`: `perimage_image_golden` and `compare_floor_low_exact` pass, then `compare_floor_low_below` fails (exit 0, wanted 1). Red for its own reason.
- `git diff 5d1f437 7296ae6 -- tests/` touches only `apply_int_round_half_up`: the constant-table check and the two pixels moved to the domain ends. That is the listed edit. It is not a weakening: the rounding cases still cover k + 0.5 and the f32 below it, for u8 and u16, low and high k. The added unit test `quantise_adds_in_f32` and the self-test cases (including `compare_floor_nonfinite` replaced by `compare_floor_nonfinite_skipped`) match the handback's list.

#### Mutants (all families, this round)

**Library**: 46 single mutants and 16 two-fault pairs, run with `cargo test --release --lib --test apply_int --test apply_f32`.
- Killed, every "Nearest wrong behaviour" item that is not equivalent:
  - N1a (u16 reciprocal multiply, 5 red) and N1b (u8, 4 red). This is not equivalent: the reciprocal gives other bits on 512 `u16` and 126 `u8` values.
  - N2 truncation (10 red), N3 half to even (9), N5 wrap (9), N6a NaN to max (1, the unit test), N6b +inf to 0 (2), N8a blend after quantising y (5), N8b integer-style blend (13), N10 BGRA as RGBA (11), N11 write before the checks (24).
- Killed, the quantiser: Q6b `>= max - 1` (7), Q7 `+ 0.4999` (10), Q8 `+ 0.5001` (9), Q9 `+ 0.5` in f64 (5, incl. `quantise_adds_in_f32`), Q11 `y * max * 1.0000001` (9), Q12 top branch `max - 1` (8), Q13 `y / (1/max)` (9), Q4b `q <= 0.5` (7).
- Killed, checks: C1 no length check, C2 no strength check, C3 `<`, C4 `>`, C5 the order swapped (`apply_error_order`, `apply_int_errors`).
- Killed, layouts: L1 to L6 (each arm of `channels` and `is_bgr`), L7 `[b, g, r]` passed to eval, L8 the R result written from y[2] (10 to 26 red each).
- Killed, strength: S1 per-pixel strength not clamped, S2 per-pixel slice shifted.
- These re-run more than 8 of the builder's kills (N1a, N1b, N2, N3, N5, N6a, N6b, N8a, N8b, N10, N11, C1 to C5, L1 to L6) with the verifier's own patches.
- Survived, all equivalent:
  - N4a (clamp y first), N4b (clamp after rounding), Q1 (no NaN test), Q2 (`&&`), Q3 (`< 0`), Q5 (`> max`), Q10 (`y.is_nan()`), and two of the verifier's own: Q4 (`q <= 0.25`) and Q6 (`q >= max - 0.5`).
  - Evidence: the verifier's exhaustive program (`qexh`, all 2^32 f32 patterns, max 255 and 65535, through the `try_from(..).unwrap_or(MAX)` store) finds 0 differing patterns for each alone and for Q1+Q2+Q3+Q5+Q6+Q10 together. The reason: `(q + 0.5) as u32` saturates NaN and negatives to 0, `max + 0.5` truncates to `max`, and +inf saturates and `try_from` clamps it.
  - N7 (strength 0 evaluated): the shared mutant is killed by `apply_f32`'s tests. N7i, the same change for the integer types only, survives. With N2 or N10 added it gives exactly the red set of N2 (10) or N10 (11) alone. The full-range identity test (all 65,536 u16 and 256 u8 values, 6 strengths of zero) and fact 4 (0 round-trip mismatches, rechecked) confirm it.
  - N9 (alpha converted and written back): it survives. With N2, N10 or L4 added it gives that fault's red set. The code never reads or writes alpha: `apply_pixel` takes `first_chunk_mut::<3>()`.
- **Two-fault check (`equivalence-needs-two-faults`).**
  - In the test suite: N4a+Q12, N4a+N2, N4b+N10, Q1+Q12, Q2+N2, Q3+Q8, Q3+N2, Q10+Q12, Q5+N6b, N7i+N2, N7i+N10, N9+N2, N9+N10 and N9+L4 each give exactly the second fault's red set.
  - Exhaustively, each equivalent paired with N2, Q8, Q12, N6a or Q4b gives 0 differences from the fault alone, except where the redundant comparison masks the second fault:
    - Q5+Q12: 2 patterns (y = 1.0);
    - Q6+N2, Q6+Q12, N4b+Q12: 33,025 (the top half code);
    - Q2, Q3, Q4 or N4b with Q4b: 2 or 3.
  - So each claim holds for the shipped quantiser, which has no second fault.
- **Q5+Q8.** The builder did not record its Q8 patch, so the verifier reproduced the pattern with its own Q12 (the top branch gives `max - 1`). Q12 has 8 red and Q5+Q12 has 7. The test that drops out is `apply_int_bgra_is_rgba_swapped`: its table's outputs never exceed 1.0, so it saw Q12 only through q == max exactly, which Q5 sends through the rounding branch (correctly to `max`). It does not matter: the 7 others still kill it, including the saturation test and the unit test, and that test exists to pin channel order, not saturation.

**Harness**: 41 mutants, each run as `per_image.sh --selftest` on a copy.
- Killed:
  - compare-floor: F1 and F2 (`<=`/`>=`), F3 and F4 (one-sided bound, N13), F5 and F6 (clamps), F7 (reason order), F8 (outside counts only low), F9 (min_d), F10 (badfile), F11 (length);
  - codes: F12 (`>=` in the max-codes test);
  - skip: K1 (`>`), K2 (no abs), K3 (non-finite not skipped), K4 (floor ignores the mask), K5 (codes ignore the mask), K6 (codes count 0);
  - driver: H2 and H3 (`SKIP_AT` at 32768·65535 and 2^32), H4 (exclusions not re-checked, N14), H5 (ffmpeg interpolation fixed, N12), H6 (`PERIMAGE_LUTRS_INTERP` ignored), H9 (pass count ignored), H10 (moved exclusions ignored), H11 (a refused kept file counted as a pass), H13 and H14 (one comparison's exit ignored), H16 (`FLOOR_LOW` -0.06, via the summary's worst-file check), H17 (`FLOOR_HIGH` 1.5), H18 (`MAX_CODES` 2), H19 (seed), H20 (excluded-count check removed), H21 (ffmpeg failure not treated as refused), H23 (floor skip off in the driver).
- Survived, accepted residue (none lets a wrong result pass on the corpus):
  - **H1**, `SKIP_AT` 2^31 - 1: it differs only for an output times 65535 in [2^31 - 1, 2^31). Exotic.
  - **H7**, `DIFFERS_MIN_OUTSIDE` 0: this is the builder's H20. Every `differs` file has 108,925 or more samples outside (CI; 126,883 or more in the verifier's image), and every `refused` file never reaches the count. The threshold only guards against a few stray samples. H20 is acceptable residue.
  - **H8**, `-gt` to `-ge`: a boundary of the same threshold.
  - **H12**, the kept-count check removed: it is implied by the 50 and 10 checks plus the "excluded name must be accepted" check. A duplicated row would make more files compared, not fewer.
  - **H15**, `FLOOR_HIGH` 1.05 to 1.06: the self-test's `floor_up` fault is 0.1 code, so it pins the constant only to about ±0.1. The constant matches DEC-009 by reading. The worst measured `x - b` is 1.026, so no current verdict depends on it.
  - **H22**, the `rc_floor = 1` condition for `differs` removed: `outside > 1000` already implies exit 1.

#### The skip rule, the exclusions, the hooks, the gates

- **The skip** is exactly the amendment.
  - `skip_mask`: `not math.isfinite(x) or abs(x * scale) >= skip_at`, with `x` the unclamped f32 and scale 65535, exact in double arithmetic.
  - It is used by both `compare-floor` and `compare --skip-f32`, and counted as `skipped=` on each ORACLE line and summed in PERIMAGE.
  - Self-test pairs on both sides of 2^31: directly (`dn:32768` compared, `32768` skipped, both signs, at scale 65536), and through the driver (red outputs 32768 and 32769, so 2147450880 compared and 2147516415 skipped).
  - CI: counts are identical on all four oracle jobs (65535 trilinear, 21882 tetrahedral). The other 39 files skip 0 in all 80 per-file lines of each job, so the skip cannot hide anything there.
  - Locally on the verifier's image: `number_1e37` skips 75,281 and 25,286, and no other file skips any.
- **The exclusions.** Every run tries all 10 under its interpolation and checks `expect`. CI shows 10 held per interpolation per job. H4 and H10 show the check is live.
  - The tsv's reason text (exit 183, the 16,383.7 to 16,384.8 codes) is not itself re-checked; only `refused` and `differs` are. That matches the spec.
  - The verifier's image reproduces the domain and input-range offsets: 16,383.74 to 16,384.75.
- **The test hooks.** `LUT_RS_ORACLE_FAULT` (`codes_up:<n>`), `PERIMAGE_ONLY`, `PERIMAGE_EXCLUSIONS`, `PERIMAGE_LUTRS_INTERP`, `PERIMAGE_EXTRA_DIR` and `PERIMAGE_FFMPEG_INTERP` are read only from the environment. Neither `.github/` nor `ci/gates.sh` nor the justfiles set any of them, so a normal run is unaffected. An unknown fault name exits 2 (`perimage_unknown_fault`).
- **`ci/gates.sh`.** `apply` is in the default `FUZZ_TARGETS`, and an empty value falls back to the default. No workflow sets the variable. The release `--test apply_int` was added to `test` and to `wasm-test`. The gate self-test has 35 passed, 0 failed, 0 skipped, including `fuzz-apply-panic`, `fuzz-apply-alloc` and `fuzz-apply-property`. No job was renamed (the workflow diff only adds steps and a path trigger).

#### Independent reference (library)

`vref`, a scratch crate on the public API.
- **Method.** For every `u8` value and every `u16` value in each of the three colour positions (the other two pseudo-random, alpha random), the verifier ran:
  - 12 cubes: random D3 at N = 2, 3 and 9, identity 33, a wide per-channel domain, D1, Shaped, and parsed `out_of_range`, `number_1e37`, `iridas_acescg_to_srgb_17`, `domain_only` and `shaper_3d`;
  - 3 layouts and both interpolations;
  - 11 uniform strengths (0, -0.0, NaN, -1, 1, 2, +inf, 0.37, 0.5, 1e-30, 0.99999994) and a per-pixel cycle with NaN, ±inf, -0.0, 1e-38 and 2.
- It compared `apply_u16`/`apply_u8` with `apply_f32` on `v / max`, followed by the verifier's own quantiser (classify, then `floor(q + 0.5)`).
- **Result:** 625,287,168 samples, with 0 mismatches, 0 alpha changes, 0 moved buffers at clamped strength 0, and 0 differences from the quantised `Cube::eval` at strength ≥ 1.

#### Independent ffmpeg re-measure

`remeasure.py`, local macOS arm64 with the native oracle's ffmpeg 9.0.2.
- **Method:**
  - its own image: seed 4242, 320 by 240, with every 17th pixel from {0, 1, 2, 32767, 32768, 65533, 65534, 65535};
  - its own accepted-set listing (50) and its own comparison, with its own skip test, clamp, `x - b` and code difference;
  - ffmpeg run through `run.sh ffmpeg-apply`.
- **Results:**
  - trilinear: 40/40 pass, `x - b` from -0.014603 to 1.019476, at most 1 code, skipped 75,281;
  - tetrahedral: 40/40 pass, -0.024119 to 1.019883, at most 1 code, skipped 25,286;
  - all 10 exclusions hold under both interpolations (4 differ, 6 refused).
- **Fact 3:** with the interpolations swapped, `iridas_acescg_to_srgb_17` (-7,751 to 7,751), `green_to_white` (-1,027 to 1,027) and `out_of_range` (±65,535) fail. The identity, `gamma2_17`, `invert_17`, `swap_rb_17`, `saturation_half_17` and `iridas_srgb_to_g22_17` pass.
- The repository's own `per_image.sh`, run locally, gives the builder's macOS lines exactly, and its `--selftest` passes (57 cases).

#### CI logs read (head `62670a3`; the `1b1aeb2` runs 48451699446 and 48451699337 also concluded success)

- **Oracle run 48444124504**, all four jobs: PERIMAGE `files=40 pass=40 excluded=10` for both interpolations, with `skipped=65535`/`21882`, and `per_image selftest: all cases passed`.
  - ubuntu-24.04 (148803163385), the container (148803163520) and ubuntu-24.04-arm (148803163560): -0.023212/1.026481 trilinear, -0.047389/1.024241 tetrahedral;
  - macos-15 (148803163073): -0.021232/1.017063 and -0.036797/1.024241.
  - These match FINDINGS.md and the builder's table.
- **CI run 48444124700.** `apply_int_digest_is_pinned` and `apply_int_digest_reference_agrees ... ok`:
  - on x86_64 (148803164305) and aarch64 (148803164328): debug, `--no-default-features`, `--features std` and `--release`;
  - on wasm32-wasip1 (148803164126): debug and `--release`.
- **Fuzz (148803305811).** `apply` ran 2,472,326 runs in 601 s, peak RSS 514 MB, no crash. The other targets and `memory_bound` were clean.
- **Gates self-test (148803305828).** 35 passed, 0 failed, 0 skipped.

#### Gates, dependencies, API, panics

- Locally: `cargo test --locked` (all pass), `just gates` (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps; exit 0; the digest test passes 7 times), `just validate` and `just decisions-index --check` (15 decisions).
- `git diff aa5b2b3..7296ae6 -- Cargo.toml Cargo.lock docs/brief/` is empty. The only `decisions/` change is DEC-009's ffmpeg row, in `c187999` (PR #102).
- The exports are unchanged (`Apply`, `Layout`, `Strength`, `ApplyError`). `apply_u16`/`apply_u8` take `(&self, &mut [T], Layout, &Apply<'_>) -> Result<(), ApplyError>`, as the contract says.
- **No panic path.**
  - The loop is `chunks_exact_mut` and `zip`, and `first_chunk_mut::<3>()` is used with an early return.
  - The store is `try_from(..).unwrap_or(MAX)`, the casts are saturating, and there is no indexing.
  - clippy's deny-level lints pass.
- `apply_f32` now runs through the shared generic. Its loads and stores are identities, and `APPLY_F32_DIGEST` and all of `tests/apply_f32.rs` still pass.

#### Text against the code

- **`docs/api-contract.md`, "Against ffmpeg (SPEC-020)".** Wrong since `62670a3`: it says `x - b` lies in the bound "on every sample", with no mention of the skip. Commit `62670a3` updated `oracle.py`, `per_image.sh` and FINDINGS, but not the contract (`tolerance-text-from-grep`). The exact correction is in `prompts/SPEC-020-ship.md` as a ship step. It is a text-only defect, not shipped behaviour.
- **DEC-009's ffmpeg row** (user's, not edited). It matches the harness on the bound, the 1-code rule, the 10 exclusions, "refuses the file (6)" and the 2^31 threshold. It omits "non-finite" from the skip condition, which the harness and FINDINGS include. Its figures are the macOS ones; Linux reaches -0.047. Suggested wording is in the ship prompt, for the user only.
- **DEC-006, integer paths** (user's). "(`(x + 0.5) as u32` on a non-negative value, which equals half away from zero)" is exact except at q = 0.49999997, which gives 1. The contract and `quantise_adds_in_f32` already state it. Suggested wording is in the ship prompt.
- **The brief, line 436** (user's): it does not mention the skip. A suggestion is in the ship prompt.
- **`oracle/FINDINGS.md`, the rustdoc, the `per_image.sh` header, the `oracle.py` docstrings and the test comments** agree with the code word for word on the bound ([-0.05, 1.05], 1 code), the rounding (half up, f32 addition) and the skip (non-finite or ≥ 2^31 in magnitude, counted).

### Cost self-report

- **Tokens (total):** see front-matter `tokens_total` (basis `transcript`): this agent's transcript `subagents/agent-aef3951800c700798.jsonl`, each `message.id` counted once with its largest `output_tokens`, input + cache creation + cache reads + output. It was measured just before the commit, so it is a floor by the last few messages.
- **Estimated USD:** null (not priced)
- **Duration (minutes):** about 120
- **Source of the number:** the agent's transcript

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The mutants ran on scratch copies of the tree, not in the worktree, so the gates could run alongside. Every file was restored and diffed clean.
- **Follow-up work identified:**
  - The contract correction, applied at ship (see the ship prompt).
  - Optional DEC-009, DEC-006 and brief wording, for the user only.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The builder's Q-numbered mutants (Q5+Q8) were named without their patches, so the 7-against-8 pair had to be reconstructed with a mutant of my own.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `tolerance-text-from-grep` was listed and is the signal behind the contract finding: the build-time amendment changed the bound's scope, and only a grep finds every place that states it.

3. **If you did this task again, what would you do differently?**
   — I would grep the whole repository for the bound's wording first, before mutating anything; the contract gap shows up in one command.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — actionability
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
