---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-021
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S          # stamped at ship: what it ACTUALLY took, same scale.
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
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-009, DEC-011, DEC-012]
  constraints: [test-before-implementation, public-friendly-content, zero-runtime-dependencies]
  related_specs: [SPEC-017, SPEC-020]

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
value_link: "Closes the two oracle-harness gaps STAGE-003 left, so the v0.1 release can cite oracle checks whose thresholds are each pinned by a red case."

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
  tokens_estimate: 20000000
  sessions:
    - cycle: build
      handoff: HANDOFF-059
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 20134031
      estimated_usd: 3.53
      duration_minutes: 150
      recorded_at: 2026-12-10
      notes: "Re-summed by the orchestrator after the merge from the full build transcript (subagent file agent-af1743dcb0706e436, 106 messages, each message.id once with its largest output_tokens): 20,134,031. The builder reported a floor of 14,907,227. Tests-first commit 6306d6d; implementation 0d8b2d1 and 53c9d7e; FINDINGS note aeb3058. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-af1743dcb0706e436 (each message.id once): input 212, output 90,400, cache write 5m 257,224 / 1h 0, cache read 19,786,195."
    - cycle: verify
      handoff: HANDOFF-060
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11172197
      estimated_usd: 5.19
      duration_minutes: 110
      recorded_at: 2026-12-10
      notes: "Re-summed by the orchestrator from the full verify transcript (subagent file agent-a66a7ca92f4e3038a, 80 messages, each message.id once with its largest output_tokens): 11,172,197. The verifier reported a floor of 10,373,169. APPROVED at a85d9d3. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a66a7ca92f4e3038a (each message.id once): input 166, output 56,621, cache write 5m 380,034 / 1h 0, cache read 10,735,376."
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
    tokens_total: 31306228
    estimated_usd: 8.72
    session_count: 3
shipped_at: 2026-12-10
---

# SPEC-021: STAGE-003 carry-over patch: pin the ffmpeg harness's `DIFFERS_MIN_OUTSIDE`, `FLOOR_HIGH` and `FLOOR_LOW` to their exact values, and pin a negative-shaper file's slack in `persample_run_golden`

## Context

STAGE-004's first spec, a patch like SPEC-014 was for STAGE-003. Two verify rounds left oracle-harness constants that no case pins exactly. None of them lets a wrong result pass on today's corpus, but the v0.1 release (SPEC-026) cites these checks as evidence, so each threshold should have a red case on both sides.

- **SPEC-020, `oracle/per_image.sh`** (HANDOFF-058, residue H7, H8 and H15):
  - `DIFFERS_MIN_OUTSIDE=1000`: changing it to 0, or `-gt` to `-ge`, survives, because no file has between 1 and 1000 samples outside the bound. Every `differs` file has 108,925 or more.
  - `FLOOR_HIGH=1.05`: changing it to 1.06 survives, because the self-test's `floor_up` fault moves the output by 0.1 code, so it pins the constant only to about ±0.1. `FLOOR_LOW` is pinned only to -0.06 (H16).
- **SPEC-017, `oracle/per_sample.sh`** (HANDOFF-052, survivors `ex_step_sign` and `ex_step_neg_rebuild`, and dropping either ±1 ULP step): the shaper slack's negative branch in `examples/oracle_samples.rs` (`ordered` and `step_ulp`) is never reached, because no corpus shaper output is negative. HANDOFF-052's verifier showed that on a crafted shaped file (shaper outputs in [-1, 1], a ×1000 table), either sign mutant raises the slack to 1000, which would hide any fault. The shipped code matched an independent `next_up`/`next_down` slack bit for bit (max 1.2e-4).

`H1` (`SKIP_AT` 2^31 - 1) stays accepted residue: `f32` values near 2^31 are multiples of 128, so no output times 65535 lies in [2^31 - 1, 2^31).

## Goal

Each of `DIFFERS_MIN_OUTSIDE`, `FLOOR_HIGH` and `FLOOR_LOW` in `per_image.sh` has self-test cases on both sides of its exact value. `persample_run_golden` pins the slack and output of a crafted shaped file with negative shaper outputs, so the mutants listed above go red.

## Verified at design time

- **The hooks exist.**
  - `examples/oracle_image.rs` reads `LUT_RS_ORACLE_FAULT`, which offers `floor_up` (adds 0.1 code to every `f32` output), `codes_up` and `codes_up:<n>`.
  - `per_image.sh` has the self-test-only `PERIMAGE_EXTRA_DIR`. SPEC-020 used it to compare constant tables on both sides of `SKIP_AT` (`perimage_skip_threshold_below` and `_above`).
  - `per_sample.sh`'s `persample_run_golden` pins `out.f32` and `slack.f32` checksums for the Resolve shaper file under both interpolations.
- **Where the exclusion check counts samples.** It reads `outside=` from `compare-floor` (`per_image.sh` around line 262), and treats a `differs` row as held only when `rc_floor == 1` and `outside > DIFFERS_MIN_OUTSIDE`.
- **The corpus is not touched.** The 50, 10 and 40 counts are pinned, so the crafted files are written to the self-test's temporary directory.

## Inputs

- `oracle/per_image.sh` (constants, the exclusion re-check, `--selftest`), `oracle/oracle.py` (`compare-floor`), `examples/oracle_image.rs` (the faults).
- `oracle/per_sample.sh` (`persample_run_golden`), `examples/oracle_samples.rs` (`ordered`, `step_ulp`, `shaped_eval`).
- HANDOFF-052 (its `ex_step_*` survivors and the crafted-file measurement) and HANDOFF-058 (H7, H8, H15 and H16).

## Outputs

- **`examples/oracle_image.rs`:**
  - `floor_up:<codes>` adds a given number of codes, an `f32`, possibly negative, to every `f32` output. Bare `floor_up` stays 0.1 code.
  - `floor_out:<n>` adds 2 codes to the first `n` `f32` output samples, in buffer order, and leaves the rest alone. `n` is a `u32`. A value that does not parse exits with the existing usage failure.
  - The module doc lists both new faults.
- **`oracle/per_image.sh --selftest`:** the new cases below, and the comment on each constant naming the cases that pin it.
- **`oracle/per_sample.sh` self-test:**
  - a crafted shaped file written to the temporary directory: a 1D shaper whose outputs span [-1, 1], including negative values, and a 3D table scaled by 1000;
  - its `out.f32` and `slack.f32` checksums pinned in `persample_run_golden`, for trilinear and tetrahedral.
- **`oracle/FINDINGS.md`:** a short SPEC-021 note recording the measured values the cases rest on.
- **No library change.** `src/` is untouched, and every digest stays the same.

## Behaviour

**`FLOOR_HIGH` and `FLOOR_LOW` cases.** Use a constant table through `PERIMAGE_EXTRA_DIR`. Choose the constant `c` so that lut-rs's `c * 65535` sits just above an integer `k`, and confirm by measurement on every oracle job that ffmpeg's code is `k`. With `floor_up:<d>`, `x - b` is then `frac + d` on every sample, the same on every platform. Four cases, each with a margin of 0.001 or less:

| case | `x - b` | expected |
|---|---|---|
| `perimage_floor_high_inside` | at most 1.05, within 0.001 of it | `reason=ok` |
| `perimage_floor_high_outside` | above 1.05, within 0.001 of it | `reason=floor_high` |
| `perimage_floor_low_inside` | at least -0.05, within 0.001 of it | `reason=ok` |
| `perimage_floor_low_outside` | below -0.05, within 0.001 of it | `reason=floor_low` |

Each case also asserts the `max_d` or `min_d` it printed, so a case cannot pass because of some other sample.

**`DIFFERS_MIN_OUTSIDE` cases.** Take a kept file that agrees, and list it as `differs` in a doctored exclusions file (as `perimage_exclusion_moved` does). Run it with `floor_out:<n>`:

| case | `n` | expected |
|---|---|---|
| `perimage_differs_at_threshold` | 1000 | `reason=exclusion_moved` |
| `perimage_differs_above_threshold` | 1001 | the exclusion holds, `reason=ok` |

Each case asserts `outside=<n>` exactly, so the fault is shown to move exactly `n` samples.

**Negative shaper.** The crafted file's shaper outputs are reached by the sample set; the build confirms at least one sample's shaper output is negative and non-zero. The handback records:
- its slack compared once with an independent slack built from `next_up` and `next_down` (or an equivalent bit-level construction), bit for bit;
- the pinned checksums.

The checksums are the same on every oracle job.

## Acceptance Criteria

- [ ] The six `per_image.sh` cases pass on every oracle job (`ubuntu-24.04`, the container, `ubuntu-24.04-arm`, `macos-15`). Each one is red under its mutant (see Nearest wrong behaviour).
- [ ] `persample_run_golden` pins the crafted file's `out.f32` and `slack.f32` for both interpolations, with identical checksums on every oracle job. `ex_step_sign`, `ex_step_neg_rebuild` and each dropped ±1 ULP step are red.
- [ ] The independent slack check agrees bit for bit (recorded in the handback).
- [ ] No change under `src/`, `tests/corpus/` or the fuzz crate; every digest is unchanged; `PERIMAGE` lines on the real corpus are unchanged.
- [ ] `just validate`, `just gates` and `cargo test --locked` pass; no CI job is renamed.

## Failing Tests

Written first, against stub faults that parse but change nothing (`floor_up:<d>` and `floor_out:<n>` accepted as no-ops), and before the crafted file's checksums are known (pin a placeholder of 0).

- **`oracle/per_image.sh --selftest`:**
  - `perimage_floor_high_outside`, `perimage_floor_low_outside`: red against the stubs (no movement, so `reason=ok`).
  - `perimage_floor_high_inside`, `perimage_floor_low_inside`: red against the stubs (their `max_d`/`min_d` assertions fail).
  - `perimage_differs_at_threshold`, `perimage_differs_above_threshold`: red against the stubs (their `outside=<n>` assertions fail).
- **`oracle/per_sample.sh` self-test:**
  - `persample_run_golden` crafted-file lines: red against the placeholder checksum.

Self-test cases run on the host and in every oracle job; none needs the network.

## Nearest wrong behaviour

Each must be built as a mutant and shown red:

1. `DIFFERS_MIN_OUTSIDE` 0, 999 and 1001.
2. `-gt` changed to `-ge` in the exclusion re-check.
3. `FLOOR_HIGH` 1.051 and 1.049.
4. `FLOOR_LOW` -0.051 and -0.049.
5. `floor_out:<n>` moving `n - 1` or `n + 1` samples.
6. `ex_step_sign` (the sign dropped in `ordered`), `ex_step_neg_rebuild` (the negative branch of `step_ulp` rebuilt without the sign bit), and each ±1 ULP step removed.
7. A crafted shaper with no negative output: the build shows the golden lines still pass under `ex_step_sign`, which is why the file needs negative outputs.

## Non-Goals

- Any change to the library, the corpus, DEC-009's bounds or the exclusions.
- `SKIP_AT` (H1), which is accepted residue.
- New corpus files: the crafted files live only in the self-test's temporary directory.

## Notes for the Implementer

- Measure first, on the host, then on every oracle job: the constant `c`, ffmpeg's code for it under both interpolations, and the resulting `x - b`. If ffmpeg's code differs from `k` on any platform, STOP and report; do not widen a margin.
- The constant-table cases may use one interpolation, if both give the same `x - b`. State which one in the case comment.
- Keep the existing `floor_up` and `perimage_floor_high`/`_low` cases unchanged.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-059) and the verify round (HANDOFF-060); edit if you disagree.*

1. **What would I do differently next time?**
   — Run the mutants the spec names against the crafted input at design, not only reason about them. The spec's "×1000 table" came from HANDOFF-052's measurement of the sign mutants; it could not make the dropped 1 ULP steps red, because the 2 ULP step was always the largest. The builder found this by running them and offset the table by 1000. The spec came in at 31.31M against a 20M estimate, with one verify round.

2. **Does any template, constraint, or decision need updating?**
   — No decision, brief or template change; DEC-009 states neither `DIFFERS_MIN_OUTSIDE` nor the self-test faults. **Signals** in `guidance/signals.yaml`:
   - `equivalence-needs-two-faults` gains SPEC-021 evidence: on the scaled-only crafted table the dropped 1 ULP steps looked equivalent, and each assertion-removal mutant was invisible until paired with the fault it guards.
   - `estimate-low-by-half` gains SPEC-021 evidence (20M estimated, 31.31M actual).

3. **Is there a follow-up spec I should write now before I forget?**
   — No. The accepted residue (constants moved by under 0.0005, the fault parser's malformed-input paths, the `u16 max = 0` guard, and `SKIP_AT`'s H1) lets no wrong result pass.

4. **Where was the worst defect caught?** — build

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, two of the ffmpeg check's limits and one branch of the OpenColorIO check's allowance had no test that would notice them being changed; now each has a test on both sides that fails if it moves.
     Technical: `FLOOR_HIGH` 1.05 and `FLOOR_LOW` -0.05 pinned to 0.0005 by a constant table (`c = 1.678e-5`, ffmpeg code 1, `x - b = 0.0997 + d`, identical on `ubuntu-24.04`, the container, `ubuntu-24.04-arm` and `macos-15`); `DIFFERS_MIN_OUTSIDE` 1000 and its `-gt` pinned exactly with `floor_out:1000`/`1001`; a crafted shaped file (shaper over [-1, 1], table 1000 plus 1000 times a quadratic) pins the slack's negative branch and each ±1 and ±2 ULP step; no library change, digests unchanged.
