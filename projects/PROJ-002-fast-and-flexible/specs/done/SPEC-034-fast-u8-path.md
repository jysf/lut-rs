---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-034
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  id: PROJ-002
  stage: STAGE-007
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-006, DEC-010]                 # [DEC-NNN, DEC-MMM]
  constraints: [test-before-implementation, numeric-contract-operations, no-unsafe-no-panics, zero-runtime-dependencies, public-friendly-content]
  related_specs: []                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-007's <capability>". Optional; null is acceptable.
value_link: "Delivers STAGE-007's fast `apply_u8`: the same output bits, faster, shown on all 2^24 inputs."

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
  tokens_estimate: 35000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-25
      notes: "orchestrator design session, main-loop, not separately metered (the corpus count, the fast-path prototype checked on all 2^24 inputs for 58 tables, the bench baseline, the reciprocal mutant probe, the design and HANDOFF-102)."
    - cycle: build
      handoff: HANDOFF-102
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 16622592
      estimated_usd: 4.15
      duration_minutes: 34
      recorded_at: 2026-12-25
      notes: "Re-summed by the orchestrator from the builder transcript (claude-sonnet-5-5, 88 messages over three runs: 182 input, 696,111 cache-write, 15,844,151 cache-read, 82,148 output); 34 min from the harness, plus a short reflection turn at ship. The first run stopped at M3 (not caught by T1); the architect amended the spec (5f11d4e) and the builder resumed."
    - cycle: verify
      handoff: HANDOFF-103
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 11342882
      estimated_usd: 4.17
      duration_minutes: 27
      recorded_at: 2026-12-25
      notes: "Verify round 1, approved at ac37aa9 (code). Re-summed by the orchestrator from the verifier transcript (claude-opus-5-5, 71 messages: 144 input, 205,552 cache-write, 11,090,917 cache-read, 46,269 output); 27 min from the harness (the handback said 75). T1 rerun (0 mismatches), 22 mutants incl. pairs, two alternating host bench runs per side, just gates green; CI self-test, fuzz and oracle jobs were still running at hand-back."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-25
      notes: "orchestrator ship session, main-loop, not separately metered: the M3 amendment at build (5f11d4e), HANDOFF-103, the verify follow-ups (benchmarks host and CI tables, inline-hint comments, the test-u8-exhaustive gate self-test case, the M5 row), reflection, signals, archive."
  totals:
    tokens_total: 27965474
    estimated_usd: 8.32
    session_count: 4
shipped_at: 2026-12-25
---

# SPEC-034: Fast `u8` path

> **OUTLINE — `cycle: frame`.** This spec exists so its ID is stable and
> siblings can declare `depends_on: [SPEC-034]`. Capture **scope** (Context /
> Goal / Non-Goals) and **dependencies** only — the *approach* is designed
> just-in-time when this moves to `design`. Do not pre-design it here.

## Context

STAGE-007 (PROJ-002), first of three backlog specs. `apply_u8` (SPEC-020) converts each
sample with `v as f32 / 255.0`, evaluates the cube and quantises, one pixel at a time. Every step
before the interpolation (the conversion, a shaper's 1D step, `map` and `cell` in `src/eval.rs`)
reads one channel, and a `u8` channel has 256 values, so those steps can be tabled per channel
(about 6 KiB, on the stack) and looked up per pixel. A `D1` body under a uniform strength is per
channel all the way through. The brief requires the fast path to equal the general path bit for
bit (DEC-006, integer paths), shown exhaustively over all 2^24 RGB inputs for every corpus table.
This spec writes the table code SPEC-035 reuses.

## Goal

`apply_u8` uses precomputed per-channel tables for `D1`, `D3` and `Shaped` bodies with the
same signature, and equals the general path on all 2^24 RGB inputs for every accepted corpus
table, both interpolations and the strength cases, with each equality test shown red against a
deliberate table fault; the bench digests do not move and the speed-up is recorded per CPU.

## What the design probe found

Probed 2026-12-25 on the host (Apple M4 Pro, macOS arm64, release build), with a prototype of the
fast path in a scratch copy of the crate (never committed).

1. **The corpus.** The lenient reader (`ParseOptions::default()`) accepts 58 `.cube` files under
   `tests/corpus/tier1` to `tier3`: 51 of tier 1's 69 (the MANIFEST's 32 `accept` and 19
   `accept+warn` rows; its 18 `error` rows are refused), all 5 of tier 2 and both of tier 3. By body:
   5 `D1`, 48 `D3`, 5 `Shaped`. The 3D sizes are 2 (42 tables), 17 (9), 32 (1) and 33 (1).
2. **The steps before the interpolation are per channel.** `Lut3d::locate` maps each channel with
   `eval::map(x, lo_c, hi_c)` then `eval::cell(t, n)`, reading only that channel; `Lut1d::eval` does
   the same per channel and then one `lerp`; a `Shaped` body is `lut.eval(shaper.eval(rgb))`. So for
   an 8-bit sample `v`, the conversion `v as f32 / 255.0`, the shaper's output, and the cell
   `(i, f)` of channel `c` depend on `v` and `c` only, and can be computed once per call for the 256
   values. A `D1` body's output for channel `c` depends on that channel's sample only.
3. **The prototype is bit-identical on every input probed.** Tables of `x` (256 `f32`), `i` and `f`
   (3 × 256 each) built per call on the stack, then the existing `tetrahedral_at` or `corners` +
   `eval::trilinear`, the existing blend and the existing quantiser, gave the same bytes as the
   general path on all 2^24 RGB inputs (`Layout::Rgb`) for all 58 tables, both interpolations, and
   `Strength::Uniform(1.0)` and `Uniform(0.37)`: 232 cases, 0 mismatches. The prototype covered
   `D3` and `Shaped`; `D1` fell back to the general path.
4. **Speed, host only.** The bench crate (`cd bench && cargo run --release --locked -- run`) on
   `main` at 733ed3a: `tetrahedral_u8_rgb` 92.5 MP/s, `trilinear_u8_rgb` 38.2 MP/s. Against the
   prototype: 106.9 and 108.8 MP/s tetrahedral (two runs), 47.5 and 47.4 trilinear; about 1.16x and
   1.24x. Both `u8` digests were unchanged (`0x0d0116f1d1ab0c3e` tetrahedral, `0x993e868c46c0a7c1`
   trilinear). No CI runner has been measured: the speed-up per CPU is this spec's to record.
5. **The exhaustive check's cost.** The general path alone over 2^24 inputs × 58 tables × 2
   interpolations took 30.2 s single-threaded on the host; general plus fast for 2 strengths took
   73.5 + 60.4 s. Three strength cases with `apply_f32` as the reference would be about 3.3 minutes
   single-threaded on the host (scaled from that run, not measured), so the test is threaded over tables and runs in release only.
6. **The nearest wrong conversion is caught.** `v * (1.0 / 255.0)` differs from `v / 255.0` for
   126 of the 256 values. With that mutant in the prototype's tables, the exhaustive check failed on
   34 of the 232 cases (tables and interpolations under both strengths), so it tells the two apart.

## Inputs

- **Files to read:** `src/apply.rs` (the general path: `check`, `apply_samples`, `apply_pixel`,
  `blend`, `clamp_strength`, `Sample`, `quantise`); `src/model/lut3d.rs` (`eval`, `locate`,
  `tetrahedral_at`, `corners`, `eval_with`); `src/model/lut1d.rs` (`eval`); `src/model/cube.rs`
  (`Cube::eval`, the `Body` arms); `src/eval.rs` (`map`, `cell`, `lerp`, `trilinear`);
  `tests/apply_int.rs` (`cubes()`, `run_matrix`, `ref_quantise`, `expected`); `tests/resample.rs`
  (`corpus_tables`, to copy the corpus walk); `src/gpu.rs:454` (the release-only `ignore`
  pattern); `tests/write.rs:476` (threads in a test); `ci/gates.sh` (`test`);
  `bench/src/workload.rs` (the pinned digests); `docs/benchmarks.md`.
- **Decisions:** DEC-006 (integer paths), DEC-010 (benchmarks and the slowdown gate).

## Outputs

- **One definition of each per-channel step**, so the general and fast paths call the same code:
  - `Lut3d`: a crate-private `locate_channel(&self, channel: usize, x: f32) -> (u32, f32)`
    (`eval::cell(eval::map(x, lo[c], hi[c]), n)`), which `locate` calls for each channel; and a
    crate-private `interpolate(&self, at: [u32; 3], f: [f32; 3], interp: Interp) ->
    Option<[f32; 3]>` (tetrahedral: `tetrahedral_at`; trilinear: `corners` then
    `eval::trilinear`), which `eval` calls as `self.interpolate(at, f, interp).unwrap_or(rgb)`.
    `eval_with` goes if nothing else uses it.
  - `Lut1d`: a crate-private `eval_channel(&self, channel: usize, x: f32) -> f32`, which `eval`
    calls for each channel. Its unreachable fallback (the channel comes back unchanged) stays.
  - No public signature, rustdoc rule or output bit of `eval` changes; every existing pinned
    digest (evaluation, apply, bench) must pass unchanged.
- **The fast path**, in a new private module `src/fast_u8.rs` (add it to `ci/package-files.txt`):
  - Built per call, on the stack, after `check` (so the errors and their order are unchanged):
    `x[v] = f32::from(v) / 255.0` for `v` in 0..=255 (the same expression as `Sample::load`, not a
    copy of it: call `<u8 as Sample>::load` or move the expression to one function both use).
  - `D3`: `at[c][v], f[c][v] = lut.locate_channel(c, x[v])`. `Shaped`: the same on
    `shaper.eval_channel(c, x[v])`. Per pixel: `y = lut.interpolate(at, f, interp)`, falling back
    to the value `Cube::eval` would fall back to (the 3D input: `x` for `D3`, the shaper output
    for `Shaped`), then `blend` and `u8::store` per channel.
  - `D1`: `y[c][v] = lut.eval_channel(c, x[v])`. Under `Strength::Uniform(s)` with the clamped
    `s` above 0, a byte table `out[c][v] = u8::store(blend(x[v], y[c][v], s))` and each pixel is
    three lookups; under `PerPixel`, `blend` and `store` per pixel from `x` and `y`.
  - Per pixel, as `apply_pixel`: a pixel with clamped strength 0 is not written and its table
    is not read; the fourth sample of `Rgba` and `Bgra` is never read or written; `Bgra`'s colour
    is read and written back as there.
  - Tables are at most about 7 KiB (`x` 1 KiB, `at` and `f` 3 KiB each, or `y` and `out`); no
    allocation, no `unsafe`, no new panic path (indexing by a `u8` into a 256-entry array is in
    range; use `get` or arrays indexed by `usize::from(u8)` so clippy's `indexing_slicing` holds).
  - `apply_u8` calls it for every body and strength. `apply_u16` and `apply_f32` are unchanged.
- **Tests:** `tests/apply_u8_exhaustive.rs` (T1), additions to `tests/apply_int.rs` (T2) and unit
  tests in `src/fast_u8.rs` (T3), below. `ci/gates.sh`'s `test` gate adds `--test
  apply_u8_exhaustive` to its release line, so it runs on the x86_64 and aarch64 `test` jobs. A
  `just u8-exhaustive` recipe in `app.just` runs T1 alone (`cargo test --release --locked --test
  apply_u8_exhaustive -- --nocapture`).
- **Docs:**
  - `apply_u8`'s rustdoc gains a **Fast path** bullet: the per-channel steps (conversion, shaper,
    domain mapping and cell, or a 1D table's whole output) are computed once per call for the 256
    values into tables on the stack (about 7 KiB), with the same operations, so the result is the
    definition's bit for bit, checked on all 2^24 RGB inputs for every accepted corpus table. "No
    allocation" still holds.
  - `docs/api-contract.md`, the Apply (SPEC-020) paragraph at "convert and quantise one pixel at a
    time (no allocation, no copy of the buffer)": `apply_u8` tables its per-channel steps once per
    call, still with no allocation; the definition is unchanged.
  - DEC-006's integer-path bullet gains one dated sentence: "(2026-12-25, SPEC-034) `apply_u8`
    computes the per-channel steps once per call for the 256 sample values and looks them up per
    pixel; the result is unchanged and is checked on all 2^24 RGB inputs."
  - `docs/benchmarks.md`: an "After SPEC-034" section with the host's before and after figures
    from named runs (both `u8` paths, and the digests unchanged); the CI per-CPU figures are added
    at ship from the pull request's `bench` jobs (job ids, head/base ratio per path).
  - `guidance/toolchain-brief.md`: one line for `just u8-exhaustive`, as for `just
    write-exhaustive`.
  - `CHANGELOG.md`, Unreleased, Changed: `apply_u8` is faster with the same output bits (SPEC-034),
    with the host figure.

## Acceptance Criteria

- [ ] **Every `u8` input, every corpus table:** for the 58 accepted tables, both interpolations
  and `Uniform(1.0)`, `Uniform(0.37)` and the per-pixel cycle, `apply_u8` on all 2^24 RGB pixels
  (`Layout::Rgb`) equals `apply_f32` on `v / 255.0` followed by the test's quantiser, byte for
  byte: 348 cases. *(T1)*
- [ ] **The table list is the corpus:** T1 checks its list against independent sources before it
  runs. *(T1)*
- [ ] **Every layout and the test cubes:** on the in-memory cubes of `tests/apply_int.rs` (`D1`,
  `D3`, `Shaped`, non-unit domains, wide entries) under every layout and strength case, a
  stated sample of 2^24 equals the definition. *(T2)*
- [ ] **Each table equals its step:** each per-channel table entry equals the general step for
  that value, and the fast path equals `apply_samples::<u8>` on seeded buffers. *(T3)*
- [ ] **Shown red:** each nearest wrong behaviour below makes a named test fail.
- [ ] **No bit moved elsewhere:** every existing test, digest and fuzz target passes unchanged,
  including the bench crate's digests on both architectures.
- [ ] **Faster on the host:** the bench crate's `tetrahedral_u8_rgb` and `trilinear_u8_rgb` are
  faster than on `main` in a named host run, recorded in `docs/benchmarks.md`; the `bench` gate's
  same-job slowdown check passes in CI.
- [ ] **Safety held:** no new `unsafe`, panic path, allocation or dependency; `no_std` and wasm32
  build; `just gates` passes.

## Failing Tests

These are equality tests: before the fast path exists they pass, because `apply_u8` is the
general path. They are shown to work by the nearest wrong behaviours at the end of this section,
each built as a scratch edit in the fast path and caught.

**`tests/apply_u8_exhaustive.rs`** (new; `std`; native only, `#[cfg(not(target_arch =
"wasm32"))]`; `#[cfg_attr(debug_assertions, ignore = "release only: ci/gates.sh test runs it")]`)

- **T1 `u8_every_input_every_corpus_table`.**
  - The list: every `.cube` under `tests/corpus/tier1`, `tier2` and `tier3` that
    `parse(&bytes, &ParseOptions::default())` accepts, sorted by tier then name. Before running,
    assert: each tier-1 file is accepted exactly when its `tier1/MANIFEST.tsv` row's `lenient`
    column is `accept` or `accept+warn`, and every MANIFEST row names a file (an independent
    source per row, design checklist line 5); every tier-2 and tier-3 file is accepted; and the
    counts by body are `D1` 5, `D3` 48, `Shaped` 5 (58).
  - The inputs: pixel `p` in 0..2^24 is `[p & 255, (p >> 8) & 255, p >> 16]`, in chunks of
    65,536 pixels.
  - The cases: `Interp::Trilinear` and `Interp::Tetrahedral`, each with `Strength::Uniform(1.0)`,
    `Strength::Uniform(0.37)` and `Strength::PerPixel` over the cycle `[1.0, 0.0, 0.37, NaN, 0.5,
    -1.0, 2.0, 0.999]`, pixel `p` taking entry `p mod 8` (0 and NaN skip the pixel, -1.0 and 2.0
    are clamped).
  - The reference: `apply_f32` with the same options on the chunk converted by `v as f32 /
    255.0`, then the quantiser written in the test (`ref_quantise` of `tests/apply_int.rs`, copied):
    the definition, not the old code.
  - The check: the chunk's bytes after `apply_u8` equal the reference's, for every chunk. On a
    mismatch, the message names the table, the case and the first pixel.
  - Threads: the tables are shared over `std::thread::available_parallelism()` threads with
    `std::thread::scope`.
  - The last line printed: `U8_EXHAUSTIVE tables=58 cases=348 pixels=5838471168 mismatches=0`
    (348 × 2^24 pixels), and the test asserts those figures.

**`tests/apply_int.rs`** (additions; run under wasm32 too)

- **T2 `apply_u8_sample_every_layout`.** Pixels `p = (k * 40_503) mod 2^24` for `k` in 0..4,096
  (40,503 is odd, so the 4,096 pixels differ), through the file's `run_matrix::<u8>` over
  `cubes()`, every layout and its strength cases, with alpha `(i * 37 + 11) & 255`. Asserts the
  compared count is above 100,000 and the file's existing `expected` agrees.

**`src/fast_u8.rs`** (unit tests, `#[cfg(test)]`)

- **T3a `tables_equal_the_general_steps`.** For a `D3` and a `Shaped` cube with a non-unit,
  per-channel-different domain, sizes 2, 17 and 33, every `v` and channel: `x[v]` has the bits of
  `<u8 as Sample>::load(v)`, and `(at, f)` equal `Lut3d::locate`'s channel for the input `[x; 3]`
  (shaper output for `Shaped`), bits compared. For a `D1` cube: `y[c][v]` equals
  `Lut1d::eval([x; 3])[c]`, and `out[c][v]` equals one pixel through `apply_samples::<u8>` under
  `Uniform(0.37)`.
- **T3b `fast_equals_apply_samples`.** 4,096 seeded random pixels per layout, for the same cubes
  and a table whose entries are all `f32::MAX` (tetrahedral output overflows to `inf`, PATCH-004),
  under `Uniform(0.0)`, `Uniform(1.0)`, `Uniform(0.37)` and a per-pixel slice: the fast path's
  bytes equal `apply_samples::<u8>`'s, so the old code is checked against too.

**Nearest wrong behaviours** (each a scratch edit of the fast path, caught, restored; recorded
in the handback; write and run them before the first verify round, signal
`order-mutants-first-round`):

| Mutant | Caught by |
|---|---|
| M1: `x[v] = f32::from(v) * (1.0 / 255.0)` | T1 (probe 6: 34 of 232 cases on the host), T3a |
| M2: `at[c][v]` one cell up, capped at `n - 2` | T1, T3a |
| M3: green's fraction read from blue's table | T3a (table-build reading), T3b, T2; not T1 (amended at build, 2026-12-25) |
| M4: the shaper skipped in the `Shaped` tables | T1 (the 5 shaped tables), T3a |
| M5: the `D1` byte table built with `s = 1` whatever the strength | T1 (`Uniform(0.37)`), T3b, T2; T3a only when the edit is in `Curves::build` (amended at ship, 2026-12-25) |
| M6: the `D1` byte table used under a per-pixel slice | T1 (per-pixel cycle), T3b |
| M7: `Bgra` read as `Rgba` in the fast path | T2, T3b (T1 is `Rgb` only) |
| M8: strength 0 not skipped (the pixel is blended at `s = 0`) | T3b (the `f32::MAX` table: `0 * inf` is NaN, quantised to 0) |
| M9: the per-pixel strength not clamped | T1 (2.0 and -1.0 in the cycle), T3b |

M8 is equivalent on every corpus table: their entries are finite and `y - x` stays finite, so
`x + 0 * (y - x)` is `x` and quantises back to `v`. Only a table that overflows shows it, which is
why T3b has one. M3 is equivalent on the corpus too: every accepted `D3` and `Shaped` table has
the same domain on all three channels, so green's and blue's cell tables hold the same values
(the corpus files with uneven domains are rejected). T3a, T3b and T2 use a different domain per
channel, which is why they catch it and T1 cannot; the build found this at step 4 and the
architect accepted those three as its catchers. The fallback of `interpolate` (`None`) cannot be reached, so no test can tell its
value; it stays the value `Cube::eval` uses. Reordering the products in a blend or a weighted sum
is not listed: the order of IEEE multiplication of non-NaN operands does not change a result
(design checklist line 10); a change of grouping does, and the fast path calls the same
functions, so it has none.

## Non-Goals

Explicit scope limits. If the implementer thinks any of these need to
happen, they should create a new spec (in this stage's backlog), not
expand this one.

- The `u16` path (SPEC-035) and strided apply (SPEC-036).
- The full 2^24-entry output cube, or `unsafe`, SIMD, threads or a dependency in `src/`.
- Any change to an output bit or a DEC-006 rule; if a table cannot match, it is dropped.
- Speeding up the interpolation itself (for example trilinear's eight checked fetches): this spec
  tables the steps before it and nothing else.
- Changing the `apply` fuzz target: it already compares `apply_u8` with `apply_f32` and the
  quantiser, so it covers the fast path as it is. Only its doc comment may say so.

## Notes for the Implementer

- **STOP** (mark the build `[?]` with a reason) if any T1 case mismatches on the host, if any
  existing digest moves, or if the host bench shows either `u8` path slower than `main`.
- T1's 348 cases are estimated at about 3.3 minutes single-threaded on the host (probe 5); report the
  threaded host time in the handback, and the release `test` gate's time before and after.
- Keep the per-pixel loop's shape close to `apply_samples`: the speed comes from the tables, not
  from reordering the loop. If a reshaped loop is faster, it is still bit-identical only if it
  calls the same functions in the same order.
- The design-time prototype is not in the repository; write the module fresh.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Run every listed nearest-wrong mutant against the design prototype, not only the subtlest
   one. I probed M1 alone; M3 needs a table whose channels have different domains, and the corpus
   has none, so the T1 catcher I named for it was wrong and the build stopped. I would also bench
   the `u16` and `f32` paths in the probe after the refactor step: the shared definitions cost
   about 25% on those paths until the builder added inline hints.

2. **Does any template, constraint, or decision need updating?**
   — Not changed now; recorded in `guidance/signals.yaml`:
   - `mutant-catcher-not-probed` (lesson, N=1): a design names a test as a mutant's catcher
     without running the mutant; M3 (T1) and M5 (T3a) were both wrong, and M8's overflow table
     needed a planted pixel the spec did not give.
   - `shared-definition-inlining` (process-debt, watch): the one-definition refactor moved the
     inlining of the `apply_*` loops; `#[inline(always)]` hints restore it, commented in
     `src/model/lut3d.rs`, with about 3.5% left on aarch64 `u16` and `f32` (inside the gate).
     SPEC-035 and SPEC-036 bench every path after their own refactor commits.

   No DEC: the hints change no output and are recorded in `docs/benchmarks.md`.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. For SPEC-035's design: a uniform strength outside [0, 1] through the fast
   path (verify V9 is caught only by the older `apply_int` tests), and a host bench of every path
   after the refactor commit.

4. **Where was the worst defect caught?**
   — build
   *(The design named T1 as M3's catcher; the build's mutation step found T1 cannot catch it on
   this corpus. No code defect reached verify.)*

5. **What can a user do now that they couldn't before?**
   — Applying a look to an ordinary 8-bit image is faster, by about 1.05 to 1.7 times depending
   on the CPU and the interpolation, with exactly the same output.
     Technical: `apply_u8` tables the per-channel steps once per call (about 7 KiB on the
     stack) for `D1`, `D3` and `Shaped`; equal to the general path on all 2^24 RGB inputs for the
     58 accepted corpus tables, both interpolations and three strength cases (T1, 348 cases,
     release `test` gate on x86_64 and aarch64). CI same-job A/B: tetrahedral `u8` 1.743 (x86_64,
     EPYC 9V45) and 1.397 (aarch64, Neoverse-N2), trilinear `u8` 1.094 and 1.051; host M4 Pro 1.45
     to 1.48 and 1.18 to 1.20. `u16` and `f32` 0.96 to 1.02; no digest moved.
