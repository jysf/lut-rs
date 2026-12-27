---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-036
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
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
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
  related_specs: [SPEC-019, SPEC-020, SPEC-027, SPEC-034, SPEC-035]  # [SPEC-NNN]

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
value_link: "Delivers STAGE-007's strided `apply_*`: padded-row buffers applied without a per-row loop."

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
  tokens_estimate: 25000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-26
      notes: "orchestrator design session, main-loop, not separately metered (a strided prototype in a scratch worktree: four row-loop shapes benched, the inline remarks compared, a 1,512-case equality test and 11 mutants run against it, a 1080p timing of contiguous, strided and row-by-row, the design and HANDOFF-106)."
    - cycle: build
      handoff: HANDOFF-106
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 21089922
      estimated_usd: 4.53
      duration_minutes: 46
      recorded_at: 2026-12-27
      notes: "Tokens and cost re-summed by the orchestrator from the builder transcript (95 messages: 63 build, 32 rework); duration from the harness (29 + 17 minutes). No STOP rule fired at build. Verify round 1 measured D1 u16 strided at 1.05 to 1.24x contiguous; the rework (c3497c5) passes the pixel closure to run_rows by value, after which D1 u16 strided is 0.91 to 0.97x."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 7606810
      estimated_usd: 2.93
      duration_minutes: 13
      recorded_at: 2026-12-27
      notes: "Tokens and cost re-summed by the orchestrator from the verifier transcript (51 messages); duration from the harness. Verify of ace5e47..d0e6971, verdict punch-list: just gates exit 0; M1-M8, M11 and two extra mutants all caught; host bench gate every path >= 0.982; fuzz hook red, clean run green; the 1080p D1 u16 strided figure was 1.05 to 1.24x contiguous (15 of 20 runs over 1.10), against the 10% criterion."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 3053139
      estimated_usd: 2.74
      duration_minutes: 11
      recorded_at: 2026-12-27
      notes: "Tokens and cost re-summed by the orchestrator from the verifier transcript (15 messages, resumed with its round-1 context); duration from the harness. Verify round 2 of b1ef684..12eef39, verdict approved at 12eef39: just gates exit 0 (2,898 passed); M1, M2, M7, M11, V1, V2 caught; host bench gate every path >= 0.992; 1080p over 15 alternating runs, strided/contiguous D1 u16 0.895-0.970, D1 u8 0.983-1.071, D3 u16 1.023-1.059, D3 u8 1.038-1.071."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-27
      notes: "orchestrator ship session, main-loop, not separately metered: the build and verify costs re-summed, two figure corrections (f9bb794), PR #176, CI's bench figures, reflection, signals, archive."

  totals:
    tokens_total: 31749871
    estimated_usd: 10.20
    session_count: 5
shipped_at: 2026-12-27
---

# SPEC-036: Strided `apply_*`

## Context

STAGE-007 (PROJ-002), third and last backlog spec. `apply_*` takes one contiguous buffer, so a
decoder or frame API that pads each row has to be applied row by row; `docs/video.md` ("Row
stride") tells callers to do that, and SPEC-027 named a strided `apply_*` as a PROJ-002 candidate.
Row by row is also slower than it needs to be: each call re-runs the checks, and with SPEC-034 and
SPEC-035 each call builds the `u8` tables again, while a `u16` row (a few thousand pixels) is far
below the 262,144-pixel threshold, so the `u16` tables are never used. A stride is in samples,
since the buffer is already typed.

## Goal

`Cube::apply_f32_strided`, `apply_u16_strided` and `apply_u8_strided` take a buffer of
`height` rows of `width` pixels, each row starting `stride` samples after the one before. Each
equals the contiguous `apply_*` on each row's `width * channels` samples, never reads or writes the
padding or anything past the last row, and returns a typed error for a stride shorter than a row,
a buffer too short for its rows, or a per-pixel slice that is not one value per pixel, before any
write. The tables of the fast paths are built once per call and the `u16` threshold counts the
whole image, so a padded frame is as fast as a contiguous one. `docs/video.md` shows it, and
`apply` fuzzing covers it.

## What the design probe found

A prototype in a scratch worktree of `origin/main` at `ffa04c4` (never pushed), on the host (Apple
M4 Pro):

1. **The row loop must not touch the contiguous loop.** The first prototype made every `apply_*`
   one row loop (the contiguous call as one row), in `fast_u8::run` and `Cube::apply_samples`.
   Every test passed, but in two runs of the host bench gate against `ffa04c4`,
   `tetrahedral_u16_rgb` was 0.957 and 0.959 and `tetrahedral_u8_rgb` 0.952 and 0.952 (inside the
   gate, but a real loss: a control with only the new error variants measured at main's rates).
   Two other shapes lost the same: a row iterator with no closure (96.9 and 133.9 MP/s against
   main's 102.6 and 142.8 in the bench's `run` mode), and a flat branch for one row beside the row
   loop in the same function (93.8 and 135.4). LLVM's inline remarks show the same decisions for
   `Lut3d::corners`, `interpolate` and the pixel closures in all of them, so the cost is in the
   loop's code generation, not a missed inline.
   **The shape that holds** keeps `fast_u8::run` and the general pixel loop exactly as they are,
   and puts the row loop in its own `#[inline(never)]` function that calls them once per row
   (`drive`, `run_rows` and `Cube::apply_rows` below). Two host gate runs against `ffa04c4`: every
   path 0.984 to 1.019 (`tetrahedral_u16_rgb` 0.987 and 0.987, `tetrahedral_u8_rgb` 1.001 and
   1.005). This is signal `shared-definition-inlining` (N=2) again; the build benches every path
   right after the refactor commit.
2. **Strided is as fast as contiguous; row by row is not.** 1920 x 1080 `Rgb`, stride `5824`
   samples (64 samples of padding), tetrahedral, strength 1, best of 15, host, ms:

   | Table | `u16` contiguous | `u16` strided | `u16` row by row | `u8` contiguous | `u8` strided | `u8` row by row |
   |---|---|---|---|---|---|---|
   | `D1`, 1,024 entries | 3.87 to 3.90 | 3.58 to 3.63 | 13.55 to 14.43 | 1.22 to 1.23 | 1.15 to 1.18 | 2.86 to 2.95 |
   | `D3` identity 33 | 17.63 to 17.67 | 17.56 to 17.72 | 19.56 to 19.94 | 12.49 to 12.50 | 12.32 to 12.46 | 13.17 to 13.28 |

   Row by row loses the `u16` tables (each row is below the threshold) and rebuilds the `u8`
   tables per row. These are host figures of a prototype, labelled as such; nothing is routed on
   them.
3. **Equality.** A 1,512-case test (three bodies, three layouts, both interpolations, four strength
   cases, seven shapes, all three sample types) found the prototype equal to the contiguous
   `apply_*` per row, bit for bit, with every padding and tail sample unchanged.
4. **An overflow edge.** With `row = width * channels` saturating, `width = usize::MAX` and
   `stride = usize::MAX` passed the stride check (the saturated row equals the stride) and failed
   later as a short buffer. The check uses `checked_mul`: a row that overflows is longer than any
   stride, so it is `Stride` with `row: usize::MAX`.
5. **Mutants.** M1 to M8 and M11 below were each applied to the prototype, run against its tests
   and restored; each was caught by the test the table names.

## The API

```rust
/// The shape of a buffer whose rows may be padded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rows {
    pub width: usize,   // pixels per row
    pub height: usize,  // rows
    pub stride: usize,  // samples from the start of one row to the start of the next
}

impl Cube {
    pub fn apply_f32_strided(&self, px: &mut [f32], rows: Rows, layout: Layout, opts: &Apply<'_>) -> Result<(), ApplyError>;
    pub fn apply_u16_strided(&self, px: &mut [u16], rows: Rows, layout: Layout, opts: &Apply<'_>) -> Result<(), ApplyError>;
    pub fn apply_u8_strided(&self, px: &mut [u8], rows: Rows, layout: Layout, opts: &Apply<'_>) -> Result<(), ApplyError>;
}

#[non_exhaustive] pub enum ApplyError {
    Length { len: usize, channels: u8 },             // unchanged; never returned by the strided forms
    StrengthLength { pixels: usize, found: usize },  // unchanged
    Stride { stride: usize, row: usize },            // new
    RowsLength { len: usize, needed: usize },        // new
}
```

- **Why separate methods and a struct.** `Apply` has public fields and is built with a struct
  literal, so a new field would break every caller; a stride argument on the existing methods
  would too. `Rows` has public fields and no `Default` for the same reason as `Apply`: callers
  build it with a literal. It is not `#[non_exhaustive]`, so a literal outside the crate works.
- **The rows.** With `channels` the layout's samples per pixel, `row = width * channels`. Row `r`
  (from 0) is `px[r * stride .. r * stride + row]`. The samples between rows (the padding), and
  any samples after the last row, are never read or written; the stride need not be a multiple of
  the channels.
- **The buffer.** `needed = (height - 1) * stride + row` when `height > 0`, else 0: the last row
  need not be padded, and a longer buffer is accepted. The length need not be a multiple of the
  channels (`Length` is never returned).
- **Strength.** `Uniform` as for the contiguous forms. `PerPixel(m)` holds one value per pixel of
  the image, `width * height` values, row-major (pixel `x` of row `r` is `m[r * width + x]`); it is
  not indexed by buffer position.
- **Checks, in this order, before any write.**
  1. `Stride { stride, row }` if `width * channels` overflows (`row` is then `usize::MAX`) or
     `stride < row`. Checked for every height, 0 and 1 included.
  2. `RowsLength { len, needed }` if `px.len() < needed`; `needed` saturates at `usize::MAX`
     (then no buffer is long enough).
  3. `StrengthLength { pixels, found }` with `pixels = width * height` if a per-pixel slice
     differs from it (this cannot overflow once check 2 passed: `width * height <= needed`).

  `width == 0` or `height == 0` is `Ok(())` once the checks pass, and nothing is written.
- **Display**, one line each: `row stride {stride} is shorter than a row of {row} samples`;
  `pixel buffer length {len} is shorter than the {needed} samples its rows need`.
- **Equality.** On `Ok`, the buffer equals calling the contiguous `apply_*` on each row's slice in
  turn, with `PerPixel(&m[r * width .. (r + 1) * width])` for row `r`, bit for bit, for every
  layout, interpolation and strength. No numeric rule changes; DEC-006 is untouched.
- **The fast paths.** `apply_u8_strided` builds the `u8` tables once per call. `apply_u16_strided`
  decides the table path on the image's `width * height` pixels against
  `fast_u16::MIN_PIXELS` and `tables_pay`, and builds the tables once per call. The bits are the
  same either way; this is speed.

## The code shape (finding 1)

- `src/apply.rs`: `Rows`; `check` keeps its checks and order and returns `Result<(), _>` as now;
  a new `pub(crate) fn check_rows(px, rows, layout, opts) -> Result<(), ApplyError>`; a new
  `pub(crate) fn for_rows(px, rows, layout, strength, each)` that calls `each(row_slice,
  row_strength)` for each row (`px.chunks_mut(stride).take(height)`, each chunk cut to `..row`
  with `get_mut`, a per-pixel slice cut with `m.chunks(width)`; no call when `row == 0` or
  `height == 0`, so `chunks_mut` never gets 0). `Cube::apply_samples` stays the checks plus the
  existing flat pixel loop (moved into an `#[inline(always)]` private `apply_line`); a new
  `#[inline(never)] pub(crate) fn apply_rows` runs `for_rows` with `apply_line` per row. The three
  public strided methods: `check_rows`, then the path.
- `src/fast_u8.rs`: `one` and `run` unchanged, keeping their `#[inline(always)]` and comment. New
  `#[inline(always)] pub(crate) fn drive(px, rows: Option<Rows>, layout, strength, pixel)`:
  `None` calls `run(px, …)`, `Some(rows)` calls `run_rows(px, rows, …, &pixel)`, a new
  `#[inline(never)]` function that runs `for_rows` with `run` per row. `d3` and `d1` take
  `rows: Option<Rows>` and call `drive` where they call `run` now. `apply` passes `None`; a new
  `pub(crate) fn apply_rows(cube, px, rows: Option<Rows>, layout, opts)` holds the body of
  `apply` after the check, and `apply_u8_strided` calls it with `Some(rows)`.
- `src/fast_u16.rs`: the same `rows: Option<Rows>` through `with_tables`, `d3` and `d1`, calling
  `fast_u8::drive`. `apply` keeps its check and calls a new `pub(crate) fn apply_rows(cube, px,
  pixels, rows: Option<Rows>, layout, opts)`, where `pixels` is the image's pixel count (the
  buffer's for the contiguous form, `width * height` for the strided one); the general-path
  fallback is `apply_samples`' loop for `None` and `Cube::apply_rows` for `Some`.
- `#[inline(never)]` on `run_rows` and `Cube::apply_rows` is the point of the shape (finding 1);
  each gets a two-line comment saying so, citing `docs/benchmarks.md` "After SPEC-036".

## Inputs

- **Files to read:** `src/apply.rs`, `src/fast_u8.rs`, `src/fast_u16.rs`, `src/error.rs`,
  `src/lib.rs` (exports); `tests/apply_int.rs` (its cubes and `XorShift`, which T1 copies);
  `fuzz/fuzz_targets/apply.rs` (the trailer bytes and the tiled mode); `docs/video.md`;
  `docs/api-contract.md` "Apply (SPEC-019)" and "Integer apply (SPEC-020)"; `docs/benchmarks.md`
  "After SPEC-035"; `ci/gates-selftest.sh` `v_bench_slowdown` (its awk edits the `pixel(...)` line
  of `one`, which stays as it is).
- **External APIs:** none.

## Outputs

- **Files created:** `tests/apply_strided.rs` (T1 to T4).
- **Files modified:**
  - `src/apply.rs`, `src/fast_u8.rs`, `src/fast_u16.rs`: the shape above. The existing unit tests
    in `fast_u8` and `fast_u16` pass `None` where they call `d1`, `d3` or `with_tables`.
  - `src/error.rs`: the two variants, their docs and `Display`; the `ApplyError` doc's order line
    names both orders (contiguous: `Length`, `StrengthLength`; strided: `Stride`, `RowsLength`,
    `StrengthLength`).
  - `src/lib.rs`: `pub use apply::{Apply, Layout, Rows, Strength};`.
  - `ci/gates.sh`, the `test` gate's release line (the one with `--test apply_u16_corpus`): gains
    `--test apply_strided`, so T2 runs in CI on x86_64 and aarch64. The wasm line (`--target
    wasm32-wasip1`) gains `--test apply_strided` too; report the `wasm-test` gate's time before
    and after (not measured at design).
  - Rustdoc: `Rows` (each field); each strided method (what it equals, the rows, the buffer, the
    strength indexing, the checks, never panics), with one doctest on `apply_u16_strided`: a 2 x 2
    `Rgb` image with stride 7, an identity table, padding `[9]` left as it is. `apply_f32`,
    `apply_u16` and `apply_u8` each gain one line pointing to their strided form.
  - `fuzz/fuzz_targets/apply.rs`: the strided mode (below) and its module-doc paragraph.
  - `docs/api-contract.md`: a "Strided apply (SPEC-036)" section after "Integer apply (SPEC-020)",
    with the code block above (the two new variants also added to the block in "Apply
    (SPEC-019)"), the rows, buffer, strength and check rules, the equality, and the fast-path line.
  - `docs/video.md` "Row stride": the strided call replaces the row-by-row advice (a short Rust
    snippet naming `Rows { width, height, stride }` with the stride in samples, and a note that a
    stride in bytes is divided by the sample size first); the `rawvideo` pipe has no padding, so
    the example applies one contiguous call per frame. The intro line keeps "row stride".
  - `examples/raw_video.rs`: the module doc's "no row padding" bullet gains "(a padded source
    would use `Cube::apply_u16_strided`)". The frame loop is unchanged: its input has no padding.
  - `docs/benchmarks.md`: an "After SPEC-036" section: the host gate runs after the refactor
    commit and on the branch (seven lines with digests), the design probe's finding 1 (the shapes
    and their ratios, labelled as a prototype probe), the build's own 1080p timing (finding 2's
    table, re-measured on the branch), and a line that CI's figures are recorded at ship.
  - `README.md`, the "Apply" bullet: one clause, "or a buffer with padded rows with the
    `_strided` forms".
  - `CHANGELOG.md`, Unreleased, Added: the strided forms, `Rows`, the two error variants, the
    1080p host figure.
- **New flags / options:** none.
- **Database changes:** none.

### The fuzz strided mode

`check_cube` reads its options with `from_end(data, k)`; the tiled mode is `from_end(data, 9) % 16
== 0`. The strided mode is `from_end(data, 9) % 16 == 1` (so about one input in 16, never both),
and runs after `check_type` for each sample type, on the same decoded samples (`in16`, `in8`, of
`len` samples), layout, interpolation and uniform strength:

- `width = 1 + from_end(data, 10) % 16`; `b = from_end(data, 11)`; `pad = b % 8` samples (so not
  always a multiple of the channels); `stride = width * step + pad`; `height = (len + pad) /
  stride` (so the last row may be unpadded, and `height` may be 0).
- Error cases: when `b & 8 != 0`, the call uses `stride - pad - 1` (one sample short of a row: a
  `Stride` error); otherwise, when `b & 16 != 0`, it uses `height + 1` (a `RowsLength` error,
  unless the buffer happens to be long enough).
- A per-pixel slice (`per_pixel`) has `width * height` values from `per_pixel_slice`, plus one when
  `slice_delta == 0` and minus one when it is 1, as the contiguous slice is.
- **Properties,** for `apply_u16_strided` and `apply_u8_strided`: no panic. The expected result is
  computed in the target from the rules in "The API", with its own `checked_mul` and saturating
  arithmetic: the error (`Stride`, then `RowsLength`, then `StrengthLength`, with their fields), or
  else the contiguous `apply_*` called on each row's slice with its strength slice. On `Ok` the
  buffer equals it and every sample outside the rows is unchanged; on `Err` the error equals it
  and the buffer is unchanged.
- A failed property panics with a message starting `strided property failed:`.
- **Test-only hook.** A new value of the existing hook, `LUT_RS_FUZZ_FAULT=strided`, flips the
  lowest bit of the first sample of the first row after the strided call and before the
  properties are checked, in this mode only (`apply` keeps its meaning; any other value does
  nothing). Like the hook's other values it ends the run as a fuzz crash (libFuzzer's own exit
  code, which a clean run never gives). Shown red by a host run: `FUZZ_TARGETS=apply FUZZ_SECONDS=60
  LUT_RS_FUZZ_FAULT=strided sh ci/gates.sh fuzz` fails with `strided property failed`, and the same
  run without the hook passes. No gate self-test case is added: the mode's failure path is the
  same panic-in-property mechanism the existing `fuzz-apply-property` case shows red, and a fuzz
  case adds minutes to the self-test job.
- The module doc gains a paragraph for the mode and the three bytes.

## Acceptance Criteria

- [ ] **Equal per row:** for each sample type, the T1 cubes, every layout, both interpolations and
  the five strength cases, each strided call equals the contiguous `apply_*` per row, bit for bit,
  with every padding and tail sample unchanged (sentinels compared by bits). *(T1)*
- [ ] **The `u16` table path on a strided image:** on a 513 x 512 `Rgb` image (262,656 pixels,
  above the threshold, each row below it) with a `D1` body (table path on every target) and a
  shaped body (table path on Apple), strided equals row by row, which runs the general path. *(T2)*
- [ ] **The checks:** each error, its fields and its order, the buffer unchanged on each; the
  zero cases `Ok`; the two overflow cases; both `Display` lines. *(T3)*
- [ ] **A stride equal to the row:** strided equals the contiguous call on the whole buffer, for
  each sample type, a `D1` and a `D3` body, `Rgb` and `Bgra`, uniform and per-pixel strength.
  *(T4)*
- [ ] **Shown red:** each nearest wrong behaviour M1 to M8 and M11 fails the tests its row names;
  M9 and M10 are measured as stated.
- [ ] **No bit moved:** every existing test, digest and fuzz target passes unchanged.
- [ ] **No slower:** after the refactor commit and on the branch, two host runs of the `bench`
  gate against the merge base have every path at or above 0.97; the `bench` gate passes in CI on
  both CPUs. `docs/benchmarks.md` records them.
- [ ] **As fast as contiguous:** on the host, the 1080p timing (finding 2's table) has each
  strided figure within 10% of its contiguous figure; recorded in `docs/benchmarks.md`.
- [ ] **Fuzzed:** the `apply` target's strided mode runs in its gate with the properties above;
  a 60-second host run with `LUT_RS_FUZZ_FAULT=strided` fails with `strided property failed`, and
  without it passes.
- [ ] **Safety held:** no new `unsafe`, panic path, allocation or dependency; `no_std` and wasm32
  build; `just gates` passes.

## Failing Tests

Written during design, before the handoff. T1 to T4 are in `tests/apply_strided.rs` (new), which
copies `tests/apply_int.rs`'s `XorShift` and cube builders (the file's own copies, not shared).

- **T1 `strided_equals_rows`.** Cubes: `nonsep_lut(5, UNIT)`, `wild_lut()`, `nonsep_lut(4,
  [0,-1,10]..[1,1,20])`, `d1_cube()`, `shaped_cube()`. Layouts `Rgb`, `Rgba`, `Bgra`; both
  interpolations; strengths `Uniform(1.0)`, `Uniform(0.37)`, `Uniform(0.0)`, `Uniform(f32::NAN)`
  and `PerPixel(m)` with `m[i]` cycling `[0.0, 1.0, 0.37, 0.8, -1.0, 2.0, NaN]` plus `i * 1e-4`
  on the in-range values (so no two pixels of a row share a strength). Shapes `(width, height,
  pad, tail)`: `(1, 1, 0, 0)`, `(7, 5, 0, 0)`, `(7, 5, 1, 0)`, `(7, 5, 5, 3)`, `(13, 4, 2, 0)`,
  `(3, 9, 7, 1)`, `(4, 3, 2, 20)` (a tail longer than the padding), `(1, 6, 1, 0)`, with `stride =
  width * channels + pad` and `len = (height - 1) * stride + width * channels + tail`. Inputs per
  type: `f32` from `XorShift` in [-0.25, 1.25) with NaN, `-0.0` and infinities planted; `u16` and
  `u8` uniform with the two ends planted. Padding and tail hold sentinels (`f32` NaN payloads
  `0x7FC0_1234 + i`, integers `0xABCD ^ i` and `0xA5 ^ i`). Expected: the contiguous `apply_*`
  on each row's slice in turn, with the row's strength slice. Compared by bits over the whole
  buffer. The test prints `STRIDED cases=3600` (3 types x 5 cubes x 3 layouts x 2 interps x 5
  strengths x 8 shapes) and asserts the count. Debug-build time on the host is under 10 s
  (prototype: 1,512 cases in 0.1 s release).
- **T2 `strided_u16_tables`.** 513 x 512 `Rgb`, pad 5, `u16` from `XorShift`; bodies `d1_cube()`
  and `shaped_cube()`; both interpolations; `Uniform(1.0)`, `Uniform(0.37)` and `PerPixel(m)` as
  T1. Expected: row by row with `apply_u16` (each row has 513 pixels, so the general path).
  Compared by bits; padding unchanged. Release only (`#[cfg_attr(debug_assertions, ignore)]`,
  as `tests/apply_u8_exhaustive.rs` does), so the `test` gate's release line runs it.
- **T3 `strided_checks`.** On a `u16` buffer of 20 samples all 7, `Rgb`, a `D3` table (and the
  same cases on `f32` and `u8` buffers of 20 samples), each asserted with `assert_eq!` on the whole
  `Result`, and the buffer unchanged after each error:
  - `Rows { width: 3, height: 2, stride: 8 }` gives `Stride { stride: 8, row: 9 }`; with `height:
    1` and with `height: 0` the same (M3);
  - `{ 3, 3, 9 }` gives `RowsLength { len: 20, needed: 27 }`;
  - `{ 3, 9, 8 }` (both wrong) gives `Stride { stride: 8, row: 9 }` (M5);
  - with `PerPixel` of 3 values: `{ 2, 2, 10 }` gives `StrengthLength { pixels: 4, found: 3 }`, and
    `{ 2, 3, 10 }` (length and slice both wrong) gives `RowsLength { len: 20, needed: 26 }`;
  - `{ usize::MAX, 2, usize::MAX }` gives `Stride { stride: usize::MAX, row: usize::MAX }` (M8);
    `{ usize::MAX / 2, 2, usize::MAX }` the same; `{ 1, usize::MAX, 3 }` gives `RowsLength { len:
    20, needed: usize::MAX }`;
  - `Ok(())` and nothing written: `{ 0, 5, 0 }`; `{ 4, 0, 12 }` on an empty buffer; `{ 1, 3, 6
    }` on 15 samples (the last row unpadded: needed 15, M4);
  - `Display` of both new variants, exact strings.
- **T4 `strided_stride_is_row`.** `stride = width * channels`, `(width, height) = (5, 4)`, for
  each type, `d1_cube()` and `nonsep_lut(5, UNIT)`, `Rgb` and `Bgra`, `Uniform(0.37)` and
  `PerPixel`: equals one contiguous call on the whole buffer.
- **Unit tests.** `fast_u8` and `fast_u16`'s existing tests pass `None` for `rows`; no new unit
  test.

### Nearest wrong behaviours

Each is a scratch edit in the file and place named, run, caught, and restored.

| # | Wrong behaviour | Where the edit is made | Caught by |
|---|---|---|---|
| M1 | per-pixel strength indexed by buffer position: `m.chunks(stride / channels)` | `apply::for_rows` | T1 (per-pixel cases with `pad >= channels`) |
| M2 | the padding written: each chunk not cut to `..row` | `apply::for_rows` | T1 (sentinels) |
| M3 | the stride checked only when `height > 1` | `apply::check_rows` | T3 |
| M4 | `needed = height * stride` (the last row must be padded) | `apply::check_rows` | T1 (`tail` 0 shapes), T3 |
| M5 | the buffer length checked before the stride | `apply::check_rows` | T3 |
| M6 | the strength count is `width`, not `width * height` | `apply::check_rows` | T1, T3 |
| M7 | `.take(height)` dropped | `apply::for_rows` | T1 (`(4, 3, 2, 20)`) |
| M8 | `row` saturating instead of checked | `apply::check_rows` | T3 |
| M9 | the `u16` table decision on one row's pixels (`width`) | `fast_u16::apply_rows`' caller in `apply_u16_strided` | speed only: the 1080p `D1` `u16` strided figure falls to the row-by-row one; measured, not a test |
| M10 | one row loop in `run` for every call (finding 1's first shape) | `fast_u8::run` | speed only: the host bench gate's tetrahedral integer paths near 0.95; measured |
| M11 | `Bgra` passed as `Rgba` to the per-row loop | `fast_u8::run_rows` | T1 (`Bgra` cases) |

Run M1 to M8 and M11 against all of T1 to T4 and report which tests fail. M9 and M10 are speed
only; run M9 with the 1080p timing and quote the figure.

## Non-Goals

- Planar, YUV or video-range layouts.
- A stride in bytes, or negative (bottom-up) strides.
- Changing the fast paths' rules (SPEC-034, SPEC-035): only their loop gains rows.
- A bench path for the strided forms; the 1080p timing is a host record.
- Changing `raw_video`'s frame loop: its pipe has no padding.

## Notes for the Implementer

- Do not change `one`, `run` or the general pixel loop's body; finding 1 is why. Bench every path
  right after the refactor commit (two host gate runs against the merge base) and stop if any path
  is below 0.97 in both.
- `chunks_mut(0)` panics: `for_rows` returns before it when `row == 0` or `height == 0`.
- Use `get_mut(..row)`, not indexing; the crate denies `indexing_slicing`.
- The fuzz target's reference loop is written in the target from the rules above; it calls the
  library's contiguous `apply_*` per row, which the target already checks against the definition.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Time the speed criterion the way verify times it: several runs, alternating which call goes
   first, and report the range. The build reported one run each (1.078 at worst) and passed the
   10% criterion; verify's 20 runs put the `D1` `u16` strided case at 1.05 to 1.24 times
   contiguous. The design prototype had passed the closure by value, so a diff of the build's row
   loop against the prototype's would also have caught it.

2. **Does any template, constraint, or decision need updating?**
   — Not changed now; recorded in `guidance/signals.yaml`:
   - `shared-definition-inlining` reaches N=3: the pixel closure passed by reference into the
     out-of-line `run_rows` made the loop reload the `u16` 1D table pointers on every lookup; by
     value, with the tables captured as slices, fixed it (c3497c5). Candidate rule: a closure
     handed to an out-of-line hot loop goes by value.
   - `single-run-speed-figure` (lesson, N=1, new): a speed criterion checked on one run per cell
     passed at build and failed at verify. Candidate rule: a timing criterion is checked over at
     least 10 alternating runs and reported as a range.

   No DEC: the spec's code shape already records why the row loop is out of line.

3. **Is there a follow-up spec I should write now before I forget?**
   — None new. `raw_video`'s frame loop stays contiguous (its pipe has no padding); a strided
   bench path in CI is listed in STAGE-007's follow-ups, beside SPEC-035's `D1` and `Shaped`
   bench paths, for the stage close to decide.

4. **Where was the worst defect caught?**
   — verify
   *(The `D1` `u16` strided figure was 1.05 to 1.24 times contiguous, over the 10% criterion;
   fixed in c3497c5. No output bit was ever wrong.)*

5. **What can a user do now that they couldn't before?**
   — A video frame or decoded image whose rows are padded can be colour-graded in one call, at the
   same speed as an unpadded image, instead of one call per row (up to 5 times slower for 16-bit).
     Technical: `Cube::apply_{f32,u16,u8}_strided` with `Rows { width, height, stride }` (stride in
     samples); bit for bit equal to the contiguous `apply_*` per row (T1, 3,600 cases), padding and
     tail never touched; `ApplyError::Stride` and `RowsLength` before any write. 1080p padded `Rgb`
     on an Apple M4 Pro, strided over contiguous across 15 to 20 alternating runs: `D1` `u16` 0.89
     to 0.97, `D1` `u8` 0.94 to 1.07, `D3` `u16` 1.02 to 1.06, `D3` `u8` 1.04 to 1.07; row by row
     was about 5 times slower for `D1` `u16`. Contiguous paths unchanged (host bench gate at or
     above 0.97; CI figures in `docs/benchmarks.md`).
