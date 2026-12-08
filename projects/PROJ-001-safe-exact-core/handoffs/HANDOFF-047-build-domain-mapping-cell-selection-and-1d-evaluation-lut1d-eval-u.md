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
  id: HANDOFF-047
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: completed                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-015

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
  status: completed                   # completed | blocked | rejected
  agent: claude-sonnet-5-5                    # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                    # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 15706097             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 21
  branch: feat/spec-015-eval-1d
  pr: 75
  completed_at: 2026-12-07              # YYYY-MM-DD
  notes: "Re-summed by the orchestrator after the PR merged from the build subagent's full transcript (96 messages, each message.id once at its largest output_tokens), including the CI wait. estimated_usd left null: list rates not available."                  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-047: 1D evaluation and the shared evaluation steps

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-015` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-015-domain-mapping-cell-selection-and-1d-evaluation-lut1d-eval-u.md`. "Verified at design time" gives each fact's file and line as read on `main` at `1578f05`; STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-015-build.md`
- **The technical brief:** `docs/brief/lut-rs-technical-brief.md`, "Numeric contract". Normative.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-006`: the numeric contract. Its Decision now fixes the lerp form (one sentence added in the design PR). Every operation and its order in this spec comes from it.
- `DEC-004`: zero runtime dependencies.
- `DEC-008`: `no_std + alloc` and the API shape.
- `DEC-012`: gates, including `wasm-test` under wasmtime.

Every decision is read-only here.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `public-friendly-content`.

### Prior related work

- SPEC-003 (`specs/done/`): `Lut1d`, `Domain`, `axis()` and `bake`.
- `tests/platform_canary.rs`: the `black_box` pattern for platform-bit tests.
- Signals that apply:
  - `red-case-both-sides`: one red case per side of every comparison and per prefix of every filter;
  - `harness-red-end-to-end`;
  - `equivalence-needs-two-faults`.

## Expected Deliverables

- `Lut1d::eval`, the shared `map`, `cell` and `lerp` steps, and `tests/eval_1d.rs`, as the spec says.
- The measured node bound, pinned in `node_bound_holds` and stated in `docs/api-contract.md`.
- `eval_digest_is_pinned` green on x86_64, aarch64 (`ubuntu-24.04-arm`, a new `test` matrix leg) and wasm32 in CI with one literal.
- A PR against `main` from branch `feat/spec-015-eval-1d`, with the description from `just pr-body SPEC-015 build`.

## Out of Scope

- 3D evaluation, `Interp`, `Cube::eval`, the shaper and the `eval` fuzz target (SPEC-016).
- `apply_*` and integer paths.
- Editing any decision, the brief or a template.
- Performance work.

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

### Execution notes

- **Branch / PR:** `feat/spec-015-eval-1d`, https://github.com/jysf/lut-rs/pull/75
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** Yes. Deviations are listed below.
- **For `verify`:** not applicable.

**Failing first (commit 6710404).** Before any stub, `cargo test --test eval_1d` did not compile: 21 errors, `E0599 no method named eval found for struct Lut1d` and the missing `map`/`cell` support functions. Against a stub `eval` that returns its input, and stubs for `map` (returns `x`), `cell` (returns `(0, t)`) and `lerp` (returns `a`), all 10 tests in `tests/eval_1d.rs` failed for their own reasons (for example `exact_nodes` got `[0, 0, 0]` where the node bits were `[1056964608, 3212836864, 1900671690]`; `signed_zero_exception` got `+0.0` where `-0.0` was expected; `eval_digest_is_pinned` and `node_bound_holds` failed against placeholder constants), and all 8 new unit tests in `src/eval.rs` failed.

**The node bound (measured, pinned in `node_bound_holds`, stated in `docs/api-contract.md`).** Every N in 2..=4097 plus 65,536, three domains (`[0,1]`, `[-0.125,1.25]`, `[0,1000]`), every node `k`, fed through the real shared `map` and `cell`. The cell was always `k` or `k - 1` (the test panics otherwise).

| Domain | max `d`, N in 2..=4097 | max `d`, N = 65,536 | pairs with `d != 0` (all sizes) |
|---|---|---|---|
| `[0, 1]` | `0x39000000` = 2^-13 (1,024 eps) at (2052, 1054) | 0 (every node exact) | 633,998 |
| `[-0.125, 1.25]` | `0x39800000` = 2^-12 (2,048 eps) at (2051, 2049) | `0x3B800000` = 2^-8 (32,768 eps) at (65536, 47744) | 2,057,104 |
| `[0, 1000]` | `0x39C00000` = 1.5 * 2^-12 (3,072 eps) at (3440, 1862) | `0x3B800000` = 2^-8 at (65536, 38016) | 795,913 |

Overall maximum `d` = `0x3B800000` = 2^-8 = 32,768 * `f32::EPSILON`. The worst pair is (65536, 47744) on `[-0.125, 1.25]`, tied with (65536, 38016) on `[0, 1000]`. The large value at N = 65,536 is the `f32` coordinate quantum against a small cell, not a defect. Run time in debug is about 0.6 s on the host and 0.9 s under wasmtime for the whole test file, so nothing is gated by `cfg(target_arch)`. The test pins six per-domain, per-range values plus the overall maximum, all by equality.

**The digest.** `eval_digest_is_pinned` pins `0x6B50_9395_6B5F_A3DD` (FNV-1a over output bits, more than 30,000 inputs). One literal. All three platforms ran it and passed (PR run 47988762323):

| Platform | Job | Job id | Evidence in the log |
|---|---|---|---|
| x86_64 | `gate test (default, no default features, std)` | 147215578223 | `uname -m` = `x86_64`; `test eval_digest_is_pinned ... ok` in each of the three runs (default, no default features, std) |
| aarch64 | `gate test (default, no default features, std) on aarch64` (`ubuntu-24.04-arm`) | 147215578247 | `uname -m` = `aarch64`; `test eval_digest_is_pinned ... ok` in each of the three runs |
| wasm32 | `gate wasm-test (wasm32-wasip1 under wasmtime)` | 147215578108 | `test eval_digest_is_pinned ... ok` |

Extra: the same literal passed on macOS arm64 (host), on MSRV 1.90 and on wasmtime locally. It was shown red on a one-bit mutant (below). An earlier literal (`0x3AFC_4C66_602B_A7C5`) was replaced before the PR: the digest table gained adjacent `-0.0` entries after the `lerp-plus-zero` mutant survived the digest. No platform ever disagreed.

**Mutants.** Applied to `src/eval.rs` and `src/model/lut1d.rs`, run with `cargo test --no-fail-fast` over the lib, `eval_1d`, `table_types` and `platform_canary`, then restored (the script is in the untracked scratch area). 40 mutants: 36 killed, 4 equivalent survivors.

- Map, killed: reciprocal `(x - lo) * (1 / span)` (unit test `map_divides_by_the_span`, digest, reference, node bound); distributed `x / span - lo / span` (digest, reference, node bound); an extra factor; the reciprocal form through an f64 emulation of a fused multiply; `f32::clamp` (NaN passes); `min(1).max(0)` then the NaN test (NaN goes to 1); `max(0).min(1)` (the `-0.0` bits); NaN checked after the clamp; NaN test dropped; NaN test alone; lower `<` against `<=` (the `-0.0` bits); lower bound `< -1`; upper `> 1` against `> 2`; upper clamp dropped; NaN to 1.
- Cell, killed: no cap (cell past the table); cap `n - 1`; cap `n - 3`; plain `n - 2` and plain `n - 1` (debug overflow in `cell_with_a_degenerate_size_does_not_panic`); `f` from the uncapped floor; `s = t * n`; `f` plus 0.0 (`-0.0` bits).
- Lerp, killed: `a + f * (b - a)` (`top_of_domain`, digest, reference, `signed_zero_exception`, unit test); swapped roles `a * f + b * (1 - f)`; two f64-emulated fused forms; output clamp; `+ 0.0` on the result (`signed_zero_exception`, unit test, reference and, after the table change, the digest); `1 - f` dropped.
- Wiring, killed: `i + 1` replaced by `i`; `hi` or `lo` taken from channel 0; channel-0 table entries for `a` or for `b`; the one-bit mutant (add `f32::EPSILON` to a channel when `f > 0.5`): `eval_digest_is_pinned` fails, and so do `exact_nodes`, `matches_reference`, `out_of_domain_and_specials`, `signed_zero_exception` and `top_of_domain`.
- Survivors, all equivalent: (1) `t > 1.0` against `t >= 1.0`: at `t == 1` both give 1.0. (2) The upper and lower branches swapped in order: the predicates are disjoint (NaN fails both comparisons). (3) The lerp terms added in the other order, `(b * f) + (a * (1 - f))`: IEEE addition is commutative bit for bit for finite operands, so the spec's "fails the digest where it matters" cannot happen. (4) `(a * (1 - f)) - (b * -f)`: `b * -f` is exactly `-(b * f)`, so this is the same addition. Second-fault inputs tried against each: NaN, `-0.0`, `+-inf`, `lo`, `hi` and their next floats, signed-zero and subnormal table entries, 1e30 entries, and the 105,600 reference inputs. None differs.
- Residue, not mutants: "reuse" (the three steps inline in `eval`) is structural; `src/eval.rs` holds them as `pub(crate)`, `eval` calls them, and `node_bound_holds` calls the same `map` and `cell` through `__test_support`. The bound's `<=` against equality and the digest over values against bits are test-side choices: the test asserts equality on seven constants and the digest hashes `to_bits()`. A per-platform constant is excluded by there being one literal in one file.

**Checks run.** On the host: `cargo test --locked`, `just gates` (fmt, clippy `-D warnings`, test x3, msrv rustc 1.90.0, nostd, wasm-build, wasm-test under wasmtime, deny, zero-deps) exit 0, `just validate`, `just decisions-index --check`, `just cost-audit`. On the PR, the 11 gate jobs and the cost-data job were green when this was written; see the PR for the fuzz and gates self-test jobs.

### Cost self-report

- **Tokens (total):** in the `handback:` block. Measured from my transcript, each `message.id` once, largest `output_tokens`, input + cache creation + cache read + output. A floor: taken before the last commit and the CI wait.
- **Estimated USD:** null. I do not have the list rates of the model that ran, and an invented figure is worse than none.
- **Duration (minutes):** about 21, first tool call to the handback commit.
- **Source of the number:** transcript.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `src/lib.rs` `__test_support` gains two thin wrappers, `map` and `cell`, over the `pub(crate)` steps, so that `tests/eval_1d.rs` (an integration test) measures the node bound through the real shared steps. `lerp` has no wrapper. All three steps stay `pub(crate)`.
  - The node bound is pinned per domain and per size range (six constants and the overall maximum), not as one constant, so the table in `docs/api-contract.md` and the test agree line by line.
  - `map` writes the NaN and lower clamp as one branch, `t.is_nan() || t < 0.0`, because the deny-level `clippy::if_same_then_else` and `eq_op` (`t != t`) reject the spec's written form. Same results; the two tests are still separate comparisons.
  - The `test` job is now a two-leg matrix with `name: ${{ matrix.name }}`. The x86_64 leg's name is unchanged. **The aarch64 leg is a new check name**, `gate test (default, no default features, std) on aarch64`; add it to branch protection if it is to be required.
  - `src/lib.rs` crate docs: one sentence updated (1D evaluation exists).
- **Follow-up work identified:**
  - `f32::mul_add` is not in `core` on this MSRV, so a fused-form mutant cannot call it; the mutants emulated it in f64. SPEC-016 and SPEC-018 can reuse that.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The spec says the terms-reordered lerp mutant fails the digest; it cannot, because IEEE addition commutes, so a verifier following the list literally would punch-list it. The `-0.0` path through `t`, `s` and `f` took a minute to derive but is consistent.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The deny-level `if_same_then_else`, `eq_op` and `manual_clamp` lints shape how `map` can be written; the toolchain brief could say that "write the comparisons out" collides with them. The PR constraint list also includes `provenance-and-clean-room`, which this spec does not touch.

3. **If you did this task again, what would you do differently?**
   — Put adjacent signed zeros in the digest table from the start (a mutant found them missing), and open the PR earlier: CI runs only on pull requests, so the aarch64 evidence cannot be seen from a bare push.

4. **Which kind of context problem was the worst one above?** — one word:
   — actionability
