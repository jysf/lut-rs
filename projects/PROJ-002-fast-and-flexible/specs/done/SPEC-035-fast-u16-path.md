---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-035
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list]  # every verify outcome, oldest first, appended by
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
  to_agent: claude-sonnet-5-5      # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-26

references:
  decisions: [DEC-006, DEC-010, DEC-014]        # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-020, SPEC-034]  # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-034]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-007's <capability>". Optional; null is acceptable.
value_link: "Delivers STAGE-007's fast `apply_u16`: the same output bits, faster, with a written coverage argument."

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
  tokens_estimate: 30000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-26
      notes: "orchestrator design session, main-loop, not separately metered (a u16 prototype in a scratch copy: three table layouts, the corpus and small-cube probes, ten mutants run against both, the bench and per-body timings by buffer size, the design and HANDOFF-104)."
    - cycle: build
      handoff: HANDOFF-104
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 29718378
      estimated_usd: 4.89
      duration_minutes: 66
      recorded_at: 2026-12-26
      notes: "Tokens and cost re-summed by the orchestrator from the builder transcript (131 messages); duration from the harness. One deviation: fast_u8 one and run gained inline(always) in the fast-path commit, because the u16 instances made trilinear_u8_rgb 15 percent slower in the A/B bench (see Deviations). tetrahedral_u16_rgb is faster in both host runs but by 1 to 4 percent, less than the design probe's 1.07x. M1 was not found by a 120-second fuzz run. The spec's task.cycle is not advanced; the orchestrator does that."
    - cycle: verify
      handoff: HANDOFF-105
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 14963679
      estimated_usd: 5.36
      duration_minutes: 29
      recorded_at: 2026-12-26
      notes: "Verdict applies to 8525ce3. Tokens and cost re-summed by the orchestrator from the verifier transcript (82 messages); duration from the harness. Punch list of 4: a stale dead_code allow in src/fast_u16.rs, the inline-hint explanation incomplete (the hints also carry the whole tetrahedral_u16_rgb gain), two CHANGELOG inaccuracies, and no fast-path test above 33 nodes (mutant O3b survives)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-26
      notes: "orchestrator ship session, main-loop, not separately metered: the verify punch list (57ec5a3), CI's aarch64 bench failure on PR #174 and the same-job experiment on both CI CPUs (exp/spec-035-table-bench), the routing by body and target on the user's decision (4fa3fbe), the CI figures, reflection, signals, archive."
  totals:
    tokens_total: 44682057
    estimated_usd: 10.25
    session_count: 4
shipped_at: 2026-12-26
---

# SPEC-035: Fast `u16` path

## Context

STAGE-007 (PROJ-002), second backlog spec; it reuses SPEC-034's table code. `apply_u16`
(SPEC-020) converts each sample with `v as f32 / 65535.0`, evaluates the cube and quantises, one
pixel at a time. As for `u8`, every step before the interpolation reads one channel, so it can be
tabled per channel; but a `u16` channel has 65,536 values, so the tables are about 1 MiB: too large
for the stack, and too large to stay in the fastest cache. Where they live is this spec's design
decision (user decision 2026-12-25). 2^48 inputs cannot be tested exhaustively, so the brief asks
for a written coverage argument and a stated sample.

## Goal

`apply_u16` keeps its signature. For a buffer of at least 262,144 pixels, it builds 65,536-entry
per-channel tables on the heap once per call and looks them up per pixel, except for a plain 3D
table under trilinear interpolation, where the tables were measured slower. Each table is shown
equal to the general path's per-channel step on all 65,536 values, for every accepted corpus table
and for synthetic tables. Whole pixels are checked against the definition on a stated sample on
both sides of the size threshold. Each test is shown red against a deliberate fault, the bench
digests do not move, and the speed-up is recorded per CPU.

## What the design probe found

Probed 2026-12-26 on the host (Apple M4 Pro, macOS arm64, release build), with a prototype in a
scratch copy of the crate (never committed): SPEC-034's `src/fast_u8.rs` ported to `u16`, with
the tables in `Vec`s.

1. **Placement: per call, not a prepared type.** Building the 3D body's tables (196,608
   `locate_channel` calls) takes about 0.19 ms per call, against about 10 ms for a 1 MP buffer. A
   reusable prepared type would save only that, at the cost of a new public type. So the tables
   are built per call, and only above a size threshold (finding 4).
2. **Table layout matters; the straight port barely helps.** On the bench's 1 MP random `u16`
   buffer, `tetrahedral_u16_rgb` went from 101.3 to 105.9 MP/s with the straight port (an `x`
   table and `u32` cell indices, about 1.75 MiB), and `trilinear_u16_rgb` from 41.0 to 38.8. A
   packed `(u32, f32)` table per channel was no better (104.9 and 38.8). The layout kept, `u8`
   cell indices (a cell index is at most `MAX_SIZE - 2` = 254) and `f32` fractions in separate
   tables, with the conversion `v / 65535.0` done per pixel and no `x` table (960 KiB), was best.
   On 1 MP buffers it measured as follows (general → fast; 8 MP gave the same ratios within 0.03):

   | Body, interpolation | Random pixels | Smooth gradient |
   |---|---|---|
   | `D3`, tetrahedral | 100.4 → 107.4 MP/s (1.07x) | 104.7 → 144.1 (1.38x) |
   | `D3`, trilinear | 40.5 → 38.8 (0.96x) | 48.1 → 45.1 (0.94x) |
   | `Shaped`, tetrahedral | 60.2 → 103.5 (1.72x) | 62.2 → 138.3 (2.22x) |
   | `Shaped`, trilinear | 27.4 → 38.8 (1.42x) | 32.9 → 45.4 (1.38x) |
   | `D1`, uniform strength (the `out` table) | 141.4 → 646.5 (4.57x) | 151.7 → 1041.8 (6.87x) |

   (`D3` rows from the 1 MP run of the kept layout; the `Shaped` and `D1` rows from the 1 MP run
   in which the `D1` tables were the straight port's, `y` and `out`; this spec builds `out` alone
   under a uniform strength.) A plain `D3` body under trilinear
   is slower with tables on every buffer measured, so it stays on the general path.
3. **Bit identity on every pixel probed.** The prototype gave the same `u16` output as
   `apply_f32` on `v / 65535.0` plus the quantiser for all 58 accepted corpus tables (5 `D1`, 48
   `D3`, 5 `Shaped`, the list of `tests/apply_u8_exhaustive.rs`), both interpolations and five
   strengths (`Uniform(1.0)`, `Uniform(0.37)`, the per-pixel cycle, `Uniform(2.0)` and
   `Uniform(-0.5)`), on 1,114,112 pixels each: 65,536 pixels on which every channel takes every
   value, plus 2^20 seeded random pixels. 580 cases, 646,184,960 pixels, 0 mismatches, 1.6 s on
   all cores. A small-cube probe (sizes 2 and 17 with a different domain per channel, a shaped
   cube, a `D1` cube, and an all-`f32::MAX` table with the overflow pixel planted, every layout,
   six strength cases, 4,096 pixels each) gave 216 cases, 0 mismatches.
4. **The size threshold.** At small buffers the build dominates. Fast over general, random pixels,
   tetrahedral at strength 1 (trilinear gave ratios as high or higher for `D1` and `Shaped`):

   | Pixels | 8,000 | 16,000 | 32,000 | 64,000 | 128,000 | 256,000 |
   |---|---|---|---|---|---|---|
   | `D3` | 0.26 | 0.46 | 0.65 | 0.77 | 0.91 | 0.98 |
   | `D1` | 0.14 | 0.28 | 0.53 | 1.00 | 1.80 | 2.83 |
   | `Shaped` | 0.18 | 0.46 | 0.73 | 1.04 | 1.38 | 1.50 |

   One threshold of 2^18 = 262,144 pixels (a 512 x 512 image) keeps every body at or above about
   break-even on random pixels, the bench's worst case, and is simple to state.
5. **Every listed mutant was run against the prototype** (signal `mutant-catcher-not-probed`).
   Each of M1 to M10 below failed the probe named in its row and was restored. M3 (green's fraction
   read from blue's table), M7 (`Bgra` read as `Rgba`) and M8 (strength 0 not skipped) pass the
   corpus probe, as predicted: every accepted corpus table has the same domain on each channel, the
   probe is `Rgb` only, and no corpus table overflows. The small-cube probe caught all three, in 96,
   40 and 9 of its 216 cases.
6. **The bench digests did not move** with the prototype (`0x353f4099f57318e3` tetrahedral,
   `0x045b8bdd977e2637` trilinear), and the `u8` paths were within run-to-run noise.
7. **The fuzz target cannot reach the threshold as it is.** libFuzzer's `-max_len=65536` gives at
   most about 10,900 `u16` pixels, below 262,144. Its `-malloc_limit_mb=2` (DEC-014) caps a single
   allocation at 2 MiB: a tiled buffer of 262,144 four-sample pixels is exactly 2,097,152 bytes, at
   the cap (whether libFuzzer refuses an allocation of exactly the cap was not probed), while a
   three-sample one (1,572,864 bytes) and each table (at most 262,144 bytes) are well under it.

## The coverage argument

For an input pixel `(r, g, b)` and clamped strength `s` above 0, the fast path writes, per
channel `c` with sample `v`, `<u16 as Sample>::store(blend(<u16 as Sample>::load(v), y_c, s))`,
where `y = lut.interpolate([at_0(r), at_1(g), at_2(b)], [f_0(r), f_1(g), f_2(b)], interp)` for
`D3` and `Shaped`, and `y_c = d_c(v)` for `D1`. The general path writes the same expression with
`(at, f)` from `Lut3d::locate`, which is `locate_channel` per channel (SPEC-034), and `y_c` from
`Lut1d::eval_channel`. The fast path calls the same functions in the same order. So if every table
entry equals the general step for its channel and value, bit for bit, the two outputs are equal on
every one of the 2^48 inputs. The table entries are checked on all 65,536 values for every
channel, for every accepted corpus table (T3) and for synthetic tables with per-channel domains
(T2). The pixel loop, the skip at strength 0 and the layouts are shared with `apply_u8`, which is
exhaustive on `Rgb` (SPEC-034), and are checked again on whole `u16` pixels (T1, T4, T5).

## Inputs

- **Files to read:** `src/fast_u8.rs` (the tables, `look`, `one`, `run`); `src/apply.rs` (`check`,
  `apply_samples`, `apply_pixel`, `blend`, `clamp_strength`, `Sample`, `quantise`, the `apply_u16`
  rustdoc); `src/model/lut3d.rs` (`locate`, `locate_channel`, `place`, `interpolate`, the inlining
  comment above `place`, `MAX_SIZE`); `src/model/lut1d.rs` (`eval_channel`); `src/eval.rs`
  (`cell`, whose `i` is at most `n - 2`); `tests/apply_u8_exhaustive.rs` (the corpus walk and
  its pins, to copy); `tests/apply_int.rs` (`cubes`, `run_matrix`, `per_pixel_cycle`);
  `fuzz/fuzz_targets/apply.rs`; `ci/gates.sh` (`test`, `fuzz`); `ci/gates-selftest.sh`
  (`v_bench_slowdown`, `v_u8_corpus_count`); `bench/src/workload.rs`; `docs/benchmarks.md`.
- **Decisions:** DEC-006 (integer paths), DEC-010 (benchmarks, the slowdown gate), DEC-014 (the
  fuzz malloc limit).

## Outputs

- **Shared loop.** `one` and `run` in `src/fast_u8.rs` become generic over the sample type
  (`T: Copy`) and `pub(crate)`, and `src/fast_u16.rs` calls them. Their bodies do not change, and
  the line `    let [out_r, out_g, out_b] = pixel([*r, *c1, *b], s);` in `one` keeps its text,
  because the gate self-test's `bench-slowdown` case edits that line (ci fix 1e90af7). This
  refactor is its own commit, and the bench is run on every path right after it (signal
  `shared-definition-inlining`): STOP if any `u8` or `f32` path is more than 3% below the merge
  base in both host runs.
- **The fast path**, a new private module `src/fast_u16.rs` (add it to `ci/package-files.txt`):
  - `pub(crate) const MIN_PIXELS: usize = 1 << 18;` with a comment giving the probe's figures.
  - `pub(crate) fn apply(cube: &Cube, px: &mut [u16], layout: Layout, opts: &Apply<'_>) ->
    Result<(), ApplyError>`, which `apply_u16` calls. In order:
    1. `check(px, layout, opts)?` (the errors and their order are unchanged).
    2. Under `Strength::Uniform(s)` with `clamp_strength(s) == 0.0`: return `Ok(())`. No table is
       built and nothing is written, as in the general path.
    3. If the buffer has fewer than `MIN_PIXELS` pixels, or the body is `Body::D3` and
       `opts.interp` is `Interp::Trilinear`: the general path, `cube.apply_samples(px, layout,
       opts)`.
    4. Otherwise `with_tables(cube, px, layout, opts)`, a private `fn(&Cube, &mut [u16], Layout,
       &Apply<'_>) -> bool` that builds the tables and runs the pixels through `run` with the
       per-pixel work below, for any body, interpolation, strength and buffer size. If any table
       cannot be allocated or a cell index does not fit a `u8`, it returns `false` before writing
       anything, and `apply` runs the general path.
  - **`D3` and `Shaped` tables:** for each channel `c` and `v` in 0..=65535, with `x =
    <u16 as Sample>::load(v)` and `level = x` (or `shaper.eval_channel(c, x)` for `Shaped`),
    `(a, f) = lut.locate_channel(c, level)`; `at[c][v] = u8::try_from(a)` and `frac[c][v] = f`.
    Three `u8` tables and three `f32` tables of 65,536 entries: 960 KiB. Per pixel, `xs` is each
    sample through `<u16 as Sample>::load` (not a table); `y = lut.interpolate(at, f, interp)`,
    falling back as in SPEC-034's `d3` (the 3D table's input); then `blend` and `<u16 as
    Sample>::store` per channel.
  - **`D1` tables:** under a uniform clamped strength `s` above 0, `out[c][v] = <u16 as
    Sample>::store(blend(x, lut.eval_channel(c, x), s))`, three `u16` tables (384 KiB), and each
    pixel is three lookups. Under `PerPixel`, `y[c][v] = lut.eval_channel(c, x)`, three `f32`
    tables (768 KiB), and per pixel `store(blend(load(v), y[c][v], s))`.
  - **Allocation:** each table is a `Vec` of 65,536 entries, reserved with `try_reserve_exact`
    and then filled; the tables are dropped before `apply` returns. No other allocation, no
    `unsafe`, no new panic path (the lookups go through a `look` over a slice with `get`, as in
    `src/fast_u8.rs`; a `u16` indexes a 65,536-entry table in range).
  - `apply_u8` and `apply_f32` are unchanged.
- **Tests:** `tests/apply_u16_corpus.rs` (T1), unit tests in `src/fast_u16.rs` (T2 to T4), an
  addition to `tests/apply_int.rs` (T5), below. `ci/gates.sh`'s `test` gate adds `--test
  apply_u16_corpus` to its release line, after `--test apply_u8_exhaustive`. An `app.just`
  recipe `u16-corpus` runs T1 alone (`cargo test --release --locked --test apply_u16_corpus --
  --nocapture`).
- **Gate self-test:** a case `test-u16-corpus` beside `test-u8-exhaustive`: a function
  `v_u16_corpus_count` that changes T1's count pin `(58, 5, 48, 5),` to `(58, 5, 48, 6),` (and
  checks the edit applied), expecting `u16_every_value_every_corpus_table \.\.\. FAILED` from
  the `test` gate. The existing `bench-slowdown` case must still show all six apply paths `FAIL
  slower`; run it on the host as in the ci fix (a copy of the repository, the violation committed
  as B over A, `ci/gates.sh bench`), and record its six ratios in the handback.
- **Fuzz:** `fuzz/fuzz_targets/apply.rs` gains a tiled mode for `apply_u16`, picked by one more
  option byte (read before the existing ones) when it is 0 (mod 16), so about one input in 16. When
  the decoded buffer and slice lengths are valid: the layout is forced to `Layout::Rgb`; the `k`
  decoded pixels are repeated to exactly 262,144 pixels (pixel `i` is pixel `i mod k`), with a
  per-pixel slice repeated the same way; and the property is that each output pixel `i` equals
  the reference output of pixel `i mod k` (`apply_f32` on the `k` pixels, then the quantiser), and
  the result is `Ok`. The comment says why it is `Rgb` and why 262,144 (findings 7 and 4). A unit
  test in `src/fast_u16.rs`, `min_pixels_reached_by_the_fuzz_tile`, asserts `MIN_PIXELS <= 1 <<
  18`, with a comment naming the fuzz target, so raising the threshold fails a test.
- **Docs:**
  - `apply_u16`'s rustdoc: the line "No allocation: pixels are converted one at a time." is
    replaced by a **Fast path** bullet. For a buffer of at least 262,144 pixels (except a 3D table
    without a shaper under trilinear interpolation, which was measured slower with tables), the
    per-channel steps (the shaper, the domain mapping and the cell, or a 1D table's whole output)
    are computed once per call for the 65,536 values into tables on the heap (at most 960 KiB,
    freed before it returns) and looked up per pixel, with the same operations, so the result is
    the definition's bit for bit. If an allocation fails, the general path runs, with the same
    result. Smaller buffers, and that 3D case, allocate nothing.
  - `docs/api-contract.md`, the Apply (SPEC-020) paragraph at "no allocation, no copy of the
    buffer": `apply_u16` allocates its tables (at most 960 KiB) once per call for buffers of at
    least 262,144 pixels; the definition is unchanged.
  - DEC-006's integer-path bullet gains one dated sentence after SPEC-034's: "(2026-12-26,
    SPEC-035) `apply_u16` does the same for buffers of at least 262,144 pixels, with its tables on
    the heap; each table is checked against the general step on all 65,536 values for every
    accepted corpus table, which, with the shared per-pixel code, covers every input."
  - `docs/benchmarks.md`: an "After SPEC-035" section with the host's before and after figures
    from named runs (both `u16` lines with digests, and the `u8` and `f32` lines unchanged within
    noise), a sentence that the bench's table is a plain `D3`, so `trilinear_u16_rgb` measures the
    general path, and the design probe's per-body table (finding 2) labelled as a design probe of a
    prototype. The CI per-CPU figures are added at ship.
  - `guidance/toolchain-brief.md`: a line for `just u16-corpus`, as for `just u8-exhaustive`,
    with its last line and host time.
  - `fuzz/fuzz_targets/apply.rs`'s module comment: the tiled mode.
  - `CHANGELOG.md`, Unreleased, Changed: `apply_u16` is faster on large buffers with the same
    output bits (SPEC-035), with the host figure, and the allocation it now makes.
  - Grep before writing (design checklist line 9): "no allocation" appears in `src/apply.rs`
    (the `apply_u16` line and the `apply_u8` bullet's "still holds", which stays),
    `docs/api-contract.md`, `src/fast_u8.rs`'s module comment (stays) and `CHANGELOG.md`
    (SPEC-034's entry, which stays).

## Acceptance Criteria

- [x] **Every table entry, every corpus table:** for the 58 accepted tables, each per-channel
  table entry equals the general step on all 65,536 values of each channel, bit for bit. *(T3)*
- [x] **Every table entry, synthetic tables:** the same for `D3`, `Shaped` and `D1` tables with a
  different domain per channel, at sizes 2, 17 and 33, a `D1` of 9 and of 1,024 entries, under
  `Uniform(0.37)`, `Uniform(1.0)` and per-pixel strengths. *(T2)*
- [x] **Whole pixels, the corpus:** for the 58 tables, both interpolations and five strength
  cases, `apply_u16` on 1,114,112 pixels (every value on every channel, plus 2^20 seeded random
  pixels) equals `apply_f32` on `v / 65535.0` plus the test's quantiser: 580 cases. *(T1)*
- [x] **Whole pixels, every layout, both sides of the threshold:** through the public
  `apply_u16`, the `apply_int` test cubes under every layout, interpolation and strength case on
  262,143 and on 262,144 pixels equal the definition. *(T5)*
- [x] **The fast function on small buffers:** `fast_u16::with_tables` equals `apply_samples::<u16>`
  on seeded buffers of every layout, with an overflowing table and its pixel planted. *(T4)*
- [x] **Shown red:** each nearest wrong behaviour below makes the named tests fail.
- [x] **No bit moved elsewhere:** every existing test, digest and fuzz target passes unchanged.
- [x] **Faster on the host:** the bench's `tetrahedral_u16_rgb` is faster than on the merge base
  in two named host runs, and `trilinear_u16_rgb` is within noise (it is the general path); every
  other path within noise; recorded in `docs/benchmarks.md`. The `bench` gate passes in CI.
  *Amended at ship (2026-12-26):* CI's bench on PR #174 measured the plain-`D3` tetrahedral table
  path at 0.919 (AMD EPYC 7763) and 0.516 (Neoverse-N2, gate FAIL) against the host's 1.04 to
  1.07. A same-job experiment on both CI CPUs (branch `exp/spec-035-table-bench`, run 52014256508,
  four extra `u16` paths) measured `D1` tables 1.8x to 7.0x on every CPU and `Shaped` tables 1.31x
  to 1.58x on an EPYC 9V74 but 0.80x to 0.87x on the Neoverse-N2. User decision (2026-12-26): Apple
  speed first; 1D tables on every target, and `Shaped` and tetrahedral plain `D3` tables on Apple
  targets only (`cfg!(target_vendor = "apple")`, `fast_u16::tables_pay`, pinned by
  `tables_pay_as_measured`). The criterion becomes: on the host, `tetrahedral_u16_rgb` faster than
  the merge base in two named runs; in CI, every bench path within noise; the experiment's figures
  recorded in `docs/benchmarks.md`; the `bench` gate passes in CI. Apple figures from two more Macs
  are a follow-up.
- [x] **Safety held:** no new `unsafe`, panic path or dependency; the only new allocation is the
  tables, behind `try_reserve_exact`; `no_std` and wasm32 build; `just gates` passes, and the gate
  self-test's `bench-slowdown` and new `test-u16-corpus` cases go red as stated.

## Failing Tests

These are equality tests: before the fast path exists they pass, because `apply_u16` is the
general path. They are shown to work by the nearest wrong behaviours at the end of this section.
Write them first with the module's table builders as stubs that return the general step, and show
them green.

**`tests/apply_u16_corpus.rs`** (new; `std`; `#![cfg(not(target_arch = "wasm32"))]`;
`#[cfg_attr(debug_assertions, ignore = "release only: ci/gates.sh test runs it")]`)

- **T1 `u16_every_value_every_corpus_table`.**
  - The list: as T1 of `tests/apply_u8_exhaustive.rs`, copied: every `.cube` under `tier1` to
    `tier3` the lenient reader accepts, checked against `tier1/MANIFEST.tsv` row by row, tier 2
    and 3 accepted whole, and the counts by body `(58, 5, 48, 5)`.
  - The pixels, 1,114,112 in one buffer: for `v` in 0..65,536, `[v, (v * 40_503) mod 65_536,
    (v * 30_011 + 17) mod 65_536]` (both multipliers are odd, so each channel takes every value
    once); then 2^20 pixels from xorshift64 seeded `0x9E37_79B9_7F4A_7C15`, each the low three
    16-bit fields of one draw. Assert the buffer has more than 262,144 pixels.
  - The cases: both interpolations, each with `Uniform(1.0)`, `Uniform(0.37)`, `Uniform(2.0)`,
    `Uniform(-0.5)` and `PerPixel` over the cycle `[1.0, 0.0, 0.37, NaN, 0.5, -1.0, 2.0, 0.999]`
    (pixel `p` takes entry `p mod 8`). `Uniform(2.0)` and `Uniform(-0.5)` are the clamp outside
    [0, 1] (SPEC-034 verify V9).
  - The reference: `apply_f32` with the same options on the buffer converted by `v as f32 /
    65535.0`, then the quantiser written in the test (`ref_quantise`, copied).
  - Threads over tables with `std::thread::scope`, as in the `u8` test.
  - The last line printed: `U16_CORPUS tables=58 cases=580 pixels=646184960 mismatches=0`, and
    the test asserts those figures.

**`src/fast_u16.rs`** (unit tests, `#[cfg(test)]`)

- **T2 `tables_equal_the_general_steps`.** The synthetic cubes of `src/fast_u8.rs`'s tests
  (copied or shared), with the `D1` table also at 1,024 entries: for every `v` in 0..=65535 and
  channel, `(u32::from(at[c][v]), frac[c][v])` equals `lut.locate(input)[c]` for the input `[x;
  3]` (the shaper's output for `Shaped`), bits compared; for `D1`, `y[c][v]` has the bits of
  `lut.eval([x; 3])[c]`, and `out[c][v]` equals one pixel `[v; 3]` through
  `apply_samples::<u16>` under `Uniform(0.37)` and under `Uniform(1.0)`.
- **T3 `corpus_tables_equal_the_general_steps`** (`extern crate std` inside the test, as in
  `src/gpu.rs`; `#[cfg(not(target_arch = "wasm32"))]`; release only, like T1; `ci/gates.sh test`
  runs `cargo test --release --lib`). The corpus walk of T1 (by `std::fs` from
  `env!("CARGO_MANIFEST_DIR")`), asserting the counts `(58, 5, 48, 5)`; for each table, the T2
  check on all 65,536 values per channel. It prints `U16_TABLES tables=58 entries=<n>
  mismatches=0`, with `n` the entries compared, and asserts it.
- **T4 `fast_equals_apply_samples`.** As `src/fast_u8.rs`'s T3b, on `u16`, calling `with_tables`
  directly (below the threshold, and for `D3` under trilinear too) and asserting it returns `true`: 4,096 seeded pixels per
  layout, for the synthetic cubes and the all-`f32::MAX` size-2 table over `[0, 1] x [0, 2] x [0,
  1]` with the pixel `[13107, 13107, 0]` planted first (`[0, 13107, 13107]` for `Bgra`; 13,107 /
  65,535 is 0.2, where tetrahedral overflows to `inf`, PATCH-004), under `Uniform(0.0)`,
  `Uniform(1.0)`, `Uniform(0.37)`, `Uniform(2.0)`, `Uniform(-0.5)` and the per-pixel cycle
  `[NaN, -1.0, 0.0, 0.25, 0.5, 1.0, 2.0, 0.9]`, both interpolations.
- **`min_pixels_reached_by_the_fuzz_tile`.** `MIN_PIXELS <= 1 << 18` (see Outputs, Fuzz).

**`tests/apply_int.rs`** (addition; runs under wasm32 too, in the gate's release line)

- **T5 `apply_u16_both_sides_of_the_threshold`** (`#[cfg_attr(debug_assertions, ignore =
  "release only")]`). For `n` in `[262_143, 262_144]`: pixels `[(k * 40_503) mod 65_536, (k *
  30_011 + 17) mod 65_536, (k * 9_973 + 5) mod 65_536]` for `k` in 0..n, through `run_matrix::<u16>`
  (every cube, layout, interpolation and strength case of the file), alpha `(i * 4099 + 7) mod
  65_536`. Asserts the compared count for each `n` (`n * 144`).

**Nearest wrong behaviours** (each a scratch edit of the fast path, caught, restored, recorded in
the handback; all were run against the design prototype, finding 5, so a catcher that does not
fail is a STOP):

| Mutant | Prototype probe (cases failed) | Caught by |
|---|---|---|
| M1: the tables' `x = f32::from(v) * (1.0 / 65535.0)` | corpus 90 of 580; small 45 of 216 | T1, T2, T3, T4 |
| M2: `at[c][v]` one cell up, capped at `n - 2` | corpus 88; small 48 | T1, T2, T3, T4 |
| M3: green's fraction read from blue's table | corpus 0; small 96 | T2, T4, T5; not T1 or T3 (corpus domains are equal per channel) |
| M4: the shaper skipped in the `Shaped` tables | corpus 16; small 48 | T1, T2, T3, T4 |
| M5: the `D1` `out` table built with `s = 1` | corpus 6; small 6 | T1 (`Uniform(0.37)`), T2 (`out` under `Uniform(0.37)`), T4 |
| M6: a `D1` `out` table at one strength used under a per-pixel slice | corpus 6; small 6 | T1 (per-pixel), T4 |
| M7: `Bgra` read as `Rgba` | corpus 0; small 40 | T4, T5 |
| M8: strength 0 not skipped per pixel (blended at `s = 0`) | corpus 0; small 9 | T4 (the overflow pixel: `0 * inf` is NaN, quantised to 0) |
| M9: the per-pixel strength not clamped | corpus 116; small 36 | T1, T4 |
| M10: the uniform strength not clamped (both the 3D and the `D1` arm) | corpus 78; small 66 | T1 (`Uniform(2.0)`), T4 |

Accepted as equivalent, with the reason (not run as kills): the threshold compared with `>` in
place of `>=`, or a `D3` trilinear buffer sent through the tables (both paths give the same bits;
only the bench can tell, and the routing is read in review); the cell index cast with `as u8` in
place of `u8::try_from` (`eval::cell` gives at most `n - 2` = 254, so both give the same value);
the allocation-failure fallback (it runs the general path, so its output is the definition, and no
test can make `try_reserve_exact` fail without a hook, which this spec does not add). Reordering
the products in a blend or a weighted sum is not listed (design checklist line 10).

## Non-Goals

- The `u8` path (SPEC-034) and strided apply (SPEC-036).
- A reusable prepared type or any new public item: the tables are built per call (finding 1).
- A table larger than the per-channel set, `unsafe`, SIMD, threads or a dependency.
- Speeding up the general path, the interpolation itself, or `D3` under trilinear.
- New bench paths (for `D1` or `Shaped` bodies): the bench's paths and digests are pinned, and the
  gate self-test counts six apply paths.
- Any change to an output bit or a DEC-006 rule; if a table cannot match, it is dropped.

## Notes for the Implementer

- **STOP** (mark the build `[?]` with a reason) if T1 or T3 reports any mismatch, if any existing
  digest moves, if the host bench shows `tetrahedral_u16_rgb` not faster than the merge base in
  both runs, if any `u8` or `f32` path is more than 3% below the merge base in both runs after
  the shared-loop refactor, or if a mutant M1 to M10 is not caught by every test its row names.
- Keep the per-pixel closures' shape close to `src/fast_u8.rs`'s `d3` and `d1`: the speed comes
  from the tables. Do not add an `#[inline]` hint to `eval::trilinear` (its comment says why).
- The prototype is not in the repository; write the module fresh.
- Report T1's and T3's threaded host times, and the release `test` gate's time before and after
  (the gate self-test runs the `test` gate in several cases, signal `hosted-job-cap-includes-setup`).

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Measure a speed claim on the CI CPUs before the routing is built on it. The design probe
   and both host runs said the plain-`D3` tetrahedral table was 1.04x to 1.07x faster; CI measured
   0.919 on the AMD EPYC 7763 and 0.516 on the Neoverse-N2 (a gate failure), and `Shaped` tables
   also lost on the N2. A throwaway branch with the probe's extra bench paths, run in CI at design,
   would have shown the per-CPU split before any build.

2. **Does any template, constraint, or decision need updating?**
   — Not changed now; recorded in `guidance/signals.yaml`:
   - `shared-definition-inlining` reaches N=2: the `u16` instances of `fast_u8::one` and `run`
     made `trilinear_u8_rgb` 15% slower until `#[inline(always)]`. Candidate rule: bench every
     path after the commit that adds a second generic instance.
   - `mutant-catcher-not-probed` reaches N=2: the spec named T2 for M3 and T2 and T3 for M5, but
     with the edit at the per-pixel call site (verify's placement) only T4, T5 and T1 catch them.
     Candidate addition: a mutant row names where the edit is made.
   - `host-only-speed-claim` (lesson, N=1, new): a speed gain measured on the host alone did not
     hold on the CI CPUs. Candidate rule: a design that routes on speed runs its probe's bench paths
     in a CI experiment before the build.

   No DEC: DEC-006's dated sentence records the routing, and the per-target choice is the user's
   decision recorded in the amended criterion.

3. **Is there a follow-up spec I should write now before I forget?**
   — Recorded in STAGE-007's backlog, not written now: permanent `D1` and `Shaped` `u16` bench
   paths (CI's bench has only plain `D3` bodies, so the Apple-only tables and the `D1` tables are
   unmeasured there), and Apple figures from two more Macs, which may widen or narrow the Apple
   routing.

4. **Where was the worst defect caught?**
   — ship
   *(CI's aarch64 bench on the pull request: the plain-`D3` table path at 0.516 of the merge
   base. Verify's punch list was documentation and one test size; no output bit was ever wrong.)*

5. **What can a user do now that they couldn't before?**
   — Applying a look to a large 16-bit image is faster on every computer for simple curve-style
   looks (about 2 to 7 times), and on Macs for full colour looks too, with exactly the same output.
     Technical: `apply_u16` builds per-call heap tables (at most 960 KiB, `try_reserve_exact`)
     for buffers of at least 262,144 pixels: `D1` bodies on every target, `Shaped` and tetrahedral
     plain `D3` on Apple targets only (`fast_u16::tables_pay`). Equal to the general path bit for
     bit: every table entry for the 58 corpus tables (T3) and 580 whole-pixel corpus cases (T1).
     Same-job CI A/B (experiment branch): `D1` uniform 7.01x (x86_64) and 5.91x (Neoverse-N2), `D1`
     per-pixel 2.13x and 1.82x; host M4 Pro: `D1` 4.6x and 2.46x, `Shaped` 1.41x to 1.64x, plain
     `D3` tetrahedral 1.04x to 1.07x. CI's bench of the final code (plain `D3`, general path on
     Linux) is 0.99 to 1.03 on every path; no digest moved.
