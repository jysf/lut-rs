---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-032
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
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
  id: PROJ-002
  stage: STAGE-006
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-006, DEC-009, DEC-010, DEC-014]  # [DEC-NNN, DEC-MMM]
  constraints: [test-before-implementation, numeric-contract-operations, oracles-shown-red, no-unsafe-no-panics, zero-runtime-dependencies]  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-031]        # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-031]             # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-006's <capability>". Optional; null is acceptable.
value_link: "Delivers STAGE-006's `compose`: a shaper and a 3D table, or two tables in sequence, baked into one 3D table with a measured, pinned bound against applying them in turn."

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
      handoff: HANDOFF-094
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 11379136
      estimated_usd: 2.20
      duration_minutes: 71
      recorded_at: 2026-12-21
      notes: "Cost re-summed by the orchestrator from the transcript (11,379,136 tokens, $2.20, 71 min). Every STOP condition was clear: all 36 T4 pins matched, T3 failed at index 13 channel 0, the oracle ran 11 pairs with worst e 7.15256e-07. Two small deviations: oracle comparison_count is checked before size_count, and ci/package-files.txt lists src/compose.rs."
    - cycle: verify
      handoff: HANDOFF-095
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11074370
      estimated_usd: 4.97
      duration_minutes: 46
      recorded_at: 2026-12-22
      notes: "Verified cold at 964ef11. Code and tests are sound: the 36 T4 pins, T3 (index 13, channel 0) and the T5 digest reproduce, 11 library mutants and 2 fuzz-harness pairs behave as expected, and 8 oracle mutants are caught except two recorded survivors. The punch list has three text items: the rustdoc says 0.07 where the T4 pin is 0.060, api-contract gives 0.97 for the [lo, 1] box where the pins reach 0.957, and FINDINGS lacks the per-platform worst. Cost re-summed by the orchestrator from the transcript (11,074,370 tokens, $4.97, 46 min)."
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-21
      notes: "orchestrator design session, main-loop, not separately metered (the eight probes, the OCIO pair survey, the 36 T4 pins, the design and HANDOFF-094/095)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-22
      notes: "orchestrator ship session, main-loop, not separately metered: the three verify punch-list text fixes (user decision: fix at ship, no second round), the per-platform oracle worst from CI run 50899912900, reflection, signals, archive."
  totals:
    tokens_total: 22453506
    estimated_usd: 7.17
    session_count: 4
shipped_at: 2026-12-22
---

# SPEC-032: `compose`

## Context

STAGE-006 (PROJ-002), second of three backlog specs; the backlog's largest. A grading or
preview app wants one 3D table a GPU samples once, not a shaper then a 3D table, or one look
after another. The brief's API is `pub fn compose(first: &Cube, then: &Cube, size: u16, interp:
Interp) -> Result<Lut3d, ComposeError>;`. Composing loses precision against applying the tables in
sequence, most where `first` has a shaper (uniform sampling of a shaper's domain), and the project
brief says the error must be measured and stated per case (risks 2 and 3). It depends on SPEC-031
for the shared node-sampling rule.

## Goal

`compose` accepts any two `Cube` bodies (`D1`, `D3`, `Shaped`) and returns one 3D table over
`first`'s input domain, with its errors typed (`TableError`, see probe 6); its difference from
`then.eval(first.eval(x))` is measured over a stated sample per corpus pair, size and interpolation
(shaped input included), recorded and pinned by a test; OCIO's chained `ociobakelut` checks the
tetrahedral result at the nodes; each check is shown red against a deliberate fault next to a
control; and a `compose` fuzz target runs clean in CI.

## What the design probe found

Probes ran on 2026-12-20 on this host (aarch64 macOS, OCIO 2.6.0 native) with scratch code that
implements the rule below. The pinned numbers in T4 come from the exact sample the test defines.

1. **The loss is in the baking, and it is large for real looks.** Against applying the two cubes in
   turn, with `e = |a - s| / max(1, |s|)` over the T4 sample: `iridas_acescg_to_srgb_17` then
   `iridas_srgb_to_g22_17` gives 0.18 at size 17, 0.136 at 33 and 0.071 to 0.079 at 65;
   `gyroflow_legal_to_full` (1D, 4,096) then `resolve_3d_acescg_to_srgb_17` gives 0.26 to 0.32 at 17
   and 0.060 to 0.069 at 65. The worst points sit where the first table's output leaves [0, 1] and
   the second table clamps it, so the composite has a kink inside a cell. Smooth pairs are much
   smaller: `resolve_1d_srgb_to_g22_17` then `gamma2_17` 2.5e-3 at 17 and 5.5e-4 at 65;
   `gamma2_17` then `resolve_1d_srgb_to_g22_17` 2.8e-4 to 7.5e-5; affine pairs
   (`saturation_half_17` then `swap_rb_17`, `invert_17` then `gamma2_17`) stay under 4e-7. A denser
   probe (101^3 grid plus 300,000 random points, absolute difference) found up to 1.27 times the T4
   figure on these pairs (`gyroflow_legal_to_full` then `resolve_3d_acescg_to_srgb_17` at 65): a
   sampled maximum is a lower bound (signal `sampled-max-is-lower-bound`), and T4 pins the
   figure for its own sample, not a bound on every point.
2. **OCIO's chained bake agrees at the nodes, tetrahedral only.** `ociobakelut --lut F --lut G
   --cubesize M --format resolve_cube` applies F then G at each node over [0, 1], tetrahedrally (as
   SPEC-031 found for one file). On the 11 pairs of `oracle/compose_pairs.tsv` at sizes 2, 9, 33 and
   65, lut-rs's tetrahedral `compose` is within DEC-009's `e <= 1e-6` (worst 7.15e-7,
   `green_to_white` then `iridas_srgb_to_g22_17` at 65, this host). Trilinear differs by up to 0.14
   at 33 and 65 on the ACEScg pairs, and at size 9 or 17 a pair of 17-point tables can agree under
   either interpolation (the nodes coincide), so the trilinear red case uses sizes 33 and 65 too.
   OCIO's agreement is therefore the same large loss as probe 1: OCIO bakes the same table.
3. **Two pairs disagree with OCIO beyond 1e-6, and are recorded, not checked.** (a)
   `gyroflow_legal_to_full` then `resolve_3d_acescg_to_srgb_17`: 1.01e-6 at 9, 1.19e-6 at 33, 1.67e-6
   at 65. The 1D step alone agrees within 3.6e-7; a sub-ULP difference in its output is amplified by
   the steep 3D table after it. (b) any pair whose `then` is `resolve_shaper_3d_17` (its shaper spans
   [-0.0069, 222.86] in 1,024 entries): 4.6e-6 to 7.5e-6. PROJ-001 met (b) on evaluation and added a
   2-ULP slack (`oracle/FINDINGS.md`); applied at the nodes here, that slack still leaves 88 failing
   components of (a) at 65 and thousands of (b), so these pairs stay out of the checked list. Their
   figures go into FINDINGS.
4. **A shaped `first` with a wide shaper domain keeps little of its look.** `resolve_shaper_3d_17`
   composed with an identity `then` (`identity_2`) over its shaper domain [-0.0069, 222.86]: the
   nodes at size 65 are 3.48 apart, so every input in [0, 1] falls in the first cell. The error over
   the whole domain is 0.87 to 0.97, and over the inputs in [lo, 1] it is 0.96 at 17, 0.91 at 33 and
   0.83 at 65, the same for both interpolations. A domain chosen by the caller would help only
   partly: baked over [0, 1] the same file still loses 0.18 at 65 and 0.13 at 129, because its 3D
   table jumps by about 1,000 between neighbouring entries. The brief's API has no domain argument;
   this spec states the loss (rustdoc, api-contract) and leaves a domain argument to question
   `compose-chosen-domain`.
5. **The rule needs no copy branch and no special case per body.** `Cube::eval` already applies a
   `Shaped` body's shaper then its table, and ignores `interp` for `D1`. The tables' own nodes are
   not special: SPEC-031 probe 1 showed that bake-of-eval at a table's own size changes entries
   (size 14 on the unit domain), and `compose` keeps that: it always bakes.
6. **Every failure is a `TableError`, so there is no `ComposeError`.** The size is checked first
   (`TableError::Size`). A finite pair can still give a non-finite entry: `first` the identity
   `Lut1d` of size 2, `then` a size-2 3D table with every entry `f32::MAX`, composed to 11
   tetrahedral returns `TableError::NonFinite { index: 13, channel: 0 }` (SPEC-031 probe 5); trilinear
   returns `Ok`. Any two bodies compose, so there is no third kind of failure. `compose` returns
   `TableError` as `resample` does; a `ComposeError` with the same two variants would add a type
   and nothing a caller can act on.
7. **Fuzz time.** The `fuzz-derived` job ran `resample` in 11 minutes on main (setup included,
   `timeout-minutes: 60`); `compose` adds about 11 more.
8. **A shortcut that looks exact is not.** `compose(D3(L), identity_2, M, i)` differs from
   `L.resample(M, i)` in the last bits in 52 of 64 probed cases, so no test may claim that identity
   (checklist 11).

## Inputs

- **Files to read:** `src/model/cube.rs` (`Body`, `Cube::eval`), `src/model/lut3d.rs` (`bake`,
  `resample` as the pattern), `src/model/lut1d.rs`, `src/error.rs` (`TableError`, `SizeError`),
  `src/lib.rs` (re-exports); `tests/resample.rs` (helpers to copy: `XorShift`, `node`, FNV);
  `fuzz/fuzz_targets/resample.rs` (decoding and the fault hook); `oracle/resample.sh`,
  `examples/oracle_resample.rs`, `oracle/oracle.py` (`cube-table`, `compare`); `.github/workflows/`
  `ci.yml` (`fuzz-derived`), `oracle.yml`, `fuzz-long.yml`; `ci/gates.sh` (`gate_wasm_test`,
  comments that list targets).
- **Decisions:** DEC-006 (numeric contract), DEC-009 (oracles, the OCIO bound), DEC-010 (fuzz),
  DEC-014 (fuzz crate), DEC-015 (encoding metadata, which `compose` does not use).
- **External tools:** `ociobakelut` through `oracle/run.sh` (native or container), run, never read.

## Outputs

- **New function** in a new file `src/compose.rs`, re-exported at the crate root
  (`pub use compose::compose;` in `src/lib.rs`):
  ```rust
  pub fn compose(first: &Cube, then: &Cube, size: u16, interp: Interp) -> Result<Lut3d, TableError>;
  ```
  The rule, which also goes into DEC-006 as a dated bullet (wording below) and into the rustdoc:
  1. `size` outside 2 to 256 returns `TableError::Size(SizeError::OutOfRange { size, min: 2, max:
     256 })` before anything is allocated or evaluated.
  2. The result's domain is `first`'s input domain: the table's domain for `D1` and `D3`, the
     shaper's domain for `Shaped`. `then`'s domain plays no part (its evaluation clamps).
  3. The result is `Lut3d::bake(size, domain, |c| then.eval(first.eval(c, interp), interp))`, with
     `Cube::eval` for both, so a `Shaped` body applies its shaper then its table and a `D1` body
     ignores `interp`. There is no copy branch. The first non-finite result in table order returns
     `TableError::NonFinite { index, channel }` (probe 6).
  4. Neither cube's title, comments, dialect, video-range flags or encoding are read or checked.
  The rustdoc states the loss in one paragraph: the result matches sequential application exactly
  at its own nodes and differs between them by an amount that depends on the looks (probe 1), and a
  shaped `first` whose shaper domain is much wider than the inputs used keeps little of its look
  (probe 4), with a pointer to `docs/api-contract.md`.
- **DEC-006 bullet** (after the Resample bullet, dated 2026-12-20, SPEC-032): "**Compose.**
  `compose(first, then, size, interp)` checks the size, then is `bake(size, d, |c| then.eval(first.eval(c,
  interp), interp))` over `first`'s input domain `d` (the shaper's for a shaped body), with no copy
  branch. Each entry equals sequential application at its node bit for bit. Between nodes the
  difference depends on the looks and is measured, not bounded: on the corpus pairs, from under 4e-7
  (affine pairs) to 0.32 (a 1D legal-to-full table then an ACEScg table, size 17), and 0.83 to 0.97
  for a shaped `first` whose shaper spans [-0.0069, 222.86] (SPEC-032). OCIO's chained bake agrees
  with the tetrahedral result at the nodes within 1e-6 on 11 pairs."
- **Fuzz target** `fuzz/fuzz_targets/compose.rs` and its `[[bin]]` in `fuzz/Cargo.toml`.
- **CI:** `fuzz-derived`'s fuzz step runs `FUZZ_TARGETS: resample compose`; its name stays.
  `fuzz-long.yml`: `compose` added to all five `matrix.target` lists and to the summary step's
  `FUZZ_TARGETS`. The comments in `ci/gates.sh` and `ci.yml` that list targets say `resample` and
  `compose` run in the second job. `gate_wasm_test`'s release line gains `--test compose`.
- **Oracle:** `oracle/compose.sh [--selftest]`, a pair list `oracle/compose_pairs.tsv`, and
  `examples/oracle_compose.rs`.
  - `compose_pairs.tsv`: one `first<TAB>then` row per pair, tier-relative names, `#` comment lines
    allowed; the 11 rows are the probe's list, in this order:
    `tier2/iridas_acescg_to_srgb_17.cube tier2/iridas_srgb_to_g22_17.cube`,
    `tier3/green_to_white.cube tier2/iridas_srgb_to_g22_17.cube`,
    `tier1/saturation_half_17.cube tier1/swap_rb_17.cube`,
    `tier1/invert_17.cube tier1/gamma2_17.cube`,
    `tier2/resolve_3d_acescg_to_srgb_17.cube tier2/iridas_srgb_to_g22_17.cube`,
    `tier2/resolve_1d_srgb_to_g22_17.cube tier1/gamma2_17.cube`,
    `tier1/identity_1d_17.cube tier1/invert_17.cube`,
    `tier1/gamma2_17.cube tier2/resolve_1d_srgb_to_g22_17.cube`,
    `tier2/iridas_acescg_to_srgb_17.cube tier3/gyroflow_legal_to_full.cube`,
    `tier1/shaper_3d.cube tier1/gamma2_17.cube`,
    `tier1/shaper_3d_reversed.cube tier2/iridas_acescg_to_srgb_17.cube`.
    The header comment says why the two pairs of probe 3 are not listed. Bodies covered: `D3` then
    `D3`, `D1` then `D3`, `D3` then `D1`, `Shaped` then `D3`.
  - The example takes the two corpus paths, a size and an output path; it exits 2 with
    `reason=domain` when `first`'s input domain is not `Domain::UNIT` (OCIO bakes over [0, 1]), and
    otherwise writes lut-rs's tetrahedral `compose` as little-endian `f32`.
    `LUT_RS_ORACLE_FAULT` in the example: `compose-trilinear`, `compose-swap` (compose `then` before
    `first`), `compose-bump=<x>` (add `x * max(1, |v|)` to entry `(M/2, M/2, M/2)` channel 0); an
    unknown value exits 2, as `oracle_resample` does.
  - The script: `EXPECTED_PAIRS=11` (fails with `reason=pair_count got <n> wanted <m>` otherwise),
    `SIZES` default `2 9 33 65`, `EXPECTED_SIZES=4`. For each pair and size: `ociobakelut --lut F
    --lut G --cubesize M --format resolve_cube` via `oracle/run.sh`, `oracle.py cube-table`, the
    example, `oracle.py compare --kind f32 --max-rel 1e-6`. After the loop it fails with
    `reason=size_count got <n> wanted 4` unless the number of distinct sizes run is
    `EXPECTED_SIZES` (signal `resample-oracle-size-pin`: a repeated size passes a plain count), then
    with `reason=comparison_count got <n> wanted <m>` unless comparisons equal pairs x
    `EXPECTED_SIZES` (44). The last line is `COMPOSE pairs=<n> pass=<n> worst=<e>
    worst_pair=<first>+<then> worst_size=<m>`. Exit 0 only if every check passed, 1 on a failed
    comparison or count, 2 on a usage or tool error.
  - For its self-test only: `COMPOSE_PAIRS` (another pair list), `COMPOSE_SIZES` (spaces or
    commas), `COMPOSE_ONLY` (check only these row numbers, 1-based, spaces or commas, after the pair
    count on the whole list).
  Both jobs in `oracle.yml` run `./oracle/compose.sh` and `./oracle/compose.sh --selftest` after the
  resample steps, and `oracle.yml`'s `paths` list gains the new files.
- **Tests:** `tests/compose.rs` (below).
- **Docs:** `docs/api-contract.md` (a Compose section: signature, the rule, errors, "exact at the
  nodes, measured between them", the T4 table, the shaped-`first` paragraph of probe 4, "OCIO
  agreement is checked for tetrahedral only", the two unchecked pairs); `oracle/FINDINGS.md` (a
  compose section: what OCIO bakes, the 11 pairs, the worst per platform run quoted as the maximum
  over every run, probe 3's two pairs with their figures and cause); `docs/fuzzing.md` (target table
  row, the second job's list); `CHANGELOG.md` (Unreleased, Added); the brief's `compose` line in
  `docs/brief/lut-rs-technical-brief.md` gets `TableError` with "(SPEC-032)".
- **Question** `compose-chosen-domain` in `guidance/questions.yaml` (added by this design).

## Acceptance Criteria

- [ ] **Entries are sequential evaluation at the nodes:** for every ordered pair of the four built
  cubes below (16 pairs), sizes 2, 9, 14 and 17 and both interpolations, the result's size is the
  requested size, its domain is `first`'s input domain (named per body in the test), and every
  entry equals `then.eval(first.eval(node, i), i)` bit for bit, the node from the DEC-006 formula.
  *(T1)*
- [ ] **Size errors:** 0, 1, 257 and 65535 return `TableError::Size(SizeError::OutOfRange { size,
  min: 2, max: 256 })` for four pairs, both interpolations, including the pair of T3 (the size is
  checked before any evaluation). *(T2)*
- [ ] **Non-finite:** the pair of probe 6 composed to 11 tetrahedral returns `TableError::NonFinite
  { index: 13, channel: 0 }`, and 13 is the first node in table order whose sequential tetrahedral
  value is non-finite; trilinear returns `Ok`. *(T3)*
- [ ] **Measured difference, pinned:** for the six cases of the T4 table, sizes 17, 33 and 65 and
  both interpolations, the maximum `e` over the T4 sample equals the pinned `f32` bit for bit
  (36 pins). *(T4)*
- [ ] **Cross-platform:** a digest of T5's results is pinned and passes on x86_64 and aarch64
  (`test` jobs) and wasm32 (`wasm-test`, debug and release). *(T5)*
- [ ] **OCIO agreement:** `oracle/compose.sh` passes in both oracle jobs with `pairs=11 pass=11`,
  and `--selftest` shows each red case with its reason next to its control (below).
- [ ] **Fuzz:** `compose` runs clean for 10 minutes in `fuzz-derived`, and `fuzz-long.yml` lists it
  in all five chunks and the summary.
- [ ] **Docs and DEC:** the DEC-006 bullet, api-contract section, FINDINGS, fuzzing.md, CHANGELOG
  and the brief line are written; `just decisions-index --check` passes.
- [ ] **Safety held:** no new `unsafe`, panic path or dependency; `just gates` passes.

## Failing Tests

**`tests/compose.rs`** (new; integration test, `std` allowed). T1, T2, T3 and T5 read no file, so
they run under wasm32; T4 reads the corpus and is `#[cfg(not(target_arch = "wasm32"))]`, as
`resample_refinement_bound` is. Copy `XorShift` and the node formula from `tests/resample.rs`.

The four built cubes (no files), values from `XorShift(0x5EED_C032)` in [-0.25, 1.25] unless
stated:
- `A`: `D3`, size 5, domain `[-0.5, -0.25, 0]` to `[1.5, 2, 1]`.
- `B`: `D3`, size 14, `Domain::UNIT` (the size where bake-of-eval moves entries, SPEC-031 probe 1).
- `C`: `D1`, size 9, domain `[-0.25; 3]` to `[1.25; 3]`.
- `S`: `Shaped`: shaper `Lut1d` size 7 over `[0; 3]` to `[4; 3]` with values in [0, 1], table `D3`
  size 5 over `Domain::UNIT`, so the shaper's domain differs from the table's.

- `"compose_entries_are_sequential_eval_at_nodes"` (T1): as the acceptance line. The expected
  domain is written per body in the test (`A`'s, `B`'s, `C`'s, and `S`'s shaper domain). The node
  formula and index order are those of `tests/resample.rs` T2. Nearest wrong, each shown red by the
  builder: `then`'s domain; the 3D table's domain for a `Shaped` first; `then` before `first`; a
  fixed interpolation for `first` or for `then`; a `Shaped` first evaluated without its shaper; a
  shortcut that, at `first`'s own 3D size, hands `first`'s table entries to `then` instead of
  `first.eval(node)` (`B` first at size 14: the probe saw 547 of 2,744 entries move, since
  bake-of-eval moves entries there); another node grouping (`lo + k as f32 * ((hi - lo) / (M - 1) as f32)`).
- `"compose_size_out_of_range"` (T2): as the acceptance line, on (A, B), (C, S), (S, A) and the T3
  pair.
- `"compose_non_finite_reports_first_entry"` (T3): as the acceptance line; the test scans the
  sequential tetrahedral value at the size-11 nodes to confirm 13 is the first non-finite one, so the
  pin cannot go stale silently.
- `"compose_measured_difference"` (T4): reads the six cases below with `parse` (lenient) from
  `tests/corpus/`, and for each size in 17, 33, 65 and each interpolation computes
  `e_max = max |a_c - s_c| / max(1, |s_c|)` in `f32`, where `a = compose(..).eval(p, i)` and `s =
  then.eval(first.eval(p, i), i)`, over this sample of the box `[lo, hi]`:
  - a grid of 41 points per axis, `u = k as f32 / 40.0` for `k` in 0 to 40, red fastest;
  - then 20,000 points from `XorShift(0x5EED_0032)`, each three `unit()` calls in r, g, b order
    (`unit` as in `tests/resample.rs`: `(next >> 40) as f32 / 16_777_216.0`);
  - each point `p_c = lo_c + (hi_c - lo_c) * u_c` in `f32`.
  The box is `first`'s input domain, except the sixth case, whose `hi` is `[1, 1, 1]`. It prints
  every `e_max` and asserts `e_max.to_bits()` equals the pin. Pins (`f32` bits, decimal for
  reading), trilinear then tetrahedral per size:

  | Case: first then then (box) | 17 | 33 | 65 |
  |---|---|---|---|
  | 1 `tier2/iridas_acescg_to_srgb_17` then `tier2/iridas_srgb_to_g22_17` | `0x3e4019d1` 0.18759848, `0x3e3a1b27` 0.1817442 | `0x3e0c1332` 0.13679197, `0x3e0ad416` 0.13557467 | `0x3da2ca0e` 0.07948695, `0x3d91de52` 0.07122482 |
  | 2 `tier2/resolve_1d_srgb_to_g22_17` then `tier1/gamma2_17` | `0x3b212ddc` 2.4593985e-3, `0x3b212dd9` 2.4593978e-3 | `0x3aae0974` 1.3277964e-3, `0x3aae0972` 1.3277961e-3 | `0x3a0f7ad8` 5.473322e-4, `0x3a0f7adc` 5.4733246e-4 |
  | 3 `tier1/gamma2_17` then `tier2/resolve_1d_srgb_to_g22_17` | `0x39938400` 2.8136373e-4, `0x39938400` | `0x38fce800` 1.205951e-4, `0x38fce800` | `0x389df800` 7.532537e-5, `0x389df800` |
  | 4 `tier3/gyroflow_legal_to_full` then `tier2/resolve_3d_acescg_to_srgb_17` | `0x3ea45d27` 0.3210232, `0x3e852bca` 0.2600997 | `0x3e201bba` 0.15635577, `0x3dff6087` 0.12469583 | `0x3d8cb9d5` 0.06871382, `0x3d76de3c` 0.060270533 |
  | 5 `tier2/resolve_shaper_3d_17` then `tier1/identity_2` (shaper domain) | `0x3f5d96b9` 0.8655811, `0x3f6a3888` 0.9149251 | `0x3f775d80` 0.96627045, `0x3f61f0d0` 0.88258076 | `0x3f6ebb00` 0.9325409, `0x3f5f37f8` 0.87194777 |
  | 6 the same, box `[lo, 1]` | `0x3f751121` 0.9572926, `0x3f751121` | `0x3f6a2242` 0.91458523, `0x3f6a2242` | `0x3f544485` 0.8291705, `0x3f544485` |

  These come from the design probe's scratch `compose`, which implements the rule above with
  `Lut3d::bake` and `Cube::eval`. If the builder's values differ, STOP and report both: either the
  rule or the sample differs from this text, and the architect decides which (DEC-004). Nearest
  wrong: any of T1's, which moves at least one pin.
- `"compose_digest"` (T5): FNV-1a 64 over the little-endian bits of every entry of, in order,
  `compose(X, Y, m, i)` for (X, Y) in (A, B), (B, C), (C, S), (S, A), m in 2, 9 and 17, trilinear
  then tetrahedral. The pinned constant is computed once on the build host and must pass unchanged
  in CI on x86_64, aarch64 and wasm32.

**`oracle/compose.sh --selftest`** cases, each asserting exit code and `reason`, each next to its
control (checklist 4):
- `compose_control`: rows 1 and 4 (`COMPOSE_ONLY=1,4`), exit 0, `reason=ok`; the summary line agrees
  with the per-comparison lines (as `resample_control`).
- `compose_interp`: `LUT_RS_ORACLE_FAULT=compose-trilinear` on row 1, exit 1, `reason=compare`
  (0.14 apart at 33 and 65); control: row 1, exit 0.
- `compose_order`: `compose-swap` on row 4 (`invert_17` then `gamma2_17` is not `gamma2_17` then
  `invert_17`), exit 1, `reason=compare`; control: row 4, exit 0.
- `compose_bump_over` and `compose_bump_under`: row 7 (`identity_1d_17` then `invert_17`, `e` 0 at
  every size today) with `compose-bump=1.5e-6` (exit 1, `reason=compare`) and `compose-bump=0.9e-6`
  (exit 0).
- `compose_pair_count` and its control: a copy of the pair list with its last row removed, exit 1,
  `reason=pair_count`, message `got 10 wanted 11`.
- `compose_size_count` and `compose_size_repeat` and their control: `COMPOSE_SIZES=2,9,33` gives
  `reason=comparison_count` with `got 3 wanted 4` (row 7 only); `COMPOSE_SIZES=2,9,33,33` gives
  `reason=size_count` with `got 3 wanted 4`; `COMPOSE_SIZES=2,9,33,65` exit 0.
- `compose_domain`: the example run directly on `tier1/domain_only.cube` then
  `tier1/gamma2_17.cube` exits 2 with `reason=domain`; control: the example on row 1's files exits 0.
- `compose_unknown_fault` and its control: `LUT_RS_ORACLE_FAULT=bogus` exits 2, `reason=harness`.
These run where OCIO runs: natively in the `native` oracle job and in the container job; not in
`cargo test`, not on wasm32 (checklist 6).

**`fuzz/fuzz_targets/compose.rs`**: two cubes from the bytes, each a `D1` (size 2 to 9), `D3`
(size 2 to 5) or `Shaped` (shaper 2 to 9, table 2 to 5), entries any finite value, domains decoded
or unit (decoding as `resample`'s target: `from_table`, `Domain::new`; an input the constructors
refuse is skipped); a target size from one byte (0, 1, 257, or 2 to 17); an interpolation from one
bit. Asserts: no panic; two calls give the same bits or the same error; an out-of-range size gives
exactly the size error; on `Ok` the size and domain are right and every entry is sequential
evaluation at its node (formula written in the target); on `Err(NonFinite { index, channel })` the
sequential value at node `index` is non-finite in `channel` and every earlier node's is finite;
never `Err(Length)`. It keeps the `LUT_RS_FUZZ_FAULT` hook (copy `fault()`).

Checklist walk (AGENTS.md §15): 1 nearest wrong behaviours are named per test above; 2 no token
rule; 3 the corpus and OCIO were probed (findings 1 to 4, 8); 4 the oracle's red cases are listed
with reasons and controls; 5 the pair list is pinned by `EXPECTED_PAIRS=11`, checked by the count
case; the T4 pins are checked against the rule by the STOP instruction; 6 the oracle cases need OCIO
(native or container), T4 needs the corpus (not wasm32); 7 the test-only hooks are
`LUT_RS_ORACLE_FAULT` (the example, exit 2 on an unknown value), `COMPOSE_PAIRS`, `COMPOSE_SIZES`
and `COMPOSE_ONLY`; 8 re-read: each Output has a test or a check above; 9 the changed claim (no `ComposeError`, `TableError` instead) appears in two places, found by
`grep -rn ComposeError`: STAGE-006's scope (updated by this design) and the technical brief's
line 257 (the build updates it, Outputs); 10 `compose_order` uses row 4,
which does not commute, not row 3 (`saturation_half` and `swap_rb` may commute, so a swap there
kills nothing); 11 "every pair" claims cover the 16
built pairs of T1 and the 11 listed pairs only, and the T4 figures are claimed for their sample, not
as bounds.

## Non-Goals

- Composing into a 1D table or keeping a shaper in the result.
- A domain argument, or any domain other than `first`'s input domain (question
  `compose-chosen-domain`).
- Extrapolation beyond either domain; clamping stays the rule (question `extrapolation-setting`).
- Composing more than two tables in one call (callers chain calls).
- Checking that `first`'s output encoding matches `then`'s input encoding (DEC-015 metadata).
- Changing tetrahedral evaluation near `f32::MAX` (signal `tetra-eval-overflow-near-max`).

## Notes for the Implementer

- Order of work: T1 to T5 and the oracle's self-test cases first, red against a `todo!()` body or an
  empty pair list; then the function; then the oracle and the fuzz target; docs last.
- The rule is three lines on top of `Lut3d::bake`; resist adding a copy branch or a per-body
  shortcut (probe 5, 8).
- T4's pins are the design's claim about the rule: if they do not reproduce, STOP (above).
- The `fuzz-derived` job's name says "10 minutes each" and stays; only its target list changes.
- The two unchecked OCIO pairs of probe 3 are figures for FINDINGS, not a failing test.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Derive every loss figure in the prose from the pins, not from the probe's own notes: the
   three punch-list items were all prose figures (0.07, 0.97, one host's worst) that drifted from
   the pinned T4 values or the CI runs. Pinning 36 figures and the oracle's pair, size and
   comparison counts at design paid off: one build and one verify, no STOP, about 22M tokens
   against a 45M estimate, and the code never changed after the build.

2. **Does any template, constraint, or decision need updating?**
   — DEC-006 gained its Compose bullet in this spec (its 0.32 now marked as sampled). Not changed
   now, recorded in `guidance/signals.yaml`: `prose-figure-not-from-pin` (lesson, N=1) and
   `compose-oracle-coverage` (process-debt: the pair list is pinned by count not content, no test
   at size 256, no OCIO pair with a shaped `then` or 1D then 1D, the affine "under 4e-7" is not
   pinned). `compose-chosen-domain` stays open in `guidance/questions.yaml`;
   `tetra-eval-overflow-near-max` stays open for the stage close.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-033 (`lut_from_hald`) is next in STAGE-006. The oracle jobs on the container
   and macos-15 now take about 18.5 of their 30 minutes; one more oracle of this size would need
   the time limit or a split looked at.

4. **Where was the worst defect caught?** — verify
   *(Three prose figures disagreed with the pins or the CI runs; the code and tests were right.)*

5. **What can a user do now that they couldn't before?**
   — Two looks applied one after the other can be baked into a single 3D table, for an app or
   device that accepts only one table, instead of chaining them by hand in another tool.
     Technical: `compose(first, then, size, interp) -> Result<Lut3d, TableError>`, size 2 to 256,
     over `first`'s input domain (the shaper's for a shaped body); each entry equals sequential
     application at its node bit for bit; between nodes the loss is measured, not bounded (under
     4e-7 for affine pairs, 0.06 to 0.32 on the corpus's ACEScg pairs, 0.83 to 0.96 for a shaped
     `first` with a wide shaper). Tetrahedral agrees with chained `ociobakelut` within 1e-6 on 11
     pairs at sizes 2, 9, 33 and 65 (worst 7.15e-7 over every platform run); two kinds of pair are
     recorded, not checked. Bit-identical across platforms (T5 digest); fuzzed in CI.
