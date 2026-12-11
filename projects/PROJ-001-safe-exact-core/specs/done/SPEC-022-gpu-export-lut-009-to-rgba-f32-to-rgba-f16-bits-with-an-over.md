---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-022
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
  stage: STAGE-004
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-10

references:
  decisions: [DEC-003, DEC-004, DEC-006, DEC-008, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, numeric-contract-operations, provenance-and-clean-room, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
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
# STAGE-004's <capability>". Optional; null is acceptable.
value_link: "GPU table export (RGBA f32 and binary16 bits) with the addressing and parity tolerance a shader needs, STAGE-004's GPU deliverable (LUT-009, DEC-008)"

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
      handoff: HANDOFF-061
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 20515542
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-10
      notes: "Build stopped once at a STOP condition and resumed on the architect's decision (question f16-shaped-table-parity). The orchestrator opened PR 112 and read the CI logs because api.github.com was unreachable for the builder. tokens_total re-summed by the orchestrator from the build transcript (101 messages, each message.id once with its largest output_tokens): 20,515,542."
    - cycle: verify
      handoff: HANDOFF-062
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13446998
      estimated_usd: null
      duration_minutes: 75
      recorded_at: 2026-12-10
      notes: "Re-summed by the orchestrator from the full verify transcript (subagent file agent-a2e86cbc4d3db60b5, 79 messages, each message.id once with its largest output_tokens): 13,446,998. The verifier reported a floor of 12,301,023. APPROVED at ab997fa. estimated_usd is null because the per-model rates were not looked up."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-10
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 33962540
    estimated_usd: null
    session_count: 3
shipped_at: 2026-12-10
---

# SPEC-022: GPU export (LUT-009): `to_rgba_f32`, `to_rgba_f16_bits` with an overflow error and `to_rgba_f16_bits_saturating`; a dependency-free round-to-nearest-even binary16 conversion checked over every `f32` pattern and against IEEE vectors; addressing and the parity tolerance documented (DEC-008)

## Context

This is STAGE-004's GPU deliverable (LUT-009), and it doesn't depend on the other STAGE-004 specs. DEC-008 fixes the shape:

- a 3D table exports as RGBA `f32` or RGBA binary16 bits, red fastest, alpha 1.0;
- `to_rgba_f16_bits` returns an error when a value is outside the binary16 range, and `to_rgba_f16_bits_saturating` clamps to ±65504;
- the documented coordinate for hardware-filtered sampling is `t * (N - 1) / N + 1 / (2N)`;
- the parity tolerance is `|a - b| / max(|b|, 0.1) <= 0.002`, with no NaN or infinity.

The brief (`docs/brief/lut-rs-technical-brief.md`, "GPU parity" and the `Lut3d` signatures) says the same. A `Lut3d` holds only finite entries, up to 1e37 in magnitude (`tests/corpus/tier1/number_1e37.cube`), and binary16 tops out at 65504, so overflow can be reached from a parsed file.

The conversion is written by hand: `[dependencies]` stays empty, and the `f16` primitive is not stable at the MSRV (1.90).

## Goal

`Lut3d` gains the three export methods and the `F16Overflow` error. The binary16 conversion rounds to nearest even, including subnormals, and matches an independent reference and the hardware conversion on every `f32` bit pattern. The addressing and parity tolerance a shader needs are documented and exercised by a CPU model of both sampling methods.

## Verified at design time

- **The IEEE vectors.** The table in "Behaviour" was confirmed on the design host (Apple M4 Pro) with clang's `_Float16`, which compiles to the hardware `FCVT` instruction. Every expected value below is that hardware's output.
- **The hardware digest over every pattern.**
  - The hash is FNV-1a 64 over the little-endian bytes of the binary16 result of every `f32` bit pattern, `0x00000000` to `0xFFFFFFFF` in order.
  - On the same host it is `0xe063384da55e2325`. The C program ran in 8 seconds.
  - NaN results are included. They follow `sign | 0x7E00 | (mantissa >> 13)`: the quiet bit is set and the payload's top bits are kept. Intel's `VCVTPS2PH` documents the same rule.
- **The range.** `65519.99609375` (`0x477FEFFF`, the largest `f32` below 65520) converts to `0x7BFF` (65504), and `65520.0` converts to infinity. So by IEEE 754's rounding, the binary16 range ends at 65520, exclusive.
- **The corpus.** `number_1e37.cube` is the one tier-1 file with 3D entries above 65520.

## Inputs

- `src/model/lut3d.rs` (the type, `table()`, red fastest), `src/error.rs` (the error style), `src/lib.rs` (re-exports, the crate doc).
- `src/eval.rs` and `Lut3d::eval`: the CPU reference that the sampling model is compared with.
- DEC-006 (domain mapping, cell selection) and DEC-008.
- `docs/api-contract.md`, `docs/provenance.md` and `README.md`.
- `tests/corpus.rs` and `tests/support/`: how the tests load the corpus, and the FNV-1a digest helpers in `tests/eval_3d.rs`.
- `ci/gates.sh` (the `test` gate's release line) and `ci/gates-selftest.sh`.

## Outputs

- **`src/gpu.rs` (new):** a second `impl Lut3d` block with:
  - `pub fn to_rgba_f32(&self) -> Vec<f32>`;
  - `pub fn to_rgba_f16_bits(&self) -> Result<Vec<u16>, F16Overflow>`;
  - `pub fn to_rgba_f16_bits_saturating(&self) -> Vec<u16>`.

  It also holds the private conversion `f32_to_f16_bits(x: f32) -> u16` and its unit tests.
- **`src/error.rs`:**

  ```rust
  #[derive(Debug, Clone, Copy, PartialEq)]
  #[non_exhaustive]
  pub struct F16Overflow {
      pub index: usize,   // entry index, as TableError::NonFinite
      pub channel: u8,    // 0, 1 or 2
      pub value: f32,     // the entry's value
  }
  ```

  It gets `Display` (one line) and `core::error::Error`, and is re-exported from the crate root.
- **`tests/gpu_export.rs` (new):** the integration tests below.
- **`ci/gates.sh`:** the `test` gate's release line also runs `cargo test --locked --release --lib`, so the exhaustive test runs on x86_64 and aarch64.
- **`ci/gates-selftest.sh`:** one red case for the exhaustive test.
- **Docs:**
  - rustdoc on the three methods and `F16Overflow`, covering the layout, alpha, rounding, the overflow rule, addressing and the tolerance;
  - a new "GPU export (SPEC-022)" section in `docs/api-contract.md`;
  - the crate doc's status paragraph in `src/lib.rs`;
  - the binary16 conversion's sources in `docs/provenance.md`;
  - README's status line, if it says the export is still to come.
- **No new flags or options.** No change to `eval`, `apply_*`, the reader or the writer, and every existing digest stays the same.

## Behaviour

**Layout.**
- Both exports hold `4 * N^3` values. Entry `i` of `table()` becomes values `4i` to `4i + 3`: red, green, blue, then alpha 1.0 (`0x3C00` in binary16).
- So texel `(r, g, b)` starts at `4 * (r + N*g + N*N*b)`.
- The `f32` export copies the bits unchanged, including -0.0 and subnormals.

**Conversion (`f32_to_f16_bits`).** IEEE 754 binary16, rounding to nearest with ties to even:
- `f32` values below the binary16 subnormal range round to ±0 or the smallest subnormal by that same rule. The sign is kept, including -0.0.
- A value whose magnitude is 65520 or more becomes ±infinity (`0x7C00` or `0xFC00`), as does ±infinity.
- NaN becomes `sign | 0x7E00 | (mantissa >> 13)`.
- It uses integer operations on `to_bits()` only: no float arithmetic, no `as` cast between float types, and no `f16` type. The result is then the same on every target by construction.

**Overflow.**
- `to_rgba_f16_bits` returns `F16Overflow` for the first entry, in table order (lowest index, then lowest channel), whose magnitude is 65520 or more: exactly the entries the conversion would turn into infinity. Values in (65504, 65520) round to 65504 and are not an error.
- `to_rgba_f16_bits_saturating` gives the same bits as `to_rgba_f16_bits` wherever that succeeds, and `0x7BFF` or `0xFBFF` (±65504) for an entry that would overflow.
- Table entries are always finite, so neither export sees NaN or infinity as input.

**IEEE vectors** (the expected values are the hardware's, above):

| input | `f32` bits | binary16 |
|---|---|---|
| +0, -0 | `00000000`, `80000000` | `0000`, `8000` |
| 1, -2 | `3F800000`, `C0000000` | `3C00`, `C000` |
| 65504 | `477FE000` | `7BFF` |
| 65519.99609375 | `477FEFFF` | `7BFF` |
| 65520, -65520 | `477FF000`, `C77FF000` | `7C00`, `FC00` |
| 2^-14 (smallest normal) | `38800000` | `0400` |
| 2^-14 - 2^-25 (tie) | `387FE000` | `0400` |
| 1023 * 2^-24 (largest subnormal) | `387FC000` | `03FF` |
| 2^-24 (smallest subnormal) | `33800000` | `0001` |
| 2^-25 (tie with 0) | `33000000` | `0000` |
| next `f32` above 2^-25 | `33000001` | `0001` |
| 3 * 2^-25 (tie) | `33C00000` | `0002` |
| smallest `f32` subnormal, and negative | `00000001`, `80000001` | `0000`, `8000` |
| 1 + 2^-11 (tie) | `3F801000` | `3C00` |
| 1 + 2^-11 + 2^-23 (above the tie) | `3F801001` | `3C01` |
| 1 + 3 * 2^-11 (tie) | `3F803000` | `3C02` |
| 2047.5 (tie, carries into the exponent) | `44FFF000` | `6800` |
| 2049, 2051 (ties) | `45001000`, `45003000` | `6800`, `6802` |
| 1/3, 0.1 | `3EAAAAAB`, `3DCCCCCD` | `3555`, `2E66` |
| +inf, -inf | `7F800000`, `FF800000` | `7C00`, `FC00` |
| quiet NaN, -quiet NaN | `7FC00000`, `FFC00000` | `7E00`, `FE00` |
| signalling NaN, low payload | `7F800001` | `7E00` |
| signalling NaN, high payload | `7FA00000` | `7F00` |
| NaN, all payload bits set | `7FFFFFFF` | `7FFF` |

**The independent reference.** A test-only function, sharing no code with `f32_to_f16_bits`:
- It computes the binary16 result arithmetically. It decodes binary16 values to `f64`, finds the two finite binary16 values nearest `x`, compares the exact `f64` distances, and takes the even one at a tie.
- Magnitudes of 65520 or more give infinity.
- NaN follows the rule above. It is the only part that uses the bits.

A sweep that walks the `f32` patterns in order, advancing a binary16 cursor, keeps the exhaustive run fast. The reference is itself checked against the IEEE vectors.

**Addressing and the sampling model** (`tests/gpu_export.rs`). Each model is an `f64` CPU emulation of a shader reading the exported buffer. It is not a GPU and not a software GPU adapter.
- **Unfiltered fetch** (the recommended path):
  1. Map `x` to `t = clamp((x - lo) / (hi - lo), 0, 1)` per channel.
  2. Take the cell `i = min(floor(t * (N - 1)), N - 2)` and the fraction `t * (N - 1) - i`.
  3. Fetch the eight texels by integer index.
  4. Interpolate them trilinearly.
- **Filtered sampling:**
  1. Compute `coord = t * (N - 1) / N + 1 / (2N)`.
  2. Emulate an exact (unquantised) hardware trilinear filter: texel space `u = coord * N - 0.5`, clamp-to-edge.
  3. Read the exported buffer.
- **Two claims rest on the models:**
  1. Both models, on the `f32` export, match `Lut3d::eval(.., Interp::Trilinear)` with a CLF metric of at most 1e-5. Record the measured maximum.
  2. Both models, on the binary16 export decoded to `f64`, match it within the published tolerance, 0.002, with no NaN or infinity. This holds for every 3D table in the corpus that exports without overflow (shaped files: the 3D table alone), except those in a pinned list, `F16_TOLERANCE_EXCLUSIONS` in `tests/gpu_export.rs`, today exactly `tier2/resolve_shaper_3d_17.cube`. Each listed table must still exceed 0.002 under at least one model, so an exclusion that stops being needed fails. Every table, excluded or not, must also meet a derived precision bound at every input, for both models: `|a - b| <= 2^-11 * max|corner| + 2^-24 + 1e-5 * max(|b|, 0.1)`, with `max|corner|` the largest magnitude among the 8 `f32` corners of the sampled cell, `a` the model on the decoded binary16 and `b` `Lut3d::eval`. Record the measured maxima, the number of tables and the derived bound's headroom. *Amended at build, 2026-12-10: architect decision with the user's approval (question f16-shaped-table-parity).*
- **The input set:** every node, every cell centre, and 4096 seeded pseudo-random points per table.

**Docs.** The rustdoc and the contract section say:
- the layout and the overflow rule;
- that a shaped cube's 1D shaper is not exported. A shader applies it first, and v0.1 has no export for it;
- that hardware-filtered sampling can't meet the tolerance on common GPUs (weights quantised to about 8 bits), so the unfiltered path is the one that can.

They also give both addressing formulas and the tolerance, with DEC-008 cited.

## Acceptance Criteria

- [ ] `to_rgba_f32`, `to_rgba_f16_bits` and `to_rgba_f16_bits_saturating` exist with the brief's signatures, and `F16Overflow` is re-exported from the crate root.
- [ ] The layout is red fastest with alpha last at 1.0 and length `4 * N^3`, checked on a table whose entries all differ.
- [ ] Every IEEE vector converts as listed.
- [ ] The exhaustive test runs in `ci/gates.sh test`'s release line on x86_64 and aarch64:
  - every `f32` pattern equals the independent reference;
  - the FNV-1a digest equals `0xe063384da55e2325`.
- [ ] A sampled version (every 4099th pattern, plus every vector) runs in the debug and wasm test runs.
- [ ] The overflow error reports the first offending entry's index, channel and value. `65519.99609375` exports and `65520` does not, with both signs. Saturation gives `0x7BFF`/`0xFBFF` and matches the erroring export everywhere else. `number_1e37.cube` errors, and its saturating export succeeds.
- [ ] Both sampling models meet their bounds on the `f32` and binary16 exports: for binary16, 0.002 on every table except the pinned exclusion list (each of which must still exceed it), and the derived precision bound on every table. The measured maxima, the table count and the headroom are in the handback. *Amended at build, 2026-12-10: architect decision with the user's approval (question f16-shaped-table-parity).*
- [ ] Each export has an FNV-1a digest over a fixed set of corpus tables, pinned and identical on x86_64, aarch64 and wasm32-wasip1.
- [ ] The gate self-test shows the `test` gate red when the pinned exhaustive digest is wrong.
- [ ] The docs listed in Outputs are updated, and a grep for each changed claim (`to_rgba`, `F16Overflow`, `65504`, `0.002`, `1/(2N)`, "GPU export") finds no stale wording (AGENTS.md section 15, item 9).
- [ ] `[dependencies]` stays empty and nothing uses `unsafe`. Every existing digest is unchanged. `just gates`, `just validate` and `cargo test --locked` pass, and no CI job is renamed.

## Failing Tests

Write these first, against stubs:
- the three methods return an empty `Vec` (or `Ok` of one);
- `f32_to_f16_bits` returns 0;
- the pinned digests are 0.

**In `src/gpu.rs` unit tests:**
- `f16_ieee_vectors`: every row of the table, through `f32_to_f16_bits` and through the reference.
- `f16_reference_matches_vectors`: the reference alone, so a wrong reference can't pass with a matching wrong conversion.
- `f16_sampled_patterns`: every 4099th `f32` pattern, against the reference.
- `f16_exhaustive`: every pattern against the reference, plus the hardware digest. It is `#[cfg_attr(debug_assertions, ignore = "release only: ci/gates.sh test runs it")]`.
- `f16_decode_roundtrip`: every one of the 65536 binary16 patterns, decoded by the test helper and converted back, gives the same bits (NaN stays NaN with its sign).

**In `tests/gpu_export.rs`:**
- `rgba_f32_layout_red_fastest_alpha_one`: N = 3, all entries distinct, including -0.0 and an `f32` subnormal, bits compared.
- `rgba_f16_layout_matches_f32_layout`.
- `f16_overflow_boundary_both_signs`: `65519.99609375` and `-65519.99609375` export; `65520` and `-65520` give `F16Overflow`.
- `f16_overflow_reports_first_entry`: two overflowing entries, the later one in a lower channel; the error names the earlier entry, its channel and its value.
- `f16_saturating_matches_and_clamps`.
- `f16_overflow_corpus_1e37`.
- `filtered_and_unfiltered_models_match_eval_f32`.
- `filtered_and_unfiltered_models_within_tolerance_f16`: 0.002 on every table that exports, except `F16_TOLERANCE_EXCLUSIONS` (each must still exceed 0.002 under a model), and the derived bound on every table. *Amended at build, 2026-12-10: architect decision with the user's approval (question f16-shaped-table-parity).*
- `export_digests_pinned`.

**In `ci/gates-selftest.sh`:** `test-f16-exhaustive` changes the pinned hardware digest. The `test` gate goes red, naming `f16_exhaustive`.

## Nearest wrong behaviour

Each must be built as a mutant and shown red, by name. Pair any survivor with a second fault before calling it equivalent (signal `equivalence-needs-two-faults`).

1. **Rounding:**
   - truncation;
   - ties away from zero;
   - ties to odd;
   - sticky bits ignored (only the first dropped bit used).
2. **Subnormals:**
   - flushed to zero;
   - the shift off by one;
   - no rounding below 2^-14.
3. **Carry:** the mantissa round-up doesn't carry into the exponent (2047.5).
4. **Overflow threshold:**
   - `> 65504` (wrongly errors on 65519.99);
   - `> 65520` (wrongly accepts 65520);
   - the sign dropped on overflow.
5. **NaN:**
   - the quiet bit not set (a low-payload signalling NaN becomes infinity);
   - the sign dropped;
   - the payload dropped.
6. **Sign:** lost on ±0 and on underflow to zero.
7. **Layout:**
   - blue fastest;
   - alpha first;
   - alpha 0;
   - three channels per texel.
8. **Error reporting:**
   - the last offending entry reported;
   - the wrong channel;
   - the value after rounding instead of the entry's value.
9. **Saturation:**
   - gives infinity;
   - clamps the wrong sign;
   - clamps values in (65504, 65520) differently from the erroring export.
10. **Addressing:**
    - `coord = t` (no texel-centre correction);
    - `1 / (2(N - 1))` as the offset;
    - the unfiltered cell not capped at `N - 2`.
11. **The reference:** its tie rule changed to ties-away. `f16_reference_matches_vectors` must catch it.

## Non-Goals

- A WGSL shader, GPU parity tests, or a software GPU adapter (v0.3).
- Exporting the 1D shaper or a whole `Cube`.
- Exporting a 3D texture in any other layout, bit depth or channel order.
- A public conversion function, or the reverse (binary16 to `f32`) in the public API.
- A new fuzz target.
- Any change to evaluation, apply, the reader or the writer.

## Notes for the Implementer

- **Write the conversion from the binary16 format definition** (IEEE 754-2019, section 3.6: p = 11, emax = 15). Record it, and the hardware reference, in `docs/provenance.md`. Don't read a copyleft implementation (`provenance-and-clean-room`).
- **Before pinning `0xe063384da55e2325`,** reproduce the hardware digest on the host with a short C program using clang's `_Float16` (outside the repository; don't commit it). Record the command and the result in the handback. If your Rust digest differs, STOP and report: don't pin your own number.
- **NaN bits are part of the exhaustive claim.** The conversion is integer-only, so they are the same on every target (signal `nan-bits-differ-by-platform`). Show that from the x86_64 and aarch64 test jobs' logs.
- **Time.** Measure the release exhaustive test's time on the host and in both test jobs. If it is over 60 seconds on a CI runner, report it before narrowing anything.
- **Unit tests** in `src/gpu.rs` may need `extern crate std` under `cfg(test)`. Follow whatever the existing unit tests in `src/eval.rs` do.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-061) and the verify round (HANDOFF-062); edit if you disagree.*

1. **What would I do differently next time?**
   — Run the design probe of a tolerance claim on every corpus table, the shaped ones included, and state any sampled maximum as "at least". The design measured binary16 parity on ordinary tables and claimed 0.002 for all of them; the builder measured the shaped Resolve table's 3D table at 1.26e-2 and stopped, and the user chose a pinned exclusion with a derived bound. The verifier's denser sampling then reached 1.77e-2, so the first figure was a lower bound; the docs now say so. The spec came in at 33.96M against a 45M estimate, with one verify round.

2. **Does any template, constraint, or decision need updating?**
   — No decision, brief or template change. DEC-008 and the brief read "falls outside" and "exceeds" the binary16 range as IEEE overflow, and claim 0.002 for no particular table, so the exclusion contradicts neither. A one-line binary16-precision caveat in DEC-008 is optional and left to the user. Fixed here: `docs/api-contract.md` no longer says a clipping saturating export meets the derived bound, and both it and the `to_rgba_f16_bits` rustdoc give 1.77e-2 as a lower bound. **Signals** in `guidance/signals.yaml`:
   - `design-probe-corpus` gains SPEC-022 evidence (the parity probe skipped the shaped table's 3D table).
   - `equivalence-needs-two-faults` gains SPEC-022 evidence (the conversion's own `>=` changed to `>` at 65520 survives all 2^32 patterns alone and is red paired with a lost carry).
   - `estimate-low-by-half` gains SPEC-022 evidence (45M estimated, 33.96M actual).
   - New lesson `sampled-max-is-lower-bound` at N=1.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. A WGSL or GLSL shader that samples the export is v0.3 work (DEC-008). The accepted residue (one equivalent overflow comparison, four mutants that only tighten the derived bound's slack) lets no wrong result pass.

4. **Where was the worst defect caught?** — build

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, a colour table could not be handed to a GPU; now it can be exported as a ready-to-upload buffer in full or half precision, with the sampling rules a shader needs written down.
     Technical: RGBA `f32` and binary16 bits, red fastest, alpha 1.0; integer-only round-to-nearest-even conversion equal to the hardware on all 2^32 `f32` patterns (digest `0xe063384da55e2325`, x86_64 and aarch64), `F16Overflow` at magnitude 65520 or more, `to_rgba_f16_bits_saturating` clamps to ±65504; `f64` models of unfiltered and filtered sampling within 3.2e-6 of `eval` on the `f32` export (53 tables) and within 0.002 on 51 binary16 tables (max 1.04e-3); one pinned exclusion (`resolve_shaper_3d_17`, 1.26e-2 at the test's points, at least 1.77e-2 under denser sampling), every table inside `2^-11 * max|corner| + 2^-24 + 1e-5 * max(|b|, 0.1)`; no shader yet (v0.3).
