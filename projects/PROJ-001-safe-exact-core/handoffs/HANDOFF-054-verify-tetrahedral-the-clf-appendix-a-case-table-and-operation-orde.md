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
  id: HANDOFF-054
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-018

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
  agent: claude-opus-5-5          # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved               # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 27755996           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 120
  branch: verify/spec-018
  pr: 90
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator after the merge from the full verify transcript (subagent file agent-a61eb5307f24fca4c, 131 messages, each message.id once with its largest output_tokens): 27,755,996, both rounds. The verifier reported a floor of 26,839,592. Round 1: punch list of 3 wording items (rustdoc and test comments missing the sign-of-zero exception) at cb02972. Round 2: APPROVED at da422c5. estimated_usd is null because the per-model rates were not looked up."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-054: Verify SPEC-018 (tetrahedral), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-018` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-018-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde.md`. Your checklist is "User decisions" (items 1 to 3), "Verified at design time", "Behaviour", "Results the tests pin", "Nearest wrong behaviour" (items 1 to 10), "Failing Tests", the acceptance criteria and "Verify plan".
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-053-build-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde.md`. Read the handback: the pinned figures, the per-file results, the mutants and the one survivor, the deviations, and the STOP the build hit (the sign of a zero).
- **DEC-006** (numeric contract; its tetrahedral bullet was amended in PRs #88 and #89) and **DEC-009** (oracles; the per-sample rule).
- `src/eval.rs`, `src/model/lut3d.rs`, `src/model/cube.rs`, `tests/eval_tetra.rs`, `docs/api-contract.md`, `fuzz/fuzz_targets/eval.rs`, `examples/oracle_samples.rs`, `oracle/per_sample.sh`, `oracle/oracle.py`, `oracle/selftest.sh`, `oracle/FINDINGS.md`, `.github/workflows/oracle.yml`, `ci/gates.sh`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-006, DEC-009, DEC-011, DEC-012. All read-only.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`, `public-friendly-content`, `provenance-and-clean-room` (CLF Appendix A is CC BY 4.0 and may be cited; OCIO is run, never read).
- **Signals to apply** (in `guidance/signals.yaml`): `red-case-both-sides`, `harness-red-end-to-end`, `harness-mutant-needs-pair`, `equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`, `tolerance-text-from-grep`, `sandbox-rejects-eval-word` (put any shell line containing that word in a script file).
- **User decisions (2026-12-08):** the weighted-sum form summed left to right and never fused; non-strict comparisons with red, then green, then blue taking precedence at a tie; and, after the build's STOP, the tie and neutral-axis claims hold "bit for bit except the sign of a zero result" (the form stays branch-free).

### Prior related work

- PR https://github.com/jysf/lut-rs/pull/90 at head `cb02972`. Commits, in order: `dcbf61b` tests first against an `Interp::Tetrahedral` stub (before the rebase it was `ae1e6c8`), `c3ca4ea` WIP implementation (stopped at the sign-of-zero STOP), `6444fb3` implementation, contract text, fuzz mode, oracle run and CI steps, `53cb78a` FINDINGS and the `ci/gates.sh` change, `cb02972` handback.
- The builder's CI evidence is from runs 48219093401 (gates) and 48219093384 (oracle). A later run (48224457323 and 48224457321) was in progress when this handoff was written; read the current state with `gh pr checks 90`.
- HANDOFF-052 (SPEC-017's verify) is the model for the oracle checks.

### How to run this round

**1. Mutants, all in this round,** each applied as a patch in your worktree and restored after:
- Every "Nearest wrong behaviour" item (1 to 10), with your own patches.
- Each of the five comparisons in the case selection: `>=` against `>`, and swapped operands.
- Each weight; each corner index in each of the six cases; each `Interp` arm; `Cube::eval` dropping `interp` for each body.
- The fuzz interpolation bit (bit 3 of the last input byte): fixed to trilinear, fixed to tetrahedral, and read from another bit. Decide whether the seed corpus reaches both modes.
- The oracle side: each of the four self-test faults, and the new hooks `LUT_RS_ORACLE_FAULT=slack-trilinear` and `PERSAMPLE_LUTRS_INTERP`.
- Re-run at least 8 of the builder's kills with your own patches.

**2. Inject at least two real faults** into `src/` that the oracle exists to catch, and run `oracle/per_sample.sh` with tetrahedral on real files (`harness-red-end-to-end`). At least CLF's literal strict tests, and tetrahedral returning trilinear. Record any that the oracle misses and why (the commutative reorders are expected misses).

**3. Apply the stop rule.** A survivor goes on the punch list only if it lets a wrong result pass, or lets two runners differ without failing. Record the rest as accepted residue, one line each.

**4. Judge the builder's claims and deviations:**
- **Test-before-implementation.** `dcbf61b` is the tests-first commit. Check it out, build it and confirm the builder's claim: 13 of 15 tests fail against the stub, each for its own reason, and the two that pass (`cube_d1_ignores_interp`, `tetra_ties_discriminate`) are intended controls.
- **The sign of a zero.** Confirm that zeros are normalised only in the tie, neutral-axis and zero-sign comparisons and nowhere else, that `tetra_zero_sign_pinned` pins the sign on the spec's examples, and that the contract and DEC-006 state the exception the same way. Re-run the exhaustive N = 2 check with your own code and confirm the differences are all in the sign of a zero.
- **The comparison mutants and the tie test.** The builder says a strict `>` in comparisons 1 to 5 is invisible to the tie test (zeros normalised) and is killed by the digest, the independent reference and, for comparisons 1 and 2, the pinned zero sign. Decide whether the tie test still proves the claim it is named for, given item 6's two-fault proof.
- **The one survivor** (the first two summands swapped). Apply `commutative-mutant-not-a-kill` and `equivalence-needs-two-faults`.
- **`Lut3d::eval_trilinear` became a shared `eval_with(rgb, reducer)`.** Confirm `eval::trilinear` and its digest are unchanged, and that trilinear output is bit-identical to `main`.
- **The pinned figures differ from the spec's probe.** Identity is 0 where N − 1 is a power of two and at most 2^-23 elsewhere; affine is 1.94e-7 to 2.26e-7 against the spec's probe figures of 1.30e-7 to 1.78e-7, because the sample differs. Confirm the contract calls them sample maxima and does not claim more.
- **`ci/gates.sh`** now runs `eval_tetra` in the release-mode digest step. Confirm the gates self-test still shows every gate red.
- **`oracle.yml`.** Confirm no job was renamed (byte-identical names to `main`), and that the slow-gate skip (`ci/slow-gates-needed.sh`) is unaffected.

**5. Re-measure independently.** Write your own tetrahedral from the spec's formula and case table, not by calling `eval::tetrahedral`. Recompute the identity, affine, tie and neutral-axis results, and compare with the pinned figures. For at least five files, including `tier2/resolve_shaper_3d_17`, `tier1/out_of_range`, `tier1/number_1e37`, `tier1/shaper_3d_reversed` and `tier2/iridas_acescg_to_srgb_17`, compute e, the exact fraction and `slack_used` with your own script from the raw `.f32` files, and compare with the ORACLE lines and FINDINGS.

**6. CI.** Read each oracle job's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. Confirm both `PERSAMPLE` lines (`interp=trilinear` and `interp=tetrahedral`) show `files=50 pass=50` on all four runners, and that the trilinear line equals SPEC-017's. Read each test leg's log for `eval_tetra_digest_is_pinned`, debug and release, on x86_64 and aarch64, and debug on wasm32.

**7. The DEC-006 text.** Confirm the amended tetrahedral bullet matches the code, the contract and the tests, word for word on the form, the case table and the zero-sign exception. The builder proposes no DEC-009 or brief wording; check that no measured figure contradicts them (`tolerance-text-from-grep`). Suggest exact corrections if any; do not edit a decision or the brief.

**8. Also check:**
- **Gates:** `cargo test --locked`; `just gates`; `just validate`; `just decisions-index --check`; `oracle/run.sh selftest`; `oracle/per_sample.sh --selftest`; `oracle/per_sample.sh` in native mode; `gh pr checks 90`.
- **No dependency and no decision edit:** `git diff origin/main...cb02972 -- decisions/ Cargo.toml Cargo.lock docs/brief/` is empty.
- **The public API:** what `src/lib.rs` now exports, and whether `Interp` stays documented and `#[non_exhaustive]`.
- **Cost:** the builder's figure is a floor and the orchestrator re-sums it. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing DEC-006, DEC-009, the brief or any decision (the user's).
- `apply_*`, integer paths and ffmpeg (SPEC-019 and SPEC-020), performance, and making the oracle jobs required checks.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict.

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent (verifier, round 1).*

### Execution notes

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/90 at head `cb02972` (local branch `verify/spec-018`); nothing pushed.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** Yes for the code, tests, oracle, gates and contract. One problem remains: two doc comments in `src/` and two test comments still say "same bits" or "bit for bit" for ties and the neutral axis, without the sign-of-zero exception the user decided on (item 3). That is the punch list.
- **For `verify`:** round 1 ⚠ PUNCH LIST (3 wording items); round 2 ✅ APPROVED at `da422c5`

### Verdict: PUNCH LIST

1. **`src/model/lut3d.rs` lines 118 to 120, the public rustdoc of `Lut3d::eval`.** It says "A point on the face between two tetrahedra gives the same bits whichever is taken, and on the neutral axis (`r = g = b`) the result is the linear step between the two diagonal corners." That is false in the sign of a zero, and it contradicts DEC-006 and user decision 3. Input for the tie: an N = 2 unit table whose corners 0 to 7 hold `-0, +0, -0, -0, -0, +0, -0, -0` (the second example in `tetra_zero_sign_pinned`), at `f = (0.5, 0.5, 0.25)`. The red-first tetrahedron gives `+0.0`; the green-first one gives `-0.0`. Input for the neutral axis: `signed_lut(2, UNIT)` at `[0, 0, 0]`. Tetrahedral gives `+0.0` where `lerp` gives `-0.0` in green and blue. Suggested text: "A point on the face between two tetrahedra gives the same result whichever is taken, and on the neutral axis (`r = g = b`) the result is the linear step between the two diagonal corners; both hold bit for bit except the sign of a zero result (DEC-006)."
2. **`src/eval.rs` lines 140 to 143, the doc comment of `eval::tetrahedral`.** It has the same unqualified claims: "At a tie either adjacent tetrahedron gives the same bits, ... which is [`lerp`]". The inputs are those of item 1. Suggested change: "...gives the same result, bit for bit except the sign of a zero result (a zero weight times a negative corner is `-0.0`)..." and "...which is [`lerp`] between `c000` and `c111` up to the sign of a zero result."
3. **`tests/eval_tetra.rs` line 552 (`tetra_ties_zero_signs_exhaustive`) and line 637 (`tetra_neutral_axis_is_lerp`).** The comments say "the same bits, signs of zero included" and "bit for bit", but both tests compare with `nbits`, which normalises zeros. The same exhaustive set does contain sign differences, which my check confirms (see "Independent reference"). Change the comments to "the same bits after the sign of a zero is normalised (DEC-006); the sign itself is pinned in `tetra_zero_sign_pinned`."

Round 2 needs only a doc and comment check plus `cargo test --locked`. Nothing in the numeric behaviour, the tests' logic, the digest or the oracle changes.

### Round 2: ✅ APPROVED at `da422c5`

- **What changed.** The builder pushed `da422c5` to `feat/spec-018-tetrahedral`, and I merged it into `verify/spec-018`. `git diff cb02972 da422c5` touches only:
  - `src/eval.rs`, in the doc comment of `eval::tetrahedral`;
  - `src/model/lut3d.rs`, in the rustdoc of `Lut3d::eval`;
  - `tests/eval_tetra.rs`, in the comments of `tetra_ties_zero_signs_exhaustive` and `tetra_neutral_axis_is_lerp`;
  - the HANDOFF-053 note.

  No code line, constant or assertion changed.
- **Punch items 1 to 3: fixed.**
  - `Lut3d::eval` now says "both hold bit for bit except the sign of a zero result (DEC-006)".
  - `eval::tetrahedral` says the same, with the mechanism (`-0.0 + +0.0` is `+0.0`) and a pointer to `tetra_zero_sign_pinned`.
  - Both test comments say they compare with zeros normalised (`nbits`), and point to `tetra_zero_sign_pinned`.
  - The wording agrees with DEC-006 line 44 and `docs/api-contract.md`.
- **Checks.**
  - Local: `cargo test --locked` (eval_tetra 16/16, all suites ok) and `just gates` exit 0.
  - `gh pr checks 90` at `da422c5`: every completed check passes. Still pending at approval: `gate fuzz`, `gates self-test`, `oracle container self-test` and `oracle native self-test (macos-15)`.
  - The fuzz job at `cb02972` (148032610330) was cancelled by the push, not failed.
  - All round-1 evidence carries over, because `src` changed only in comments.
- **Ship prompt.** `specs/prompts/SPEC-018-ship.md` says to merge once every check is green. No DEC-006, DEC-009 or brief wording needs changing.

### Mutants (my own patches; `cargo test --locked --no-fail-fast --lib --test eval_tetra --test eval_3d --test eval_1d`; each restored)

56 mutants: 55 killed and 1 survivor.

- **Comparisons (10).** Each of the five, made strict and with swapped operands. Every swapped-operand mutant is killed widely (the case table, the hand tests, ties and the digest). A strict `>` is killed only by `tetra_matches_independent_reference` and `eval_tetra_digest_is_pinned`, plus `tetra_zero_sign_pinned` for comparisons 1 and 2. This is consistent with the claim: at a tie the adjacent tetrahedron gives the same value, and only a zero's sign moves.
- **CLF literal strict chain (ties to t6).** Killed by the tie test, the CLF-literal test, the zero-sign tests, `tetra_ties_discriminate` and the digest.
- **Corners (16).** Both middle corners of each of the six cases (12), including spec item 4, t4's `c2` taken as t5's. Also t4's `a` and `b` swapped, t2's `b` and `c` swapped, `c000` and `c111` swapped in the destructuring, and green and red swapped in the destructuring. All are killed by the case table, the reference and the digest.
- **Channel wiring (2).** The blue channel using `b2` for `b1`, and `c1`'s red and green swapped. Both killed.
- **Weights (8).** `a-1` and `1-b` for `1-a`; `b-a` and `a-c` for `a-b`; `c-b` and `a-c` for `b-c`; `b` and `1-c` for `c`. All killed.
- **Weight formed after its product (3),** for `w0`, `w1` and `w2`. All killed by the reference, the tie test and the digest.
- **Summation (5).**
  - Right to left, in pairs, reversed, and the last two summands swapped: all killed by the digest, the reference and the tie test. The neutral-axis test does not see them, as the spec says.
  - **Survivor:** the first two summands swapped, `(w1*p1 + w0*p0) + ...`. It is equivalent by construction, because IEEE addition is commutative for any operands. NaN cannot arise, since the entries and weights are finite (`commutative-mutant-not-a-kill`). Accepted residue.
- **Fused multiply-add (`f64` emulation).** Killed by the digest, the reference, the neutral-axis test and the tie test.
- **Difference expansion, both term orders.** Killed by the tie, neutral-axis, reference and digest tests.
- **Green before red with the difference form (two faults).** The tie test fails, so this is killed. The difference form alone already fails the tie test, so the pairing adds little. The real equivalence evidence for item 6 is my value check: there are zero value differences between admissible tetrahedra (below). Precedence alone is not bit-equivalent, because the sign of a zero moves, and it is killed by `tetra_zero_sign_pinned`, the reference and the digest. So no equivalence claim is needed.
- **Output clamped.** Killed.
- **`Interp` arms (4).** Tetrahedral to trilinear, trilinear to tetrahedral, both swapped, and tetrahedral returning the input: all killed. The second is killed by the `eval_3d` digest and reference too.
- **`Cube::eval` (2).** Shaped dropping `interp` is killed by `cube_eval_shaped_passes_interp` and the digest. D3 dropping `interp` is killed only by `cube_d1_ignores_interp`'s D3 part, which is one test but enough.
- **Builder's kills re-run with my own patches:** clf-literal, all 10 comparisons, t4 `c2` as t5's, weights, weight-after-product, sums, fused, difference ×2, `Interp` arms and `Cube` shaped. That is well over 8.

**Fuzz interpolation bit** (`eval` target, nightly-2026-07-11, cargo-fuzz 0.13.2, 40 s each, in a detached worktree):

| Case | Result |
|---|---|
| clean | green, 163,608 executions (the machine was loaded) |
| fault in the tetrahedral red channel (`* INFINITY`) | red after 11 executions |
| same fault, bit fixed to trilinear | green, 401,521 executions |
| fault in the trilinear red channel | red after 10 executions |
| same fault, bit fixed to tetrahedral | green, 501,851 executions |
| either fault, bit read from bit 2 | red after about 10 executions |
| `LUT_RS_FUZZ_FAULT=panic` | red |

The bit matters in both directions. Reading another bit is equivalent for coverage, because both modes are still reached; that is accepted residue. The seed corpus reaches both modes: 68 tier-1 files end in `0x0A` and 1 in `0x0D` (both tetrahedral), and 1 ends in `'1'` (trilinear). Most seeds therefore start tetrahedral, and trilinear is reached through one seed and mutation. Accepted residue: trilinear was red in under a second.

**Oracle side** (`per_sample.sh --interp tetrahedral` on one file, natively; each next to a passing control):

| Fault | Effect |
|---|---|
| (a) real fault: slack always trilinear | shaper file, exit 1, `max_rel` (slack_used 50, one component over) |
| (a) hook `slack-trilinear` live | same, exit 1 |
| (a) hook neutralised (parsed as `Fault::None`) | exit 0, so the self-test case would go red |
| (b) real fault: D1 asked for tetrahedral | `identity_1d_17`, exit 2, `harness` |
| (c) header fix reverted (1D wins) | `shaper_3d_reversed`, exit 2, `harness` |
| (d) real fault: lut-rs always trilinear | iridas, exit 1, `max_rel`, max 0.120 |
| (d) hook `PERSAMPLE_LUTRS_INTERP=trilinear` live | same, exit 1 |
| (d) hook neutralised | exit 0, so the self-test case would go red |

Each harness mutant is paired with its real fault (`harness-mutant-needs-pair`).

- **Thin margin, accepted residue:** `persample_tetra_slack_wrong_interp` is red by one component (51 to 50 slack uses, one over). It is red, but only just.

### Real faults injected into `src/`, end to end (`oracle/per_sample.sh --interp tetrahedral`, native, all 50 files)

| Fault | Result | Files that fail |
|---|---|---|
| CLF literal strict tests | exit 1, 42/50 | `out_of_range` (4.0), `number_1e37` (1.0), `number_negative_zero` (1.0), `number_leading_zeros` (0.857), `number_leading_dot` (0.5), iridas (0.056), resolve_3d (0.053), `green_to_white` (0.013) |
| Tetrahedral returns trilinear | exit 1, 41/50 | the eight above plus `resolve_shaper_3d_17` (iridas 0.120) |
| Difference expansion, path order | exit 1 | `number_1e37`, e = 1 |
| Difference expansion, reversed order | exit 1 | `number_1e37`, e = 1 |
| Summation right to left | **missed** | — (worst 1.27e-4, slack 53) |
| Precedence green before red | **missed** | — |
| Fused (`f64` FMA) | **missed** | — |
| `Cube::eval` shaped drops `interp` | exit 2, `harness` | the example's `base == cube.eval` assertion on `tier1/shaper_3d` |

- **Expected misses.** The three missed faults are commutative or rounding-only, as expected (`commutative-mutant-not-a-kill`). The digest and the reference pin them.
- **Observation, pre-existing from SPEC-017 and not a punch item.** With CLF literal, `resolve_shaper_3d_17` has max e 17.6 but passes. Its slack is worked out through the same faulty table, so the slack absorbs it. The spec's fact 3 counted it among 9 failures, and the harness shows 8. The fault is still caught on 8 other files.

### Independent reference and re-measurement

My own Rust crate is written from DEC-006 and the spec's formula: my own `map` and `cell`, my own corner fetch, and the case selection as a *stable descending sort* of the axes. That is a different formulation from the spec's case table; I checked that the two are equivalent on every tie pattern. It does not call `eval::tetrahedral`.

- **Reference:** 2,880,000 inputs bit-identical to the library. Tables: N = 2, 3, 4, 7, 16, 17, 33, 65; three domains including per-channel ones; random, any-bits, ±0 and subnormal entries. Inputs: any-bits, the neutral axis, and in and out of domain. Of these, 2,073,561 differ from trilinear.
- **Exhaustive N = 2:** each corner in {-0, +0, -1, +1}, and f in {0, 0.25, 0.5, 1}³, on three channels. That is 4,194,304 evaluations, with 0 library and reference mismatches. Across 7,864,320 (input, admissible order) pairs: 7,642,496 have the same bits, 221,824 differ in the sign of a zero only, and **0 differ in value**. Neutral axis against `lerp`: 46,080 of 262,144 differ in zero sign only, and 0 in value.
- **Random ties:** N = 2 to 65 on tables with ±0 entries, 4,200,008 pairs. 97,326 differ in zero sign only, and 0 in value. Neutral axis: 46,051 of 350,002 differ in zero sign only, and 0 in value.
- **Identity:** 200,000 inputs per N, for N = 2 to 65, 129 and 256. The maximum is 0 for every N − 1 a power of two. For other sizes the maximum is **1.79e-7** (N = 19, 24, 35, 37, 39, 42, 43, 44, 47, 50), above the pinned 1.19e-7 = 2^-23. N = 8 and 14 give 1.19e-7.
- **Affine** (same matrix and offset, 500,000 inputs): 2.44e-7 (N = 2), 2.41e-7 (17), 2.41e-7 (33), 2.38e-7 (65), 2.29e-7 (129). The pinned values are 1.94e-7 to 2.26e-7.
- **What the two figures mean.** Both are higher on a larger sample, as expected for sample maxima. The contract calls them "maxima on that sample, not proofs", so it claims no more than was measured. No correction is needed. The ship step may add one note that a larger sample reaches 1.79e-7 and 2.44e-7.
- **Dyadic:** my own dyadic matrix on the 2^-10 grid, N = 2 to 65, 350,000 inputs, 0 inexact.
- **Trilinear unchanged:** 2.4M trilinear evaluations (`Lut3d::eval` and shaped `Cube::eval`, any-bits and in-domain inputs, N = 2 to 64) are byte-identical between `main` (`2695633`) and `cb02972`. Same SHA-1, `81921453…`. `tests/eval_3d.rs` and `tests/eval_1d.rs` are untouched by the diff.
- **Per file, tetrahedral, native macOS arm64.** These are my own e, exact and slack_used, computed in Python from the raw `.f32` files and not using `oracle.py`. All agree with the ORACLE lines and FINDINGS:

  | File | max e | p99 | exact | slack_used |
  |---|---|---|---|---|
  | `resolve_shaper_3d_17` | 1.26898e-4 | 4.9306e-6 | 0.551432 | 51 |
  | `out_of_range` | 1.78814e-7 | | 0.962891 | 0 |
  | `number_1e37` | 0 | | 1.0 | |
  | `shaper_3d_reversed` | 0 | | 1.0 (body=shaped, OCIO tetrahedral) | |
  | iridas | 1.19209e-7 | | 0.848307 | |
  | `identity_1d_17` | 0 | | 1.0 (OCIO asked for linear) | |

### Test before implementation

`dcbf61b` was built in a detached worktree. 13 of its 15 tests fail against the stub, each for its own reason. `cube_d1_ignores_interp` and `tetra_ties_discriminate` pass, and both are intended controls. `per_sample.sh --interp tetrahedral` exits 2 with `unknown_interp`. The builder's claim holds. Two failures come from a provisional constant, not from the stub's value: the identity "other" class expected 1 ULP and the stub gave 0. `tetra_zero_sign_pinned` was added after user decision 3, after the STOP, which is expected.

### Claims and deviations judged

- **Sign of a zero.** `nbits` is used only in `tetra_ties_same_bits`, `tetra_ties_zero_signs_exhaustive` and `tetra_neutral_axis_is_lerp`. Every other comparison is on raw bits. `tetra_zero_sign_pinned` pins both examples (the neutral origin and the f = (0.5, 0.5, 0.25) tie). The contract and DEC-006 state the exception the same way. The `src/` docs do not, which is the punch list.
- **Comparison mutants and the tie test.** The tie test checks the library against every admissible order's weighted reduction with zeros normalised. That proves the claim it is named for: the admissible tetrahedra agree in value. It is not meant to pin the precedence, which is pinned by the bit-for-bit reference, the digest and the zero-sign test.
- **`eval_with`.** It is the same map, cell and fetch, passed a `fn` pointer. Trilinear is byte-identical, as above.
- **Pinned figures.** These are sample maxima, as above.
- **`ci/gates.sh`.** The release step now includes `--test eval_tetra`. The gates self-test shows 32 passed, 0 failed, 0 skipped (jobs 148014564836 and 148032610341). Accepted residue, pre-existing: the release digest step has no red case of its own.
- **`oracle.yml`.** Only steps were added, and no job `name:` changed. `ci/slow-gates-needed.sh` is not in the diff.
- **Public API.** `src/lib.rs` exports `eval::Interp` as before. `Interp` stays `#[non_exhaustive]` and documented, and both doctests (wildcard and compile_fail) gained `Tetrahedral`.
- **No dependency or decision edit.** `git diff origin/main...cb02972 -- decisions/ Cargo.toml Cargo.lock docs/brief/` is empty.

### CI read (head `cb02972`, runs 48224457323 gates and 48224457321 oracle)

- **Test legs.** x86_64 (148032547838) and aarch64 (148032547871) each run `eval_tetra_digest_is_pinned ... ok` three times in debug and once in `--release` (the `--test eval_1d --test eval_3d --test eval_tetra` step). wasm32 (148032547806) passes in debug.
- **Oracle jobs:**

  | Job | Runner | trilinear (worst, slack_used) | tetrahedral (worst, slack_used) |
  |---|---|---|---|
  | 148032547511 | container | 8.55112e-05, 71 | 1.26958e-4, 54 |
  | 148032547819 | ubuntu-24.04 | 8.55112e-05, 71 | 1.26958e-4, 54 |
  | 148032547892 | macos-15 | 8.55112e-05, 70 | 1.26898e-4, 51 |
  | 148032547750 | ubuntu-24.04-arm | 8.52942e-05, 70 | 1.26898e-4, 51 |

  Every job has `files=50 pass=50` on both lines. The trilinear lines equal SPEC-017's (HANDOFF-052) plus `interp=trilinear`. Each job prints `oracle selftest` and `per_sample selftest: all cases passed`, and `header_reader_order` and the `persample_tetra_*` cases print ok.
- **Pending.** The 10-minute fuzz gate (148032610330) was still pending when I wrote this. The builder's run 48219093401 fuzz job passed.

### Local gates

All green: `cargo test --locked`, `just gates`, `just validate`, `just decisions-index --check`, `oracle/run.sh selftest` (99 ok, including `header_reader_order`), and `oracle/per_sample.sh --selftest`. Native `per_sample.sh` gives trilinear `worst=8.55112e-05 slack_used=70` and tetrahedral `worst=0.000126898 slack_used=51`, both 50/50. `gh pr checks 90` is all pass except the fuzz job, which is pending.

### DEC-006, DEC-009, the brief and the contract

- **DEC-006 line 44** is identical, character for character, to the spec's "Decision edit". The form, the case table and the zero-sign exception all match the code and `docs/api-contract.md`. No correction.
- **The DEC-006 explanation of the zero sign.** "a zero weight times a negative corner is `-0.0` and `-0.0 + +0.0` is `+0.0`" explains the mechanism correctly: a sign difference arises only when the running sum is a zero.
- **DEC-009.** Unaffected.
- **The brief.** Line 443 ("tetrahedral is exact on the neutral axis for neutral-preserving LUTs") is not contradicted, because `-0.0 == +0.0` as values. No brief wording needs changing.
- **The contract.** Correct, and it scopes the identity and affine figures as sample maxima.

### Cost self-report

- **Tokens (total):** 26839592 (both rounds; floor, see notes)
- **Estimated USD:** null
- **Duration (minutes):** about 120
- **Source of the number:** harness transcript `subagents/agent-a61eb5307f24fca4c.jsonl`, each message.id counted once at its largest `output_tokens`, input + cache creation + cache read + output. It was measured before the final handback edits and commit, so it is a floor.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier.
- **Follow-up work identified:** none new. The two observations (the shaper slack absorbing a gross fault, and the release digest step having no red case of its own) predate SPEC-018.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff asks to confirm that "the contract and DEC-006 state the exception the same way". It does not mention the rustdoc in `src/`, which is where the stale claim survived.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Grep every "same bits" and "bit for bit" in the diff first. A user-changed claim has to be chased into every doc comment, not only the contract.

4. **Which kind of context problem was the worst one above?**
   — none
