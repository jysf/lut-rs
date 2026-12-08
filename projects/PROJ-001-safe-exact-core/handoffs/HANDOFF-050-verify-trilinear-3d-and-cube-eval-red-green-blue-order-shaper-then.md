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
  id: HANDOFF-050
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed            # pending | accepted | completed | rejected

task:
  spec_id: SPEC-016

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
  status: completed            # completed | blocked | rejected
  agent: claude-opus-5-5                # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11751365            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-016
  pr: 79
  completed_at: 2026-12-08           # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the verify subagent's full transcript (72 messages, each message.id once at its largest output_tokens). Verdict APPROVED at b474346."                # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-050: Verify SPEC-016 (trilinear 3D and `Cube::eval`), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-016` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-016-trilinear-3d-and-cube-eval-red-green-blue-order-shaper-then.md`. "Behaviour" (the exact seven-lerp order), "Results the tests pin exactly", the two measured-bound sections, "Nearest wrong behaviour" (items 1 to 9), the acceptance criteria and "Verify plan" are your checklist.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-049-build-trilinear-3d-and-cube-eval-red-green-blue-order-shaper-then.md`. Read the handback: the identity and affine figures, the dyadic result, the three digest literals, the fuzz stats, the mutants and survivors, and the deviations.
- **SPEC-015** (archived under `specs/done/`) and HANDOFF-048, for the shared `map`, `cell` and `lerp` steps this spec reuses.
- **DEC-006** (numeric contract) and `docs/api-contract.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-004, DEC-006, DEC-008, DEC-010, DEC-012, DEC-014. All read-only.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `public-friendly-content`.
- **Signals to apply** (in `guidance/signals.yaml`):
  - `red-case-both-sides`: one red case per side of each comparison and per branch.
  - `equivalence-needs-two-faults`: every equivalence claim, including the builder's two survivors.
  - `commutative-mutant-not-a-kill`: only reordering a commutative operation is equivalent by construction. Swapping `lerp`'s arguments is not.
- **User decision (2026-12-07):** `#[non_exhaustive] pub enum Interp { Trilinear }`, with no wildcard arm in the crate's own match. SPEC-018 adds Tetrahedral.

### Prior related work

- PR https://github.com/jysf/lut-rs/pull/79 at head `b474346`. CI run 48032218368 at that head: 13 of 13 checks pass, including `gate fuzz` (job 147359853486) and `gates self-test` (job 147359853705). The test legs at that head are x86_64 147359853577, aarch64 147359853574 and wasm32 147359853213.
- Commits, in order: `8eb1da5` tests first, `6fb921b` stubs, `3d90d42` implementation, `9d58bc6` fuzz target and contract text, `904c988` zero-sign digest table, `b474346` handback and fuzz timeout.

### How to run this round

**1. Mutant families, all in this round:**
- Every "Nearest wrong behaviour" item (1 to 9), with your own patches.
- The argument order of each of the seven lerps. Each stride. Each `+ 1` (and its `saturating_add`). Each `Body` arm in `Cube::eval`.
- The `cell` cap in `eval::cell`, to prove the 3D path calls the shared step (item 3).
- Re-run at least 8 of the builder's kills with your own patches, across the order, the indexing, `Cube::eval`, the bounds and the digests.

**2. Inject at least two real faults** that a test is meant to catch. For example: green before red; green and blue strides swapped; `Cube::eval` applying the 3D table before the shaper; a bound constant changed by one ULP; a digest folded over values instead of bits.

**3. Apply the stop rule.** A survivor goes on the punch list only if it lets a wrong result pass a test, or lets two platforms differ without failing. Record the rest as accepted residue, one line each.

**4. Judge the builder's claims and deviations:**
- **The identity bound for non-power-of-two sizes.** The design probe measured `0x34800000` (2.38e-7, 4 ULP). The builder pins `0x34400000` (1.79e-7, 4 ULP at N = 8) and says the input set was not tuned. Both say 4 ULP, so the absolute figures differ only in where the worst input falls. Decide whether the pinned figure is honest for the stated sample, and whether `docs/api-contract.md` describes the sample precisely enough that a reader does not take it as a supremum.
- **The wasm32 skip of N = 256** in `identity_bound_holds` (`tests/eval_3d.rs` line 762, `#[cfg(not(target_arch = "wasm32"))]`). The spec bans per-platform constants. This is a per-platform sample, not a constant. Decide whether it is acceptable, and confirm the native run proves N = 256 sets neither maximum.
- **The affine bound per size** (N = 2, 17, 33, 65) and **the dyadic result** (exact on all 24,018 inputs on the 2^-10 grid at N = 2, 3, 5, 17, 33, 65). Is the exact subset stated in the contract text no wider than what was tested?
- **The two survivors:** the unreachable `None => rgb` fallback arm, and a wildcard arm in the `Interp` match (equivalent while there is one variant, checked by inspection). Test the first with a second fault if you can reach it. For the second, confirm by inspection that there is no wildcard arm.
- **The zero-sign mutant that first survived the 3D digest**, the whole-channel `-0.0`/`+0.0` table added for it, and `negative_zero_tables`. Confirm that a sign-of-zero fault now turns the 3D digest red.
- **The 1D re-pin.** It moved from `0x6B50_9395_6B5F_A3DD` to `0x8A27_F113_AE33_C65A` after adding a `lo = 0` table with `table[0] = -0.0`. The builder says a `t <= 0.0` mutant in `map` fails the new 1D digest and passes the old one. Check that claim. It closes SPEC-015's `-0.0` follow-up.
- **The `compile_fail` doctest** for `#[non_exhaustive]`. Confirm it fails for the right reason (a missing wildcard outside the crate), not for an unrelated compile error.
- **The `mul_add` lerp mutant** "can't be built in `no_std`". Use the f64 emulation as HANDOFF-048 did, if a fused form is worth checking.
- **Fuzz mode A** passes the whole input, first byte included, to `parse`. **Mode B** decodes to finite values and ordered domains. Check that mode B cannot also skip, by construction, the inputs that matter (sizes 2 to 5, both mode bytes). Check the reach figures (mode A 0.5%, mode B 79%) against the target's code.
- **The fuzz job timeout** went from 40 to 60 minutes in `.github/workflows/ci.yml`, with a comment fix in `ci/gates.sh`. The job name is unchanged (it still says "parse targets"). Confirm the name is byte-identical to `main`'s, since it is a required check. Record for the user that the name no longer describes every target it runs; renaming it is their call, because branch protection lists it.
- **The release run** of the evaluation tests in the `test` gate. Confirm both digests ran in release on the two native legs.

**5. The bounds.** Recompute the identity figures (both classes) and the affine per-size figures independently, with your own code and not the test's, for a sample of sizes: at least N = 2, 3, 5, 8, 17, 33, 65 and 129. Check that the pinned constants, the tests and the `docs/api-contract.md` text all agree.

**6. The digests on CI.** Read each leg's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`, using the job ids above. Confirm that the aarch64 leg ran on aarch64, that both `eval_digest_is_pinned` and `eval_3d_digest_is_pinned` ran on all three platforms and in release on the two native legs, and that no per-platform digest constant exists.

**7. Also check:**
- **The independent reference** in `tests/eval_3d.rs` is written from DEC-006 and the spec's lerp order, does not call the library's steps, and covers at least 100,000 inputs.
- **Test-before-implementation:** at `6fb921b` the tests fail against the stubs, each for its own reason.
- **Fuzz:** read the `fuzz` job log for the `eval` target's final stats; run the target locally with `LUT_RS_FUZZ_FAULT=panic` and see it go red. Confirm `eval` is in the gate loop in `ci/gates.sh`, and that the fuzz crate still depends only on `libfuzzer-sys`.
- **Gates:** `cargo test --locked` on the host, on MSRV 1.90 and with the wasm strategy; `just gates`; `just validate`; `just decisions-index --check`; `REQUIRE_ALL=1 ./ci/gates-selftest.sh`; `gh pr checks 79`.
- **No decision edit, no dependency:** `git diff origin/main...b474346 -- decisions/ Cargo.toml Cargo.lock` is empty.
- **Cost:** the builder's figure (23.5M) is a floor. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Any decision's wording, and the brief's affine sentence (the user's, raised at ship).
- Tetrahedral (SPEC-018), the OCIO oracle (SPEC-017), `apply_*` and integer paths (SPEC-019, SPEC-020), and performance.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `verify/spec-016` (local) / https://github.com/jysf/lut-rs/pull/79 at `b474346`
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** Yes.
- **For `verify`:** round 1, reviewed cold. My own patches throughout: a script applies each mutant, runs `cargo test --locked --release --no-fail-fast --lib --test eval_1d --test eval_3d` (`--doc` for the `Interp` one), and restores the file. `git status` was clean after every run.

### Verdict

APPROVED — merge at commit `b47434688c56cb57b849ba43ca736bbf6c133d60` (`b474346`).

### Mutant families

82 runs: 79 single mutants and 3 runs for the 1D re-pin claim. 76 of the 79 were killed, 3 survived, and all 3 are accepted residue.

- **Order, item 1 (6 killed):** green first (G, R, B), G, B, R, blue first (B, R, G), B, G, R, red then blue then green (the red lerps paired along blue), and green steps pairing `c00` with `c01`. Each is killed by `order_and_pairing`, `matches_reference`, the unit test `trilinear_order_is_red_then_green_then_blue`, `per_channel_domains` and the 3D digest.
- **Each of the seven lerps' arguments swapped (7 killed):** each one is killed by 11 to 13 tests, including `negative_zero_tables` and the digest.
- **High corner first, `lerp(v1, v0, 1 - f)`, item 4 (3 killed, one per axis):** killed by `matches_reference` and the digest; blue is also killed by `per_channel_domains`.
- **Other lerp-role mutants (5 killed):** the wrong fraction on the second green step and on the blue step; an output clamp to [0, 1]; the shared lerp as `a + f*(b - a)`; and a fused lerp emulated in f64, `(a*(1-f) + b*f)` rounded once. That last one is HANDOFF-048's emulation, and both digests kill it.
- **Strides, item 2 (5 killed):** green and blue swapped; red slowest; red and green swapped; the two rotations. Each is killed by `corner_index`, `exact_nodes`, `top_of_domain` and others.
- **Each `+ 1` (27 killed):**
  - all 12 drops, one per `1` in the seven `fetch` calls;
  - all 12 moves of a `1` to another axis;
  - the three `saturating_add` offsets replaced by `0`.
- **Steps copied, not called, item 3 (6 killed):**
  - `map` reimplemented with `f32::clamp`, once on each axis: killed by `out_of_domain_and_specials`, `matches_reference`, `negative_zero_tables` and the digest;
  - the shared `cell` cap set to `n - 1`: killed by the 3D tests `exact_nodes`, `top_of_domain`, `per_channel_domains`, `shaper_then_main`, `affine_dyadic_exact` and the 3D digest, which proves the 3D path calls `eval::cell`;
  - the shared `map` without its NaN rule, and with `t <= 0.0`: both killed, the 3D digest included.
- **`Cube::eval`, each `Body` arm, item 5 (7 killed):**
  - the 3D table first, then the shaper;
  - the shaper skipped;
  - the shaper only;
  - the `Shaped` arm returning the input;
  - the shaper's output clamped to [0, 1], killed only by `shaper_then_main`'s wide-domain half (as the builder said);
  - the `D1` arm ignored, killed by `cube_d1_is_lut1d`;
  - the `D3` arm ignored, killed by `cube_d1_is_lut1d`.
- **Outputs, item 8 (2 killed):**
  - one-bit output (XOR 1): killed by 13 tests;
  - zero-sign only (a 3D output `-0.0` becomes `+0.0`): killed by `eval_3d_digest_is_pinned` and `negative_zero_tables`. The sign-of-zero fault now turns the 3D digest red.
- **`Interp`, item 6:**
  - without `#[non_exhaustive]`: killed by the `compile_fail` doctest;
  - a wildcard arm (`_ => [0.0; 3]`) added to `Lut3d::eval`'s match: survived, as expected.
- **In-test faults, items 7 and 8 (5 killed):**
  - `IDENTITY_OTHER` moved one ULP;
  - `IDENTITY_POW2` moved one ULP;
  - the N = 17 affine constant moved one ULP;
  - the 3D digest folded over values instead of bits;
  - the identity bound measured only at sizes where N - 1 is a power of two (`identity_bound_holds` fails, on the other class).
- **The fallback arm, with two faults:**
  - `None => rgb` replaced by `None => [0.0; 3]`: survived;
  - a second fault that makes the arm reachable (`fetch(1, 1, 1)` changed to `fetch(2, 1, 1)`, so the top corner of the last cell runs past the table): killed by 11 tests, with either arm. The arm is reachable only through a fault that the corner tests already catch.

**Survivors, all accepted residue:**

1. **The fallback `None => [0.0; 3]`.** Equivalent because the arm cannot be reached: `cell` caps `i` at `N - 2`, so all eight corners exist. With a second fault that makes it reachable, both versions of the arm are killed.
2. **A wildcard arm in `match interp`.** Equivalent while `Interp` has one variant. I checked by inspection that the crate has exactly one match on `Interp` (`src/model/lut3d.rs`, `Lut3d::eval`) and that it has no wildcard arm. When SPEC-018 adds a variant, that match becomes a compile error.
3. **The lerp's terms added in the other order, `(b * f) + (a * (1.0 - f))`.** Equivalent by construction: IEEE addition commutes (`commutative-mutant-not-a-kill`). Not a kill and not a fault.

None of the three lets a wrong result pass a test or two platforms differ, so none goes on a punch list.

**The 1D re-pin claim, checked:**

- With `map` changed to `t <= 0.0`, the old digest test (no `-0.0` table, literal `0x6B50_9395_6B5F_A3DD`) still passes `eval_digest_is_pinned`. Only `map_below_the_domain`, `matches_reference` and the 3D digest fail.
- With the new table and literal `0x8A27_F113_AE33_C65A`, the same mutant fails `eval_digest_is_pinned`.
- A control run of the old test file against the unmutated code passes.
- The claim holds, and SPEC-015's `-0.0` follow-up is closed.

### Real faults injected, and what found each

1. **Green before red (G, R, B):** found by `order_and_pairing`, the unit order test, `matches_reference`, `per_channel_domains`, `eval_3d_digest_is_pinned` and `affine_bound_holds`.
2. **Green and blue strides swapped:** found by `corner_index`, `exact_nodes`, `top_of_domain`, `affine_dyadic_exact`, `matches_reference` and the digest, among others.
3. **`Cube::eval` applying the 3D table before the shaper:** found by `shaper_then_main` and `eval_3d_digest_is_pinned`.
4. **A bound constant changed by one ULP** (identity, both classes; affine at N = 17): found by `identity_bound_holds` and `affine_bound_holds`.
5. **The 3D digest folded over values instead of bits:** found by `eval_3d_digest_is_pinned`.
6. **A sign-of-zero fault in 3D outputs:** found by `eval_3d_digest_is_pinned` and `negative_zero_tables`.

### The bounds, recomputed

I wrote my own trilinear from DEC-006's text in a scratch crate outside the repository. It does not call the library or the test, and it uses its own node rule, cell step and identity and affine tables. On the stated sets I rebuilt each input set from the `docs/api-contract.md` description, using the test's seed literals.

**Identity, the stated set, N = 2 to 65 plus 129 and 256:**

- N - 1 a power of two: `0x3380_0000` (2^-24), 1 ULP, at every size in the class.
- Other sizes: `0x3440_0000` (3 * 2^-24, 1.79e-7), 4 ULP at N = 8.
- The per-size figures match the builder's: 2 ULP at N = 4, 6, 7 and 11; N = 256 gives `0x3440_0000` and 3 ULP.

**Identity, an independent sample** (splitmix64, 200,000 triples per size, a quarter with one channel on a node; then 5,000,000 triples at N = 4, 6, 7, 8, 10, 16, 22, 60 and 256):

- Other sizes: never above `0x3440_0000` / 4 ULP (4 ULP also appears at N = 16, 22, 29, 38, 46, 60 and 61).
- Power-of-two class: never above `0x3380_0000` / 1 ULP.
- The probe's `0x3480_0000` did not appear in any run. The pinned `0x3440_0000` is honest, and is no artefact of a small sample.

**The `docs/api-contract.md` identity text** names the set (nodes, midpoints, 20,000 xorshift triples, seed XOR N) and says "maxima on that input set, not a proof for all inputs". A reader cannot take it as a supremum.

**The wasm32 skip of N = 256:**

- It is a per-platform sample, not a per-platform constant, and the constants are the same on every platform.
- N = 256 ties the absolute maximum (`0x3440_0000`) but has 3 ULP, under N = 8's 4. Dropping it changes neither maximum, so wasm32 asserts the same constants.
- The native legs run N = 256, and the wasm32 leg's `identity_bound_holds` passed. I accept the skip.

**Affine, general matrix, the stated set** (50,000 xorshift triples, seed `0x1B87_3593_CC9E_2D51`):

| N | My figure | Pinned |
|---|---|---|
| 2 | `0x348E_6666` | `0x348E_6666` |
| 17 | `0x3498_0000` | `0x3498_0000` |
| 33 | `0x3486_6666` | `0x3486_6666` |
| 65 | `0x3496_6666` | `0x3496_6666` |

All four equal the constants, the tests and the contract text. My extra sizes on the same set: N = 3 `0x3489_999A`, N = 5 `0x348B_3333`, N = 8 `0x34A1_999A` (3.01e-7), N = 129 `0x3489_999A`.

**Affine, general matrix, a larger independent sample** (500,000 splitmix triples per size):

- The maxima are higher than the pinned figures: 3.07e-7 at N = 2, 17 and 129; 3.04e-7 at N = 33; 2.95e-7 at N = 65; 3.31e-7 at N = 8.
- Between 11% and 23% of inputs are exactly the correctly rounded result.

**The affine text** says "over 50,000 xorshift triples per size", so it names its sample. Unlike the identity text, it does not say that the figures are not a bound for all inputs. That is a wording gap, not a wrong result; it is recorded under follow-ups.

**Dyadic exact subset:**

- My code checked every input on the 2^-10 grid, all 1025^3 = 1,076,890,625 triples at each of N = 2, 3, 5, 17, 33 and 65: zero mismatches.
- On 200,000 random non-grid inputs per size, about 69% mismatch. That is why the contract does not claim random inputs.
- The contract's "for every input whose channels are multiples of 2^-10 in [0, 1]" is therefore exactly what was tested (exhaustively, by me). It is no wider than the evidence.

### The digests on CI

Run 48032218368 checked out the merge of `b474346` into `fa2875a` (`HEAD is now at 7e6e3a9 Merge b47434688c56...`). I read every leg with `gh api --allow-escape-sequences .../jobs/<id>/logs`.

**x86_64, job 147359853577** (`ubuntu-26.04`, toolchain `stable-x86_64-unknown-linux-gnu`):

- `eval_digest_is_pinned` and `eval_3d_digest_is_pinned` ok in debug under `cargo test --locked`, `--no-default-features` and `--features std`;
- both ok in release under `cargo test --locked --release --test eval_1d --test eval_3d`;
- `identity_bound_holds` ok in each run.

**aarch64, job 147359853574** (`ubuntu-24.04-arm`, toolchain `stable-aarch64-unknown-linux-gnu`): the same four runs. Both digests ok in debug three times and in release once.

**wasm32, job 147359853213** (`cargo test --locked --target wasm32-wasip1` under wasmtime 51.0.0): both digests and `identity_bound_holds` ok.

**One literal each:** `EVAL_DIGEST = 0x8A27_F113_AE33_C65A` and `EVAL_3D_DIGEST = 0x27BB_2836_2328_0340`. Neither test has a `cfg` on the literal; the only `cfg` is the N = 256 sample skip.

### Builder's claims and deviations, judged

- **Identity figure `0x3440_0000` instead of the probe's `0x3480_0000`:** honest. It reproduces on my code and does not move on samples 25 times larger. The contract text describes the sample and disclaims a supremum.
- **wasm32 skip of N = 256:** acceptable. It is a sample, not a constant, and N = 256 sets neither maximum (shown above).
- **Affine per-size figures:** correct on the stated set. The contract names the sample. Wording gap noted below.
- **Dyadic result:** correct, and it holds exhaustively on the whole grid, not only on the 24,018 tested inputs.
- **Two survivors:** both accepted.
  - The fallback arm was tested with a second fault that reaches it.
  - The wildcard was checked by inspection: one match on `Interp` in the crate, with no wildcard.
- **Zero-sign mutant and `negative_zero_tables`:** confirmed. The fault now turns the 3D digest red.
- **The 1D re-pin:** confirmed, with the old test passing and the new one failing under `t <= 0.0`.
- **`compile_fail` doctest:** fails for the right reason. Compiled outside the crate, the snippet gives `error[E0004]: non-exhaustive patterns: '_' not covered`, and nothing else. Without `#[non_exhaustive]` the doctest compiles, so it fails as a test.
- **Fuzz mode A (whole input, first byte included):** acceptable. It lets the tier-1 seeds parse.
- **Fuzz mode B:** it cannot skip the inputs that matter by construction:
  - the size is `2 + byte % 4`, so all of 2 to 5 occur;
  - the flags byte picks `D3` or `Shaped`;
  - an even domain byte gives `Domain::UNIT`, which never fails, and the table values are forced finite;
  - an input is skipped only when a non-unit domain decodes to equal bounds or an overflowing span.
- **Fuzz reach figures, checked locally** (120 s with `LUT_RS_FUZZ_COUNTS=1`, 2.47M runs): mode A 12,229 of 1,907,093 (0.64%), mode B 151,668 of 190,059 (79.8%). This matches the builder's 0.5% and 79%.
- **Fuzz job timeout 40 to 60 minutes:** fine. The job name is byte-identical to `main`'s (`gate fuzz (parse targets, 10 minutes each, then the memory bound)`, same md5 at `origin/main` and `b474346`). **For the user:** the name no longer describes every target it runs (it now also runs `eval`). Renaming it is the user's call, because branch protection lists it.
- **Release run in the `test` gate:** present in `ci/gates.sh`, and both digests ran in release on both native legs (above).

### Other checks run

- **`just gates`:** exit 0. It runs fmt, clippy `-D warnings`, test (including the new release run), msrv on 1.90.0, nostd on thumbv7m, wasm-build, wasm-test under wasmtime, deny and zero-deps. Both digests passed in every test run, MSRV and wasm included.
- **`REQUIRE_ALL=1 ./ci/gates-selftest.sh`:** `gates-selftest: 32 passed, 0 failed, 0 skipped`, exit 0.
- **`just validate`:** pass (20 artifacts). **`just decisions-index --check`:** up to date (15 decisions).
- **`gh pr checks 79`:** 13 of 13 pass at `b474346`. That includes `gate fuzz` (job 147359853486) and `gates self-test` (job 147359853705).
- **Fuzz on CI** (job 147359853486): the `eval` target ran 600 s, `Done 2454592 runs in 601 second(s)`, 4,084 exec/s, 9,907 new units, peak RSS 468 MB, no crash. `eval` is in the `ci/gates.sh` loop after the three parse targets.
- **Fuzz locally:**
  - `LUT_RS_FUZZ_FAULT=panic` on `eval` goes red: `panicked at fuzz_targets/eval.rs:31:20`, libFuzzer `deadly signal`, non-zero exit;
  - a clean 120 s run had no crash (2,468,326 runs, peak RSS 723 MB).
- **Fuzz crate dependencies:** still only `libfuzzer-sys = "=0.4.13"`, plus the path dependency on `lut-rs`.
- **Test-before-implementation, from `git archive` copies:**
  - at `8eb1da5`, `tests/eval_3d.rs` does not compile (`unresolved import lut_rs::Interp`, `no method named eval`);
  - at `6fb921b` (stubs returning the input), the two unit tests fail on hand-computed bits;
  - `eval_digest_is_pinned` fails on the old literal (left `9955190568155072090`, which is `0x8A27_F113_AE33_C65A`);
  - all 13 `eval_3d` tests fail, each on its own assertion (a node entry, the clamped NaN result, the order bits, the 101.5 code average, the placeholder digest and affine constants of 0).
- **Independent reference:** `reference()` in `tests/eval_3d.rs` computes `t`, `s`, `i` and `f` and the seven lerps inline from DEC-006's wording. It imports only the public types and calls no `eval` step. `matches_reference` covers more than 100,000 inputs: it asserts `count >= 100_000` over five sizes and three domains, with 5,000 random plus 1,000 any-bits inputs plus 1,728 specials per table.
- **Decisions and dependencies:** `git diff origin/main...b474346 -- decisions/ Cargo.toml Cargo.lock fuzz/Cargo.lock` is empty. `#![forbid(unsafe_code)]` is still in `src/lib.rs`.

### Cost self-report

- **Tokens (total):** 10,700,000
- **Estimated USD:** null
- **Duration (minutes):** about 75
- **Source of the number:** transcript (`subagents/agent-aee8f5d014794449b.jsonl`, deduplicated by `message.id`, output at its maximum), floor: transcript sum of 67 deduplicated messages, 10,648,777, taken before the final commit, rounded up to 10.7M

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none beyond the builder's, all judged acceptable above.
- **Follow-up work identified:**
  - **For the user:** the brief's sentence that affine transforms baked into a 3D LUT are "reproduced exactly" is false. Only the dyadic grid subset holds; `docs/api-contract.md` records this.
  - **For the user:** the fuzz job's required-check name no longer covers the `eval` target.
  - **Optional wording:** the affine paragraph in `docs/api-contract.md` could add that the figures are maxima on that sample, not bounds for all inputs. 500,000 independent inputs reach 3.07e-7 at N = 2, against a pinned 2.65e-7.
  - **Optional:** fuzz mode A reaches `eval` on 0.6% of its inputs. Mode B carries the evaluation coverage, so this needs nothing now.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff did not say how to treat the "probe vs pinned" gap: a larger independent sample settled it.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The sandbox rejects any shell line containing the word "eval" (the builder said so too); the fuzz runs needed a script file.
3. **If you did this task again, what would you do differently?**
   — Run the exhaustive dyadic grid first; it turns a sampled claim into a proved one for under a minute of CPU.
4. **Which kind of context problem was the worst one above?**
   — none
