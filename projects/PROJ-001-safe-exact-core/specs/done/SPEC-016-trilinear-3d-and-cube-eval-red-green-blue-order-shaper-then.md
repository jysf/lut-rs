---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-016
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
  decisions: [DEC-004, DEC-006, DEC-008, DEC-010, DEC-012, DEC-014]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, numeric-contract-operations, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-015, SPEC-017, SPEC-018]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-015]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-003's <capability>". Optional; null is acceptable.
value_link: "3D trilinear evaluation and Cube::eval, the path every later evaluation, apply and oracle spec in STAGE-003 builds on"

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
  tokens_estimate: 45000000
  sessions:
    - cycle: build
      handoff: HANDOFF-049
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 31541844
      estimated_usd: 5.83
      duration_minutes: 330
      recorded_at: 2026-12-08
      notes: "Re-summed by the orchestrator from the build subagent's full transcript (143 messages, each message.id once at its largest output_tokens). Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-ab2e1429c2b9d145f (each message.id once): input 300, output 121,937, cache write 5m 611,741 / 1h 0, cache read 30,807,866."
    - cycle: verify
      handoff: HANDOFF-050
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11751365
      estimated_usd: 4.61
      duration_minutes: 75
      recorded_at: 2026-12-08
      notes: "Re-summed by the orchestrator from the verify subagent's full transcript (72 messages, each message.id once at its largest output_tokens). Verdict APPROVED at b474346. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-aee8f5d014794449b (each message.id once): input 148, output 60,525, cache write 5m 221,065 / 1h 0, cache read 11,469,627."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-08
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 43293209
    estimated_usd: 10.44
    session_count: 3
shipped_at: 2026-12-08
---

# SPEC-016: Trilinear 3D and `Cube::eval`: red, green, blue order, shaper then main, affine exactness and the identity bound, `Interp`, and the `eval` fuzz target

## Context

Part of STAGE-003 (Evaluation) in PROJ-001. SPEC-015 shipped `Lut1d::eval` and the three shared steps in `src/eval.rs`: `map`, `cell` and `lerp`. This spec builds 3D trilinear evaluation on those steps and adds `Cube::eval`. `Cube::eval` applies a Resolve shaper first, then the 3D table. The `eval` fuzz target lands here, because this is the first spec with the whole evaluation path. Tetrahedral is SPEC-018.

## Goal

`Lut3d::eval` and `Cube::eval` with `Interp::Trilinear` follow DEC-006's red, green, blue order bit for bit. The identity bound and the affine bound are measured and stated, since the probe below shows "exact" holds only on a stated subset. The 3D digest is pinned on x86_64, aarch64 and wasm32. The `eval` fuzz target runs clean in CI.

## Verified at design time (AGENTS.md section 15 probe)

Read and run on 2026-12-07 against `main` at `97f572a`. The probes ran in a scratch crate outside the repository, with the contract's steps copied from `src/eval.rs`.

1. **The contract.** DEC-006, "Trilinear": "Linear along red, then green, then blue. Each linear step, here and in 1D, is `a * (1 - f) + b * f`, evaluated as `(a * (1 - f)) + (b * f)`". The brief's "Trilinear" adds: "The order is part of the contract because it affects the last bit."
2. **The shared steps** in `src/eval.rs`: `map` (line 13), `cell` (line 30) and `lerp` (line 48), all `pub(crate)`. `Lut1d::eval` is at `src/model/lut1d.rs` line 125.
3. **The 3D type.** `src/model/lut3d.rs`: `Lut3d { size: u16, domain: Domain, table: Box<[[f32; 3]]> }`. Sizes run from 2 to 256, red fastest, `index = r + N*g + N*N*b`, and every entry is finite. It has no `eval` yet.
4. **The cube.** `src/model/cube.rs`: `Body::{D1(Lut1d), D3(Lut3d), Shaped { shaper: Lut1d, lut: Lut3d }}`. The brief's API sketch has `Cube::eval(&self, rgb, interp)` with the comment "shaper, then main", plus `Lut3d::eval(&self, rgb, interp)` and `enum Interp { Trilinear, Tetrahedral }`. `docs/api-contract.md` line 22 lists the same.
5. **You decided on 2026-12-07** that `Interp` lands now as `#[non_exhaustive] pub enum Interp { Trilinear }`. SPEC-018 adds `Tetrahedral`.
6. **`lerp(a, a, f)` is not always `a`.** It differs in 34,196 of 1,000,000 random `(a, f)` in [0, 1). So the green and blue steps change the last bit of an identity table's red channel even though the values they combine are equal. This is why the identity bound below is measured, not assumed.
7. **The identity bound** (probe, unit domain, 200,000 inputs per size, a quarter of them with one channel on a node):
   - The worst error is 1 ULP (`2^-24` absolute, bits `0x3380_0000`) at every sampled size where `N - 1` is a power of two: 2, 3, 5, 9, 17, 33, 65 and 129.
   - It is up to 4 ULP (absolute `2.3841858e-7`, bits `0x3480_0000`) at other sizes. For example N = 4, 6, 7 and 256 reach `1.7881393e-7`, and N = 8 reaches 4 ULP.
   - This agrees with the brief's expectation ("1 ULP is expected at sizes where N − 1 is a power of two, and is not assumed elsewhere").
8. **Affine tables are not reproduced exactly.** The brief says "affine transforms baked into a 3D LUT are reproduced exactly by both interpolations." The probe disagrees:
   - **A general affine table:** a 3x3 matrix with non-dyadic coefficients plus an offset, baked at N = 2, 17, 33 and 65. Only about 12% of random input triples equal the correctly rounded affine result, and the worst error against `f64` is about `3.2e-7`.
   - **A dyadic table** (coefficients 1/2, 1/4, 1/8 and 7/8): exact on every input on a `2^-10` grid (100,000 of 100,000 at each size), but not on random inputs (about 71% exact, worst `1.6e-7`).
   - So "exact" holds only on a stated subset. Elsewhere it is a measured bound. This is the node-exactness finding again (DEC-006, "Node exactness"). The brief is not edited; this spec and `docs/api-contract.md` state what holds.
9. **Finite in, finite out.** `lerp(f32::MAX, f32::MAX, f)` is finite for every `f32` in [0, 1] (checked exhaustively). So a finite table cannot produce an infinity through `lerp`; the fuzz target asserts it.
10. **Fuzzing.** `ci/gates.sh` line 137 loops over `parse parse_structured parse_write_parse`. Each target runs `FUZZ_SECONDS` (600) under `-malloc_limit_mb=$FUZZ_MALLOC_LIMIT_MB`, seeded from `tests/corpus/tier1`. The fuzz crate has one dependency, `libfuzzer-sys` (DEC-014), and no `arbitrary`. The CI job is named `gate fuzz (parse targets, 10 minutes each, then the memory bound)`; adding a target adds about 10 minutes.
11. **SPEC-015's follow-ups:**
    - The 1D digest has no table with `table[0] = -0.0` on a `lo = 0` domain, so the `x = -0.0` path is pinned only by `matches_reference`.
    - CI runs the digest in debug builds only. `ci/gates.sh`'s `test` gate runs `cargo test` without `--release`.

## Inputs

- **Decisions:** DEC-006 (numeric contract), DEC-004 (data model and enums), DEC-008 (`no_std` and the API shape), DEC-010 and DEC-014 (fuzzing), DEC-012 (gates).
- **Brief:** `docs/brief/lut-rs-technical-brief.md`: "Numeric contract", the API sketch, and "Property tests".
- **Code:** `src/eval.rs`, `src/model/lut3d.rs`, `src/model/lut1d.rs`, `src/model/cube.rs`, `src/model/mod.rs`, `src/lib.rs`; `tests/eval_1d.rs`; `fuzz/` and `ci/gates.sh`.
- **Shipped spec:** SPEC-015 (`specs/done/`), for the shared steps, the digest pattern and the bound pattern.

## Outputs

- **New public enum:** `Interp`, declared `#[non_exhaustive] pub enum Interp { Trilinear }`, re-exported from the crate root. It derives `Debug, Clone, Copy, PartialEq, Eq, Hash` and has no `Default`. Its doc says that tetrahedral arrives in a later change.
- **New public functions,** neither of which can fail or panic:
  - `Lut3d::eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3]`;
  - `Cube::eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3]`.
- **`src/eval.rs`** gains the trilinear step as a `pub(crate)` function. SPEC-018 then adds tetrahedral beside it without moving anything.
- **New test file** `tests/eval_3d.rs`.
- **Modified files:**
  - `tests/eval_1d.rs`: one more digest table, then the literal re-pinned (below);
  - `docs/api-contract.md`: the Evaluation section;
  - `src/lib.rs`: the module docs and the re-export;
  - `fuzz/`: a new `eval` target;
  - `ci/gates.sh`: the fuzz loop, and a release run of the evaluation tests.
- No runtime dependency, and no new dependency in the fuzz crate.

## Behaviour

### `Lut3d::eval` with `Interp::Trilinear`

For input `rgb`, each axis `a` in (red, green, blue) uses the shared steps with that channel's own domain bounds and `N = size`:

1. `t_a = map(rgb[a], lo[a], hi[a])`, then `(i_a, f_a) = cell(t_a, N)`. This is the same `map` and `cell` that `Lut1d::eval` uses, called, not copied.
2. **The eight corners.** For `dr, dg, db` in {0, 1}, the corner is `table[(i_r + dr) + N * (i_g + dg) + N * N * (i_b + db)]`. Compute the index in `usize` with checked arithmetic, and fetch with `.get()`. The fallback for an index that cannot occur returns `rgb` unchanged, with a comment saying why it cannot occur.
3. **Interpolate, for each output channel `c`, in exactly this order.** Write `v(dr, dg, db)` for channel `c` of that corner.
   - **Red first, four lerps, all with `f_r`:**
     - `c00 = lerp(v(0,0,0), v(1,0,0), f_r)`
     - `c10 = lerp(v(0,1,0), v(1,1,0), f_r)`
     - `c01 = lerp(v(0,0,1), v(1,0,1), f_r)`
     - `c11 = lerp(v(0,1,1), v(1,1,1), f_r)`
   - **Then green, two lerps, with `f_g`:**
     - `c0 = lerp(c00, c10, f_g)`
     - `c1 = lerp(c01, c11, f_g)`
   - **Then blue, one lerp, with `f_b`:** `out[c] = lerp(c0, c1, f_b)`.

   The low corner is always `lerp`'s first argument. No step is reordered, merged or fused. The result is never clamped.

`Interp` is `#[non_exhaustive]`, but inside the crate a `match` on it is exhaustive. Write it with no wildcard arm, so SPEC-018's new variant is a compile error until it is handled.

### `Cube::eval`

- `Body::D3(lut)`: `lut.eval(rgb, interp)`.
- `Body::Shaped { shaper, lut }`: `lut.eval(shaper.eval(rgb), interp)`. The shaper's output goes straight into the 3D table's `map`, so the 3D domain clamps it.
- `Body::D1(lut)`: `lut.eval(rgb)`. A 1D table has one interpolation, so `interp` is ignored; the doc comment says so.
- The match over `Body` is exhaustive (DEC-004).

### Results the tests pin exactly

All of these go in `tests/eval_3d.rs` and assert bits.

- **Exact nodes.** For N in {2, 3, 5, 17, 33, 65}, over `Domain::UNIT`, at every node triple where all three `s` compute to an integer, `eval` returns that node's entry bit for bit. Use two tables: an identity table, and a non-separable, non-monotone table whose entries depend on all three indices (for example `[(r*7 + g*3 + b) % N, (b*5 + r) % N, (g*11 + b*2) % N]` scaled, with one negative channel).
- **The top of the domain.** `rgb = hi` gives `table[N^3 - 1]`. One channel at `hi` and the others inside gives the last cell, with that channel's `f = 1`.
- **Order and pairing.** For each of the three axes, one input and table where evaluating that axis first, or pairing corners another way, changes the last bit. Pin the expected bits. Then show by mutant that each alternative order fails (see "Nearest wrong behaviour").
- **The corner index.** A table whose entries encode their own `(r, g, b)` index (each a distinct dyadic value). Then a cell-centre input at `f = 0.5` on every axis, in a cell away from the origin, returns the exact dyadic average, so a swapped stride (`g + N*r`, or green and blue swapped) fails.
- **Out of domain, NaN and infinities, per channel.** Each channel independently takes `NaN`, `-inf`, `lo - 1`, `+inf`, `hi + 1` and `f32::MAX`. The result equals the result for the clamped input (`lo` or `hi` on that channel). Assert bits.
- **Per-channel domains.** `lo = [0, -1, 10]`, `hi = [1, 1, 20]`, with inputs in different cells per channel, gives each axis its own cell.
- **The shaper.** A `Body::Shaped` cube's `eval` equals `lut.eval(shaper.eval(rgb))` bit for bit, on the reference input set. Include a shaper whose output leaves the 3D domain, so the 3D clamp is exercised.
- **`Body::D1`.** `Cube::eval` equals `Lut1d::eval` bit for bit.
- **A reference in the test.** `tests/eval_3d.rs` holds its own trilinear, written from DEC-006's text and this spec, not copied from `src/` and not calling the library's steps. On a fixed pseudo-random set (the test's own xorshift seeded with a literal; at least 100,000 inputs across sizes 2, 3, 4, 17 and 33 and three domains, including subnormals, `-0.0`, and values just inside and just outside each bound), `Lut3d::eval` and the reference agree bit for bit.

### The identity bound (measured, then stated)

- **What to measure.** For every N from 2 to 65, plus 129 and 256, over `Domain::UNIT`, evaluate the identity table on a fixed, deterministic input set:
  - every node coordinate on each axis, paired with the other channels from the test's xorshift;
  - every cell midpoint;
  - 20,000 xorshift triples.
  Record the largest `|out[c] - in[c]|` as an exact `f32` (its bits), and the largest difference in ULPs (the difference of `to_bits()` for non-negative values). Report both separately for sizes where `N - 1` is a power of two and for all other sizes.
- **What to state.** The two maxima for each class, with the sizes and the input set that produced them. Name the bound as measured on that set: no proof covers all inputs. The probe expects 1 ULP (`2^-24`) when `N - 1` is a power of two, and at most 4 ULP otherwise. If the measurement differs from that, report it; do not tune the input set.
- **Where it lives.**
  - `identity_bound_holds` in `tests/eval_3d.rs` recomputes both classes and asserts each maximum equal to its stated constant, not `<=`.
  - `docs/api-contract.md`, under Evaluation, states it beside SPEC-015's node bound and names DEC-006.
- **Run time.** Keep it under a few seconds in release. If it is too slow in debug or under wasmtime, gate only the 129 and 256 sizes behind `#[cfg(not(target_arch = "wasm32"))]` and say so in a comment.

### Affine tables (measured, with the exact subset stated)

- **The exact subset.** Bake a dyadic affine table (coefficients from {0, 1/8, 1/4, 1/2, 7/8, 1}, rows summing to at most 1, offset 0) with `Lut3d::bake` at N = 2, 3, 5, 17, 33 and 65, over `Domain::UNIT`. On every input whose channels are multiples of `2^-10` in [0, 1] (a fixed sample of at least 20,000), `eval` equals the affine result computed in `f32` exactly. Assert bits. `affine_dyadic_exact` pins this.
- **The general bound.** For a non-dyadic matrix plus an offset (the probe's matrix: rows `[0.7, 0.2, 0.1]`, `[-0.15, 1.1, 0.05]`, `[0.3, -0.4, 1.25]`; offset `[0.05, -0.1, 0.2]`), measure the largest `|eval - affine_f64|` on the fixed random set at N = 2, 17, 33 and 65.
  - Pin it as an exact `f32` constant by equality in `affine_bound_holds`.
  - State it in `docs/api-contract.md`, with the subset where exactness holds. The probe saw about `3.2e-7`.
- **The brief.** The brief's "reproduced exactly" sentence is not edited in this spec. The api-contract text is the record; the ship reflection raises the brief for the user.

### The cross-platform digests

- **The 3D digest.** `tests/eval_3d.rs` gains `eval_3d_digest_is_pinned`: the same FNV-1a 64 over `to_bits()` and the same `black_box` pattern as `tests/eval_1d.rs`, with one literal.
  - **Tables:**
    - identity at 2, 17 and 33;
    - the non-separable table at 5 and 14;
    - a table with negative, above-1, subnormal and adjacent `-0.0` entries;
    - a per-channel domain table;
    - one `Body::Shaped` cube through `Cube::eval`.
  - **Inputs:**
    - every node and every cell centre of the 2, 5 and 14 tables;
    - the specials per channel (`NaN`, `±inf`, `±0.0`, `f32::MIN_POSITIVE`, a subnormal, `f32::MAX`, `lo`, `hi`, the next float above `hi` and below `lo`);
    - 10,000 xorshift triples.
  - **Shown red:** a one-bit output mutant fails it, and so does a mutant that changes only a zero's sign.
- **The 1D digest gains one table.** Add a `lo = 0` table with `table[0] = -0.0` and `table[1] > 0` to `eval_1d.rs`'s digest tables, then re-pin `EVAL_DIGEST`. State the old and new literals in the handback. This closes SPEC-015's follow-up: the `x = -0.0` path changes the result's zero sign there.
- **Platforms.** No CI change is needed: the `test` job already has the x86_64 and `ubuntu-24.04-arm` legs, and `wasm-test` runs wasm32. Confirm both digests ran on all three.
- **Release builds.** In `ci/gates.sh`'s `test` gate, add a run of the evaluation tests in release: `cargo test --locked --release --test eval_1d --test eval_3d`. Both digests then also cover optimised code on x86_64 and aarch64. `REQUIRE_ALL=1 ./ci/gates-selftest.sh` must still pass. If its `test` case needs a change to stay red for the right cause, make it and say so.

### The `eval` fuzz target

- **`fuzz/fuzz_targets/eval.rs`**, a `[[bin]]` in `fuzz/Cargo.toml`, with no new dependency. It decodes its input bytes itself:
  - **Mode A** (first byte even): the rest goes to `parse` in lenient mode. On `Ok`, evaluate `Cube::eval` on input triples taken from the last bytes (as `f32::from_bits`, so NaN, infinities and subnormals occur) and on a fixed list of specials.
  - **Mode B** (first byte odd): build a `Lut3d` of size 2 to 5 with `Lut3d::from_table`, with entries and a `Domain` from the bytes. Skip when a constructor returns an error. Optionally add a `Lut1d` shaper, then evaluate on triples from the bytes.
- **Properties:**
  - no panic;
  - evaluating the same input twice gives the same bits;
  - every output is finite (point 9 above: a finite table gives finite output).
  - The target keeps the `LUT_RS_FUZZ_FAULT` hook the other targets have, so the gate self-test's fault cases apply to it.
- **The gate.** Add `eval` to the loop at `ci/gates.sh` line 137. Do not rename the CI job; its name is a required check. Seeding from `tests/corpus/tier1` works for mode A.
- **Run it locally** for at least 10 minutes, and report the run's final stats in the handback.

## Nearest wrong behaviour

1. **Order.**
   - Blue or green first.
   - Red first, but green and blue swapped in the second and third steps.
   - The four red lerps paired by blue instead of by green (for example `c00 = lerp(v(0,0,0), v(1,0,0))`, then combining `c00` with `c01` along blue).
   - Each of these must fail an order-and-pairing test and the reference.
2. **Corner index.**
   - Green and blue strides swapped (`r + N*b + N*N*g`).
   - Red slowest (`b + N*g + N*N*r`).
   - `i + 1` taken on the wrong axis for one corner.
   - The corner-index test must fail on each.
3. **The steps copied, not called.**
   - `map` or `cell` reimplemented inside `Lut3d::eval` (for example with `f32::clamp`) instead of calling `eval::map` and `eval::cell`.
   - Show by mutant that a change to `eval::cell`'s cap fails a 3D test, which proves the 3D path calls it.
4. **Lerp roles.**
   - The high corner as `lerp`'s first argument on one axis (`lerp(v1, v0, 1 - f)`).
   - A clamp on the output.
5. **`Cube::eval`.**
   - The 3D table applied first, then the shaper.
   - The shaper skipped.
   - The shaper's output clamped to [0, 1] instead of to the 3D domain.
   - `Body::D1` ignored.
6. **`Interp`.**
   - A wildcard arm in the crate's own match, which would let SPEC-018's variant fall through to trilinear silently.
   - `Interp` without `#[non_exhaustive]`.
   - Check the first by inspection.
7. **The bounds.**
   - Identity measured only at power-of-two sizes.
   - Asserted with `<=`.
   - The ULP figure computed on values instead of bits.
   - The affine exact case asserted on random inputs, where it does not hold, by weakening the comparison until it passes.
8. **The digests.**
   - The hash over values instead of bits.
   - The 1D re-pin made without the new `-0.0` table, which would leave the follow-up open.
   - A per-platform constant.
9. **Fuzz.**
   - The target not added to the gate loop.
   - Mode B skipping every input because of a bad size or domain decode. Report how many inputs reached `eval` in each mode.

## Acceptance Criteria

- [ ] `Interp`, `Lut3d::eval` and `Cube::eval` exist as specified, and every "Results the tests pin exactly" case passes bit for bit.
- [ ] `Lut3d::eval` and the test's reference agree bit for bit on at least 100,000 inputs.
- [ ] `identity_bound_holds`, `affine_dyadic_exact` and `affine_bound_holds` pass. `docs/api-contract.md` states the identity bound, the affine bound and its exact subset, and the sample each was measured on.
- [ ] `eval_3d_digest_is_pinned` and the re-pinned `eval_digest_is_pinned` pass on x86_64, aarch64 and wasm32 in CI, each with one literal, and in release on the two native legs.
- [ ] The `eval` fuzz target runs in the `fuzz` gate, clean, and was run locally for at least 10 minutes.
- [ ] Every "Nearest wrong behaviour" item is built as a mutant and either killed, or recorded in the handback as residue with the reason.
- [ ] These pass:
  - `cargo test --locked` on the host and on MSRV 1.90;
  - the wasm strategy;
  - `just gates`;
  - `REQUIRE_ALL=1 ./ci/gates-selftest.sh`;
  - `just validate` and `just decisions-index --check`.
  The CI run on the PR is green.
- [ ] No runtime dependency, no `unsafe` and no panic path. Clippy is clean under the crate's lints, and no decision is edited.

## Failing Tests

Written before the build and watched failing first. They cannot compile until `Interp` and `eval` exist: show the compile failure, then each test failing for its own reason against stubs that return the input.

- **`tests/eval_3d.rs`:**
  - `exact_nodes`, `top_of_domain`, `order_and_pairing`, `corner_index`, `out_of_domain_and_specials`, `per_channel_domains`, `shaper_then_main`, `cube_d1_is_lut1d`;
  - `matches_reference`;
  - `identity_bound_holds`, `affine_dyadic_exact`, `affine_bound_holds`;
  - `eval_3d_digest_is_pinned`.
- **`tests/eval_1d.rs`:** `eval_digest_is_pinned` fails on the old literal once the new table is added. Show this, then re-pin.
- **A unit test** for the trilinear step in `src/eval.rs`, against hand-computed bits.

## Verify plan (for the first verify round)

- **Mutants, all in round 1:**
  - every "Nearest wrong behaviour" item;
  - each of the seven lerps' argument order;
  - each stride;
  - each `+ 1`;
  - each `Body` arm.
  - Apply `red-case-both-sides` and `equivalence-needs-two-faults`. Before claiming that an operand-order mutant is equivalent, check `commutative-mutant-not-a-kill`: only reordering a commutative operation is equivalent by construction.
- **The bounds.** Recompute the identity and affine figures independently, with your own code, for a sample of sizes. Check that the constants, the tests and the api-contract text agree.
- **The digests on CI.** Read each leg's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. Confirm that both digests ran on x86_64, aarch64 and wasm32, and in release on the two native legs.
- **Fuzz.** Read the `fuzz` job's log for the `eval` target's final stats, and run it locally with a planted panic (`LUT_RS_FUZZ_FAULT=panic`) to see it go red.
- **Stop rule.** Punch-list a survivor only if it lets a wrong result pass a test, or lets two platforms differ without failing.

## Non-Goals

- Tetrahedral and its tie rule (SPEC-018).
- The OCIO per-sample oracle (SPEC-017). Agreement with OCIO is checked there, not here.
- `apply_*`, strength and integer paths (SPEC-019 and SPEC-020).
- Editing the brief's affine sentence. That is for the user, raised at ship.
- Performance work.

## Notes for the Implementer

- **Index arithmetic.** `N <= 256`, so `N^3 <= 16,777,216`, which fits a `u32`. Compute in `usize` with `checked_mul` and `checked_add` anyway (the `arithmetic_side_effects` lint). `i + 1` is `saturating_add`, as in `Lut1d::eval`.
- **Casts.** Each cast gets a reasoned `#[allow]`, as in `src/eval.rs`.
- **`no_std`.** Nothing here needs `std`, and the `nostd` gate must stay green.
- **Constraints to tick in the PR:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-049) and the verify round (HANDOFF-050); edit if you disagree.*

1. **What would I do differently next time?**
   — Put a whole-channel `-0.0`/`+0.0` table in the 3D digest at design. The design named the digest as the zero-sign guard again without giving it such a table; the builder's zero-sign mutant survived until it added one and `negative_zero_tables`. Also state the expected figure per class as one value, not "2.38e-7 or 4 ULP": the builder measured 1.79e-7 (still 4 ULP), and the verifier needed 5 million independent inputs per size to show the probe's 2.38e-7 does not occur. The brief's claim that affine transforms are "reproduced exactly" was wrong: the design probe found it, the build measured it, and the verifier proved the exact subset (dyadic tables on the 2^-10 grid) over all 1025^3 grid inputs. The spec came in at 43.29M against a 45M estimate.

2. **Does any template, constraint, or decision need updating?**
   — No decision or template changed. **Signals** in `guidance/signals.yaml`:
   - New process-debt `sandbox-rejects-eval-word`: the agents' sandbox rejects a shell line containing the word "eval", so the fuzz runs needed a script file. Builder and verifier both hit it; candidate line for `guidance/toolchain-brief.md`.
   - `commutative-mutant-not-a-kill` gains SPEC-016 evidence: the spec made no such claim, and the verifier recorded the reordered lerp terms as equivalent by construction.
   - `equivalence-needs-two-faults` gains SPEC-016 evidence: the unreachable fallback arm, made reachable by a second fault, is killed by 11 tests whichever value it returns.
   - `estimate-low-by-half` gains SPEC-016 evidence (45M estimated, 43.29M actual).
   **For the user:**
   - The brief (`docs/brief/lut-rs-technical-brief.md`) says affine transforms baked into a 3D LUT are "reproduced exactly". That is false; `docs/api-contract.md` records what holds. The edit is yours.
   - The required check `gate fuzz (parse targets, 10 minutes each, then the memory bound)` now also runs the `eval` target. Renaming it means changing branch protection, so it is yours.
   - Optional: the general-affine paragraph in `docs/api-contract.md` could say, as the identity paragraph does, that its figures are maxima on the stated 50,000-input sample, not bounds for all inputs (500,000 inputs reach 3.07e-7 at N = 2, against a pinned 2.65e-7).

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-018 adds `Interp::Tetrahedral`; the crate's match on `Interp` has no wildcard, so the new variant is a compile error there until it is handled. SPEC-015's `-0.0` follow-up is closed: the 1D digest now has a `lo = 0` table with `table[0] = -0.0`, and a `t <= 0.0` mutant in `map` fails it.

4. **Where was the worst defect caught?** — build

5. **What can a user do now that they couldn't before?**
   — Before, a parsed 3D or shaped `.cube` could not be applied; now `Cube::eval` and `Lut3d::eval` map an RGB triple through it with trilinear interpolation, with output bit-identical on x86_64, aarch64 and wasm32 (3D digest `0x27BB_2836_2328_0340`) and an identity table reproduced within 1 ULP where N - 1 is a power of two and within 4 ULP otherwise.
