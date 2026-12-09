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
  id: HANDOFF-053
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 39146000               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-018-tetrahedral
  pr: 90
  completed_at: 2026-12-09               # YYYY-MM-DD
  notes: "Re-summed by the orchestrator after the merge from the full build transcript (subagent file agent-ab5680b2757f756bc, 148 messages, each message.id once with its largest output_tokens): 39,146,000. It covers both build sessions (stopped at the sign-of-zero STOP line, resumed after the user chose option A) and the round-2 wording fix at da422c5. The builder reported a floor of 30,794,635. estimated_usd is null because the per-model rates were not looked up."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-053: Tetrahedral interpolation

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-018` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-018-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde.md`. Its "User decisions" section fixes the form and the tie rule. "Verified at design time" gives the probe's figures and each fact's file and line on `main` at `d79a228`; STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-018-build.md`
- **Shipped work to reuse:**
  - SPEC-015's `map`, `cell` and `lerp` (`src/eval.rs`);
  - SPEC-016's `Lut3d::corners`, its tests, independent reference, bounds and digests (`tests/eval_3d.rs`);
  - SPEC-017's oracle (`examples/oracle_samples.rs`, `oracle/per_sample.sh`, `oracle/oracle.py`).
  All three specs are archived under `specs/done/`, with their handoffs.
- **CLF Appendix A** (provenance P-04, CC BY 4.0), `docs.acescentral.com/clf/specification`: the six tetrahedra. You may read it. OCIO is run as a tool and never read.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-006`: the numeric contract. Its tetrahedral bullet was amended in the design PR, with the user's approval, to name the weighted-sum form and the tie rule. It is read-only from here.
- `DEC-009`: the per-sample OCIO rule (relative above magnitude 1, 1e-6, the 2 ULP shaper slack).
- `DEC-011`: public-friendly content.
- `DEC-012`: gates and CI structure.

Every decision, and the brief, is read-only in this cycle.

### Constraints that apply

- `no-unsafe-no-panics` and `numeric-contract-operations`: only `+ - * /`, comparisons and conversions; no `mul_add`, and nothing reordered.
- `zero-runtime-dependencies`.
- `test-before-implementation`: a separate tests-first commit, pushed, failing against stubs.
- `oracles-shown-red`: every comparison has a fault that fails and a control that passes.
- `provenance-and-clean-room`, `public-friendly-content`.

### Signals that apply

- `red-case-both-sides`, `harness-red-end-to-end`, `harness-mutant-needs-pair`, `equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`.
- `sandbox-rejects-eval-word`: put any shell line containing that word in a script file.

## Expected Deliverables

- `Interp::Tetrahedral`, the reduction, the `Lut3d::eval` arm, and the docs and contract text, as the spec says.
- The tests in "Failing Tests". The tetrahedral digest is pinned on three platforms, and both existing digests are unchanged.
- The fuzz target covering both interpolations.
- The oracle changes: `run`'s interpolation argument, `per_sample.sh --interp tetrahedral`, the header-reader order fix, the `oracle.yml` steps, and the FINDINGS table from the container job.
- A PR against `main` from branch `feat/spec-018-tetrahedral`, with the description from `just pr-body SPEC-018 build`.

## Out of Scope

- Any change to trilinear or to its digest.
- `apply_*`, integer paths and ffmpeg (SPEC-019 and SPEC-020).
- Editing any decision, the brief or a template, and renaming any CI job.
- Performance.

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

- **Branch / PR:** `feat/spec-018-tetrahedral`, https://github.com/jysf/lut-rs/pull/90
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** yes. The one wording the build could not meet as the first spec wrote it (tie and neutral-axis exactness "bit for bit") was changed by the user on 2026-12-08 (option A: "except the sign of a zero result"); the tests and the contract text follow that. No wasm32 release-mode run exists (the wasm test leg is debug only, as for SPEC-016); the digest is bit-identical in debug on wasm32 and in debug and release on x86_64 and aarch64.

### Cost self-report

- **Tokens (total):** 30794635
- **Estimated USD:** null (no price table applied)
- **Duration (minutes):** about 240, over two sessions
- **Source of the number:** harness transcript (`subagents/agent-ab5680b2757f756bc.jsonl`), each message.id once, largest `output_tokens`, input + cache creation + cache read + output. It was taken before the last commits, so it is a floor.

### Failing-first evidence

- Tests-first commit: `dcbf61b` (pre-rebase SHA `ae1e6c8`), pushed; the rebase onto main at `2695633` rewrote it.
- Against the stub (`Interp::Tetrahedral => rgb`), 13 of 15 Rust tests failed, each for its own reason: the case table (the input instead of 35.625), the CLF-literal case (the input instead of 40.5), ties, the exhaustive zero-sign test, neutral axis and neutral channels (stub outputs differ), the 100k reference test and the specials test (the stub passes NaN where the clamp gives 0), the dyadic exactness test, the identity bound (class 0 against the provisional pin), the affine bound, the digest (not the provisional 0), and the shaped cube. Two passed on purpose: `cube_d1_ignores_interp` (control) and `tetra_ties_discriminate` (it checks the difference form and CLF-literal against the library, which differ from the stub).
- Oracle: `oracle/run.sh selftest` failed at `header_reader_order` ("3D before 1D was not read as 3D"); `per_sample.sh --selftest` failed at `persample_control` (no `interp=` in the summary); and every new tetrahedral case reached `reason=unknown_interp`, exit 2, because the driver rejected `--interp tetrahedral` (checked for iridas, the shaper file, `identity_1d_17`, `shaper_3d_reversed` and `identity_2`).

### Results

- **Identity** (SPEC-016's sample; N = 2 to 65, 129, 256): exactly 0 where N - 1 is a power of two (2, 3, 5, 9, 17, 33, 65, 129); for the other sizes, at most `2^-23 = 1.19e-7` (`0x3400_0000`), 3 ULP (trilinear: 5.96e-8 and 1.79e-7). The pins are `IDENTITY_POW2 = {0, 0}` and `IDENTITY_OTHER = {0x3400_0000, 3}`.
- **Affine** (SPEC-016's tables, N = 2, 17, 33, 65): `0x3450_0000` (1.94e-7), `0x3473_3333` (2.26e-7), `0x3470_0000` (2.24e-7), `0x3469_999A` (2.18e-7); the dyadic subset is exact. The probe's own sample gave 1.30e-7 to 1.78e-7; these figures are on the test's sample and are not comparable one to one.
- **Ties:** 120,000 ties (N = 2, 3, 5, 17, 33; two tables; each pair kind with the third fraction above and below) and the exhaustive N = 2 corner check over {-0, +0, -1, +1}: no difference in value, bits equal after normalising zeros. The sign rule is pinned in `tetra_zero_sign_pinned` (the red-first tetrahedron gives `+0.0` where the green-first one gives `-0.0` on the f = (0.5, 0.5, 0.25) example).
- **Neutral axis:** equal to `lerp(c000, c111, f)` on 180,000 inputs (three tables per size, N = 2 to 65), bits equal after normalising zeros. Equal channels hold on neutral-preserving tables, on every input.
- **Digest:** `EVAL_TETRA_DIGEST = 0x8062_2DE1_C8E1_2D0A`; the trilinear and 1D digests are unchanged.
- **Per-file OCIO, tetrahedral:** all 50 files pass on all four runners. Worst file without a shaper: `tier1/out_of_range.cube` at max e 1.79e-7 (macOS and aarch64; 1.19e-7 or lower in the container and on ubuntu-24.04). Shaper file `tier2/resolve_shaper_3d_17.cube`: raw max e 1.27e-4, `slack_used` 54 of 1,536 (3.5%) in the container and on ubuntu-24.04, 51 (3.3%) on macOS and aarch64. `tier1/shaper_3d_reversed.cube` passes (max e 0). Trilinear is unchanged (`slack_used` 71 in the container, 70 on macOS and aarch64). The table is in `oracle/FINDINGS.md`.
- **STOP conditions:** the sign-of-zero STOP hit before the user's decision (reported earlier, fixed by option A). After it, none: no file without a shaper over 1e-6, the shaper file under 10%, `shaper_3d_reversed` passes, no tie or neutral-axis difference in value. `persample_tetra_slack_wrong_interp` does fail with `max_rel`, so that case needed no STOP.
- **Self-tests:** `oracle/run.sh selftest` (with `header_reader_order`) and `oracle/per_sample.sh --selftest` (with the new cases `persample_tetra_control`, `persample_tetra_lutrs_trilinear[_control]`, `persample_tetra_slack_wrong_interp[_control]`, `persample_tetra_d1_linear`, `persample_tetra_d1_asked_tetrahedral`, `persample_header_order`, `persample_interp_in_summary_*`, and two tetrahedral run checksums) pass natively and in all four oracle jobs.

### CI (run 48219093384 for the oracle, 48219093401 for the gates; head 53cb78a)

- Test legs: x86_64 job 148014489648 (debug three times plus release), aarch64 job 148014489718 (same), wasm32 job 148014489817 (debug). `eval_tetra_digest_is_pinned ... ok` in each.
- Oracle jobs: container 148014370635, macos-15 148014370893, ubuntu-24.04 148014370998, ubuntu-24.04-arm 148014371008. Each prints `PERSAMPLE ... interp=trilinear` and `PERSAMPLE ... interp=tetrahedral`, and passes both self-tests.
- Gates self-test job 148014564836; fuzz job 148014564914.

### Mutants (`cargo test --locked --no-fail-fast --lib --test eval_tetra --test eval_3d --test eval_1d`, then `--doc`; each restored)

54 mutants of the build; 53 killed and 1 survivor:

- **CLF literal strict tests** (ties to the last case): killed by the tie test, the CLF-literal test and the digest.
- **The five comparisons**, each strict and each with swapped operands (10): all killed. A swapped operand is killed by the case table and the hand tests. A strict `>` is killed only by the digest, the independent reference and, for the first two comparisons, `tetra_zero_sign_pinned`, because at a tie it picks the adjacent tetrahedron, which gives the same value (the claim itself) but can differ in the sign of a zero or in the last bit of non-neutral outputs (see the equivalence note below).
- **Each corner** (12 corner choices, plus c000, c111, the order of a, b): all killed by the case table and the digest.
- **Each weight** (`1 - a` as `a - 1` and `1 - b`; `a - b` as `b - a` and `a - c`; `b - c` as `c - b` and `a - c`; `c` as `b` and `1 - c`): all killed; and the three weights-after-product forms (`a*p - b*p`): killed by the digest and the reference.
- **Summation:** right to left, pairs, and the reversed order: killed by the digest. The neutral-axis test does not see them, as recorded (two non-zero terms commute). **Survivor:** swapping the first two summands of the sum (`(w1*p1 + w0*p0) + ...`) is equivalent by construction (addition is commutative) and is not a kill.
- **Fused sum** (f64 emulation of a fused multiply-add): killed by the digest, the reference and the neutral-axis test.
- **Difference expansion**, both term orders: killed by the tie test, the neutral-axis test and the digest.
- **Green before red at a tie** (the first comparison strict) alone: killed, not equivalent in bits. The tie test normalises zeros and cannot see it (the claim), but the digest, the independent reference (bit for bit) and the pinned sign do. With the difference expansion as a second fault (`equivalence-needs-two-faults`), the tie test also fails: killed.
- **`Interp` arms:** tetrahedral to trilinear, trilinear to tetrahedral, swapped, tetrahedral returning the input: all killed (the first by the digest, the case table and the CLF-literal test; the second by the existing `eval_3d` tests).
- **`Cube::eval`:** shaped drops `interp` (killed by `cube_eval_shaped_passes_interp` and the digest); D3 drops `interp` (killed by `cube_d1_ignores_interp`'s D3 part).
- **Output clamped, blue channel using another corner:** killed.
- **Fuzz mode byte:** with a fault inside the tetrahedral reduction (red channel times infinity), the fuzz target goes red in under a second with the real byte and runs clean (609,306 executions in 40 s) when the byte is mutated to always pick trilinear. A clean run is 451,239 executions in 40 s. `LUT_RS_FUZZ_FAULT=panic` goes red.
- **Oracle side:** slack worked out with trilinear (`persample_tetra_slack_wrong_interp`, `max_rel`), OCIO asked for tetrahedral on a 1D file (`persample_tetra_d1_asked_tetrahedral`, exit 2, `reason=harness`, with ocio-eval's refusal in the output), the header-reader fix reverted (`header_reader_order` fails; and `persample` on `shaper_3d_reversed` exits 2 `harness`), and lut-rs trilinear against OCIO tetrahedral (`persample_tetra_lutrs_trilinear`, `max_rel`), each next to a passing control.
- **Equivalence note:** an individual strict `>` in comparisons three to five is not detected by the tie test (it picks the adjacent tetrahedron, same value up to a zero's sign). It is detected by the bit-for-bit digest and reference, so no equivalence needs to be claimed.

### Verify round 2 (punch list)

Three wording items, each missing the sign-of-zero exception: the public docs of `Lut3d::eval`, the doc comment on `eval::tetrahedral` (which now also says the zero term can be `-0.0` and flip the sign of a zero sum), and two comments in `tests/eval_tetra.rs` (now saying the tests compare with zeros normalised and pointing to `tetra_zero_sign_pinned`). Comments and docs only; no code or constants changed.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `ci/gates.sh`: the release-mode digest step now also runs `eval_tetra` (the spec asks for the digest test in debug and release; the step only listed `eval_1d` and `eval_3d`).
  - `Lut3d::eval_trilinear` became `eval_with(rgb, reduce)`, shared by both arms (map, cell and corner fetch are not duplicated); `eval::trilinear` and its digest are untouched.
  - The fuzz target picks the interpolation from bit 3 of the last input byte (not the first byte, whose low bits already pick the mode and are fixed by the seed files).
  - `LUT_RS_ORACLE_FAULT=slack-trilinear` and `PERSAMPLE_LUTRS_INTERP` are new self-test hooks.
  - Two Rust tests passed against the stub (see above).
  - The identity "other sizes" class is 3 ULP and 1.19e-7 on the test sample, not the probe's 1.19e-7 with an unstated ULP; the affine maxima (1.94e-7 to 2.26e-7) are above the probe's 1.30e-7 to 1.78e-7 because the sample differs.
- **Follow-up work identified:** none new.
- **Proposed DEC-009 or brief wording:** none; no measured figure contradicts them. The brief's identity expectation for N - 1 a power of two (exact) now holds for tetrahedral on the sample.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The neutral-axis and tie claims said "bit for bit" on "any table", which is false in the sign of a zero on tables with `-0.0` entries; the spec's own probe tables did not show it. A one-hour exhaustive check at N = 2 would have found it at design time.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The gates script lists the release digest tests by name, which is a place to touch for each new digest.

3. **If you did this task again, what would you do differently?**
   — Write the exhaustive corner/zero-sign check first, as part of the tests-first commit, and keep long edits in script files from the start (the sandbox refuses long heredocs).

4. **Which kind of context problem was the worst one above?**
   — fidelity
