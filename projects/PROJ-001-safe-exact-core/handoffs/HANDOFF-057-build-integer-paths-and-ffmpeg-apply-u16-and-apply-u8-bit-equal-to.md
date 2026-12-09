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
  id: HANDOFF-057
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-09
  status: completed                # pending | accepted | completed | rejected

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
  status: blocked                  # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 29318049           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-020-integer-paths
  pr: #101
  completed_at: 2026-12-09         # YYYY-MM-DD
  notes: "Floor: measured live before the CI wait and the final commit (121 deduplicated messages, 376,439 output tokens, cache reads dominate). estimated_usd and duration_minutes not measured."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-057: Integer paths and ffmpeg

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-020` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-020-integer-paths-and-ffmpeg-apply-u16-and-apply-u8-bit-equal-to.md`.
  - Its "User decisions" section fixes the ffmpeg bound and the excluded files.
  - "Verified at design time" gives the probe's figures, and each fact's file and line on `main` at `6f8e490`. STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-020-build.md`
- **Shipped work to reuse:**
  - `Cube::apply_f32` and its private helpers (`src/apply.rs`, SPEC-019);
  - the digest and independent-reference style of `tests/apply_f32.rs`;
  - the harness pattern of `oracle/per_sample.sh` and `examples/oracle_samples.rs` (SPEC-017);
  - `oracle.py`'s `gen-image`, `ffmpeg-apply` and `compare` (SPEC-004);
  - the `eval` fuzz target and the fuzz gate (SPEC-016).
  SPEC-004, SPEC-016, SPEC-017 and SPEC-019 are archived under `specs/done/`, with their handoffs.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-006`: the numeric contract, including the integer-paths bullet. It is unchanged.
- `DEC-009`: oracle policy. Its tolerance bullet's ffmpeg row was amended in the design PR, with the user's approval.
- `DEC-010`: fuzzing.
- `DEC-004`: the public API shape.
- `DEC-011`: public-friendly content.
- `DEC-012`: gates and CI structure.

Every decision, and the brief, is read-only in this cycle.

### Constraints that apply

- `no-unsafe-no-panics` and `numeric-contract-operations`.
- `zero-runtime-dependencies`.
- `test-before-implementation`: a separate tests-first commit, pushed, failing against the stubs.
- `public-friendly-content`.

### Signals that apply

- `red-case-both-sides`: the `compare-floor` edge cases.
- `equivalence-needs-two-faults` and `commutative-mutant-not-a-kill`: the spec names three mutants expected to be equivalent, and each needs the evidence it names.
- `disclose-test-edits`: list every test changed after the tests-first commit, with the reason.
- `signed-zero-in-exactness-claims`: the quantiser's `-0.0` and the strength ends.
- `sandbox-rejects-eval-word`: put any shell line containing that word in a script file.

## Expected Deliverables

- `Cube::apply_u16` and `Cube::apply_u8` in `src/apply.rs`, the docs and the contract section.
- `tests/apply_int.rs`, with `APPLY_INT_DIGEST` pinned on three platforms and the existing digests unchanged.
- `oracle/per_image.sh` with its self-test, `oracle.py compare-floor`, `oracle/ffmpeg_exclusions.tsv` and `examples/oracle_image.rs`.
- The oracle workflow steps, and the `PERIMAGE` lines from both modes in `oracle/FINDINGS.md`.
- The `apply` fuzz target in the fuzz gate.
- A PR against `main` from branch `feat/spec-020-integer-paths`, with the description from `just pr-body SPEC-020 build`.

## Out of Scope

- Fast integer paths, SIMD and performance.
- `u8` against ffmpeg, and ffmpeg interpolations other than trilinear, tetrahedral and `lut1d` linear.
- Any change to `eval`, `apply_f32` or their digests.
- Editing any decision, the brief or a template, and renaming any CI job.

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

- **Branch / PR:** `feat/spec-020-integer-paths` / #101
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** no: the per-image oracle fails on x86_64 for `tier1/number_1e37.cube` (a STOP, see "CI"). Everything else passes locally and in the test legs.
- **Tests-first commit:** `5d1f437` (stubs and failing tests). Implementation `f86b349`; mutation follow-up `2dfd3b4`.
- **`APPLY_INT_DIGEST`:** `0x30A6_BDDE_8709_5A54` (FNV-1a, u16 as 2 LE bytes, u8 as 1 byte). Pinned in the tests-first commit from the reference path; the library agrees.
- **Red at tests-first (against stubs that write nothing):** `apply_int_round_half_up`, `apply_int_table_moves_pixels`, `apply_int_saturates`, `apply_int_strength_one_equals_eval`, `apply_int_alpha_untouched`, `apply_u8_equals_f32_then_quantise_all_values`, `apply_u16_equals_f32_then_quantise_random`, `apply_int_bgra_is_rgba_swapped`, `apply_int_digest_is_pinned` (got 0x7DCE1E35832FFA41), `apply_u16_full_red_range`, and unit test `quantise_non_finite`. Controls green against the stubs: `apply_int_errors`, `apply_int_errors_leave_buffer`, `apply_int_strength_zero_is_identity`, `apply_int_digest_reference_agrees`. The `compare-floor` self-test cases (low_below, high_above, both_sides, nonfinite, length, outside, badfile) and the driver cases that need the real floor were red against a stub that always passes.
- **Tests edited after tests-first:**
  - `apply_int_round_half_up`: the 1D constant table is not constant at interior points (lerp), so the table assertion became `eval([0.0;3])` and `eval([1.0;3])` and the pixels `[[0,0,0],[max;3]]`.
  - Added after: unit test `quantise_adds_in_f32`; self-test `compare_floor_extremes`; and, from the mutation pass, `compare_floor_both_violated`, a `compare_floor_nonfinite` outside-count check, `perimage_codes_zero`, `perimage_codes_one` (needs the new `LUT_RS_ORACLE_FAULT=codes_up:<n>`), `perimage_ffmpeg_refused`.
- **PERIMAGE lines (macOS arm64, local; CI lines are under "CI"):**
  - `PERIMAGE files=40 pass=40 worst_low=-0.021232 worst_high=1.017063 worst_file=tier1/out_of_range.cube excluded=10 interp=trilinear`
  - `PERIMAGE files=40 pass=40 worst_low=-0.036797 worst_high=1.024241 worst_file=tier1/out_of_range.cube excluded=10 interp=tetrahedral`
- **Mutants:** every item in "Nearest wrong behaviour", every quantiser comparison, every check, every layout arm, every compare-floor comparison and the harness constants were built.
  - Killed on the first run: N1a, N1b, N2, N3, N5, N6a, N6b, N8a, N8b, N10, N11, Q4, Q6, Q7, Q8, Q9, Q10, Q11 to Q15, C1 to C7, L1 to L6, F3 to F7, F9 to F13, F15, H12a to c, H14a, b, H15, H17, H18, H19, H21 to H23, E1 to E4.
  - Survived the first run and killed after adding a test: F8 (`compare_floor_both_violated`), F14 (`compare_floor_nonfinite` outside count), H16 (`perimage_codes_one`), H24 (`perimage_ffmpeg_refused`), and F1/F2 were found equivalent (below).
  - Equivalent, with evidence (scratch programs outside the repo, exhaustive over all 4,294,967,296 f32 bit patterns for max 255 and 65535):
    - N4a (clamp y first), N4b (clamp after rounding), Q1 (no NaN check), Q2 (`||` to `&&`), Q3 (`<=` to `<`), Q5 (`>=` to `>`): 0 patterns differ, alone and in all 15 subsets of the four independent ones (30 runs, 0 differences). Cause: Rust's saturating `as u32` cast sends NaN and negatives to 0 and the top branch is a clamp. The whole quantiser is `((q + 0.5) as u32).min(max)`.
    - N7 (strength 0 still evaluated and quantised) and N9 (alpha converted and written back): the round trip `quantise(v / max) == v` holds for all 256 and 65536 values; with tables of +-f32::MAX entries and a huge domain, 1,184,256 strength-0 samples (0 non-finite outputs, 0 differ).
    - F1 and F2 (`v < 0` to `<=`, `v > scale` to `>=` in the clamp): the clamp returns the same value at the boundary (0 or scale), so no input differs.
  - Second-fault check: the 15-subset runs above pair the equivalent quantiser mutants with each other, and the N7 run carries a second fault in the table (+-f32::MAX entries, huge domain). I did not run the equivalent mutants combined with a separate behavioural fault (such as Q4 or N2); those faults are each killed alone, so this is a gap in the evidence, not a measured result.
  - Residue: H20 (`DIFFERS_MIN_OUTSIDE` 1000 to 0) survives. Every `differs` file in the set has at least 131,052 samples outside, and every `refused` file has 0 outside, so no file sits between 0 and 1000. The threshold only guards against a handful of stray samples; it has no case in the 50 files.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 29,318,049 (floor; basis `transcript`: 121 deduplicated messages of this agent's transcript, each message counted once with its largest output, 376,439 output tokens, cache reads dominate)
- **Estimated USD:** null (not priced)
- **Duration (minutes):** null (not measured)
- **Source of the number:** the agent's transcript, measured before the final CI wait and the last commit

### CI

**STOP: the oracle jobs on x86_64 fail the per-image check.** Per the build prompt, a container or ubuntu-24.04 measurement of `x - b` outside [-0.05, 1.05] is a STOP, so nothing was changed to make it pass.

- Oracle run 48431734117 (push/PR), jobs: container self-test 148759845570 (fail), native ubuntu-24.04 148759845290 (fail), native ubuntu-24.04-arm 148759845640 (pass), native macos-15 148759845700 (pending when this was written). Dispatch run 48431737112 was started too.
- Both failing jobs print the same line:
  `PERIMAGE files=40 pass=39 worst_low=-0.023212 worst_high=65535.000000 worst_file=tier1/number_1e37.cube excluded=10 interp=trilinear`
  and for that file `u16 max=65535 p99=65535 exact=0.661336 reason=max_codes` and `floor n=196608 min_d=-0.005859 max_d=65535.000000 outside=65535 reason=floor_high`.
- The file has one corner entry `1e37 0 0` in a 2x2x2 table. lut-rs saturates the large result to 65535; ffmpeg on x86_64 gives codes about 65535 lower (0) for 65535 samples. The aarch64 Linux and local macOS arm64 ffmpeg agree with lut-rs. My reading, not verified: ffmpeg's float to u16 conversion of a huge value behaves differently per CPU (an x86 conversion overflow), so the platform difference is in ffmpeg, not in lut-rs. The per-sample f32 check passes for this file everywhere.
- The `--selftest` steps pass on all legs. The ubuntu-24.04-arm PERIMAGE lines: trilinear `files=40 pass=40 worst_low=-0.023212 worst_high=1.026481 worst_file=tier1/out_of_range.cube`; tetrahedral `files=40 pass=40 worst_low=-0.047389 worst_high=1.024241 worst_file=tier1/out_of_range.cube`.
- Not run after the failure (the trilinear step stopped the job before the tetrahedral step on x86_64): tetrahedral on x86_64.
- CI run 48431734060: all test legs green (x86_64 job 148759845611, aarch64 148759845320, msrv 148759845595, nostd 148759845363, wasm-test 148759845539, wasm-build 148759845573, clippy, fmt, deny, zero-deps). The `gate fuzz` job 148759922931 and the gates self-test 148759922921 were still running when this was written, so the `apply` fuzz run was not read.
- Decision needed from the orchestrator: either `tier1/number_1e37.cube` joins the exclusions as a `differs` file (it would count 11 excluded and 39 kept, which changes the spec's 40/10 expectation and DEC-009's list), or the bound is reworked for huge table values. Neither is mine to choose.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `tier1/whitespace_padding.cube` and `tier1/keyword_case.cube` are 3D files of size 2, not 1D as the spec's fact 2 says. ffmpeg's `lut3d` refuses them ("3D LUT is empty"); `lut1d` says "1D LUT is empty". The `refused` expectation and the 36/4 split of the 40 compared files still hold. The reason text in `oracle/ffmpeg_exclusions.tsv` was corrected.
  - Proposed DEC-009 wording (not applied, decisions are read-only): where it says ffmpeg "reads a valid 1D file as empty (2)", say instead that `lut3d` refuses a valid 3D file of size 2.
  - Test-only hook `LUT_RS_ORACLE_FAULT=codes_up:<n>` added to `examples/oracle_image.rs` for the mutation pass.
- **Follow-up work identified:** none.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's fact 2 named two files as 1D that are 3D. Also, the f32 edge (`0.49999997 + 0.5` rounds to 1.0) and the interior lerp of a constant 1D table only showed up as test failures.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — That Rust's saturating cast makes several quantiser comparisons equivalent mutants, so the expected-equivalent list needed the exhaustive evidence worked out rather than assumed.

3. **If you did this task again, what would you do differently?**
   — Write the mutant runner and the exhaustive scratch programs before the harness, and add the self-test cases the mutants asked for (both-violated, outside count, refused kept file) in the first pass.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — fidelity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
