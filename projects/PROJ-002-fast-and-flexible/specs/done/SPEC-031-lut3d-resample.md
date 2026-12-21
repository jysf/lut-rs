---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-031
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list]  # every verify outcome, oldest first, appended by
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
  to_agent: claude-sonnet-5-5                 # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-006, DEC-009, DEC-010, DEC-014]  # [DEC-NNN, DEC-MMM]
  constraints: [test-before-implementation, numeric-contract-operations, oracles-shown-red, no-unsafe-no-panics, zero-runtime-dependencies]  # [constraint-id-1, constraint-id-2]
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
# STAGE-006's <capability>". Optional; null is acceptable.
value_link: "Delivers STAGE-006's `resample`: the same look at a new 3D size, with its rule in DEC-006 and its difference from the source measured."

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
    - cycle: build
      handoff: HANDOFF-090
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 21980425
      estimated_usd: 3.46
      duration_minutes: 82
      recorded_at: 2026-12-20
      notes: "Oracle pin corrected by the architect to 39 files (tier 3 included) after a mid-build STOP; random-table C 61.67. Deviations: fuzz-long summary step sets FUZZ_TARGETS to all six targets; RESAMPLE_ONLY accepts commas or spaces. tokens_total re-summed by the orchestrator from the subagent transcript (both runs, before and after the STOP; dedupe by message id). The user must add the fuzz-derived job name to the main ruleset required checks."
    - cycle: verify
      handoff: HANDOFF-091
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 15922775
      estimated_usd: 5.28
      duration_minutes: 51
      recorded_at: 2026-12-20
      notes: "Punch list of 3, all text: (1) the refinement bound in DEC-006, the rustdoc and CHANGELOG is stated for every size - 1 multiple of N - 1 but fails at legal sizes outside the tested k 2 to 4, size <= 129 (random 65 to 193 tetrahedral C 138.9, 86 to 256 C 162.3, 128 to 255 C 163.3); (2) docs/fuzzing.md says fuzz-derived is a required check (it is not yet) and gives the target sizes as 0 to 257; (3) HANDOFF-090's reflection is unanswered. Code, tests, fuzz target, oracle and CI pass; 16 wrong behaviours built, all caught except two (one equivalent, one oracle coverage gap). tokens_total re-summed by the orchestrator from the subagent transcript (dedupe by message id); duration from the harness."
    - cycle: build
      handoff: HANDOFF-092
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 2299701
      estimated_usd: 0.64
      duration_minutes: 13
      recorded_at: 2026-12-20
      notes: "Round 2: three text fixes and the oracle comparison count, tests first. tokens_total re-summed by the orchestrator from the subagent transcript (dedupe by message id); duration from the harness."
    - cycle: verify
      handoff: HANDOFF-093
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 7935806
      estimated_usd: 3.16
      duration_minutes: 14
      recorded_at: 2026-12-20
      notes: "Punch list of 2, both text: (1) DEC-006 Resample bullet cites SPEL instead of SPEC-031 (typo from b98ffdc); (2) the 5.07e-7 x86_64 worst in docs/api-contract.md and oracle/FINDINGS.md is not a property of x86_64: the round-2 CI x86_64 native run gives 6.56e-7 (green_to_white at 65) with the same OCIO 2.6.0 and cache key, round 1 gave 5.07e-7. Round-1 items 1 to 3 closed; item 4 count check works (156 comparisons, 14 self-test cases, 10 harness mutants built, all caught except -lt and a duplicated size). tokens_total re-summed by the orchestrator from the subagent transcript; duration from the harness. Both items fixed at ship (user decision), no third round."
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-20
      notes: "orchestrator design session, main-loop, not separately metered (the numeric and OCIO probes, the design, the mid-build pin correction to 39 files, the round-2 design and the four handoffs)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-20
      notes: "orchestrator ship session, main-loop, not separately metered: the two round-2 punch-list fixes, the bound's margin stated over the whole range, reflection, signals, archive."
  totals:
    tokens_total: 48138707
    estimated_usd: 12.54
    session_count: 6
shipped_at: 2026-12-20
---

# SPEC-031: `Lut3d::resample`

## Context

STAGE-006 (PROJ-002), first of three backlog specs. v0.1 can bake a 3D table from a closure
(`Lut3d::bake`, node formula in DEC-006) and evaluate a `Cube`, but cannot give the same look at
another size. Users need that for a GPU texture budget (65 to 33, say) or to match another tool's
size. The brief's API is `impl Lut3d { pub fn resample(&self, size: u16, interp: Interp) ->
Result<Lut3d, SizeError>; }`; this design widens the error to `TableError` (below). This spec also
writes the node-sampling rule SPEC-032 (`compose`) reuses.

## Goal

`Lut3d::resample` exists, with a DEC-006 rule for which nodes are sampled, the result's domain and
where the result is exact. Exactness is tested where promised, the difference from the source is
bounded by a test for refinements and measured and recorded otherwise, the result agrees with
`ociobakelut --cubesize` (tetrahedral) within DEC-009's OCIO bound and that check is shown red
against deliberate faults, and a `resample` fuzz target runs clean in its own CI job.

## What the design probe found

Probes ran on 2026-12-20 on this host (aarch64 macOS) with scratch code that implements the rule
below; numbers are pinned by the tests where the Failing Tests say so.

1. **Bake-of-eval at a table's own size is not a copy.** `Lut3d::bake(N, d, |c| self.eval(c,
   interp))` changes entries at many sizes. Swept over sizes 2 to 65 with random tables in
   `[-0.5, 1.5]`: on the unit domain the first is size 14 (1,569 trilinear and 1,561 tetrahedral
   values change), then 20, 22 and most sizes above; on `[-0.5, -0.25, 0]` to `[1.5, 2, 1]` sizes
   10, 11 and 13 already change; on `[0, 100]` size 4 does. The worst change is about 2e-5. Sizes
   whose `N - 1` is a power of two (2, 3, 5, 9, 17, 33, 65) changed none on any domain. This is
   DEC-006's "node exactness" caveat: `s = t * (N - 1)` is not always an integer at a node. The rule
   therefore returns a copy when `size == self.size()`.
2. **Refinement is tight.** When `M - 1` is a multiple of `N - 1` (each old node is a new node),
   the resampled table evaluates to the source's value at every point, within rounding: over a
   37^3 grid, `|resampled.eval(x) - source.eval(x)| <= C * f32::EPSILON * max|entry|` with `C` at
   most 3.53 on every 3D corpus table (`resolve_shaper_3d_17`'s main table) and at most 55.67 on
   random tables (size 33 to 97 on the domain `[0, 100]`; the build's own random tables reached
   61.67, corrected 2026-12-20). Both interpolations hold this: the six
   tetrahedra of DEC-006 are the same under an integer refinement. A wrong interpolation gives `C`
   near 1e5 on `iridas_acescg_to_srgb_17` (absolute difference 0.12).
3. **Other sizes lose detail, as expected.** Down to 9 or to 18 from 17, the difference from the
   source is look-dependent: 1.8e-3 to 3.1e-3 on `gamma2_17`, 0.235 to 0.43 on the ACEScg tables,
   41 to 381 on `resolve_shaper_3d_17` (its main table spans about 2,000). There is no general
   bound; the numbers are recorded, not gated.
4. **`ociobakelut` resamples tetrahedrally and over [0, 1].** It has no interpolation option. On
   `iridas_acescg_to_srgb_17` to 33 it agrees with lut-rs tetrahedral within 9.5e-7 absolute and
   differs from trilinear by 0.12. It ignores a source `DOMAIN_*` or `LUT_3D_INPUT_RANGE`, so files
   with another domain (`domain_only`, `input_range_only`) do not compare. Over the accepted
   unit-domain 3D corpus files at sizes 2, 9, 33 and 65 (`--format resolve_cube`, which writes 6
   decimals), the worst `e = |a - o| / max(1, |o|)` is inside DEC-009's 1e-6. The design probe
   covered tiers 1 and 2 only (38 files, worst 5.96e-7); the build found the selection also takes
   tier 3's `green_to_white` (size 33): 39 files, 156 comparisons, worst 6.56e-7
   (`green_to_white` to 65). Corrected 2026-12-20 after the build's stop.
5. **Tetrahedral evaluation can overflow on finite entries near `f32::MAX`.** With every entry
   `f32::MAX`, size 2, about 10% of points with full-precision fractions give `inf` under
   tetrahedral (the weights' rounding pushes the sum past `f32::MAX`); trilinear gave none in 5e7
   points. So a tetrahedral resample of a finite table can produce a non-finite entry: resizing that
   table to 11 fails at entry 13, channel 0. `bake` already reports this as
   `TableError::NonFinite`, so `resample` returns `TableError`, not `SizeError`. Parsed tables
   cannot reach it (the reader rejects magnitudes above 1e37). The `eval` fuzz target asserts "a
   finite table gives a finite output", which this contradicts; that is v0.1 behaviour, out of this
   spec, recorded as signal `tetra-eval-overflow-near-max`.
6. **Fuzz CI time.** The `fuzz` job runs five targets at 10 minutes each inside `timeout-minutes:
   60`; a sixth does not fit. The derived-table targets get their own job.

## Inputs

- **Files to read:** `src/model/lut3d.rs` (`bake`, `fill`, `check`, `eval`), `src/eval.rs`,
  `src/error.rs` (`TableError`, `SizeError`); `fuzz/fuzz_targets/eval.rs` (decoding and the fault
  hook to copy); `oracle/per_sample.sh`, `oracle/oracle.py`, `examples/oracle_samples.rs` (the
  harness shape to copy); `.github/workflows/ci.yml` (`fuzz` job), `.github/workflows/oracle.yml`,
  `.github/workflows/fuzz-long.yml`; `ci/gates.sh` (`gate_fuzz`, `gate_wasm_test`).
- **Decisions:** DEC-006 (numeric contract), DEC-009 (oracles, the OCIO bound), DEC-010 (fuzz),
  DEC-014 (fuzz crate).
- **External tools:** `ociobakelut` through `oracle/run.sh` (native or container), run, never read.

## Outputs

- **New function** in `src/model/lut3d.rs`:
  ```rust
  impl Lut3d {
      pub fn resample(&self, size: u16, interp: Interp) -> Result<Lut3d, TableError>;
  }
  ```
  The rule, which also goes into DEC-006 as a dated bullet (wording below) and into the rustdoc:
  1. `size` outside 2 to 256 returns `TableError::Size(SizeError::OutOfRange { size, min: 2, max:
     256 })` before anything is allocated or evaluated.
  2. `size == self.size()` returns a copy, equal bit for bit (the sign of zero included); `interp`
     is not used.
  3. Otherwise the result is `Lut3d::bake(size, self.domain(), |c| self.eval(c, interp))`: the
     domain is kept, node `k` of `size` is `lo + (hi - lo) * (k as f32 / (size - 1) as f32)` with
     the first and last nodes exactly `lo` and `hi`, and each entry is `self.eval` at its node. The
     first non-finite result in table order returns `TableError::NonFinite { index, channel }`
     (reachable only with entries near `f32::MAX`, see probe 5).
- **DEC-006 bullet** (add after "`bake` node coordinates", dated 2026-12-20, SPEC-031): "**Resample.**
  `Lut3d::resample(size, interp)` checks the size, returns a copy at the table's own size, and
  otherwise is `bake(size, domain, |c| eval(c, interp))` over the same domain. At its own size the
  result equals the source bit for bit. When `size = k (N - 1) + 1` with `k` 2 to 4 and `size <= 129` (round 2: narrowed to the tested range), the result
  evaluates to the source's value within `128 * f32::EPSILON * max|entry|` (measured at most 61.67
  on random tables, 3.53 on the corpus; SPEC-031). At other sizes the difference depends on the
  look and is recorded, not bounded."
- **Fuzz target** `fuzz/fuzz_targets/resample.rs` and its `[[bin]]` in `fuzz/Cargo.toml`.
- **CI:** a new job in `.github/workflows/ci.yml`, `fuzz-derived`, named
  `gate fuzz (derived tables, 10 minutes each, then the memory bound)`, a copy of the `fuzz` job
  whose fuzz step runs `./ci/gates.sh fuzz` with `FUZZ_TARGETS: resample`; same `needs`, `if`,
  toolchains and artifact upload (artifact name `fuzz-artifacts-derived`), `timeout-minutes: 60`.
  The `fuzz` job and `gates.sh`'s default target list stay as they are; the comments in
  `gates.sh` and `ci.yml` that list targets say `resample` runs in the second job.
  `.github/workflows/fuzz-long.yml`: `resample` added to all five `matrix.target` lists.
- **Oracle:** `oracle/resample.sh [--selftest]`, a new `oracle.py cube-table IN OUT` subcommand
  (reads the data rows of a 3D `.cube` written by `ociobakelut`, writes them as little-endian
  `f32`; exit 2 with `reason=` on a row that is not three numbers or a row count that is not a
  cube), and `examples/oracle_resample.rs` (prints, for a corpus file, `skip <why>` when its body
  is not `D3` or its domain is not `Domain::UNIT`, otherwise writes lut-rs's tetrahedral resample
  at the given size as little-endian `f32`). The script:
  - selects files as `per_sample.sh` does (tier 1 lenient-accepted and OCIO-accepted, then every
    tier 2 and tier 3 file), lets the example skip non-`D3` and non-unit-domain files, and fails
    with `reason=file_count` unless exactly `EXPECTED_FILES=39` files are checked;
  - for each file and each size in `2 9 33 65`: `ociobakelut --lut F --cubesize M --format
    resolve_cube` via `oracle/run.sh`, `oracle.py cube-table`, the example, then `oracle.py compare
    --kind f32 --max-rel 1e-6`;
  - prints `RESAMPLE files=<n> pass=<n> worst=<e> worst_file=<name> worst_size=<m>` last; exit 0
    only if every comparison passed, 1 on a failed comparison or count, 2 on a tool error;
  - takes `RESAMPLE_MANIFEST` and `RESAMPLE_ONLY` for its self-test only, as `per_sample.sh` does;
  - `LUT_RS_ORACLE_FAULT` in the example: `resample-trilinear` (resample with trilinear) and
    `resample-bump=<x>` (add `x * max(1, |v|)` to entry `(M/2, M/2, M/2)` channel 0).
  Both jobs in `oracle.yml` run `./oracle/resample.sh` and `./oracle/resample.sh --selftest`
  after the per-sample steps.
- **Tests:** `tests/resample.rs` (below). `gate_wasm_test`'s release line gains `--test resample`.
- **Docs:** `docs/api-contract.md` (the v0.2 section: signature, the three-part rule, errors, the
  refinement bound, a table of the measured differences from probe 3 for the corpus 17-point
  tables at 9, 18, 33 and 65, and "OCIO agreement is checked for tetrahedral only");
  `docs/fuzzing.md` (target table row, the second CI job); `oracle/FINDINGS.md` (a resample
  section: what OCIO bakes, the domain caveat, the 6.56e-7 worst); `CHANGELOG.md` (Unreleased,
  Added); the `resample` line in `docs/brief/lut-rs-technical-brief.md` gets `TableError` with
  "(SPEC-031)".

## Acceptance Criteria

- [ ] **Own size is a copy:** for sizes 2, 3, 10, 14, 17 and 44, three domains and both
  interpolations, `resample(self.size(), i)` equals the source bit for bit, `-0.0` entries included.
  *(T1)*
- [ ] **Entries are `eval` at the bake nodes:** for the (N, M) pairs below, both interpolations and
  three domains, every entry equals `self.eval(node, i)` bit for bit, with the node computed in the
  test from the DEC-006 formula; the size is `M` and the domain is the source's. *(T2)*
- [ ] **Refinement bound:** for every 3D table in tiers 1 and 2 that lut-rs accepts (main table of a
  shaped file included) and for random tables, with `M = k(N - 1) + 1`, `k` in 2 to 4, `M <= 129`,
  the difference over a 37^3 grid is at most `128 * f32::EPSILON * max|entry|`, both
  interpolations. *(T3)*
- [ ] **Size errors:** 0, 1, 257 and 65535 return `TableError::Size(SizeError::OutOfRange { size, min:
  2, max: 256 })`, both interpolations, also when called on a table of size 2. *(T4)*
- [ ] **Non-finite:** the size-2 table with every entry `f32::MAX`, resampled to 11 tetrahedral,
  returns `TableError::NonFinite { index: 13, channel: 0 }`, and 13 is the first node (table order)
  whose tetrahedral `eval` is non-finite; resampled to 11 trilinear it returns `Ok`. *(T5)*
- [ ] **Cross-platform:** a digest of the resampled tables in T6 is pinned and passes on x86_64 and
  aarch64 (`test` jobs) and wasm32 (`wasm-test`, debug and release). *(T6)*
- [ ] **OCIO agreement:** `oracle/resample.sh` passes in both oracle jobs with `files=39 pass=39`,
  and `--selftest` shows each red case with its reason next to its control (below).
- [ ] **Fuzz:** `resample` runs clean for 10 minutes in the `fuzz-derived` job, and `fuzz-long.yml`
  lists it in all five chunks.
- [ ] **Docs and DEC:** the DEC-006 bullet, the api-contract text and table, FINDINGS, fuzzing.md,
  CHANGELOG and the technical brief line are written, and `just decisions-index --check` passes.
- [ ] **Safety held:** no new `unsafe`, panic path or dependency; `just gates` passes.

## Failing Tests

**`tests/resample.rs`** (new; integration test, `std` allowed, no file reads in T1, T2, T4 to T6 so
they run under wasm32). Random tables come from a seeded xorshift in the file, values in
`[-0.5, 1.5]` with a few `-0.0`. Domains: `Domain::UNIT`, `[-0.5, -0.25, 0] to [1.5, 2, 1]`,
`[0, 0, 0] to [100, 100, 100]`.

- `"resample_own_size_is_a_copy"` (T1): sizes 2, 3, 10, 14, 17, 44 x three domains x both
  interpolations; compares `table()` with `to_bits`. Nearest wrong: no copy branch (bake-of-eval at
  the own size) changes entries at size 14 on the unit domain and at size 10 on the second domain (probe 1); the builder shows this red.
- `"resample_entries_are_eval_at_bake_nodes"` (T2): pairs (2, 3), (2, 65), (5, 7), (9, 2), (14, 65),
  (17, 9), (17, 33), (33, 18) x three domains x both interpolations. The test computes node `k` of
  `M` per channel as `if k == 0 { lo } else if k == M - 1 { hi } else { lo + (hi - lo) * (k as f32 /
  (M - 1) as f32) }` and the index as `r + M*g + M*M*b`. Asserts `size() == M`, `domain() ==
  source.domain()` and every entry's bits. Nearest wrong: the other interpolation, `Domain::UNIT`
  instead of the source's domain, and `lo + k as f32 * ((hi - lo) / (M - 1) as f32)` (another
  grouping); the builder shows each red.
- `"resample_refinement_bound"` (T3): reads tier 1 and tier 2 `.cube` files with `parse` (lenient),
  keeps `D3` bodies and the `lut` of `Shaped` bodies, plus random tables of sizes 2, 3, 5, 9, 17 and
  33 on the three domains; prints the worst `C` per table and asserts `C <= 128`. Nearest wrong: the
  other interpolation (C near 1e5 on `iridas_acescg_to_srgb_17`). Skipped under wasm32
  (`#[cfg(not(target_arch = "wasm32"))]`), as the corpus tests are.
- `"resample_size_out_of_range"` (T4): as the acceptance line.
- `"resample_non_finite_reports_first_entry"` (T5): as the acceptance line; the test also scans
  `eval` at the size-11 nodes to confirm index 13 is the first non-finite one, so the pin cannot go
  stale silently.
- `"resample_digest"` (T6): FNV-1a 64 over the little-endian bits of every entry of, in order,
  `golden_cube`'s 9^3 table (`tests/support/golden.rs`) resampled to 2, 5, 9 and 17, then the
  size-14 random table on `[0, 100]` resampled to 33, each trilinear then tetrahedral. The pinned
  constant is computed once on the build host and must then pass unchanged in CI on x86_64, aarch64
  and wasm32.

**`oracle/resample.sh --selftest`** cases, each asserting exit code and `reason`, each next to its
control (checklist 4):
- `resample_control`: two files (`tier1/gamma2_17.cube`, `tier2/iridas_acescg_to_srgb_17.cube`),
  exit 0, `reason=ok`.
- `resample_interp`: `LUT_RS_ORACLE_FAULT=resample-trilinear` on `tier2/iridas_acescg_to_srgb_17.cube`,
  exit 1, `reason=compare`.
- `resample_bump_over` and `resample_bump_under`: `tier1/identity_17.cube` (worst `e` 0 today) with
  `resample-bump=1.5e-6` (exit 1, `reason=compare`) and `resample-bump=0.9e-6` (exit 0): the bound's
  margin, both sides.
- `resample_file_count` and its control: a manifest copy with one accepted unit-domain 3D row marked
  as rejected by OCIO, exit 1, `reason=file_count`.
- `resample_cube_table_bad_row`: `oracle.py cube-table` on a file with a two-number data row, exit 2
  with its `reason`; control on a good file.
These run where OCIO runs: natively in the `native` oracle job and in the container job; not in
`cargo test`, not on wasm32, and not without the oracle toolchain (checklist 6).

**`fuzz/fuzz_targets/resample.rs`**: a source table of size 2 to 5 from the bytes (decoding as the
`eval` target's mode B: `Lut3d::from_table`, any finite value, a decoded or unit domain), a target
size from one byte (0, 1, 257, or 2 to 17), an interpolation from one bit. Asserts: no panic; two
calls give the same bits or the same error; an out-of-range size gives exactly the size error; the
own size gives a copy; on `Ok` every entry is `eval` at its node (the formula above, written in the
target) and size and domain are right; on `Err(NonFinite { index, channel })` `eval` at node `index`
is non-finite in `channel` and every earlier entry is finite; never `Err(Length)`. It keeps the
`LUT_RS_FUZZ_FAULT` hook of the other targets (copy `fault()`).

Checklist walk (AGENTS.md §15): 1 nearest wrong behaviours are named per test above; 2 no token
rule; 3 the corpus and OCIO were probed (findings 1 to 5); 4 the oracle script's red cases are
listed with reasons; 5 `EXPECTED_FILES=39` is checked against the manifest by the count case; 6 the
oracle cases need OCIO (native or container), T3 needs the corpus (not wasm32); 7 the test-only
hooks are `LUT_RS_ORACLE_FAULT` (the example, exit 1 on an unknown value, as `oracle_samples`) and
`RESAMPLE_MANIFEST`/`RESAMPLE_ONLY`; 9 the changed claim (the error type) appears in the technical
brief line 256, `docs/api-contract.md` and STAGE-006's scope, each listed; 10 no ordering mutant is
claimed; 11 "every member" claims: the size list in T1 and the pair list in T2 are the members
tested, and the refinement claim is narrowed to `k` in 2 to 4, `M <= 129` where it is tested.

## Round 2 (verify round 1 punch list, HANDOFF-091; user chose rework and a second verify, 2026-12-20)

Fix exactly these. Items 1 to 3 are the verifier's; item 4 is the architect's, from the verifier's
follow-up O7 (a gap nothing catches).

1. **The refinement bound is stated wider than it is tested (text).** DEC-006's Resample bullet,
   the `resample` rustdoc (`src/model/lut3d.rs`) and the CHANGELOG line say the
   `128 * f32::EPSILON * max|entry|` bound holds whenever `size - 1` is a multiple of `N - 1`. T3
   tests `size = k (N - 1) + 1` with `k` 2 to 4 and `size <= 129`, and the bound fails outside:
   random tables reach C = 182.5 at 86 to 256 tetrahedral and 163 at 128 to 255 trilinear
   (orchestrator and verifier runs). Fix: narrow all three texts, and `docs/api-contract.md`'s
   first sentence of "Refinement bound", to the tested range, and add one sentence that larger
   refinements were measured above the bound (C up to about 180 at size 256) and are not bounded.
   Same wording in all four places. The bound, T3 and the code do not change.
2. **`docs/fuzzing.md` (text).** It calls `fuzz-derived` a required check of the `main` ruleset (it
   is not until the user adds it: say "to be added to the required checks"), and its table row
   gives the target sizes as 0 to 257 (the target picks 0, 1, 257, or 2 to 17).
3. **HANDOFF-090's reflection (text).** Answer its four questions from the round-1 build.
4. **The OCIO check does not count its comparisons (oracle, tests first).** With the size list cut
   to `2 9 33`, `oracle/resample.sh` and its self-test both pass (verifier's O7). Add a check that
   exactly `files x sizes` comparisons ran (156 for the full run), failing with
   `reason=comparison_count got <n> wanted <m>`. Add a self-test-only variable `RESAMPLE_SIZES`
   (default `2 9 33 65`) and a pinned `EXPECTED_SIZES=4`: the count check compares the number of
   sizes run with `EXPECTED_SIZES`. Self-test cases, written first and shown red against today's
   script: `resample_size_count` (`RESAMPLE_SIZES="2 9 33"`, exit 1, `reason=comparison_count`) and
   its control. Also name the platform for the worst figure in `docs/api-contract.md` and
   `oracle/FINDINGS.md`: 6.56e-7 on aarch64 (macOS and Linux), 5.07e-7 on x86_64.

## Non-Goals

- Resampling a `Lut1d` or a shaped `Cube` (only `Lut3d`, as the brief states).
- Composing tables (SPEC-032).
- Changing `bake`, `eval` or any existing DEC-006 rule, or the `eval` fuzz target's finite-output
  assertion (signal `tetra-eval-overflow-near-max`).
- An OCIO check for trilinear resampling (`ociobakelut` has no option; T2 and T3 cover it).
- A bound for downsampling or non-refining sizes.

## Notes for the Implementer

- `resample` is a few lines on top of `check` and `bake`; most of the work is the tests, the fuzz
  target, the oracle script and its self-test, and the docs. Copy shapes; do not invent new ones.
- The size check must come first, so `resample(257)` on any table reports the size and allocates
  nothing; then the copy branch; then `bake`.
- The CI job split is the one non-local change: copy the `fuzz` job whole, change only the name,
  the job id, the `FUZZ_TARGETS` env on the fuzz step and the artifact name. Do not change the
  existing job's name: it is a required check. Say in the handback that the user must add the new
  job's name to the `main` ruleset's required checks.
- The oracle example must not use `resample`'s own code path to read OCIO's output: `oracle.py
  cube-table` reads it. It may use `lut_rs::parse` for the source file, as `oracle_samples` does.
- Run `oracle/resample.sh` natively (`ORACLE_MODE=native`, the default) and record its last line
  and the `--selftest` output in the handback.

---

## Reflection

1. **What would I do differently next time?**
   — Sweep the whole range a bound is stated for at design. The probe measured refinement only at
   T3's sizes, so the bound was written for every multiple of `N - 1` (round 1 found C 182 at size
   256) and then, once narrowed, its margin was quoted from sizes 2 to 33 (round 2 found C 120 of
   128 at N 37). Also count the corpus by listing it, not from memory: the pin of 38 files missed
   tier 3 and stopped the build. Two builds and two verify rounds, about 48M tokens against a 25M
   estimate; the code itself never changed after round 1.

2. **Does any template, constraint, or decision need updating?**
   — DEC-006 gained its Resample bullet in this spec. Not changed now, recorded in
   `guidance/signals.yaml`: `bound-stated-beyond-sweep` (lesson, N=1; candidate design-checklist
   line), `oracle-worst-varies-by-runner` (lesson, N=1) and `resample-oracle-size-pin`
   (process-debt: a repeated size passes the count; the fuzz target list in two places; T3 has no
   random table where the margin is smallest). `tetra-eval-overflow-near-max` stays open for the
   stage close.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-032 (compose) builds on `resample` and states error bounds too, so its
   design should sweep the stated range (the lesson above). The user still has to add "gate fuzz
   (derived tables, 10 minutes each, then the memory bound)" to the `main` ruleset's required
   checks.

4. **Where was the worst defect caught?** — verify
   *(The refinement bound overclaimed for sizes above 129; round 1 caught it from the tree.)*

5. **What can a user do now that they couldn't before?**
   — A 3D look can be turned into the same look at another grid size, for a smaller texture or to
   match another tool, instead of rebuilding it by hand.
     Technical: `Lut3d::resample(size, interp)`, size 2 to 256; a copy at the table's own size;
     otherwise `bake` of `eval` over the same domain. Refinements `size = k (N - 1) + 1`, `k` 2 to
     4, `size <= 129`, stay within `128 * f32::EPSILON * max|entry|` (measured 3.53 on the corpus,
     up to about 120 on random tables). Tetrahedral agrees with `ociobakelut --cubesize` within
     1e-6 on 39 files at sizes 2, 9, 33 and 65 (worst 6.56e-7 on every platform run). Tables near
     `f32::MAX` return `TableError::NonFinite` under tetrahedral. Bit-identical output across
     platforms (T6 digest); own fuzz job in CI.
