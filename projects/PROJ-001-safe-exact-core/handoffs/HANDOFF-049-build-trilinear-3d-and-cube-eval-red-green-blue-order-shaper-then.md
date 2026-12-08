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
  id: HANDOFF-049
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5          # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 23500000           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 330
  branch: feat/spec-016-trilinear
  pr: 79
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "tokens_total is a floor: summed from the transcript before the final commit and the CI wait (116 deduplicated messages, 23,492,443). Re-sum after the session."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-049: Trilinear 3D and `Cube::eval`

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-016` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-016-trilinear-3d-and-cube-eval-red-green-blue-order-shaper-then.md`. "Verified at design time" gives each fact's file and line as read on `main` at `97f572a`. STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-016-build.md`
- **The technical brief:** `docs/brief/lut-rs-technical-brief.md`, "Numeric contract", which is normative.
- **Shipped SPEC-015** (`specs/done/`): the shared steps, the digest pattern and the bound pattern this spec extends.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-006`: the numeric contract. The trilinear order and the lerp form come from it.
- `DEC-004`: the data model. `Body` stays an exhaustive enum; `Interp` is `#[non_exhaustive]` by the user's decision of 2026-12-07.
- `DEC-008`: `no_std + alloc` and the API shape.
- `DEC-010` and `DEC-014`: fuzzing, its time budget, the pinned toolchain, and the fuzz crate's single dependency.
- `DEC-012`: gates, including `wasm-test` under wasmtime.

Every decision is read-only here.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `public-friendly-content`.

### Prior related work

- SPEC-015 (PR https://github.com/jysf/lut-rs/pull/75): `src/eval.rs`, `Lut1d::eval`, `tests/eval_1d.rs`, the aarch64 `test` leg.
- SPEC-010 and SPEC-011: the fuzz gate, the `LUT_RS_FUZZ_FAULT` hook and the gate self-test.
- Signals that apply:
  - `red-case-both-sides`;
  - `harness-red-end-to-end`;
  - `equivalence-needs-two-faults`;
  - `commutative-mutant-not-a-kill`.

## Expected Deliverables

- `Interp`, `Lut3d::eval`, `Cube::eval`, the trilinear step in `src/eval.rs`, and `tests/eval_3d.rs`, all as the spec says.
- The identity bound and the affine bound, measured, pinned by equality, and stated in `docs/api-contract.md` with the dyadic exact subset.
- `eval_3d_digest_is_pinned`, and `eval_digest_is_pinned` re-pinned with its new `-0.0` table. Both must pass on x86_64, aarch64 and wasm32 in CI, and in release on the two native legs.
- The `eval` fuzz target, in the `fuzz` gate.
- A PR against `main` from branch `feat/spec-016-trilinear`, with the description from `just pr-body SPEC-016 build`.

## Out of Scope

- Tetrahedral (SPEC-018), the OCIO oracle (SPEC-017), and `apply_*` and the integer paths.
- Editing any decision, the brief or a template.
- Renaming any CI job.
- Performance work.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-016-trilinear`, https://github.com/jysf/lut-rs/pull/79
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** Yes, with the notes under "Deviations". Two items are residue by design (an unreachable fallback arm and a wildcard-arm equivalent), listed below.
- **For `verify`:** not applicable (build).

### Failing first

- `cargo test --locked --test eval_3d` against the committed tests failed to compile: `unresolved import lut_rs::Interp` and `no method named eval found for &Lut3d` (commit `8eb1da5`).
- `eval_digest_is_pinned` in `tests/eval_1d.rs` with the new `-0.0` table and the old literal: left `9955190568155072090` (`0x8A27_F113_AE33_C65A`), right `7732842830155981789` (`0x6B50_9395_6B5F_A3DD`).
- Unit tests `trilinear_hand_computed` and `trilinear_order_is_red_then_green_then_blue` failed against a stub returning the fractions.
- With stubs returning the input (commit `6fb921b`), 12 of the 13 tests failed each on its own assertion (a node's entry, the clamped result, the order bits, the code average 101.5, the digest). `identity_bound_holds` passed against the stub because its placeholder constants were 0, so the placeholders were changed to the probe's figures and it then failed (left `Worst { abs_bits: 0, ulps: 0 }`).
- The five order alternatives are checked inside `order_and_pairing` to give other bits on each of the three pinned cases, so a case that stops discriminating fails the test.

### The bounds (measured with the test's own sets; no tuning)

Identity table over `Domain::UNIT`, sizes 2 to 65 plus 129 and 256, per size: every node coordinate and every cell midpoint on each axis (other channels from the xorshift), plus 20,000 xorshift triples (seed literal XOR N). Measured in release and debug, same figures.

| Class | max `\|out - in\|` | bits | max ULPs |
|---|---|---|---|
| N - 1 a power of two (2, 3, 5, 9, 17, 33, 65, 129) | 5.96e-8 = 2^-24 | `0x3380_0000` | 1 (every one of those sizes) |
| all other sizes (2..=65 plus 256) | 1.79e-7 = 3 * 2^-24 | `0x3440_0000` | 4 (at N = 8; 3 elsewhere; 2 at N = 4, 6, 7, 11) |

Compared with the probe: the power-of-two class matches (1 ULP, `0x33800000`). The other class matches in ULPs (4) but the largest absolute error is `0x34400000` (1.79e-7), not the probe's `0x34800000` (2.38e-7); the probe used 200,000 inputs per size, this set 20,000 plus the nodes and midpoints. Not tuned. N = 256 sets neither maximum (3 ULP, `0x34400000`), which is why the wasm32 run skips it (200 MB table) and still equals the constants.

Affine, `Lut3d::bake` with the table entries the f64 affine of each node rounded once to f32; 50,000 xorshift triples per size, max `|eval - affine_f64|`:

| N | max error | `f32` bits pinned |
|---|---|---|
| 2 | 2.652e-7 | `0x348E_6666` |
| 17 | 2.831e-7 | `0x3498_0000` |
| 33 | 2.503e-7 | `0x3486_6666` |
| 65 | 2.801e-7 | `0x3496_6666` |

The probe's figure was about 3.2e-7 (a different table and sample); same order.

**Dyadic exact result.** Coefficients `[[0.5, 0.25, 0.125], [0.125, 0.875, 0], [0.25, 0, 0.75]]` (rows sum to 0.875, 1, 1), offset 0, N = 2, 3, 5, 17, 33, 65 over the unit domain: 24,018 inputs (4,000 random multiples of `2^-10` per size plus three corner points), all bit-equal to the f32 affine result. No failure, so no stop.

### Digests (one literal each, for every platform)

- 1D `EVAL_DIGEST`: old `0x6B50_9395_6B5F_A3DD`, new `0x8A27_F113_AE33_C65A` (adds a `lo = 0` table `[-0.0, -0.0, -0.0], [0.5, 1.0, 0.25], [2.0, -0.0, 4.0]`).
- 3D `EVAL_3D_DIGEST`: `0x27BB_2836_2328_0340` (more than 60,000 inputs).

### CI (run 48025015360, head `904c988`)

- x86_64 `gate test (default, no default features, std)`: job 147335381823. Debug: `eval_digest_is_pinned` and `eval_3d_digest_is_pinned` ok three times. Release: `cargo test --locked --release --test eval_1d --test eval_3d` ok.
- aarch64 `... on aarch64`: job 147335381646, same, debug three times and release.
- wasm32 `gate wasm-test (wasm32-wasip1 under wasmtime)`: job 147335381534, both digests and `identity_bound_holds` ok.
- Also green: fmt 147335381546, clippy 147335381019, deny 147335381641, msrv 147335381710, nostd 147335381430, wasm-build 147335381407, zero-deps 147335381554, cost-capture 147335381488, self-test 147335381436 (21m14s).
- `gate fuzz`: the first run (job 147335381460) was cancelled at the job's `timeout-minutes: 40` while the `eval` target was running (parse, parse_structured and parse_write_parse had finished, 10 minutes each), because the added target needs about 10 more minutes. Fixed in this PR: `timeout-minutes: 60`; the job name is unchanged. The rerun's result and job id are in the PR and the final report.

### Fuzz

Local, `cargo +nightly-2026-07-11 fuzz run eval fuzz/corpus/eval tests/corpus/tier1 -- -max_total_time=660 -max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048 -print_final_stats=1` (macOS arm64): 12,422,042 runs in 661 s, 18,792 exec/s, 23,958 new units, peak RSS 608 MB, no crash. Inputs that reached `eval`, from the target's own counters (`LUT_RS_FUZZ_COUNTS=1`), at the last print before the end (11,084,949 + 915,051 of 12.42M): mode A 54,594 of 11,084,949 (0.5%; parse must accept the bytes), mode B 719,165 of 915,051 (79%). Planted fault: `LUT_RS_FUZZ_FAULT=panic` on the same target exits 77 with `panicked at fuzz_targets/eval.rs:31:20` (libFuzzer `deadly signal`).

### Mutants (script restores each file; `cargo test --no-fail-fast --lib --test eval_1d --test eval_3d`, plus `--doc` for the `Interp` one)

About 80 built. Killed:

- **Order (6 permutations other than red, green, blue):** all killed (`order_and_pairing`, `matches_reference`, digest, unit test, affine tests).
- **Each of the seven lerps' argument order swapped:** all seven killed. The `lerp(v1, v0, 1 - f)` form on red, green and blue: killed (digest and `matches_reference`; blue also `per_channel_domains`). Wrong fraction on a step (two): killed. Output clamp: killed. `a + f*(b-a)` lerp: killed.
- **Strides:** green and blue swapped, red slowest, red and green swapped, green stride `N*N` with blue `N`, green stride 1: all five killed (`corner_index`, `exact_nodes` and others).
- **Each `+ 1`:** 12 dropped (one per `1` in the seven corner calls) and 7 moved to a wrong axis: all 19 killed; the three `saturating_add` offsets removed: killed. Four swaps of positions in the corner array: killed.
- **Copied steps:** `map` reimplemented with `f32::clamp` and without the NaN rule on each axis (6): killed (`out_of_domain_and_specials`, `matches_reference`). `cell` reimplemented with cap `n - 1` on each axis (3): killed. Shared `cell` cap changed to `n - 1`: killed by 3D tests `exact_nodes`, `top_of_domain`, `per_channel_domains` and others, which shows the 3D path calls it. Shared `map` NaN rule dropped, reciprocal form: killed.
- **Cube:** 3D then shaper, shaper skipped, shaper output clamped to [0, 1] (killed only by `shaper_then_main`'s wide-domain half), D1 arm ignored, D3 arm ignored, Shaped arm ignored, D1 arm running the lerp twice, Shaped arm shaper only: all killed.
- **Output:** clamp to [0, 1]: killed. One-bit mutant (red output XOR 1): killed, digest included. Zero-sign-only mutant (`-0.0` to `+0.0`): initially survived the 3D digest; found by this mutant, fixed by adding the table of whole-channel `-0.0`/`+0.0`, the test `negative_zero_tables` and re-pinning; now killed by both. `Interp` without `#[non_exhaustive]`: killed by the new `compile_fail` doctest on `Interp` (and its passing twin).
- **1D follow-up closed:** `map` with `t <= 0.0` (turns `-0.0` into `+0.0`) fails `eval_digest_is_pinned` with the new table and passes it with the old table (checked both).
- **Not buildable:** a `mul_add` fused lerp does not compile in a `no_std` crate (`f32::mul_add` is in `std`); the contract forbids it and the gate keeps it out.

Survivors (residue):

1. Fallback arm `None => rgb` replaced by `[0.0; 3]`: unreachable (`i <= N - 2` on every axis, so all eight corners exist); no input can reach it. Equivalent by unreachability, not shown by a two-fault run.
2. A wildcard arm in the crate's own `match interp`: equivalent today with one variant. Checked by inspection that `Lut3d::eval` has no wildcard, and the doctest pins `#[non_exhaustive]` from outside; adding a variant in SPEC-018 turns the match into a compile error.

### Checks

- `just gates` (fmt, clippy, test incl. the new release run, msrv 1.90.0, nostd, wasm-build, wasm-test, deny, zero-deps): exit 0. `REQUIRE_ALL=1 ./ci/gates-selftest.sh`: 32 passed, 0 failed, 0 skipped (the first run without `~/.cargo/bin` on PATH reported toolchains missing; rerun with PATH). `just validate`, `just decisions-index --check`, `just cost-audit`: pass. No `unsafe`, no new dependency in the crate or the fuzz crate, no decision, brief or template edited, no CI job renamed.

### Cost self-report

- **Tokens (total):** 23,500,000 (floor: the transcript sum, 116 deduplicated messages, 23,492,443, taken before the final commit and the CI wait)
- **Estimated USD:** null
- **Duration (minutes):** about 330
- **Source of the number:** transcript, measured per docs/cost-tracking.md; a floor, because it was taken before my last commit and the CI wait finished.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The fuzz target's mode A passes the whole input to `parse` (first byte included), not "the rest": the tier-1 seed files start with `L` (even) and would otherwise be damaged. Mode B decodes finite floats and ordered domains so most inputs reach `eval`.
  - A `compile_fail` doctest on `Interp` was added so the `#[non_exhaustive]` mutant is killed.
  - The identity maximum for the other class is `0x3440_0000`, not the probe's `0x3480_0000`; same 4 ULP.
  - `identity_bound_holds` skips N = 256 on wasm32 only.
  - `.github/workflows/ci.yml`: the `fuzz` job's `timeout-minutes` went from 40 to 60 (four targets plus the build and the memory bound exceed 40 minutes); a comment there and one in `ci/gates.sh` say so. No job renamed.
- **Follow-up work identified:** the brief's "reproduced exactly" affine sentence needs the user's edit (api-contract records the true subset). SPEC-018 adds `Tetrahedral` as a compile error in `Lut3d::eval`'s match.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Whether mode A's `parse` input includes the first byte; and how to tell which bound ("2.38e-7 or 4 ULP") is expected for the other class.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The sandbox here rejects a command that both exports PATH and runs git, or mentions the word "eval" in a shell line; worth a line in the toolchain brief.

3. **If you did this task again, what would you do differently?**
   — Put a whole-channel `-0.0` table in the 3D digest from the start; the zero-sign mutant was the only survivor of consequence.

4. **Which kind of context problem was the worst one above?**
   — actionability
