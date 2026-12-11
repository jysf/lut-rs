---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-015
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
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
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-004, DEC-006, DEC-008, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, numeric-contract-operations, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-003, SPEC-016, SPEC-018]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-003's <capability>". Optional; null is acceptable.
value_link: "delivers STAGE-003's 1D evaluation under DEC-006, the shared map, cell and lerp steps every later evaluator reuses, and the cross-platform bit-identity evidence"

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
  tokens_estimate: 50000000
  sessions:
    - cycle: build
      handoff: HANDOFF-047
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 15706097
      estimated_usd: 3.36
      duration_minutes: 21
      recorded_at: 2026-12-07
      notes: "Re-summed by the orchestrator after the PR merged from the build subagent's full transcript (96 messages, each message.id once at its largest output_tokens), including the CI wait. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a9d0f262609ea0fd3 (each message.id once): input 198, output 75,760, cache write 5m 433,534 / 1h 0, cache read 15,196,605."
    - cycle: verify
      handoff: HANDOFF-048
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 10995148
      estimated_usd: 4.43
      duration_minutes: 45
      recorded_at: 2026-12-07
      notes: "Re-summed by the orchestrator from the verify subagent's full transcript (73 messages, each message.id once at its largest output_tokens). Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-ae7bef30461e8fecf (each message.id once): input 152, output 64,605, cache write 5m 199,234 / 1h 0, cache read 10,731,157."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 26701245
    estimated_usd: 7.79
    session_count: 3
shipped_at: 2026-12-07
---

# SPEC-015: Domain mapping, cell selection and 1D evaluation: `Lut1d::eval` under DEC-006, NaN and out-of-domain input, the node-exactness bound measured and stated, and the cross-platform output digest (x86_64, aarch64, wasm32)

## Context

Part of STAGE-003 (Evaluation) in PROJ-001, and the stage's first evaluation spec. Every later evaluator (trilinear, tetrahedral, `Cube::eval` with a shaper, `apply_*`) reuses the three steps fixed here: domain mapping, cell selection and the interpolation form. DEC-006 and the brief's "Numeric contract" fix the first two. They say only "linear interpolation" for the third. You chose the form on 2026-12-07: `a * (1 - f) + b * f`.

## Goal

`Lut1d::eval` follows DEC-006 exactly, with a measured and stated node-exactness bound. A digest of evaluation output is pinned in a test that runs on x86_64, aarch64 and wasm32 in CI, so a one-bit difference on any of them fails.

## Verified at design time (AGENTS.md section 15 probe)

Read on 2026-12-07 against `main` at `1578f05`. Nothing was run that changes the repository.

1. **The contract.**
   - DEC-006, "Decision": `t = (x - lo) / (hi - lo)` clamped to [0, 1], NaN to 0; `s = t * (N - 1)`; `i = min(s as u32, N - 2)`; `f = s - i as f32`. Only `+ - * /`, comparisons and conversions; no `mul_add`, no `f32::floor`, `round`, `trunc` or `clamp`-style helpers that are not in `core`.
   - Brief, "Numeric contract": the `f32` path never clamps its output; input at the top of the domain lands in the last cell with `f = 1`; "1D. Linear interpolation per channel with the same domain mapping and cell selection."
   - DEC-006's node example: N = 14, k = 7 over [0, 1] gives `s = 7.0000005`.
2. **The type.** `src/model/lut1d.rs`: `Lut1d { size: u32, domain: Domain, table: Box<[[f32; 3]]> }`, sizes 2 to 65,536. Every entry is finite. There is no `eval` yet.
3. **The domain.** `Domain::new` (`src/model/domain.rs` line 28) rejects a non-finite bound, `lo >= hi`, and a span `hi - lo` that is not finite. So `hi - lo` is finite and positive for every channel of every `Domain`.
4. **Node coordinates.** `axis()` (`src/model/mod.rs` line 32) gives node `k` as `lo + (hi - lo) * (k as f32 / (N - 1) as f32)`, with the first and last nodes exactly `lo` and `hi`. That is what `bake` feeds its closure.
5. **Lints** (`Cargo.toml`): `indexing_slicing`, `unwrap_used`, `expect_used`, `panic` and `arithmetic_side_effects` deny; the cast lints warn, and `-D warnings` makes an unexplained cast fail.
6. **Platforms in CI** (`.github/workflows/ci.yml`): the `test` job runs on `ubuntu-latest` (x86_64) only, and `wasm-test` runs `cargo test --locked --target wasm32-wasip1` under wasmtime. **No aarch64 test job exists.** `tests/platform_canary.rs` already pins two `f32` results with `black_box`.
7. **The API contract.** `docs/api-contract.md` line 22 lists `Lut3d::eval` and `Cube::eval` under Evaluation. It does not list `Lut1d::eval`.

## Inputs

- **Decisions:** DEC-006 (numeric contract), DEC-004 (zero dependencies), DEC-008 (no_std and the API shape), DEC-012 (gates).
- **Brief:** `docs/brief/lut-rs-technical-brief.md`, "Numeric contract".
- **Code:** `src/model/lut1d.rs`, `src/model/domain.rs`, `src/model/mod.rs`, `src/lib.rs`; `tests/platform_canary.rs`, `tests/table_types.rs`.
- **Docs and CI:** `docs/api-contract.md`, `.github/workflows/ci.yml`, `ci/gates.sh`.

## Outputs

- **New public function:** `Lut1d::eval(&self, rgb: [f32; 3]) -> [f32; 3]`. It cannot fail and cannot panic. There is no `Interp` argument: a 1D table has one interpolation.
- **New crate-internal module** `src/eval.rs` (or `src/model/eval.rs`), holding the three shared steps as `pub(crate)` functions, so SPEC-016 and SPEC-018 reuse them rather than copy them:
  - `map(x, lo, hi) -> f32` (domain mapping, clamp and NaN);
  - `cell(t, n) -> (u32, f32)` (cell selection);
  - `lerp(a, b, f) -> f32` (the interpolation form).
- **New test file** `tests/eval_1d.rs`.
- **Modified:** `docs/api-contract.md` (the Evaluation row, and a stated node bound), `.github/workflows/ci.yml` (an aarch64 test leg).
- **Already done in the design PR:** DEC-006 gains one sentence (below). The builder does not edit DEC-006.
- No dependency, no new gate, no fuzz target (the `eval` fuzz target lands with `Cube::eval` in SPEC-016).

## Behaviour

### The three steps, per channel `c`

For input `x = rgb[c]`, `lo = domain.lo()[c]`, `hi = domain.hi()[c]`, `N = size`:

1. **Map.** `t = (x - lo) / (hi - lo)`, computed exactly in that order with one subtraction, one subtraction and one division. Do not precompute a reciprocal or a scale; it changes the last bit. Then:
   - if `t` is NaN (`t != t`), `t = 0`;
   - else if `t < 0`, `t = 0`;
   - else if `t > 1`, `t = 1`.
   Write the comparisons out. Do not use `f32::max`, `f32::min` or `f32::clamp`: their NaN rules are not the contract's, and the order above is.
   So `x = +inf` gives `t = 1`, `x = -inf` gives `t = 0`, and `x = NaN` gives `t = 0` (the domain minimum).
2. **Cell.** `s = t * (N - 1) as f32`; `i = min(s as u32, N - 2)`; `f = s - i as f32`. `N - 2` uses saturating integer arithmetic. Because `0 <= s <= N - 1`, the cast is the floor and `i <= N - 2`.
3. **Interpolate.** `out[c] = a * (1 - f) + b * f`, with `a = table[i][c]` and `b = table[i + 1][c]`, evaluated as `(a * (1.0 - f)) + (b * f)`: one subtraction, two multiplications, one addition, in that order.
   - At `f = 0` the result equals `a`, and at `f = 1` it equals `b`, bit for bit with one exception: the zero product's sign. When the endpoint is `-0.0` and the other term is `+0.0`, the sum is `+0.0`. The tests pin this exception explicitly rather than hiding it.
   - The result is never clamped. Values below 0 or above 1 in the table come through.
   - Table access uses `.get()`. The fallback for an index that cannot occur returns the channel unchanged, and a comment says why it is unreachable.

### Results the tests pin exactly

- **Exact nodes.** For N in {2, 3, 5, 9, 17, 33, 65, 257, 4097, 65536} over `Domain::UNIT`, and every node `k` where `s` computes to an integer, `eval` returns `table[k]` bit for bit, for an identity table and for a non-monotone table (for example `table[k] = [(k * 37 % N) as f32, -(k as f32), 1e30]` scaled to stay finite).
- **The top of the domain.** `x = hi` gives `table[N - 1]` exactly, for every N in the list.
- **Midpoints.** For N = 2 and table `[[0, 2, -4], [1, 6, 4]]` over the unit domain, `x = 0.5` gives exactly `[0.5, 4, 0]`.
- **Out of domain, NaN and infinities.** `x` in {`NaN`, `-inf`, `lo - 1`, `-0.0` when `lo = 0`} gives `table[0]`. `x` in {`+inf`, `hi + 1`, `f32::MAX`} gives `table[N - 1]`. Assert bits, not only values. One case pins the signed-zero exception: `table[0] = -0.0` with a positive `table[1]` gives `+0.0` for `x = lo`, and `-0.0` when `table[1]` is also `-0.0` or negative.
- **Per channel.** Each channel uses its own domain. A domain of `lo = [0, -1, 10]`, `hi = [1, 1, 20]` with inputs that land in different cells per channel gives each channel's own result.
- **A reference in the test.** `tests/eval_1d.rs` holds its own implementation of the three steps, written from DEC-006's text, not copied from `src/`. On a fixed pseudo-random input set (a test-side xorshift seeded with a literal; at least 100,000 inputs across sizes and domains, including subnormals, `-0.0`, values just inside and just outside each bound), `eval` and the reference agree bit for bit.

### The node-exactness bound (measured, then stated)

DEC-006 says results at grid nodes are exact only when `s` computes to an integer, and otherwise "within a bound measured by the evaluation specs". This spec measures it for 1D.

- **What to measure.** For every N from 2 to 4,097, plus 65,536, over `Domain::UNIT` and over two non-unit domains (`[-0.125, 1.25]` and `[0, 1000]`), and for every node `k`: feed `eval` the node coordinate `bake` would give (`axis()`'s formula) and record
  - `d = |f|` if `i == k`, or `|1 - f|` if `i == k - 1` (how far the cell position landed from the node), and
  - whether `i` is `k` or `k - 1`, or anything else (which would be a bug).
- **What to state.** The maximum `d` over all of them, as an exact `f32` (its bits) and as a multiple of `f32::EPSILON`. Then the output bound follows: at a node, `|eval - table[k]| <= d * |table[k ± 1] - table[k]|` plus the rounding of one lerp, with the measured `d`.
- **Where it lives.**
  - A test in `tests/eval_1d.rs`, `node_bound_holds`, recomputes the maximum and asserts it equals the stated constant exactly. A change that makes it larger or smaller fails, and either is a contract change to look at.
  - `docs/api-contract.md`, under Evaluation, states the constant, the sizes and domains it covers, and the output bound. It names DEC-006.
  - The handback reports how many (N, k) pairs had a non-integer `s` per domain, and the worst pair.
- Run time: keep the measurement under a few seconds in release and in debug. If debug is too slow on wasmtime, gate only the 65,536 size behind `#[cfg(not(target_arch = "wasm32"))]` and say so in a comment; the digest below still covers wasm32.

### The cross-platform digest

- **The test.** `tests/eval_1d.rs` gains `eval_digest_is_pinned`. It evaluates a fixed input set through a fixed list of tables and folds every output's `to_bits()` into a 64-bit FNV-1a hash, written in the test. It asserts the hash equals a literal.
  - **Tables:** identity at 2, 17 and 4,097; the non-monotone table above at 14 and 65; a table with negative, above-1, subnormal and `-0.0` entries; one per-channel domain as in the per-channel case.
  - **Inputs:** every node coordinate and every cell midpoint of each table, the specials (`NaN`, `±inf`, `±0.0`, `f32::MIN_POSITIVE`, a subnormal, `f32::MAX`, `lo`, `hi`, the next float above `hi` and below `lo`), and 10,000 pseudo-random inputs from the test's xorshift.
  - Use `core::hint::black_box` on the inputs, as `tests/platform_canary.rs` does.
- **Shown red:** change one output bit (a mutant that adds `f32::EPSILON` to one channel when `f > 0.5`) and the digest fails. Show it in the handback.
- **On each platform.**
  - x86_64: the existing `test` job.
  - wasm32: the existing `wasm-test` job (`wasm32-wasip1` under wasmtime).
  - aarch64: add `ubuntu-24.04-arm` to the `test` job as a matrix leg, running the same `./ci/gates.sh test`. The x86_64 leg keeps its job name, so required-check names do not change; if a name must change, say so in the PR for the user to update branch protection.
  - The builder's macOS arm64 run is extra evidence, not a CI substitute.
- **What the digest proves:** that the three platforms agree bit for bit. It does not prove the results are right; the exact cases and the reference do.

### DEC-006 gains one sentence (in the design PR)

Under "Trilinear" in DEC-006's Decision, after "Linear along red, then green, then blue", the design PR adds: "Each linear step, here and in 1D, is `a * (1 - f) + b * f`, evaluated as `(a * (1 - f)) + (b * f)` (decided 2026-12-07, SPEC-015)." The brief's "1D" line is not edited; DEC-006 is the record. You chose the form; the design PR shows the exact wording for your review.

## Nearest wrong behaviour

1. **Map:**
   - the reciprocal precomputed (`(x - lo) * inv`);
   - `f32::max`/`min` used for the clamp, so NaN goes to the wrong bound or through;
   - NaN checked after the clamp;
   - `x - lo` and `hi - lo` computed in another order or fused.
2. **Cell:**
   - `i = s as u32` without the `N - 2` cap. At the top of the domain `i + 1` is past the table, and the `.get()` fallback returns the input; the top-of-domain test must fail on it;
   - `f` computed as `s - (s as u32) as f32` before the cap, so the top gives `f = 0` in the last cell plus one;
   - `N - 2` computed with plain subtraction.
3. **Lerp:**
   - `a + f * (b - a)` (the other form; fails the top-of-domain test on a table with non-dyadic steps, and the digest);
   - `a * (1 - f) + b * f` with the terms added in the other order (fails the digest where it matters; show which input);
   - a clamp on the output.
4. **The bound:**
   - measured only on the unit domain;
   - asserted with `<=` instead of equality, so a regression that lowers precision slightly still passes in one direction;
   - `i` other than `k` or `k - 1` ignored instead of failing.
5. **The digest:**
   - the hash over `f32` values (so `-0.0` and `0.0`, or two NaNs, fold the same) instead of bits;
   - no aarch64 leg, or the leg running a different gate;
   - a mismatch on one platform "fixed" by pinning a per-platform constant.
6. **Reuse:** the three steps written inline in `Lut1d::eval`, so SPEC-016 copies them.

## Acceptance Criteria

- [ ] `Lut1d::eval` behaves as specified, and every "Results the tests pin exactly" case passes bit for bit.
- [ ] `eval` and the test's own reference agree bit for bit on at least 100,000 inputs.
- [ ] `node_bound_holds` passes, and `docs/api-contract.md` states the measured constant, its coverage and the output bound.
- [ ] `eval_digest_is_pinned` passes on x86_64, aarch64 (`ubuntu-24.04-arm`) and wasm32 in CI with one literal, and is shown red on a one-bit mutant.
- [ ] Every "Nearest wrong behaviour" item is built as a mutant and killed, or recorded as residue with the reason, in the handback.
- [ ] `cargo test --locked` on the host and MSRV 1.90, the wasm strategy, `just gates`, `just validate` and `just decisions-index --check` pass. The CI run on the PR is green.
- [ ] No dependency, no `unsafe`, no panic path; clippy clean under the crate's lints.
- [ ] No decision is edited by the build (DEC-006's sentence lands in the design PR).

## Failing Tests

Written before build and watched failing first (they cannot compile until `eval` exists; show the compile failure, then each failing for its own reason with a stub that returns the input).

- **`tests/eval_1d.rs`:**
  - `exact_nodes`, `top_of_domain`, `midpoints`, `out_of_domain_and_specials`, `per_channel_domains`;
  - `matches_reference`;
  - `node_bound_holds`;
  - `eval_digest_is_pinned`.
- **Unit tests** for `map`, `cell` and `lerp` in the new module, each against hand-computed bits.

## Verify plan (for the first verify round)

- **Mutants, all in round 1:** every "Nearest wrong behaviour" item, plus each side of each comparison in `map` (`<` against `<=`, the NaN test), each operand order in `lerp`, and the cap in `cell`. One red case per side and per prefix (`red-case-both-sides`).
- **The digest on CI.** Read each leg's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. Confirm the aarch64 leg ran on aarch64 (`uname -m` or the runner's arch in the log) and ran `eval_digest_is_pinned`.
- **The bound.** Recompute it independently for a sample of N, and check the stated constant and the api-contract text agree.
- **Stop rule:** a survivor is punch-listed only if it lets a wrong result pass a test, or lets two platforms differ without failing.

## Non-Goals

- 3D evaluation, `Interp`, `Cube::eval` and the shaper (SPEC-016).
- `apply_*`, strength and integer paths (SPEC-019, SPEC-020).
- The OCIO oracle (SPEC-017). 1D agreement with OCIO is checked there.
- Performance work. Clarity first; v0.2 handles speed.

## Notes for the Implementer

- **Floats and the lints.** `arithmetic_side_effects` does not flag `f32` arithmetic, but it does flag integer arithmetic: use `saturating_sub` for `N - 2` and checked or saturating arithmetic for `i + 1`. Each cast gets a reasoned `#[allow]` with the range argument in a comment.
- **`no_std`.** Nothing here needs `std`. The `nostd` gate must stay green.
- **Constraints to tick in the PR:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `public-friendly-content`.

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-047) and the verify round (HANDOFF-048); edit if you disagree.*

1. **What would I do differently next time?**
   — Check each "Nearest wrong behaviour" claim against IEEE before writing it. Item 3 said the lerp with its two terms added in the other order "fails the digest where it matters". It cannot: addition of non-NaN operands commutes bit for bit, so that mutant is equivalent by construction. The builder said so and the verifier confirmed it. The design also named the digest as the sign-of-zero guard without putting adjacent `-0.0` entries in its table; the builder found that gap and re-pinned. The spec came in at 26.70M against a 50M estimate, the first spec well under.

2. **Does any template, constraint, or decision need updating?**
   — No decision or template changed. **Signals** in `guidance/signals.yaml`:
   - A new lesson, `commutative-mutant-not-a-kill` (N=1): a "Nearest wrong behaviour" list should not claim that reordering a commutative IEEE operation (addition, multiplication) changes a result.
   - `equivalence-needs-two-faults` gains SPEC-015 evidence: applied by the builder and the verifier to the four survivors, and the claims held.
   - SPEC-015 evidence is added to `estimate-low-by-half` (50M estimated, 26.70M actual, the first over-estimate).
   **For the user:** the aarch64 test leg is a new check, `gate test (default, no default features, std) on aarch64`; adding it to branch protection is your call.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Two non-blocking items for SPEC-016, which re-pins the digest:
   - the `x = -0.0` path on a `lo = 0` domain with `table[0] = -0.0` is seen by `matches_reference` but not by the digest; add such a table when the digest is next re-pinned;
   - CI runs the digest in debug builds only; a release-profile digest run would also cover optimised codegen (the verifier ran release locally on stable and nightly, and the literal held).

4. **Where was the worst defect caught?** — build

5. **What can a user do now that they couldn't before?**
   — Before, a parsed 1D LUT could not be applied; now `Lut1d::eval` maps an RGB triple through it, with nodes landing within 2^-8 of exact at N = 65,536 (1.5 × 2^-12 for N up to 4,097) and output bit-identical on x86_64, aarch64 and wasm32 (digest `0x6B50_9395_6B5F_A3DD`).
