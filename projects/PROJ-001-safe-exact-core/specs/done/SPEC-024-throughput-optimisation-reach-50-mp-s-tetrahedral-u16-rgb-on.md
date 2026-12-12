---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-024
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  id: PROJ-001
  stage: STAGE-004
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-11

references:
  decisions: [DEC-001, DEC-003, DEC-006, DEC-010, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, numeric-contract-operations, zero-runtime-dependencies, test-before-implementation, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-018, SPEC-019, SPEC-020, SPEC-023]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-023]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-004's <capability>". Optional; null is acceptable.
value_link: "The throughput target (50 MP/s tetrahedral u16 on x86-64) met with every digest unchanged, or measured per CPU for the user to recalibrate DEC-010; STAGE-004's performance deliverable"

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
  tokens_estimate: 65000000
  sessions:
    - cycle: build
      handoff: HANDOFF-065
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 21161648
      estimated_usd: null
      duration_minutes: 300
      recorded_at: 2026-12-11
      notes: "STOP rule fired: every x86_64 CI bench run of the final code commit had tetrahedral u16 under 50 MP/s (27.6 to 33.8). User decision 2026-12-11: DEC-010 recalibrated, no absolute target; the per-CPU table is the v0.1 record, so the build completes. Everything else in the spec is done and green. tokens_total re-summed by the orchestrator from the full subagent transcript after the session ended (the builder reported a 19,305,918 floor). Duration is wall clock, most of it waiting on the 40-minute fuzz job before the bench jobs could be re-run."
    - cycle: verify
      handoff: HANDOFF-067
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 16181643
      estimated_usd: null
      duration_minutes: 75
      recorded_at: 2026-12-11
      notes: "tokens_total re-summed by the orchestrator from the full subagent transcript after the session ended (94 deduplicated messages; the verifier reported a 14,442,014 floor). Verdict punch-list, text only (docs/benchmarks.md x2, README.md); code at 5d76b76 needs no change."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-12
      notes: "orchestrator ship session, main-loop, not separately metered; the consolidate PR #124 and the punch-list fix PR #125 were also written in the main loop, not separately metered. PATCH-001 (PR #123, closed unmerged; builder 11,419,874 tokens) is recorded in signal bench-placement-false-alarm, not in this spec's cost."
  totals:
    tokens_total: 37343291
    estimated_usd: null
    session_count: 3
shipped_at: 2026-12-12
---

# SPEC-024: Throughput optimisation: reach 50 MP/s tetrahedral `u16` RGB on every x86-64 CI CPU with every digest unchanged, or bring the per-CPU measurement to the user to recalibrate DEC-010

## Context

The brief's one throughput target is at least 50 megapixels/s for tetrahedral `u16` RGB on one x86-64 core (DEC-010, question `throughput-target`). SPEC-023 measured it for the first time: 20.8 MP/s on the x86_64 runner's Xeon 6975P-C. Four runs drew four CPUs, measuring the unchanged code at 14.2 (AMD EPYC 7763), 19.2 (Xeon Platinum 8573C), 20.8 (Xeon 6975P-C) and 24.0 MP/s (AMD EPYC 9V45). The project success criterion is to reach the target with every digest unchanged, or to recalibrate DEC-010 from measurement with the user's approval (user decision 2026-12-09).

**How "met" is judged (user decision 2026-12-11).** The target is met only if every x86_64 CI `bench` run of the build's final commit shows tetrahedral `u16` at 50 MP/s or more (the head side's median), each recorded with its CPU model. If any CPU falls short, the builder stops and brings the per-CPU table to the user, who accepts or recalibrates DEC-010.

**Amended at build, 2026-12-11 (user decision).** Every x86_64 run fell short (27.6 to 33.8 MP/s, about 2x the base on each), and the user recalibrated DEC-010: the 50 MP/s target is dropped, the per-CPU table is the v0.1 throughput record, and the same-job slowdown gate is the only ongoing check. The criteria below that measure against 50 MP/s are met by recording the table; the STOP that fired is resolved by that decision.

The stage scope fixes the means: loop structure, hoisted per-table invariants, bounds-check elimination by construction, and the integer conversion. No SIMD intrinsics, no `unsafe`, and no change that moves a digest bit (DEC-003, DEC-006).

## Goal

Make `Cube::apply_u16`, `apply_u8` and `apply_f32` faster without changing any output bit, chiefly by evaluating tetrahedral interpolation from the four corners it uses and choosing the tetrahedron without data-dependent branches. Record the result per CPU against 50 MP/s.

## Verified at design time

Probe on the design host (Apple M4 Pro, load average about 39 from other work), with the SPEC-023 `bench` workload (33-cubed table, 1,000,000 random RGB pixels), in a scratch worktree, not committed. Medians of three runs, MP/s:

| Tetrahedral path | main (`66603b0`) | four-corner fetch | four corners and a case table |
|---|---|---|---|
| `u16` | 32.9 | 47.4 | 88.9 |
| `u8` | 33.4 | 46.4 | 88.5 |
| `f32` | 38.2 | 57.5 | 104.8 |

- **Where the time goes.** On main, tetrahedral is slower than trilinear (trilinear `u16` 37.6) although it does less arithmetic. It fetches all 8 corners with checked index arithmetic (`Lut3d::corners`), and picks one of six tetrahedra through nested branches, which random pixels mispredict.
- **Four-corner fetch.** One base index and the per-axis strides (1, N, N²). The two middle corners' offsets come from the case. Four `get`s in place of eight checked fetches: about 1.45×.
- **Case table.** The case is the three comparisons as bits, `k = (fr >= fg) | (fg >= fb) << 1 | (fr >= fb) << 2`. A constant 8-entry table, built from the nested-branch rule, maps `k` to the order of the fractions and the two middle-corner offsets. That removes the branches: about 2.7× on main in total.
- **Bits.** All seven SPEC-023 bench output digests were unchanged, and so was every test in `cargo test --release` (including the pinned `eval_tetra`, `apply_f32` and `apply_int` digests and `tetra_zero_sign_pinned`).
- **x86-64 is unmeasured.** The host's main-to-runner ratio was about 0.68 in SPEC-023. A 2.7× gain on the runners' range (14.2 to 24.0) would land near 38 to 65 MP/s, so the slowest CPU may miss the target. That is why the STOP rule below exists.
- The probe used `as` casts and plain indexing, which the crate's lints deny. The build has to express the same thing within them.

## Inputs

- `docs/brief/lut-rs-technical-brief.md` "Performance"; DEC-010, DEC-003, DEC-006 (the operation order the output depends on), DEC-012.
- `src/model/lut3d.rs` (`eval`, `eval_with`, `corners`), `src/eval.rs` (`map`, `cell`, `trilinear`, `tetrahedral`), `src/apply.rs` (`apply_samples`, `apply_pixel`, `Sample`, `quantise`), `src/model/cube.rs` (`Cube::eval`).
- The pinned digests and tie tests: `tests/eval_tetra.rs` (`eval_tetra_digest_is_pinned`, `tetra_zero_sign_pinned`, the tie and end tests), `tests/eval_3d.rs`, `tests/apply_f32.rs`, `tests/apply_int.rs`, `tests/gpu_export.rs`, and `bench/src/workload.rs` (`workload_outputs_pinned`).
- `docs/benchmarks.md`, the `bench` CI job and `ci/gates.sh bench` (SPEC-023).

## Outputs

- **`src/model/lut3d.rs`:**
  - A tetrahedral evaluation that reads only `c000`, the two middle corners of the chosen path and `c111`, through one base index and the strides 1, N and N². The tetrahedron is chosen from a constant 8-entry case table indexed by the three comparisons.
  - The table is built from the nested-branch rule of `eval::tetrahedral`, in a `const` block or written out with a test that checks each entry. It gives, for each `k`, the order of the fractions (`a >= b >= c`) and the two middle corners. Two of the 8 comparison patterns cannot occur for fractions in [0, 1]. They still map to what the nested branches give for the same comparison results, so the table is equal to the branches for every `k`, not only the reachable ones.
  - The weights (`1 - a`, `a - b`, `b - c`, `c`) and the sum `(((w0 * p0) + (w1 * p1)) + (w2 * p2)) + (w3 * p3)` are unchanged: same operations, same order, never fused.
  - If an index is out of range, the input comes back, as `eval_with`'s unreachable arm does today. No panic, no `unwrap`.
  - Trilinear may use the same base-index fetch for its eight corners. Its reduction order is unchanged.
- **`src/eval.rs`:** `tetrahedral` and `trilinear` stay as written. They are the reference the fast path is tested against. If `tetrahedral` is then used only by tests, it moves under `#[cfg(test)]` or gets an `#[allow(dead_code, reason = ...)]`. It is not deleted.
- **`src/apply.rs`** (optional, measured): per-call invariants may be lifted out of the pixel loop. Examples are the interpolation, the layout's channel order and the clamped uniform strength, through generics or a `match` outside the loop. The `s == 0.0` early return, the blend `x + (s * (y - x))`, `load` (a division by 65535.0 or 255.0, never a reciprocal multiply) and `quantise` keep their exact operations. A `u8` load through a 256-entry table of `f32::from(v) / 255.0` is allowed, built once by the same division. A 65,536-entry `u16` table is not, because of its cache cost.
- **`src/model/cube.rs`:** unchanged unless dispatch is lifted.
- **`docs/benchmarks.md`:**
  - a new "After SPEC-024" table: the head medians of every x86_64 and aarch64 CI `bench` run of the final commit, each with its CPU model, and the host;
  - the per-CPU result against 50 MP/s;
  - the gate's ratios (head over base) for every path.
- **`guidance/questions.yaml`:** `throughput-target`'s notes gain the per-CPU table. Its status is not changed; the ship decides it with the user.
- No public API change, no new public item, no change to `Cargo.toml` `[dependencies]`, no new `unsafe`, no `#[allow]` of `indexing_slicing`, `arithmetic_side_effects`, `unwrap_used` or `panic`.

## Behaviour

- Every public result is bit-identical to main for every input, including NaN, ±0, ±inf, subnormals, inputs outside the domain, the top of the domain (the last cell with `f = 1`) and every tie pattern among the fractions. The sign of a zero result included (`tetra_zero_sign_pinned`).
- `Lut3d::eval`, `Cube::eval`, `apply_f32`, `apply_u16`, `apply_u8` and the GPU export keep their signatures, errors and documentation of what they compute. Rustdoc that describes how corners are fetched may be updated; the numeric contract text is not changed.
- No allocation is added to any `apply_*` call.

## Acceptance Criteria

- [ ] Every existing test passes unchanged, including every pinned digest and every oracle and golden test. The SPEC-023 bench output digests are unchanged on both CI architectures.
- [ ] The new equivalence tests (Failing Tests) pass: the case table equals the nested-branch rule for all 8 patterns, and the fast path equals the 8-corner reference bit for bit on every input set.
- [ ] The PR's CI `bench` jobs pass on x86_64 and aarch64. No path is reported slower or "output changed", and the tetrahedral paths' head/base ratios are recorded.
- [ ] At least four x86_64 `bench` runs of the final commit are recorded, each with its CPU model and its tetrahedral `u16` head median. The target is met only if every one is at or above 50 MP/s. Otherwise STOP (below). (Amended 2026-12-11: the target was dropped from DEC-010; five runs recorded, STOP resolved by the user.)
- [ ] `docs/benchmarks.md` and `throughput-target` record the per-CPU figures.
- [ ] Every CI job passes, including fuzz (the `eval` and `apply` targets), wasm and the gate self-test, with `forbid(unsafe_code)` and the crate's deny lints unchanged.

## Failing Tests

Written first, red against stubs: the fast tetrahedral function returns `[0.0; 3]` (or the input), and the case table is all zeros.

- **In `src/model/lut3d.rs` (unit tests; the functions are private):**
  - `tetra_case_table_matches_branches`: for each `k` in 0..8, the table's fraction order and middle-corner offsets equal what `eval::tetrahedral`'s nested branches choose for the same three comparison results. This covers all 8 patterns, the 2 unreachable ones included.
  - `tetra_fast_matches_reference_on_grid`: on a 2-, 3-, 17- and 33-cubed baked table with a non-default domain and negative entries, inputs are:
    - every lattice point and the midpoint of every cell edge on a 9-point grid per axis;
    - every tie pattern (`fr = fg`, `fg = fb`, `fr = fb`, all three equal) in several cells;
    - 0, 1, -0.0, NaN, ±inf, the largest subnormal, the domain bounds and just outside them.

    `to_bits` of each channel must equal `eval::tetrahedral` on the 8 corners from `corners`.
  - `tetra_fast_matches_reference_random`: 1,000,000 xorshift64 inputs over a domain widened 10% beyond the table's (so clamping runs), on the 33-cubed bench table and a 65-cubed one. Bits must be equal.
  - `tetra_fast_matches_reference_on_zero_sums`: corner values chosen so a channel sums to zero with negative corners, at ties. The sign of the zero must equal the reference's.
  - If trilinear's fetch changes, `trilinear_fetch_matches_reference` covers it the same way (grid and random).
- **In `tests/` (public surface, existing):** every pinned digest, run unchanged. No test file under `tests/` is edited.
- **Gate:** the PR's own CI `bench` jobs, which fail on any moved output bit or a slower path. A self-test case is not added, because SPEC-023's three cases cover the gate.

## Nearest wrong behaviour

Build each one as a mutant and show it red, by name. Before calling any survivor equivalent, pair it with a second fault (signal `equivalence-needs-two-faults`).

1. **Case table:**
   - two cases' middle corners swapped;
   - one case's fraction order wrong (`b` and `c` swapped);
   - an unreachable pattern mapped differently from the branches (only `tetra_case_table_matches_branches` can catch it: say so);
   - `>` in place of `>=` in one comparison (a different tetrahedron at ties: shown by the zero-sign test).
2. **Fetch:**
   - `c111` offset missing a stride (`1 + N` in place of `1 + N + N²`);
   - the second middle corner read at the first's offset;
   - the strides of green and blue swapped;
   - the last-cell cap lost (`i = n - 1` at the top of the domain), so the fetch is out of range.
3. **Arithmetic:**
   - the sum regrouped `((w0 * p0) + (w1 * p1)) + ((w2 * p2) + (w3 * p3))`;
   - a weight formed after its product (`a * p1 - b * p1`);
   - `map` with a reciprocal multiply in place of the division, if spans are hoisted.
4. **Apply** (if changed):
   - the `u8` load table off by one entry;
   - the `s == 0.0` skip applied to the uniform case only, or lifted wrongly for per-pixel strength;
   - BGR and RGB swapped in the lifted dispatch.
5. **The unreachable fallback** returning zeros in place of the input: equivalent alone, so show it red paired with fault 2d.

Not killable by a test, so check by reading and list in the handback: no `unsafe`, no new `#[allow]` of the deny lints, no allocation added to `apply_*`.

## Non-Goals

- SIMD intrinsics, `std::arch`, `unsafe`, or a dependency (DEC-003, DEC-001).
- Any change that moves an output bit, including a reordered or fused sum, a reciprocal in place of a division, or a different tie rule (DEC-006).
- A new public API (for example a fast integer path that does not equal the `f32` definition; that is v0.2).
- Multi-threading: the target is one core.
- Changing DEC-010, the brief or the `throughput-target` status. A shortfall goes to the user.
- Changing the bench workload, the gate, its threshold or its round count.

## Notes for the Implementer

- **STOP and report, without tuning anything to pass, if:**
  - any existing test, digest or oracle result changes;
  - the lints can only be satisfied with an `#[allow]` of `indexing_slicing`, `arithmetic_side_effects`, `unwrap_used` or `panic`;
  - any x86_64 `bench` run of the final commit has tetrahedral `u16` below 50 MP/s. Report the per-CPU table (CPU model, run id, head median, head/base ratio) for every x86_64 run you observe, and the aarch64 and host figures. The user decides: accept, keep optimising in this spec, or recalibrate DEC-010 (user decision 2026-12-11);
  - a CI `bench` job takes over 20 minutes.
- **Sampling CPUs.** A push gives one x86_64 run. Re-run the `bench` jobs of the final commit's run (`gh run rerun <run> --job <id>`) until at least four x86_64 runs are recorded. Each job logs its CPU model.
- **Bit-identity first.** Commit the equivalence tests against stubs, then the fast path, then any `apply.rs` change, each measured with `ci/gates.sh bench` against the previous commit on the host. Drop an `apply.rs` change that does not gain at least 3% on the host's tetrahedral `u16`: it is code to verify for nothing.
- **Lint-clean indexing.** Use `get` with a `let ... else` fallback, fixed-size arrays and `match`, or `&` masks the compiler can see are in range. Each `as` cast follows the crate's existing pattern: a `#[allow(clippy::cast_...)]` with a `reason`, or `usize::from` / `try_from`.
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those. Note that `cargo test eval` filters also trip it.
- **Public-friendly** (DEC-011): CPU model strings are fine; host names and user paths are not.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-065), the verify round (HANDOFF-067), the closed PATCH-001 and fix PR #125; edit if you disagree.*

1. **What would I do differently next time?**
   — Set a throughput target from a runner measurement, not a host probe: the host's 2.7x became about 2x on the runners, so the 50 MP/s rule ("every x86_64 CPU seen") was missed on all of them and the target was dropped from DEC-010. Build the per-CPU record from every run of the final code, not a snapshot at the build's end; verify found three same-code runs missing. And before building a fix for a measurement tool, test the fix's premise in the cheapest way: PATCH-001 split the bench binary (11.42M tokens) and its own placement test showed on the first CI run that parser code still moved. The spec came in at 37.34M against a 65M estimate, with one verify round (a text-only punch list) fixed in a main-loop PR.

2. **Does any template, constraint, or decision need updating?**
   — Done in this spec, with the user's approval: DEC-010 recalibrated (no absolute target; the per-CPU table is the v0.1 record; the same-job gate is the only ongoing check; range corrected to 27.6 to 43.2 MP/s at the punch-list fix), DEC-003's Validation records that the target was dropped rather than a lint weakened, and the brief's success signal and scope line follow DEC-010. **Signals** in `guidance/signals.yaml`:
   - `runner-cpu-not-pinned` gains SPEC-024 evidence (four x86_64 models, and a Neoverse-V3 on aarch64), N=2.
   - `equivalence-needs-two-faults` gains SPEC-024 evidence (fault 5 equivalent alone, killed paired with the lost last-cell cap).
   - `commutative-mutant-not-a-kill` gains SPEC-024 evidence (operand swaps equivalent; swapping the two middle terms a real kill).
   - `estimate-low-by-half` gains SPEC-024 evidence (65M estimated, 37.34M actual).
   - New risk `bench-placement-false-alarm` (identical parser code measured 11% slower on an EPYC 9V45 and 6% on the host; PATCH-001 did not cure it).
   - New process-debt `bench-selftest-exact-count` (`bench-bit-moved` requires exactly two failing paths and prints only 60 log lines, which end before the comparison table).

3. **Is there a follow-up spec I should write now before I forget?**
   — No new one. SPEC-025 (24-hour fuzz) and SPEC-026 (v0.1 release) are next in STAGE-004. If `parse_65` raises a false alarm again, making it report-only or giving it its own threshold is a DEC-010 decision for the user, tracked by `bench-placement-false-alarm`.

4. **Where was the worst defect caught?** — verify

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, applying a LUT with the most accurate (tetrahedral) interpolation ran at about half its current speed; now it is about twice as fast on typical servers and three times on an Apple laptop, with exactly the same output.
     Technical: `Lut3d::eval`'s tetrahedral arm reads only `c000`, the two middle corners and `c111` (one base index, strides 1, N and N*N) and picks the tetrahedron from a const 8-entry table indexed by `(fr>=fg) | (fg>=fb)<<1 | (fr>=fb)<<2`; weights and sum order unchanged (DEC-006), so every pinned digest holds and 6,386,234 verify inputs match the previous library bit for bit; tetrahedral `u16` 27.6 to 43.2 MP/s on four hosted x86_64 CPU models (1.7x to 2.0x same-job), 37.3 to 46.3 on aarch64 (Neoverse-N2, V3), about 94 on an Apple M4 Pro (2.9x to 3.1x); trilinear unchanged; no `unsafe`, dependency or public item; the 50 MP/s target was dropped from DEC-010; known gate limit: `parse_65` code placement (about 11% on an EPYC 9V45).
