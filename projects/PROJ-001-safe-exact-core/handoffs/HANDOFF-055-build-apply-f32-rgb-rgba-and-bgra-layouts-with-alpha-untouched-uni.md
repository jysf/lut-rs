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
  id: HANDOFF-055
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-09
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-019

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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model)
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 17492414               # REAL combined count — what cost-audit reads
  estimated_usd: null              # no list rate for this model in docs/cost-tracking.md, so not priced
  duration_minutes: null
  branch: feat/spec-019-apply-f32
  pr: 95
  completed_at: 2026-12-09
  notes: "Re-summed by the orchestrator after the merge from the full build transcript (subagent file agent-aeae04752ec0edc2a, 98 messages, each message.id once with its largest output_tokens): 17,492,414, including the CI wait after the handback. The builder reported a floor of 11,144,656. estimated_usd is null because the per-model rates were not looked up."
  synced_at: 2026-12-09
---

# HANDOFF-055: `apply_f32`

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-019` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-019-apply-f32-rgb-rgba-and-bgra-layouts-with-alpha-untouched-uni.md`. Its "User decision" section fixes the blend. "Verified at design time" gives the probe's figures and each fact's file and line on `main` at `fe44422`; STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-019-build.md`
- **Shipped work to reuse:**
  - `Cube::eval` (`src/model/cube.rs`);
  - the error style in `src/error.rs`;
  - the digest and independent-reference style of `tests/eval_3d.rs` and `tests/eval_tetra.rs`.
  SPEC-015, SPEC-016 and SPEC-018 are archived under `specs/done/`, with their handoffs.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-006`: the numeric contract. Its strength bullet was amended in the design PR, with the user's approval, to name the exact ends at 0 and 1. It is read-only from here.
- `DEC-004`: the public API shape.
- `DEC-011`: public-friendly content.
- `DEC-012`: gates and CI structure.

Every decision, and the brief, is read-only in this cycle.

### Constraints that apply

- `no-unsafe-no-panics` and `numeric-contract-operations`: only `+ - * /`, comparisons and conversions; no `mul_add`, and nothing reordered.
- `zero-runtime-dependencies`.
- `test-before-implementation`: a separate tests-first commit, pushed, failing against the stub.
- `public-friendly-content`.

### Signals that apply

- `red-case-both-sides`, `equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`.
- `signed-zero-in-exactness-claims`: the strength 0 and 1 claims are bit for bit, so test them with `-0.0`, NaN payloads and ±inf.
- `tolerance-text-from-grep`: if any stated claim's wording changes, grep the rustdoc and test comments too.
- `sandbox-rejects-eval-word`: put any shell line containing that word in a script file.

## Expected Deliverables

- `src/apply.rs` with `Layout`, `Apply`, `Strength` and `Cube::apply_f32`, plus `ApplyError` in `src/error.rs`, the exports, the docs and the contract section, as the spec says.
- The tests in "Failing Tests", with `APPLY_F32_DIGEST` pinned on three platforms and the `eval` digests unchanged.
- A PR against `main` from branch `feat/spec-019-apply-f32`, with the description from `just pr-body SPEC-019 build`.

## Out of Scope

- `apply_u16`, `apply_u8`, quantisation, ffmpeg and the `apply_*` fuzz target (SPEC-020).
- Any change to `eval` or its digests.
- Editing any decision, the brief or a template, and renaming any CI job.
- Performance and parallelism.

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

- **Branch / PR:** `feat/spec-019-apply-f32`, https://github.com/jysf/lut-rs/pull/95
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** yes. `cargo test --locked`, `just gates` (fmt, clippy, test, msrv 1.90, nostd `thumbv7m-none-eabi`, wasm-build, wasm-test under wasmtime, deny, zero-deps), `just validate` and `just decisions-index --check` pass. No file under `decisions/` or the brief changed.

**Failing-first evidence.** Tests-first commit: `13d9a62a98c2224a596e8a59efb28a60b78f63a8` (pushed on its own), against a stub that runs both checks and writes nothing.

| Test | Against the stub |
|---|---|
| `apply_strength_one_equals_eval` (red) | pixel 0 stayed `[NaN, NaN, NaN]` where `eval` gives `[0.0, 0.5, 0.0]` |
| `apply_formula_inside_unit_interval` (red) | pixel 0 unchanged where the formula moves it |
| `apply_bgra_is_rgba_swapped` (red, through its `eval` assertion) | the `Bgra` pixel was unchanged, `eval([R, G, B])` blended is not |
| `apply_per_pixel_indexed_by_pixel` (red) | pixel 0 unchanged where the formula at its own value moves it |
| `apply_passes_interp` (red) | the buffer stayed the input, `eval(.., Tetrahedral)` is different |
| `apply_f32_digest_is_pinned` (red) | hash of the unchanged inputs, `0x921C89B667A5B2E5`, against the provisional 0 |
| `apply_clamp_matches_reference` (added, red) | pixel 0 unchanged where the reference clamp and blend move it |
| `apply_nonfinite_inside_is_nan` (added, red) | the strength 1 half: `buf[0]` stayed NaN, not finite |
| `apply_difference_overflow_is_nonfinite` (added, red) | the buffer stayed `[3e38; 3]`, finite |

Controls that pass against the stub, as the spec lists: `apply_strength_zero_is_identity`, `apply_unchanged_pixel_stays`, `apply_alpha_untouched`, `apply_pixels_independent`, `apply_length_errors`, `apply_errors_leave_buffer`, `apply_error_order`, `apply_empty_buffers`, `apply_error_display`, `apply_d1_ignores_interp`, plus `apply_public_shape`. All 20 tests pass on the implementation, in debug and release on the host.

**Digest.** `APPLY_F32_DIGEST = 0x147D_3FA7_0869_ABCC`, the same in debug and release on the host (aarch64 macOS), on MSRV 1.90 and under wasmtime (`wasm32-wasip1`). The `eval` digests are unchanged (`tests/eval_3d.rs`, `tests/eval_tetra.rs` untouched and passing). CI (run 48265935261, head `b9e42f2`), `apply_f32_digest_is_pinned ... ok` read from each job's log through `gh api .../jobs/<id>/logs`:
- job 148171399033, test on x86_64: debug (default, no default features, `std`) and `--release`;
- job 148171399065, test on aarch64: the same four runs;
- job 148171399007, wasm-test under wasmtime 51: debug and, added in this PR to `ci/gates.sh`, `--release --target wasm32-wasip1 --test apply_f32`;
- job 148171399237, msrv 1.90.0 (debug).
`ci/gates.sh` also gained `--test apply_f32` on the existing release line of the `test` gate and the wasm release run; no job name changed. The earlier run on `8680d68` had only the debug legs, which is why the release lines were added.

**Mutants** (`mutants.py` scratch script: each applied to `src/apply.rs`, `cargo test --test apply_f32`, then restored; 60 built).

Killed, with the first-killing tests in brackets:
- N1 literal formula with no exact ends (`strength_zero_is_identity`, `strength_one_equals_eval`, digest); N2a only the `s == 0` end (`strength_one_equals_eval`); N2b only the `s == 1` end (`strength_zero_is_identity`); N3 lerp with exact ends (`formula_inside_unit_interval`, `unchanged_pixel_stays`); N4a `(x + s*y) - s*x`, N4b lerp through f64, N4e `((1-s)*x) + (s*y)` (formula test and digest); N5a NaN as 1, N5b no clamp, N5c negatives kept, N5d clamp on the output (strength 0 and 1 tests, clamp test, digest); N6 BGRA without the swap; N7a alpha blended, N7b alpha canonicalised (`alpha_untouched`); N8 RGBA with stride 3 (`pixels_independent`, others); N9 per-pixel slice indexed by sample (`per_pixel_indexed_by_pixel`); N10 writes before the checks (`errors_leave_buffer`, alone); N11 check order swapped (`error_order`, alone); N12 slice compared with `px.len()` (`length_errors`, `errors_leave_buffer`); N13 `interp` dropped (`passes_interp`, formula test, digest).
- Clamp comparisons: `is_nan` removed (C1), `<= 0` to `>= 0` (C3), `>= 1` to `<= 1` (C5), the upper end returning `s` (C6), the lower end returning `s` (C7). The two exact ends: `s == 0` to `<` (E2) or `!=` (E6), `s == 1` to `>` (E4), `<=` (E5), and the `s == 1` end returning `x` (E7).
- Each check: length check removed (K2) or weakened to a remainder above 1 (K1), strength check removed (K3), `!=` to `<` (K4) or `>` (K5), `Length` reporting the wrong `len` (K6) or `channels` (K8), `StrengthLength` fields swapped (K7).
- Each layout arm: `Rgb` stride 4 (L1), `Rgba` stride 3 (L2), `Bgra` stride 3 (L3), `Rgba` read as BGR (L4), `Rgb` read as BGR (L5), a Bgra read swapped but written back unswapped (L6), green written with red's blend (L7), a blend using the wrong channel's `y` (L8).
- The control `apply_d1_ignores_interp`: shown red by D1, a mutant that makes a `Body::D1` cube write nothing under `Tetrahedral`.
- Per-value clamp skipped for per-pixel (P1) and for uniform (P2); per-pixel slice's first value used for every pixel (P3).

Survivors, all equivalent, with what I tried:
- **N4c** `x + ((y - x) * s)` and **N4d** `(s * (y - x)) + x`: a commutative reordering of one IEEE multiplication or addition, the same bits by construction (`commutative-mutant-not-a-kill`). Not counted as kills.
- **C2** clamp `<= 0` to `< 0`: after it, `0.0` and `-0.0` are kept as themselves, and `apply_pixel` leaves any `s == 0.0` (which `-0.0` is) untouched, so nothing observable moves. Inputs tried through `apply_clamp_matches_reference`: `0.0`, `-0.0`, a subnormal, `-1`, `-inf`, NaN. Second-fault pairing: C2 together with E2 (`s == 0` to `<`) is killed, but E2 is killed alone, so the pair adds nothing.
- **C4** clamp `>= 1` to `> 1`: `1.0` is kept as `1.0`, the same value. Same inputs tried (`1.0`, `0.999_999_94`, `1.000_000_1`, `f32::MAX`, `+inf`).
- **E1** `s == 0` to `s <= 0` and **E3** `s == 1` to `s >= 1`: `s` is already in [0, 1] when these run (the clamp is the only caller path), so the branches coincide. Tried with the clamp mutants N5b/N5c (which let out-of-range values through): those are killed alone.

**Proposed DEC-006 or brief wording.** None contradicted. One observation for the architect, not a change request: the DEC-006 "Determinism" bullet says no reliance on NaN payloads, and the formula inside (0, 1) on an infinite pixel (`inf - inf`) makes a NaN whose sign bit differs between x86_64 and aarch64. The digest therefore hashes a NaN colour sample as one value, and the tests compare an inside-strength NaN only through `is_nan()`; every other comparison is on bits. The contract section says which NaN is produced is not specified. This is a documented deviation from "bit-identical" for that one case, not from the digest itself.

### Cost self-report

- **Tokens (total):** in the `handback:` block above.
- **Estimated USD:** null: no list rate for `claude-sonnet-5-5` is recorded in `docs/cost-tracking.md`.
- **Duration (minutes):** not recorded by the harness.
- **Source of the number:** the agent transcript, deduplicated by `message.id`; a floor, since CI was still running when it was taken.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Three tests beyond the spec's list: `apply_clamp_matches_reference` (every clamp value through a reference clamp and the reference blend), `apply_nonfinite_inside_is_nan` and `apply_difference_overflow_is_nonfinite` (the two contract caveats, fact 3 and the overflow of `y - x`), and `apply_public_shape`. The first three are red against the stub; the spec's listed reds and controls behave as listed.
  - `apply_d1_ignores_interp` is a control (passes against the stub) as the spec says; it is shown red only by a mutant that makes a D1 body behave differently under `Tetrahedral`.
  - The digest hashes a NaN colour sample as one value (alpha samples are hashed as they are): see the DEC-006 note above. Without it the digest would differ between x86_64 and aarch64 wherever an infinite pixel meets a strength inside (0, 1).
  - `Apply`'s rustdoc carries a doctest.
- **Follow-up work identified:** SPEC-020 inherits the blend, the layouts and the check order. Its quantisation step must decide what a NaN colour result inside (0, 1) becomes.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The digest's "bit-identical on three platforms" together with "pixels including the specials" and a strength inside (0, 1): an infinite pixel gives `inf - inf`, a NaN whose bits are platform-defined, and DEC-006 says to rely on no NaN payload. The spec did not say how the digest should treat it, so I hashed a NaN colour sample as one value and said so.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No decision was missing. The DEC-006 "Determinism" bullet (no NaN payload) bears on the digest and was only reachable by reading the whole decision.

3. **If you did this task again, what would you do differently?**
   — Write the mutant runner before the implementation, so that the first run of every mutant happens on the tests-first commit's neighbour and the red/control table comes straight from it.

4. **Which kind of context problem was the worst one above?**
   — actionability
