---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-019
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
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-004, DEC-006, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, numeric-contract-operations, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-015, SPEC-016, SPEC-018, SPEC-020]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-016, SPEC-018]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-003's <capability>". Optional; null is acceptable.
value_link: "the first buffer API, apply_f32, whose blend and layouts the integer paths in SPEC-020 inherit, completing STAGE-003's apply outcome for f32"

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
    - cycle: build
      handoff: HANDOFF-055
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 17492414
      estimated_usd: 4.13
      duration_minutes: null
      recorded_at: 2026-12-09
      notes: "Re-summed by the orchestrator after the merge from the full build transcript (subagent file agent-aeae04752ec0edc2a, 98 messages, each message.id once with its largest output_tokens): 17,492,414, including the CI wait after the handback. The builder reported a floor of 11,144,656. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-aeae04752ec0edc2a (each message.id once): input 208, output 75,712, cache write 5m 675,719 / 1h 0, cache read 16,740,775."
    - cycle: verify
      handoff: HANDOFF-056
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 9910237
      estimated_usd: 4.28
      duration_minutes: null
      recorded_at: 2026-12-09
      notes: "Re-summed by the orchestrator after the merge from the full verify transcript (subagent file agent-affd55310bb250c79, 64 messages, each message.id once with its largest output_tokens): 9,910,237. The verifier reported a floor of 6,094,047. Round 1: APPROVED at 7850387, conditional on PR #97 (DEC-006 NaN bits). Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-affd55310bb250c79 (each message.id once): input 132, output 65,278, cache write 5m 209,888 / 1h 0, cache read 9,634,939."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-09
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 27402651
    estimated_usd: 8.41
    session_count: 3
shipped_at: 2026-12-09
---

# SPEC-019: `apply_f32`: RGB, RGBA and BGRA layouts with alpha untouched, uniform and per-pixel strength (clamped, NaN as 0), `ApplyError` on a length mismatch, strength 0 and 1 properties

## Context

Part of STAGE-003 (Evaluation) in PROJ-001. `Cube::eval` (SPEC-015, SPEC-016, SPEC-018) maps one colour. Nothing yet applies a LUT to a pixel buffer. `apply_f32` is the first buffer API. SPEC-020 defines `apply_u16` and `apply_u8` as `apply_f32` followed by quantisation, so this spec fixes the behaviour they inherit.

## Goal

`Cube::apply_f32(px, layout, &opts)` evaluates every pixel of an interleaved `f32` buffer in place:
- it supports RGB, RGBA and BGRA, and the alpha sample is never read or written;
- strength is uniform or per pixel, clamped to [0, 1] with NaN as 0, and blended by the rule the user chose on 2026-12-09;
- strength 0 leaves the buffer bit-identical, and strength 1 writes exactly `Cube::eval`'s output;
- a buffer or strength slice of the wrong length returns `ApplyError`, and nothing is written;
- the output is bit-identical on x86_64, aarch64 and wasm32.

## User decision (2026-12-09)

**The blend: DEC-006's literal form, with exact ends.** For each colour channel, with `s` the clamped strength, `x` the input sample and `y` the LUT's output for that pixel:
- `s == 0`: the pixel is left untouched (not written, and the LUT is not evaluated);
- `s == 1`: `y` is written as it is;
- otherwise `x + (s * (y - x))`, in that order, never fused.

The design probe (facts 1 and 2) showed why:
- The literal form alone is bounded and monotone inside (0, 1), but at `s = 1` it is not the LUT's output on 44% of wide-range inputs. With an infinite or NaN pixel it also changes the pixel at `s = 0`.
- The lerp form `(x * (1 - s)) + (y * s)`, as in `eval`'s linear step, is exact at both ends. Inside (0, 1) it moves a pixel the LUT leaves unchanged on 18% of inputs, and it can overshoot and go non-monotone.
- The branches are on `s` only, which a shader can match.

DEC-006's strength line is amended in this design PR, with the user's approval (see "Decision edit").

**NaN bits (2026-12-09, after the build).** An infinite colour sample at a strength inside (0, 1) computes `inf - inf`, a NaN whose bits differ between x86_64 and aarch64. The user kept the formula as it is, with no canonicalising branch, and DEC-006's determinism line now reads "bit-identical on x86_64, aarch64 and wasm32, except the bits of a NaN result". The digest hashes a NaN colour sample as one value, and the tests check such a sample with `is_nan()`. Every other comparison stays on bits.

## Verified at design time (AGENTS.md section 15 probe)

Each fact was checked on `main` at `fe44422`, on macOS arm64. The probe crate is not committed. STOP if any fact has moved or differs.

1. **The blend forms.** The probe ran:
   - 20,000,000 random pairs inside (0, 1): full-mantissa `f32`, magnitudes 2^-7 to 2^2, both signs, `s` strictly inside (0, 1);
   - 2,000,000 pairs at the ends, with magnitudes 2^-8 to 2^3;
   - the 144 pairs of 12 specials: ±0, ±1, ±inf, NaN, ±1e38, a subnormal, 0.5 and `f32::MAX`.

   | Form | `s = 1` ≠ `y` | ends, specials (`s = 0`, `s = 1`) | outside [x, y] | non-monotone in `s` | `x == y` moved |
   |---|---|---|---|---|---|
   | `x + (s * (y - x))` | 885,635 of 2M | 60 and 61 of 144 | 0 | 0 | 0 |
   | `(x * (1 - s)) + (y * s)` | 0 | 39 and 39 of 144 | 20 | 223 | 3,612,467 |
   | literal, with the exact ends (chosen) | 0 | 0 and 0 of 144 | 0 | 0 | 0 |

   The literal form overflows to a non-finite result on 2 finite special pairs at `s = 0.5` (`y - x` overflows: `f32::MAX` with `-1e38`, both ways round; corrected at ship, since `1e38 - (-1e38)` is `2e38`, below `f32::MAX`). The lerp form does not. Record this in the contract; it is not a STOP.
2. **On a real table** (the 17-point identity `Lut3d`, trilinear, the diagonal `r = g = b`, 2,000,000 inputs): the LUT returned its input bit for bit on 1,930,635, and the chosen blend left all of those unchanged, each at its own random `s` inside (0, 1).
3. **Non-finite pixels inside (0, 1).** With the identity table, a NaN, +inf or -inf red sample gives NaN at `s = 0.5`. The LUT maps them to 0, 1 and 0, which is what `s = 1` writes. Document this; do not special-case it.
4. **Where things live:**
   - There is no `apply` code in `src/`. `src/lib.rs` line 17 says "applying LUTs to pixels arrives in a later change", and its exports are lines 48 to 55.
   - `Cube::eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3]` is `src/model/cube.rs` line 103. It ignores `interp` for `Body::D1`.
   - The errors live in `src/error.rs`: `#[non_exhaustive]`, `Debug, Clone, PartialEq, Eq`, a one-line `Display` and `core::error::Error`.
   - `docs/api-contract.md` line 23 lists the Apply row, and line 397 says `apply_*` returns `ApplyError` on a length mismatch.
   - The brief gives the signatures (lines 246 to 253) and the strength rule (lines 310 to 312).
   - DEC-006's strength line is line 45.

## Decision edit (in this PR, approved by the user)

DEC-006's strength bullet becomes:

> - **Strength.** `out = in + s * (lut(in) - in)`, evaluated as `in + (s * (lut(in) - in))` and never fused, with `s` clamped to [0, 1] and NaN treated as 0. At `s = 0` the pixel is left untouched and the LUT is not evaluated; at `s = 1` the LUT's output is written as it is. The formula alone misses both ends on wide-range or non-finite input: strength 0 is the identity and strength 1 equals the LUT, bit for bit (decided 2026-12-09, SPEC-019).

The integer-paths bullet stays as it is.

## Inputs

- **Files to read:**
  - `src/model/cube.rs`, `src/eval.rs`, `src/error.rs` and `src/lib.rs`;
  - `tests/eval_3d.rs` and `tests/eval_tetra.rs` (their digest and independent-reference style);
  - `docs/api-contract.md`;
  - DEC-006 (as amended here) and DEC-004.
- **External tools:** none. `apply_f32` at strength 1 is `Cube::eval`, which SPEC-017 and SPEC-018 already check against OCIO.

## Outputs

- **Files created:**
  - `src/apply.rs`: `Layout`, `Apply`, `Strength`, `Cube::apply_f32` and the blend.
  - `tests/apply_f32.rs`: the tests below.
- **Files modified:**
  - `src/error.rs`: `ApplyError`.
  - `src/lib.rs`: the exports, and the crate docs (line 17).
  - `docs/api-contract.md`: an "Apply (SPEC-019)" section.
- **The public API**, as the brief gives it:
  ```rust
  impl Cube {
      pub fn apply_f32(&self, px: &mut [f32], layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
  }
  #[non_exhaustive] pub enum Layout { Rgb, Rgba, Bgra }                    // Debug, Clone, Copy, PartialEq, Eq
  pub struct Apply<'m> { pub interp: Interp, pub strength: Strength<'m> }  // Debug, Clone, Copy, PartialEq
  #[non_exhaustive] pub enum Strength<'m> { Uniform(f32), PerPixel(&'m [f32]) } // Debug, Clone, Copy, PartialEq
  #[non_exhaustive] pub enum ApplyError {                                 // Debug, Clone, PartialEq, Eq
      Length { len: usize, channels: u8 },           // px.len() is not a multiple of the layout's channels
      StrengthLength { pixels: usize, found: usize }, // a per-pixel slice's length is not the pixel count
  }
  ```
  - `Apply` is not `#[non_exhaustive]`, so callers can build it with a struct literal. It has no `Default`.
  - `Display` messages are one line. For example: "pixel buffer length 10 is not a multiple of 4 channels" and "per-pixel strength has 3 values for 4 pixels".
- **No new dependency.** The code is `core`-only, like `eval`.

## Behaviour

- **Layouts.** `Rgb` is 3 samples per pixel as R, G, B. `Rgba` is 4 samples as R, G, B, A. `Bgra` is 4 samples as B, G, R, A: the pixel's colour is passed to `Cube::eval` as `[R, G, B]`, and each result is written back to the sample it came from.
- **Alpha.** The fourth sample of `Rgba` and `Bgra` is never read or written, so its bits (including a NaN payload) are unchanged.
- **Checks first, then writes.** The order is:
  1. `px.len() % channels != 0` returns `Length { len, channels }`;
  2. with `PerPixel(m)`, `m.len() != px.len() / channels` returns `StrengthLength { pixels, found }`.

  Both checks run before any sample is written, so on an error the buffer is unchanged.
- **Empty buffers.** An empty buffer is `Ok(())`, with `Uniform` or with an empty per-pixel slice.
- **Strength clamp, per value.** NaN and anything not above 0 (including `-0.0` and `-inf`) become 0. Anything at or above 1 (including `+inf`) becomes 1. Everything else is kept.
- **The blend.** See "User decision". The three channels of a pixel share one `s`, and each channel blends with its own `x` and `y`.
- **Interpolation.** `opts.interp` goes to `Cube::eval` unchanged. `Body::D1` ignores it.
- **No clamp, no panic.** Output samples are not clamped (DEC-006's output range rule). There is no indexing that can panic: use `chunks_exact_mut` and `zip`, or checked access.
- **Uniform strength 0** leaves the whole buffer untouched; it still runs both checks.

## Results the tests pin

- **Strength 1 equals the LUT.** For `Uniform(1.0)`, `Uniform(2.0)`, `Uniform(f32::INFINITY)`, and per-pixel values of 1, 1.5 and +inf: every colour sample equals `Cube::eval`'s output bit for bit. This covers wide-range pixels (magnitudes up to 1e30, both signs), `-0.0`, NaN, ±inf, all three layouts, both interpolations, and the `D1`, `D3` and `Shaped` bodies.
- **Strength 0 is the identity.** For `Uniform` 0, `-0.0`, -1, `-inf` and NaN, and the same values per pixel: the buffer's bits are unchanged, including NaN payloads and ±inf in colour samples.
- **The formula inside (0, 1).** On at least 100,000 pixels with `s` drawn inside (0, 1), each colour sample equals `x + (s * (y - x))` bit for bit, with `y` from `Cube::eval`. The expected value is computed in the test, not by calling the library's blend.
- **An unchanged pixel stays unchanged.** On the identity table at points where `Cube::eval` returns its input bit for bit, every `s` leaves the pixel unchanged. The lerp form fails this.
- **Alpha.** For `Rgba` and `Bgra`, at `s` of 0, 0.5 and 1, every alpha sample's bits are unchanged, including NaN payloads (for example `0x7FC0_1234`) and ±inf.
- **BGRA order.** On a table whose three output channels differ (not separable, not symmetric), at `s` of 1 and 0.5:
  - a `Bgra` buffer gives the same results as the `Rgba` buffer with B and R swapped;
  - each `Bgra` pixel's colour equals the blend of `Cube::eval([R, G, B])`.
- **Stride and indexing.**
  - Every pixel of a mixed buffer equals the result of applying that one pixel alone.
  - With a per-pixel slice holding a distinct value inside (0, 1) for each pixel, each pixel equals the formula at its own value.
- **Errors.**
  - Each error is returned with its fields, for example:
    - an RGB buffer of 10 samples gives `Length { len: 10, channels: 3 }`;
    - a 4-pixel RGBA buffer with a 3-value slice gives `StrengthLength { pixels: 4, found: 3 }`.
  - When both checks fail, `Length` wins.
  - A slice the length of `px` rather than the pixel count is refused.
  - The buffer's bits are unchanged after every error.
  - Each `Display` is one line, and `ApplyError` implements `core::error::Error`.
- **Digest.** One constant, `APPLY_F32_DIGEST`, is pinned over the outputs of a fixed set. The set covers every layout, both interpolations, `D1`, `D3` and `Shaped` bodies, and uniform strengths of 0, 0.37 and 1. It also includes a per-pixel slice holding NaN, -1, 0, 0.25, 1 and 2, and pixels including the specials. The constant must be bit-identical on x86_64, aarch64 and wasm32, with no per-platform value. The existing `eval` digests stay unchanged.

STOP and ask the architect if:
- any existing digest changes;
- strength 1 differs from `Cube::eval` on any input, or strength 0 changes any bit;
- the public shape above cannot be built as written. Example: a lifetime or `#[non_exhaustive]` rule blocks a struct literal of `Apply` outside the crate.

## Nearest wrong behaviour

Each item must be built as a mutant and must fail.

1. **The literal formula with no exact ends.** "Strength 1 equals the LUT" fails on wide-range input, and "strength 0 is the identity" fails on a ±inf or NaN pixel.
2. **Only one exact end** (only `s == 0`, or only `s == 1`). The other end's test fails.
3. **The lerp form `(x * (1 - s)) + (y * s)`**, with the exact ends. The formula test and "an unchanged pixel stays unchanged" fail.
4. **A fused or reordered blend**: `(x + s * y) - s * x`, or `x * (1 - s) + s * y` emulated through `f64`. The formula test and the digest fail.
5. **A wrong clamp:**
   - NaN as 1;
   - no clamp, so `s = 2` extrapolates;
   - negative values kept;
   - the clamp applied to the output instead of to `s`.
   The strength 0 and 1 tests fail.
6. **BGRA treated as RGBA** (no swap). The BGRA test fails.
7. **Alpha touched:**
   - alpha blended as a fourth channel;
   - alpha read and written back through a canonicalising step, for example `if a.is_nan() { f32::NAN } else { a }`, which loses a NaN payload.
   The alpha test fails.
8. **RGBA walked with stride 3.** The stride test fails.
9. **The per-pixel slice indexed by sample, not by pixel.** The indexing test fails.
10. **Writes before the checks** (a check made lazily, inside the loop). The "unchanged after an error" test fails.
11. **The check order swapped.** The "both fail" case returns `StrengthLength`.
12. **The slice compared with `px.len()`** instead of the pixel count. The error test fails.
13. **`interp` dropped** (always trilinear). A `D3` buffer with tetrahedral differs from `Cube::eval(…, Tetrahedral)`, and the digest fails.

## Acceptance Criteria

- [ ] `Cube::apply_f32`, `Layout`, `Apply`, `Strength` and `ApplyError` exist with the shape and derives in "Outputs", are exported from the crate root, and are documented, including the rules in "Behaviour" and the non-finite result inside (0, 1) (fact 3).
- [ ] Every "Results the tests pin" item is a test. The formula test covers at least 100,000 pixels.
- [ ] `APPLY_F32_DIGEST` is pinned, and the debug and release runs agree on all three platforms. The `eval` digests are unchanged.
- [ ] `docs/api-contract.md` has an "Apply (SPEC-019)" section. It gives the layouts, the alpha rule, the clamp, the blend with its exact ends, the check order, and the behaviour at non-finite input and on overflow of `y - x`.
- [ ] Every "Nearest wrong behaviour" item is shown red by `cargo test`, each next to a control.
- [ ] Gates:
  - `cargo test --locked`, `just gates`, `just validate` and `just decisions-index --check` pass;
  - MSRV 1.90, no_std (`thumbv7m`) and the wasm strategy pass;
  - no new dependency;
  - no edit under `decisions/` beyond the DEC-006 line made in this design PR.

## Failing Tests

Write these first, in their own commit, and push it. Use a stub `apply_f32` that runs both checks, then returns `Ok(())` without writing.

**Red against the stub.** Write down why each one fails.

- **`tests/apply_f32.rs`:**
  - `apply_strength_one_equals_eval`
  - `apply_formula_inside_unit_interval`
  - `apply_bgra_is_rgba_swapped` (through its `Cube::eval` assertion)
  - `apply_per_pixel_indexed_by_pixel`
  - `apply_passes_interp` (equals `Cube::eval(…, Tetrahedral)` and differs from trilinear on the chosen input)
  - `apply_f32_digest_is_pinned` (against a provisional constant, which is then re-pinned)

**Controls.** These pass against the stub, because it writes nothing. Each one is shown red by the mutants in "Nearest wrong behaviour" instead:
- `apply_strength_zero_is_identity`: items 1 and 5.
- `apply_unchanged_pixel_stays`: item 3.
- `apply_alpha_untouched`: item 7.
- `apply_pixels_independent`: item 8.
- `apply_length_errors`, `apply_errors_leave_buffer`, `apply_error_order`, `apply_empty_buffers` and `apply_error_display`: items 10 to 12.
- `apply_d1_ignores_interp`.

All of these run on the host, with no network, container or oracle.

## Verify plan

- **Mutants:** every "Nearest wrong behaviour" item, plus:
  - each comparison in the clamp and the two exact ends (`==` against `>=` or `<=`, and NaN handling);
  - each check;
  - each layout arm.

  Apply `red-case-both-sides`, `equivalence-needs-two-faults` and `commutative-mutant-not-a-kill`.
- **Re-measure independently.** Recompute the strength 0 and 1 properties, the formula and the unchanged-pixel property with your own code. Check fact 1's table with your own probe.
- **Read** each test leg's log for the digest test, in debug and release on three platforms.
- **The DEC-006 text.** Confirm it matches the code, the contract and the tests.

## Non-Goals

- `apply_u16` and `apply_u8`, the quantisation, the ffmpeg comparison and the `apply_*` fuzz target (SPEC-020).
- Planar layouts, strides or padding between rows, and premultiplied alpha.
- Parallelism and performance (the brief's throughput target belongs to the benchmark work).
- Colour-encoding conversion: the blend is computed in the LUT's input encoding, as the brief says.
- Editing DEC-009 or the brief.

## Notes for the Implementer

- **Reuse `Cube::eval`**; do not reach into the tables.
- **The independent reference** in the tests must compute the blend from this spec's formula, not by calling the library's blend.
- **For NaN payloads**, build values with `f32::from_bits` and compare with `to_bits`.
- **The sandbox rejects shell lines containing the word "eval"** (`sandbox-rejects-eval-word`). Put such commands in a script file.
- **Constraints to tick in the PR:**
  - `no-unsafe-no-panics`;
  - `zero-runtime-dependencies`;
  - `test-before-implementation` (a separate tests-first commit, pushed);
  - `numeric-contract-operations`;
  - `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-055) and the verify round (HANDOFF-056); edit if you disagree.*

1. **What would I do differently next time?**
   — Check each design fact's worked example by hand, and ask about cross-platform NaN bits at design. The spec's overflow example (`1e38`, `-1e38`) does not overflow; the builder corrected its test without listing the change, and the verifier found it. The probe ran on one platform, so `inf - inf` giving different NaN bits on x86_64 and aarch64 surfaced only in the build, and DEC-006's determinism line needed a second decision PR (#97). The spec came in at 27.40M against a 35M estimate, with one verify round.

2. **Does any template, constraint, or decision need updating?**
   — **DEC-006**, both lines user-approved on 2026-12-09: the determinism line excludes the bits of a NaN result (#97), and the strength bullet's reason now names the `-0.0` case at `s = 0`. `docs/api-contract.md` says the same. **Signals** in `guidance/signals.yaml`:
   - `signed-zero-in-exactness-claims` gains SPEC-019 evidence (N=2): a stated reason for the exact ends left out the `-0.0` sample at `s = 0`.
   - `commutative-mutant-not-a-kill` gains SPEC-019 evidence: the reordered blends `x + ((y - x) * s)` and `(s * (y - x)) + x` survive as equivalent.
   - `equivalence-needs-two-faults` gains SPEC-019 evidence: the clamp and exact-end boundary survivors held under a second fault.
   - `estimate-low-by-half` gains SPEC-019 evidence (35M estimated, 27.40M actual).
   - New process-debt `disclose-test-edits`: a test changed in the implementation commit is a deviation to list, even when it was red against the stub in both forms.
   - New lesson `nan-bits-differ-by-platform`: a probe on one platform cannot show NaN bits; a spec whose outputs can be NaN states whether those bits are part of the cross-platform claim.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-020 inherits the blend: its quantisation must say what a NaN sample becomes (DEC-006's `(x + 0.5) as u32` gives 0) and keep the `u8`/`u16` results bit-identical despite the NaN-bits exception.

4. **Where was the worst defect caught?** — design

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, a LUT could only map one colour at a time; now it can be applied to a whole RGB, RGBA or BGRA image buffer at any strength, with the alpha channel left exactly as it was.
     Technical: `Cube::apply_f32` with strength clamped to [0, 1] (NaN as 0) and the blend `x + (s * (y - x))` with exact ends: strength 0 is bit-identical and strength 1 equals `Cube::eval` bit for bit. A length error leaves the buffer unchanged. `APPLY_F32_DIGEST` is pinned on x86_64, aarch64 and wasm32 in debug and release, except the bits of a NaN result. Caveats: inside (0, 1) a non-finite sample gives NaN, and `y - x` can overflow near `f32::MAX`. The verifier's independent reference matched on 1,512,000 pixels.
