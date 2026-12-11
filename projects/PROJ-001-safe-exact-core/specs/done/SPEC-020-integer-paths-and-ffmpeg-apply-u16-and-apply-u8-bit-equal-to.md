---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-020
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
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-004, DEC-006, DEC-009, DEC-010, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, numeric-contract-operations, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-004, SPEC-017, SPEC-018, SPEC-019]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-018, SPEC-019]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-003's <capability>". Optional; null is acceptable.
value_link: "apply_u16 and apply_u8 on top of apply_f32, the ffmpeg whole-image check with DEC-009's ffmpeg row set from measurement, and the apply fuzz target, completing STAGE-003's apply and oracle outcomes"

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
  tokens_estimate: 60000000
  sessions:
    - cycle: build
      handoff: HANDOFF-057
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 50859176
      estimated_usd: 9.50
      duration_minutes: null
      recorded_at: 2026-12-09
      notes: "Re-summed by the orchestrator after the merge from the full build transcript (subagent file agent-a215958f8b3c50da0, 230 messages, each message.id once with its largest output_tokens): 50,859,176, including the STOP, the skip-rule resume and the CI waits. The builder reported 46,961,650 and an earlier STOP-time 29,318,049, both floors. duration_minutes is null because it was not measured. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a215958f8b3c50da0 (each message.id once): input 470, output 227,103, cache write 5m 897,609 / 1h 0, cache read 49,733,994."
    - cycle: verify
      handoff: HANDOFF-058
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 24209618
      estimated_usd: 8.01
      duration_minutes: 120
      recorded_at: 2026-12-09
      notes: "Re-summed by the orchestrator from the full verify transcript (subagent file agent-aef3951800c700798, 109 messages, each message.id once with its largest output_tokens): 24,209,618. The verifier reported a floor of 22,347,881. APPROVED at 7296ae6. The contract correction (skip rule missing from 'Against ffmpeg') is a ship step. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-aef3951800c700798 (each message.id once): input 220, output 84,328, cache write 5m 311,441 / 1h 0, cache read 23,813,629."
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
    tokens_total: 75068794
    estimated_usd: 17.51
    session_count: 3
shipped_at: 2026-12-09
---

# SPEC-020: Integer paths and ffmpeg: `apply_u16` and `apply_u8` bit-equal to `apply_f32` then quantise (half up, saturating), ffmpeg whole-image comparison at `u16` for both interpolations with DEC-009's ffmpeg row amended from measurement, and the `apply_*` fuzz target

## Context

Part of STAGE-003 (Evaluation) in PROJ-001, and its last spec. `Cube::apply_f32` (SPEC-019) applies a LUT to an `f32` buffer. Integer pixels, the common case for images, have no path yet.

DEC-009's ffmpeg row ("at most 1 code, at least 99.9% exact") was written before any measurement. SPEC-004 found that even an identity LUT misses 99.9% through ffmpeg (questions `identity-baseline` and `oracle-identity-baseline`). Nothing yet compares lut-rs with ffmpeg on a whole image.

## Goal

- `Cube::apply_u16` and `Cube::apply_u8` apply a LUT to interleaved integer buffers in place. They give exactly `apply_f32` on `v / max`, followed by DEC-006's quantisation, bit for bit.
- `oracle/per_image.sh` compares `apply_u16` with ffmpeg 9.0.2 on every accepted corpus file that ffmpeg reads the same way, for both interpolations. It uses the bound the user approved on 2026-12-09, and each of its rules is shown red.
- The `apply` fuzz target runs clean for 10 minutes in CI.

## User decisions (2026-12-09)

1. **The ffmpeg bound: round-down within 0.05.**
   - Let `x` be lut-rs's `f32` output times 65535, clamped to [0, 65535], and `b` ffmpeg's `u16` code. Then `x - b` must lie in [-0.05, 1.05].
   - `apply_u16` must be within 1 code of `b`.
   - The 99.9% exact figure is dropped. ffmpeg rounds down and lut-rs rounds half up, so the exact fraction is about 50% on real LUTs whatever the interpolation does (fact 1).

   DEC-009's ffmpeg row, the brief's tolerance table and the two baseline questions are updated in this design PR.
2. **The excluded files: exclude them and pin the reasons.** 10 of the 50 accepted files are left out of the bound. Each has a recorded reason, and every run checks that the reason still holds (fact 2). If ffmpeg starts reading one the way lut-rs does, the run fails and says so.

## Verified at design time (AGENTS.md section 15 probe)

Each fact was checked on `main` at `6f8e490`, on macOS arm64, with the native oracle's ffmpeg 9.0.2. The probe emulated `apply_u16` as `apply_f32` on `v / 65535.0`, then `x * 65535.0`, clamped, then `(x + 0.5) as u32`. It ran ffmpeg through `oracle.py ffmpeg-apply` on one 256 by 256 image from `oracle.py gen-image --seed 20`. The probe crate is not committed. STOP if any fact has moved or differs.

1. **ffmpeg rounds down.** On the 40 matching files, for both interpolations (`lut1d` linear for 1D files):
   - `apply_u16` against ffmpeg is at most 1 code everywhere.
   - The exact fraction runs from 0.499 (`gamma2_17`, `saturation_half_17`) to 0.994. The identity is 0.992 trilinear and 0.968 to 0.982 tetrahedral, as SPEC-004 measured.
   - Truncating lut-rs's output instead lifts real LUTs to 0.9987 to 0.9999 exact, but drops the identity to 0.934. So ffmpeg is "round down, within a few hundredths of a code".
   - `x - b` (defined in decision 1) runs from -0.0368 (`out_of_range`, tetrahedral) to 1.0242 (same file).

   | file | interp | `apply_u16` exact | max codes |
   |---|---|---|---|
   | `identity_17` | trilinear | 0.992254 | 1 |
   | `identity_17` | tetrahedral | 0.981522 | 1 |
   | `gamma2_17` | trilinear | 0.499013 | 1 |
   | `tier2/iridas_acescg_to_srgb_17` | tetrahedral | 0.616506 | 1 |
   | all 40 files, both | | 0.499 to 0.994 | 1 |
2. **The 10 excluded files.** The accepted set is the 50 files `oracle/per_sample.sh` uses (its `EXPECTED_FILES=50`). Excluded:
   - `tier1/domain_only.cube` and `tier1/input_range_1d.cube`: ffmpeg ignores `DOMAIN_MIN`/`DOMAIN_MAX` and `LUT_1D_INPUT_RANGE`. `x - b` is 16,383.7 to 16,384.8 codes.
   - `tier1/shaper_3d.cube` and `tier2/resolve_shaper_3d_17.cube`: ffmpeg ignores the 1D shaper. `x - b` reaches ±65,535.
   - `tier1/input_range_only.cube`, `tier1/input_range_unused.cube`, `tier1/shaper_3d_reversed.cube` and `tier1/shaper_ranges.cube`: ffmpeg refuses the file and exits 183 ("Error initializing filters").
   - `tier1/whitespace_padding.cube` and `tier1/keyword_case.cube`: valid 3D files of size 2 (an indented and a lower-case size keyword) that ffmpeg's `lut3d` refuses. Corrected at build: the design probe mistook them for 1D files.

   That leaves 40 files: 36 with a 3D table, checked with both interpolations, and 4 1D files, checked with `lut1d` linear.
3. **The bound tells the interpolations apart.** With lut-rs's interpolation swapped against ffmpeg's:
   - non-separable tables fail by hundreds of codes or more: `tier2/iridas_acescg_to_srgb_17` (`x - b` -7,102 to 7,103), `tier3/green_to_white` (-934 to 935) and `tier1/out_of_range` (±65,535);
   - separable tables (identity, `gamma2_17`, `invert_17`, `swap_rb_17`, `saturation_half_17`, `tier2/iridas_srgb_to_g22_17`) still pass, because both interpolations give the same result on them.

   So the interpolation self-test case must use a non-separable file.
4. **The integer round trip.** For every `v` in 0..=255 and 0..=65535, `((v as f32 / max) * max)`, clamped and rounded half up, gives `v` back: 0 mismatches. So "apply_f32 then quantise" at strength 0 gives the input unchanged, and skipping the pixel at strength 0 is the same result.
5. **Non-finite output.** A 2-point table with corners at ±`f32::MAX` gave no non-finite `apply_f32` output from integer input on a 7 by 257 grid, under either interpolation. The quantiser's non-finite rule below is therefore defensive, and it is tested directly as a unit test.
6. **Where things live:**
   - `src/apply.rs` (184 lines): `clamp_strength` (line 77), `blend` (91), `Cube::apply_f32` (125) and `apply_pixel` (170).
   - `ApplyError` is `src/error.rs` line 143, and the exports are `src/lib.rs` lines 43 and 51.
   - `docs/api-contract.md` line 23 already names `Cube::apply_u16/u8` (SPEC-020), and "Apply (SPEC-019)" starts at line 393.
   - The brief's signatures are lines 247 and 248.
   - `oracle/oracle.py`: `gen-image` (line 181), `ffmpeg-apply` (284) and `compare` (443).
   - `oracle/per_sample.sh` gives the accepted-set rule (line 79) and the self-test pattern.
   - `.github/workflows/oracle.yml` runs `per_sample.sh` at lines 107 to 116 (native) and 167 to 176 (container).
   - Fuzz: the target list is `ci/gates.sh` line 139, and `fuzz/Cargo.toml` declares `eval` at line 41.

## Build-time amendment (user decision, 2026-12-09)

The build stopped on `tier1/number_1e37.cube`, whose table holds `1e37`. On x86_64 (`ubuntu-24.04` native and the container), ffmpeg gives codes near 0 on the red channel of about a third of the samples, where lut-rs saturates to 65535. ffmpeg on aarch64 and macOS also saturates. The likely cause is ffmpeg's float-to-integer conversion overflowing, which x86 and ARM handle differently. The per-sample `f32` check passes for this file everywhere.

The user chose to skip those samples. The rule:
- **The skipped samples.** Samples where lut-rs's **unclamped** `f32` output times 65535 is at least 2^31 (2147483648.0) in magnitude, or is non-finite, are not compared, by either `compare-floor` or the codes comparison.
- **Counting them.** They are counted. `compare-floor` and `per_image.sh` print `skipped=<n>` on each `ORACLE` line and in the `PERIMAGE` summary.
- **The skip count must match across platforms.** It depends only on lut-rs's output, so it must be the same on every platform. Record the counts in `oracle/FINDINGS.md`.
- **A self-test case for the skip.** It must show a sample just below 2^31 still compared, and one at 2^31 skipped.
- **Nothing else changes.** The 40 and 10 split, the bound and the exclusions stay as they are.

DEC-009's ffmpeg row carries this sentence. It also corrects the reasons for the exclusions: ffmpeg refuses 6 files, not 4 refused and 2 "1D empty".

## Inputs

- **Files to read:**
  - `src/apply.rs`, `src/error.rs`, `src/lib.rs` and `tests/apply_f32.rs` (the digest and reference style);
  - `docs/api-contract.md`;
  - `oracle/oracle.py`, `oracle/per_sample.sh`, `oracle/run.sh` and `examples/oracle_samples.rs` (the harness pattern, `LUT_RS_ORACLE_FAULT`);
  - `oracle/FINDINGS.md`;
  - `fuzz/fuzz_targets/eval.rs`, `fuzz/Cargo.toml` and `ci/gates.sh`;
  - DEC-006, DEC-009 (as amended here), DEC-010 and DEC-012.
- **External tools:** ffmpeg 9.0.2 from the oracle (native and container), as pinned in `oracle/PINS`. It is run as a black box; its source is not read (DEC-009).

## Outputs

- **Public API**, as the brief gives it:
  ```rust
  impl Cube {
      pub fn apply_u16(&self, px: &mut [u16], layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
      pub fn apply_u8(&self, px: &mut [u8], layout: Layout, opts: &Apply) -> Result<(), ApplyError>;
  }
  ```
  - `Layout`, `Apply`, `Strength` and `ApplyError` are unchanged. No new error variant.
- **Files modified:**
  - `src/apply.rs`: the two methods and one private quantiser shared by both. Its unit tests sit in a `#[cfg(test)]` module.
  - `src/lib.rs`: the crate docs.
  - `docs/api-contract.md`: an "Integer apply (SPEC-020)" section after "Apply (SPEC-019)".
  - `oracle/oracle.py`: a `compare-floor` subcommand (below).
  - `.github/workflows/oracle.yml`: per-image steps in both jobs, next to the per-sample ones. The job names stay.
  - `oracle/FINDINGS.md`: the measured per-image numbers from both oracle modes.
  - `fuzz/Cargo.toml` and `ci/gates.sh`: the `apply` target.
- **Files created:**
  - `tests/apply_int.rs`: the library tests.
  - `examples/oracle_image.rs`: reads `rgb48le` and writes lut-rs's `u16` and `f32` outputs.
  - `oracle/per_image.sh`: the harness and its `--selftest`.
  - `oracle/ffmpeg_exclusions.tsv`: the 10 excluded files and their reasons.
  - `fuzz/fuzz_targets/apply.rs`: the fuzz target.
- **No new dependency.** The library code is `core`-only.

## Behaviour (library)

- **The definition.** For each colour sample `v` of a pixel, with `max` = 65535.0 or 255.0:
  1. `x = v as f32 / max`, a division (not a multiply by a reciprocal);
  2. the pixel's three `x` values go through `apply_f32`'s per-pixel rule with the same strength, interpolation and layout. That rule is the clamp, the exact ends and the literal blend;
  3. each result `y` is quantised: `q = y * max`; NaN gives 0; `q <= 0` gives 0 (including `-inf` and `-0.0`); `q >= max` gives `max` (including `+inf`); otherwise `(q + 0.5) as u32`.

  The result must equal `apply_f32` on the converted buffer, followed by that quantisation, bit for bit, for every input.
- **The strength ends.** At `s = 0` the pixel is not written and the LUT is not evaluated, as in `apply_f32`. By fact 4 this equals the definition. At `s = 1` the quantised LUT output is written.
- **Alpha.** The fourth sample of `Rgba` and `Bgra` is never read or written.
- **Checks first.** The same two checks as `apply_f32`, in the same order (`Length` before `StrengthLength`), run before any write. An empty buffer is `Ok(())`.
- **Sharing code.** Implement the per-pixel step once, for example generic over a small private trait or as a helper that takes the three converted values. Do not copy `apply_f32`'s loop three times. `apply_f32`'s behaviour and `APPLY_F32_DIGEST` do not change.
- **No allocation, no panic.** The pixels are converted one at a time; no `Vec<f32>` copy of the buffer. Use `chunks_exact_mut` and `zip`.

## Behaviour (ffmpeg harness)

- **`oracle/per_image.sh [--interp trilinear|tetrahedral]`.**
  1. Build the accepted set as `per_sample.sh` does (the same awk rule and tiers) and require 50 files.
  2. Remove the 10 files listed in `oracle/ffmpeg_exclusions.tsv`, and require 40.
  3. Generate one 256 by 256 image with `oracle.py gen-image --seed 20` (the probe's image).
  4. For each file, run:
     - lut-rs: `examples/oracle_image.rs` writes `apply_u16`'s output (`rgb48le`) and `apply_f32`'s output on `v / 65535.0` (raw `f32`), at strength 1, with the requested interpolation;
     - ffmpeg: `oracle.py ffmpeg-apply`, with the interpolation always explicit. 3D files use `--filter lut3d --interp <interp>`; 1D files use `--filter lut1d --interp linear` under both settings, as `per_sample.sh` handles 1D files;
     - the bounds: `oracle.py compare --kind u16 --max-codes 1` on the two `u16` images, then `oracle.py compare-floor` on the `f32` output and ffmpeg's image.
  5. Print one line per file, then `PERIMAGE files=<n> pass=<n> worst_low=<min x-b> worst_high=<max x-b> worst_file=<name> excluded=<n> interp=<name>`.
  6. Exit codes:
     - 0 only if every file passed and every exclusion still held;
     - 1 for a failed bound, a moved exclusion or a file-count mismatch;
     - 2 for a usage or tool error.
  7. `ORACLE_MODE` picks native or container, as for `per_sample.sh`.
- **`oracle.py compare-floor <a.f32> <b.u16> --scale 65535 --low -0.05 --high 1.05`.** Each value of `a` is multiplied by the scale and clamped to [0, scale]; NaN is treated as a fail. It computes `d = that - b`. It prints one `ORACLE` line with `n`, `min_d`, `max_d`, `outside` (the count with `d` outside [low, high]), the verdict and the reason (`ok`, `floor_low`, `floor_high`, `length`, `badfile`, `nonfinite`). It exits 0, 1 or 2 like `compare`. The scale, low and high are required arguments, with no defaults.
- **`oracle/ffmpeg_exclusions.tsv`.** Columns `file`, `expect` and `reason`:
  - `expect` is `refused` (ffmpeg exits non-zero) or `differs` (ffmpeg runs, and `compare-floor` fails with more than 1,000 samples outside the bound);
  - `reason` is the text from fact 2.

  Each run tries every excluded file under the run's interpolation and checks its `expect`. If one now agrees, or is refused when `differs` was expected (or the reverse), the run prints `reason=exclusion_moved <file>` and fails.
- **CI.** Both oracle jobs add these steps after the per-sample ones, each a separate step:
  - `./oracle/per_image.sh`;
  - `./oracle/per_image.sh --interp tetrahedral`;
  - `./oracle/per_image.sh --selftest`, with `if: always()`.

  The steps are named like the per-sample steps.
- **Container re-measure.** Record both modes' `PERIMAGE` lines in `oracle/FINDINGS.md`. STOP if the pinned container or `ubuntu-24.04` native run measures `x - b` outside [-0.05, 1.05] on any of the 40 files. Do not widen the bound; DEC-009 is the user's.

### Self-test cases (`per_image.sh --selftest`)

Each case is red with its own named reason, next to a passing control. They are run on a small subset, with `PERIMAGE_ONLY`, as `per_sample.sh` does.

- `perimage_control`: `tier2/iridas_acescg_to_srgb_17.cube`, both interpolations. Exit 0.
- `perimage_interp_swap`: lut-rs tetrahedral against ffmpeg trilinear on that file (`PERIMAGE_LUTRS_INTERP`). Exit 1, `floor_high` or `floor_low` (fact 3).
- `perimage_floor_high`: the example adds 0.1 code (`0.1 / 65535`) to every `f32` output (`LUT_RS_ORACLE_FAULT=floor_up`). Exit 1, `floor_high`.
- `perimage_floor_low`: the example subtracts 0.1 code (`floor_down`). Exit 1, `floor_low`.
- `perimage_codes`: the example adds 2 codes to every `apply_u16` sample, saturating (`codes_up`). Exit 1, `max_codes`.
- `perimage_exclusion_moved`: an exclusions copy that wrongly lists `identity_17.cube` as `differs`. Exit 1, `exclusion_moved`.
- `perimage_exclusion_refused`: an exclusions copy that lists `domain_only.cube` as `refused`. Exit 1, `exclusion_moved`.
- `perimage_file_count`: an exclusions copy with an 11th row. Exit 1, `file_count`.
- `perimage_interp_explicit`: the printed `ffmpeg-graph=` line has `interp=` on every run.
- `compare-floor` unit cases, at the edges of the bound:
  - `d` of exactly -0.05 passes, and just below fails `floor_low`;
  - `d` of exactly 1.05 passes, and just above fails `floor_high`;
  - a NaN in `a` gives `nonfinite`;
  - files of different lengths give `length`, exit 2.

  Pick the "just below" and "just above" values to be the next representable value in the arithmetic `compare-floor` uses, not a round number (`red-case-both-sides`).

## Results the tests pin (`tests/apply_int.rs` and the unit tests)

- **Bit-equal to `apply_f32` then quantise.** The expected value is computed in the test: convert, call `apply_f32`, quantise with the test's own quantiser written from this spec. Each case equals `apply_u16` and `apply_u8` sample for sample, on:
  - every `u8` value (0 to 255) in every channel position, for the three layouts, both interpolations, the `D1`, `D3` and `Shaped` bodies, and strengths 0, 0.37, 1 and per-pixel values including NaN, -1 and 2;
  - at least 200,000 random `u16` pixels, the same matrix;
  - every `u16` value 0..=65535 in the red channel, on a non-separable `D3` table, both interpolations, strength 1.
- **The rounding rule.** On a 1D table built so that `y * max` lands on chosen values:
  - exactly `k + 0.5` rounds up to `k + 1`;
  - the `f32` just below `k + 0.5` rounds to `k`.

  Do this for one small `k` and one near the top (`k` = 65534 for `u16`, 254 for `u8`).
- **Saturation.** A table with outputs below 0 and above 1 (as `tier1/out_of_range.cube`) gives 0 and `max`, never a wrap.
- **Strength 0 is the identity.** Every sample is unchanged, including all 256 `u8` values and all 65,536 `u16` values.
- **Strength 1 equals the quantised `Cube::eval`.** Every pixel equals `Cube::eval` on `v / max`, then quantised.
- **Alpha untouched.** For `Rgba` and `Bgra`, all `u8` alpha values and `u16` alpha values of 0, 1, 32768 and 65535 are unchanged at strengths 0, 0.5 and 1.
- **BGRA order.** On a non-separable table, a `Bgra` buffer gives the same result as the `Rgba` buffer with B and R swapped.
- **Errors.**
  - The same `Length` and `StrengthLength` cases as `tests/apply_f32.rs`, for both types.
  - The buffer is unchanged after every error.
  - When both checks fail, `Length` wins.
- **The quantiser's non-finite rule** (unit test in `src/apply.rs`):
  - NaN gives 0, `+inf` gives `max`, `-inf` gives 0, `-0.0` gives 0;
  - `f32::MAX` gives `max`, and `-f32::MAX` gives 0.
- **Digest.** Pin one constant, `APPLY_INT_DIGEST`, over the `u16` and `u8` outputs of a fixed set:
  - every layout, both interpolations and the three bodies;
  - uniform strengths of 0, 0.37 and 1;
  - a per-pixel slice holding NaN, -1, 0, 0.25, 1 and 2.

  Integer output has no NaN, so the digest has no exception. It must be identical on x86_64, aarch64 and wasm32, in debug and release. `APPLY_F32_DIGEST` and the `eval` digests stay unchanged.

STOP and ask the architect if:
- any existing digest changes;
- an integer result differs from `apply_f32` then quantise on any input;
- a design-time fact has moved;
- the container or `ubuntu-24.04` measures `x - b` outside the bound;
- the public shape cannot be built as written.

## Nearest wrong behaviour

Each item must be built as a mutant and must fail.

1. **`v * (1.0 / max)` instead of `v / max`.** The full-range equality tests and the digest fail. If the multiply gives the same bits for every `u8` and `u16` value, record it as equivalent with that check as the evidence.
2. **Truncation instead of half up** (ffmpeg's rule). The rounding test, the equality tests and the digest fail.
3. **Round half to even.** The `k + 0.5` test fails for an even `k`.
4. **Clamp after rounding, or clamp `y` to [0, 1] before multiplying.** Check whether either is equivalent. Clamping `y` first is equivalent for finite `y` (`1.0 * max == max`), so its only difference is NaN, which the unit test pins. List it as equivalent only with that evidence.
5. **No clamp (wrap with `as u16`).** The saturation test fails.
6. **NaN to `max`, or `+inf` to 0.** The quantiser unit test fails.
7. **Strength 0 still evaluating and quantising.** It is equivalent by fact 4. The verifier confirms with the full-range identity test, and lists it as equivalent with that evidence.
8. **The blend done on integers**, or the blend after quantisation. The strength 0.37 equality tests fail.
9. **Alpha converted and written back.** For `u8` and `u16` the round trip is exact (fact 4), so this is equivalent on the bits. The rule "never read or written" is still what the contract says. The verifier confirms it is equivalent and states that the code does not touch alpha.
10. **BGRA treated as RGBA.** The BGRA test fails.
11. **Writes before the checks.** The "unchanged after an error" test fails.
12. **ffmpeg's interpolation omitted or fixed** in `per_image.sh`. `perimage_interp_explicit` and `perimage_interp_swap` fail.
13. **The bound compared one-sided** (only `high`, or only `low`) in `compare-floor`. `perimage_floor_low` or `perimage_floor_high` fails.
14. **The exclusions not re-checked** (a fixed skip list). The two exclusion cases fail.

## Acceptance Criteria

- [ ] `Cube::apply_u16` and `Cube::apply_u8` exist with the brief's signatures and are documented, including the definition, the rounding and the non-finite rule.
- [ ] Every "Results the tests pin" item is a test. `APPLY_INT_DIGEST` is pinned and agrees on three platforms in debug and release. The existing digests are unchanged.
- [ ] `docs/api-contract.md` has an "Integer apply (SPEC-020)" section.
- [ ] `oracle/per_image.sh` passes on the 40 files for both interpolations, in both oracle jobs. Its self-test shows every case red with its named reason, next to the control.
- [ ] `oracle/FINDINGS.md` records each mode's `PERIMAGE` lines.
- [ ] The `apply` fuzz target runs 10 minutes clean in the CI fuzz gate, within the memory bound.
- [ ] Every "Nearest wrong behaviour" item is shown red, or listed as equivalent with the evidence the item names.
- [ ] Gates pass:
  - `cargo test --locked`, `just gates`, `just validate` and `just decisions-index --check`;
  - MSRV 1.90, no_std (`thumbv7m`) and the wasm strategy;
  - no new dependency;
  - no edit under `decisions/` or the brief beyond this design PR's.

## Failing Tests

Write these first, in their own commit, and push it. They must fail against stubs: `apply_u16` and `apply_u8` that run both checks and return `Ok(())` without writing, and a `compare-floor` that always passes. Write down why each red test fails. The error and strength 0 tests pass against the stub and are the controls.

- **`tests/apply_int.rs`:**
  - `apply_u8_equals_f32_then_quantise_all_values`
  - `apply_u16_equals_f32_then_quantise_random`
  - `apply_u16_full_red_range`
  - `apply_int_round_half_up`
  - `apply_int_saturates`
  - `apply_int_strength_zero_is_identity` (control)
  - `apply_int_strength_one_equals_eval`
  - `apply_int_alpha_untouched`
  - `apply_int_bgra_is_rgba_swapped`
  - `apply_int_errors` and `apply_int_errors_leave_buffer` (controls)
  - `apply_int_digest_is_pinned`
- **`src/apply.rs` unit test:** `quantise_non_finite`.
- **`oracle/per_image.sh --selftest`:** the cases above. The red cases fail against the stub `compare-floor` and must turn red only with the real one.

The library tests run on the host, with no network. The `per_image.sh` cases need ffmpeg, so they run in the oracle jobs (natively or in the container) and on a host with the native oracle provisioned.

## The `apply` fuzz target

`fuzz/fuzz_targets/apply.rs`, in the style of `eval.rs`:
- It builds a cube the same two ways (parsed, or built from the bytes).
- It uses the bytes for a layout, an interpolation, a strength (uniform from 4 bytes, or per pixel), and buffers of each type, including lengths that are not a multiple of the channels.

It checks:
- **No panic.**
- **The same input twice gives the same bits.**
- **On `Ok`:**
  - the `u16` and `u8` outputs equal `apply_f32` then quantise, computed in the target;
  - alpha samples are unchanged.
- **On `Err`:** the buffer is unchanged.

Add `apply` to the target list in `ci/gates.sh` at line 139, at 10 minutes, under the existing memory bound. Add the `LUT_RS_FUZZ_FAULT` hook. The gate's self-test must show the new target red under `panic` and `alloc`, like the others.

## Verify plan

- **Mutants:**
  - every "Nearest wrong behaviour" item;
  - each comparison in the quantiser;
  - each check;
  - each layout arm;
  - each `compare-floor` comparison.

  Apply `red-case-both-sides`, `equivalence-needs-two-faults` and `commutative-mutant-not-a-kill`.
- **Re-measure independently.** Write your own `u16` quantiser and comparison (not the library's, not `oracle.py`'s), run ffmpeg on a different seed and size, and confirm:
  - the 40-file bound;
  - the 10 exclusions;
  - fact 3's swap results.
- **Read the CI logs:**
  - each test leg's log for the digest test, in debug and release on three platforms;
  - both oracle jobs' `PERIMAGE` lines.
- **The DEC-009 text.** Confirm it matches the harness, `FINDINGS.md` and the contract.

## Non-Goals

- Fast integer paths (fixed-point or table-driven), and SIMD (v0.2, and DEC-003).
- `u8` against ffmpeg. The stage asks for `u16`, and `u8` is the same code with another `max`.
- Other ffmpeg interpolations (nearest, pyramid, prism), `lut1d` beyond linear, and the 10 excluded files beyond re-checking their reason.
- Planar layouts, strides, premultiplied alpha, parallelism and performance.
- Editing DEC-006, or editing DEC-009 and the brief beyond this design PR.

## Notes for the Implementer

- **Reuse** `apply_f32`'s per-pixel rule, `Cube::eval` and the `tests/apply_f32.rs` helpers by copying their style. A test file cannot import another test file.
- **Build `per_image.sh` from `per_sample.sh`.** Keep the same structure, environment variable style (`PERIMAGE_ONLY`, `PERIMAGE_LUTRS_INTERP`, `PERIMAGE_EXCLUSIONS`), mode handling and summary line.
- **ffmpeg is a black box.** Do not read its source or documentation beyond the filter's options (DEC-009). The round-down observation is a measured fact, not a reading of the code.
- **The sandbox rejects shell lines containing the word "eval"** (`sandbox-rejects-eval-word`). Put such commands in a script file.
- **Constraints to tick in the PR:**
  - `no-unsafe-no-panics`;
  - `zero-runtime-dependencies`;
  - `test-before-implementation` (a separate tests-first commit, pushed);
  - `numeric-contract-operations`;
  - `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-057) and the verify round (HANDOFF-058); edit if you disagree.*

1. **What would I do differently next time?**
   — Run the design probe for an external tool on every CI platform, and read keywords the way the parser does. The probe ran ffmpeg on macOS only, so the x86_64 overflow on `tier1/number_1e37.cube` surfaced as a build STOP and needed a second decision PR (#102). Fact 2's grep for `^LUT_3D_SIZE` missed indented and lower-case keywords, so two size-2 3D files were called 1D; the builder found it. After the skip amendment, the contract kept "on every sample"; the verifier found it. The spec came in at 75.07M against a 60M estimate, with one verify round.

2. **Does any template, constraint, or decision need updating?**
   — **DEC-009**: the overflow skip (#102), and at ship the skip sentence names the non-finite case too. **DEC-006**: the rounding note says the `f32` just below 0.5 gives 1. **The brief**: the ffmpeg row mentions the skip. All three user-approved on 2026-12-09. `docs/api-contract.md` "Against ffmpeg" now states the skip. **Signals** in `guidance/signals.yaml`:
   - `tolerance-text-from-grep` gains SPEC-020 evidence (N=3): the build-time skip changed the bound's scope, and the contract's "on every sample" and the brief's row were not found.
   - `equivalence-needs-two-faults` gains SPEC-020 evidence: the quantiser's redundant comparisons are equivalent alone over all 2^32 patterns, and some mask a second fault, which the tests still kill.
   - `estimate-low-by-half` gains SPEC-020 evidence (60M estimated, 75.07M actual).
   - `disclose-test-edits` gains SPEC-020 evidence: the builder listed every test edited after tests-first, and the verifier confirmed the list.
   - `nan-bits-differ-by-platform` gains SPEC-020 evidence: ffmpeg's float-to-integer overflow differs by CPU, another cross-platform difference a one-platform probe could not show.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. STAGE-003 closes next. The harness residue (`DIFFERS_MIN_OUTSIDE`, and `FLOOR_HIGH` pinned only to about 0.1 code) is recorded in HANDOFF-058 and needs a corpus file between the thresholds to pin it.

4. **Where was the worst defect caught?** — build

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, a LUT could only be applied to floating-point images; now it can be applied to ordinary 8-bit and 16-bit images, with results that match the floating-point path exactly and stay within one code of ffmpeg on 40 corpus files.
     Technical: `Cube::apply_u16` and `Cube::apply_u8`, bit for bit `apply_f32` on `v / max` then the quantiser (NaN and `q <= 0` give 0, `q >= max` gives `max`, otherwise `(q + 0.5) as u32` in `f32`); `APPLY_INT_DIGEST` pinned on x86_64, aarch64 and wasm32 in debug and release; ffmpeg 9.0.2 `x - b` in [-0.05, 1.05] and `apply_u16` within 1 code on 40 files under both interpolations, 10 exclusions re-checked each run, overflow samples skipped and counted; the `apply` fuzz target clean for 10 minutes. The verifier's independent reference matched on 625,287,168 samples.
