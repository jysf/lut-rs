---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-038
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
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
  stage: STAGE-008
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-006, DEC-003, DEC-004, DEC-012, DEC-014]  # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-031, SPEC-032, SPEC-037, SPEC-039]  # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-008's <capability>". Optional; null is acceptable.
value_link: "Delivers STAGE-008's `compare`: how far two LUTs differ (maximum and p99, per channel and combined), reproducibly on every target, for gating resampled, composed and re-exported tables."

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
      recorded_at: 2026-12-27
      notes: "orchestrator design session, main-loop, not separately metered (a compare prototype and T1 to T7 in a scratch copy: the corpus domain probe, the node-coincidence probe, the NaN-from-eval probe, size and time, the wasm32 digest, thirteen mutants run against it; the design and HANDOFF-108)."
    - cycle: build
      handoff: HANDOFF-108
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 7434906
      estimated_usd: 1.69
      duration_minutes: 25
      recorded_at: 2026-12-28
      notes: "No STOP rule fired; T1 to T7 passed first run with the spec's counts and digest, M1 to M13 each failed the tests their row names. The build prompt limits files to the spec's Outputs, the timeline and this handoff, so the spec's task.cycle is left for the orchestrator's advance-cycle."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 6641345
      estimated_usd: 2.62
      duration_minutes: 19
      recorded_at: 2026-12-28
      notes: "re-summed by the orchestrator from the subagent transcript (48 messages). Verify of 2f53bf2..36c4438, verdict approved at 36c4438: just gates exit 0 (12 gates, 2,984 passed, 0 failed, 34 ignored; compare doctest ran); tests/compare.rs printed COMPARE oracle=400, symmetric=316, digest = 0x313D070725260EE3 in debug, release, wasm32 debug and wasm32 release (wasmtime 51.0.0); tests/canonical.rs printed the same three lines and digest 0xD956A0C26BDDB988 at 2f53bf2 and at 36c4438; M1 to M13 re-run, each failing exactly the tests the handback lists, plus own mutants (blue-fastest sample order, worst starting at the upper corner) caught and one accepted residue (NaN-to-inf arm dropped: unreachable with today's evaluation; paired with M3 it hides a NaN from max but T6 fails on the NaN p99); fuzz compose 60 s with LUT_RS_FUZZ_FAULT=compare exit 1 (C2), 60 s clean; peak RSS on one 950-file corpus 463 MB branch vs 446 MB main, from empty 449 MB branch vs 457 MB main (noise; limit 2,048 MB)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-28
      notes: "orchestrator ship session, main-loop, not separately metered: the CompareError wording fixed in the spec (core::error::Error), the build PR opened, reflection, signals, archive."
  totals:
    tokens_total: 14076251
    estimated_usd: 4.31
    session_count: 4
shipped_at: 2026-12-28
---

# SPEC-038: `compare`

## Context

STAGE-008 (PROJ-002), second backlog spec, independent of SPEC-037. The project brief's
`compare(a, b, &CompareOptions) -> Comparison` reports how far two LUTs differ: the maximum and p99
difference, per channel and combined, over a dense sample, in the tables' own encoding. It is what
a caller gates on when a LUT is resampled, composed or re-exported, and v0.3 will use it to state
CPU/GPU parity. The stage asks for it to be built on evaluation (no new numeric rule), with the
sample, the domain rule and the p99 definition decided here.

## Goal

`compare` evaluates any two accepted cubes over a stated sample grid with `Cube::eval` and returns
the maximum and p99 difference, per channel and combined, bit-identical on x86_64, aarch64 and
wasm32. It is zero on a cube compared with itself and symmetric, and each figure is shown red
against a doctored, non-identity pair.

## What the design probe found

A prototype of `src/compare.rs` and of T1 to T7 below ran in a scratch copy of `main` at `242e3b6`
on 2026-12-27 (Apple M4 Pro). The figures here are from it.

1. **A grid that lands on the nodes sees nothing between them.** A smooth look baked at 17 points
   and the same look baked at 33 agree exactly at every node of the 17-point table. Compared over
   17, 33, 65 or 129 samples per axis, every difference is 0; over 38, 68 or 97 samples the maximum
   is 0.0445 (blue). Comparing a 33-point corpus table with its own 17-point resample gave 0 at 17,
   33, 65 and 129 samples and 1.2e-7 at 38, 68 and 97. So the default must not share nodes with
   common table sizes: 68 samples put a sample every 1/67 of the domain, and as 67 is prime an
   interior sample coordinate is (in exact arithmetic) a node coordinate only of tables of 68, 135
   or 202 points.
2. **Domains differ in practice.** The 58 corpus tables have three input domains: [0, 1] (53),
   [-0.5, 1.5] (4) and one shaper over [-0.0069, 222.86]. 269 of the 1,653 corpus pairs have
   different input domains. For `tier1/domain_only.cube` (over [-0.5, 1.5]) against
   `tier2/iridas_acescg_to_srgb_17.cube`, the p99 over the union of the domains is 9.216 (red) and
   over [0, 1] 7.180: where the domains differ the figure depends on the rule, so it is stated.
3. **Evaluation can give infinity, not NaN.** PATCH-004's table of `f32::MAX` gives `+inf` under
   tetrahedral interpolation at `(0.2, 0.1, 0.0)`. Over 3,000 random size-2 tables of entries from
   {±`f32::MAX`, ±3e38, ±1, 0}, on an 11-point grid, both interpolations: 23,958,000 outputs, 3,493
   infinite, none NaN. So a difference can be infinite, and `inf - inf` would be NaN unless equal
   values are caught first; the rule below catches them.
4. **Size and time** (release build, host). 68 samples (314,432 points): 5.9 to 6.3 ms for two
   `D3` tables; 129 samples (2,146,689): 36 to 41 ms; 38 samples (54,872): 1.0 ms. The memory is 16
   bytes a sample (three channel lists and the combined list): 5.0 MB at 68, 34.3 MB at 129.
5. **Bit identity.** The prototype's digest over the corpus pairs (T7) was the same on aarch64
   (host) and wasm32 (wasmtime): `0x313D_0707_2526_0EE3`. x86_64 is checked by CI.
6. **Every mutant M1 to M13 below ran against the prototype** and failed the tests its row names
   (design checklist line 13). The prototype passed clippy with the crate's lints and built
   `no_std`.

## The API

```rust
/// What `compare` samples and how it evaluates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompareOptions {
    /// Samples per axis, 2 to 129 (`MIN_SAMPLES`, `MAX_SAMPLES`). Default 68.
    pub samples: u16,
    /// The interpolation for both cubes' 3D tables (a `D1` ignores it). Default `Tetrahedral`.
    pub interp: Interp,
    /// The box sampled. `None` (the default): the union of the two cubes' input domains.
    pub domain: Option<Domain>,
}

/// How far two cubes differ over the sample. Every figure is at least 0.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Comparison {
    pub max: [f32; 3],          // the largest difference in each channel
    pub p99: [f32; 3],          // the p99 difference in each channel
    pub max_combined: f32,      // the largest combined difference
    pub p99_combined: f32,      // the p99 combined difference
    pub worst: [f32; 3],        // the sample of `max_combined`, the first in sample order
    pub samples: u32,           // the number of samples, `samples^3`
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CompareError {
    /// `samples` is below `min` or above `max` (both inclusive).
    Samples { samples: u16, min: u16, max: u16 },
    /// The union of the two input domains is not a valid domain (its span overflows).
    Domain(DomainError),
}

impl CompareOptions {
    pub const MIN_SAMPLES: u16 = 2;
    pub const MAX_SAMPLES: u16 = 129;
}

pub fn compare(a: &Cube, b: &Cube, opts: &CompareOptions) -> Result<Comparison, CompareError>;
```

`CompareOptions` follows `ParseOptions`: public fields, `Default`, not `#[non_exhaustive]`, so
`CompareOptions { samples: 129, ..Default::default() }` works. `Comparison` is
`#[non_exhaustive]`: only the crate builds one, and a figure can be added later. `CompareError`
implements `Display` and `core::error::Error` (with `source` for the domain case), as every error in `src/error.rs` does.

**The brief said `-> Comparison`.** `compare` returns a `Result` because `samples` is a public
field that can be out of range, and because two built cubes' domains can have a union too wide for
a `Domain`. Both are checked before anything is allocated or evaluated, in that order. This is the
same move as `Lut3d::resample` returning `TableError` where the brief said `SizeError`.

## The rule

1. **Checks.** `samples` outside 2 to 129 returns `CompareError::Samples { samples, min: 2, max:
   129 }`. Then the domain: `opts.domain` if given; otherwise the union of the two input domains,
   per channel the smaller lower bound and the larger upper bound, through `Domain::new`; an error
   there returns `CompareError::Domain` (only `SpanNotFinite` can occur, and only for built
   domains: parsed bounds are at most 1e37). The input domain is the table's for `D1` and `D3`
   and the shaper's for `Shaped`, as for `compose`.
2. **The sample.** Along each channel, `samples` values: the lower bound, the upper bound, and in
   between `lo + (hi - lo) * (k as f32 / (samples - 1) as f32)` for `k` = 1 to `samples - 2`
   (the crate's bake-node formula, `model::axis`). The points are every combination, in table
   order: red fastest, then green, then blue.
3. **The difference** at each point and channel, with `x = a.eval(p, interp)` and
   `y = b.eval(p, interp)`: 0 if `x` and `y` have the same bits; otherwise `|x - y|`, and `+inf`
   if that is NaN. The same-bits case makes a cube against itself 0 where evaluation gives `inf`
   (finding 3); the NaN case cannot occur with today's evaluation (no NaN output) and is there so
   a NaN could never hide from the maximum.
4. **Combined** at each point: the largest of the three channel differences. It stays in the
   tables' own units, needs no arithmetic and cannot overflow; `max_combined` is therefore the
   largest of `max`, and `p99_combined` is at least each channel's `p99`.
5. **Maximum:** the largest difference over all points (0 if all are 0). `worst` is the point
   where the combined difference first reaches `max_combined` in sample order; when every
   difference is 0 it is the first point, the domain's lower corner.
6. **p99:** nearest rank. Sort the `n` differences with `f32::total_cmp`; the p99 is the one at
   1-based rank `ceil(99 n / 100)`, computed in integers. `total_cmp` orders every bit pattern, so
   the value at a rank is the same whatever sort or selection finds it (`select_nth_unstable_by`
   is fine).
7. **No other arithmetic.** No new numeric rule enters DEC-006: evaluation is `Cube::eval`, the
   grid is `axis`, and the rest is one subtraction, `abs`, comparisons and integer arithmetic.
   Symmetry follows: `x - y` is exactly `-(y - x)`.

Neither cube's title, comments, dialect, encoding or video-range flags is read. `compare` does not
check that the two cubes share an encoding: the brief says "in the tables' own encoding", and
checking is the caller's (`Cube::encoding` is there to read).

## The code shape

The prototype was about 110 lines in one function and four helpers (`input_domain`, `union`,
`diff`, `p99`). Three `Vec<f32>` (one a channel) and one for the combined differences, each with
capacity `samples^3`, filled in one pass that also keeps the running maxima and `worst`; then four
`p99` selections. It must pass the crate's lints (`indexing_slicing`, `arithmetic_side_effects`):
iterate, use `saturating_mul` and `div_ceil`, and `get` or `checked_sub`, as the prototype did.

## Inputs

- **Files to read:** `src/compose.rs` (input domain by body, the function's rustdoc shape);
  `src/model/mod.rs` (`axis`); `src/model/cube.rs` (`Cube::eval`); `src/model/domain.rs`
  (`Domain::new` and its errors); `src/error.rs` (`HaldError`, `DomainError`, `Display` and the
  `std` `Error` impls); `src/parse/options.rs` (the `ParseOptions` precedent); `tests/canonical.rs`
  (the embedded corpus and its MANIFEST checks); `tests/eval_overflow.rs` (the overflow point);
  `fuzz/fuzz_targets/compose.rs` (the two decoded cubes and the `fault` hook).
- **Related code paths:** `src/lib.rs` (module list and re-exports), `ci/gates.sh` (the
  `wasm-test` release line), `ci/package-files.txt`.

## Outputs

- **Files created:**
  - `src/compare.rs`: `CompareOptions` (with `Default`, `MIN_SAMPLES`, `MAX_SAMPLES`),
    `Comparison`, `CompareError` (with `Display` and `core::error::Error`) and
    `compare`, with rustdoc that states the rule above, the default and why it is 68 (finding 1),
    the memory (16 bytes a sample, 34 MB at 129), and a doctest (a cube against itself is 0; a
    retitled cube is 0; `samples: 1` is `CompareError::Samples`).
  - `tests/compare.rs`: T1 to T7.
  - `tests/support/corpus.rs`: the embedded corpus list, the MANIFEST check and `corpus()`, moved
    out of `tests/canonical.rs` so both tests use one list (`#[path = "support/corpus.rs"]`, as
    `support/golden.rs` is shared). `tests/canonical.rs` keeps its tests and its printed lines
    and digest unchanged, and keeps `embedded_list_is_the_directory`.
- **Files modified:**
  - `src/lib.rs`: `mod compare;` and `pub use compare::{CompareError, CompareOptions, Comparison,
    compare};`.
  - `tests/canonical.rs`: uses `support/corpus.rs` (no other change).
  - `ci/package-files.txt`: `src/compare.rs` (signal `outputs-gate-side-files`).
  - `ci/gates.sh`: `--test compare` added to the `wasm-test` gate's release line.
  - `fuzz/fuzz_targets/compose.rs`: properties C1 to C5 and the `LUT_RS_FUZZ_FAULT=compare` hook
    (below); its module doc names them.
  - `docs/api-contract.md`: a section "`compare` (SPEC-038)" under "v0.2 additions": the
    signatures, the rule, the default and its reason, the error order, the `Result` deviation
    from the brief, and the measured figures (findings 1, 2 and 4).
  - `README.md`: a Features bullet ("Compare two LUTs").
  - `CHANGELOG.md`: Unreleased, Added.
- **New public items:** `compare`, `CompareOptions`, `Comparison`, `CompareError`. No new flag.
  `CompareOptions::default()` is `{ samples: 68, interp: Interp::Tetrahedral, domain: None }`.

## Acceptance Criteria

- [ ] `compare` equals an oracle written in the test from the rule above, bit for bit in every
  field, over 64 neighbouring pairs of corpus and built cubes, both interpolations, 2 and 9
  samples for all and 38 for every eighth, and an explicit domain (T1).
- [ ] A cube against itself gives all zeros and `worst` at the domain's lower corner, and
  `compare(a, b)` and `compare(b, a)` agree bit for bit (T2).
- [ ] Each figure is shown red on doctored non-identity pairs: one channel, only between nodes,
  under 1% of samples (maximum moves, p99 does not) and over 1% (p99 moves) (T3); the p99 rank is
  pinned exactly (T4).
- [ ] The checks, their order, the default options and the union domain behave as stated (T5);
  infinite evaluation gives 0 against itself and `inf` against a finite cube (T6).
- [ ] The digest over the corpus pairs is the one literal `0x313D_0707_2526_0EE3` on x86_64,
  aarch64 and wasm32 (T7, in the debug runs and the `wasm-test` release line).
- [ ] The `compose` fuzz target checks C1 to C5 on every pair it builds; a 60-second run with
  `LUT_RS_FUZZ_FAULT=compare` fails with `compare property failed:`, and a 60-second run without
  it is clean.
- [ ] No `unsafe`, no panic path, no dependency; `no_std + alloc` builds; every gate green.
- [ ] The rustdoc, `docs/api-contract.md`, the README and the CHANGELOG say the same thing about
  the sample, the domain, the combined figure, the p99 and the errors.

## Failing Tests

All in `tests/compare.rs`. "Corpus" is the 58 tables of `tests/support/corpus.rs` (the list
`tests/canonical.rs` embeds today), in corpus order. "Built" is, in this order:
- `look17`: `Lut3d::bake(17, [0,1], |[r, g, b]| [r * r * 0.8 + 0.2 * g * b, (g + r * b) * 0.5,
  b.sqrt() * 0.9 + 0.1 * r])`, as `D3`; `look33`: the same at 33;
- `look17` with every red `0.0` entry set to `-0.0`;
- `Lut3d::bake(3, [-0.5, 0, 0.25]..[1.5, 2, 1], identity)`;
- `Shaped`: the shaper `Lut1d` of 5 entries over [-0.25, 2] with entry `k` = `[x * x, x, x.sqrt()]`
  for `x = k / 4`, then `look` at 9;
- a `D1` of 4 entries over [0, 1]: `[0, 0.1, 0]`, `[0.2, 0.5, 0.4]`, `[0.7, 0.6, 0.6]`,
  `[1, 0.9, 1.1]`;
- a size-2 `D3` over [0, 1] whose entries alternate `[MAX, -MAX, MAX]` and `[-MAX, MAX, -MAX]`
  (`MAX` = `f32::MAX`).

The oracle in the test: the axis as rule 2 (written out, not `axis`), the union as rule 1, the
difference as rule 3, the combined as rule 4, `worst` as rule 5, and the p99 by sorting a copy with
`sort_by(f32::total_cmp)` and taking rank `(99 n).div_ceil(100)`.

- **T1 `compare_matches_oracle`:** for each neighbouring pair (corpus then built, 64 pairs), both
  interpolations: 2 and 9 samples, and 38 for pairs 0, 8, 16, ...; plus 9 samples over the
  explicit domain `[0.1, -0.2, 0.3]..[0.9, 1.4, 0.7]`. Every field, as bits, equals the oracle's.
  Prints `COMPARE oracle=400`.
- **T2 `compare_self_and_symmetry`:** every corpus and built cube against itself, 9 samples, both
  interpolations: `max`, `p99`, `max_combined`, `p99_combined` all 0 and `worst` the input
  domain's lower corner. For each cube `i` and `j` in `i + 1`, `i + 7`, `i + 29` (where it
  exists), both interpolations: `compare(i, j)` and `compare(j, i)` agree in every field's bits.
  Prints `COMPARE symmetric=316`.
- **T3 `compare_red_pairs`:** with `a` = `look17` and default options:
  - one channel: every green entry + 1/1024 gives red and blue `max` and `p99` 0, green `max` and
    `p99` above 0.0009, and the combined figures equal green's;
  - between nodes only: `a` against `look33` gives `max_combined` 0 at 17 samples and above 1e-4,
    with `p99_combined` above 0, at the default;
  - under 1%: entry `8 + 8 * 17 + 8 * 289` (the centre node) red + 0.5 gives red `max` above 0.4
    and every `p99` 0;
  - over 1%: red + 0.5 on every entry whose red index is 15 or 16 gives red `p99` above 0.1 and
    `p99_combined` equal to it.
- **T4 `compare_rank`:** `Lut3d::identity(5)` against the same table with red + 3 at entry 31, + 2
  at entry 62 and + 1 at entry 93, 5 samples (every sample a node), both interpolations: 125
  samples, red `max` 3, red `p99` 2 (rank 124 of 125), `p99_combined` 2, `worst` `[0.25; 3]`.
- **T5 `compare_options_and_errors`:** `samples` 0, 1, 130 and `u16::MAX` give
  `CompareError::Samples { samples, min: 2, max: 129 }`; 2 gives 8 samples and 129 gives
  2,146,689. `CompareOptions::default()` is `(68, Tetrahedral, None)`. `look` at 5 against the
  identity over `[-0.5, 0, 0.25]..[1.5, 2, 1]`, 3 samples: `worst` is `[-0.5, 2.0, 0.0]` (the
  union is sampled). Size-2 identities over `[-3e38, 0, 0]..[0, 1, 1]` and `[0, 0, 0]..[3e38, 1,
  1]` give `CompareError::Domain(DomainError::SpanNotFinite { channel: 0 })`, `samples: 1` with
  either gives `Samples` (samples are checked first), and an explicit domain `[0, 1]` gives `Ok`.
- **T6 `compare_non_finite`:** the size-2 table of `f32::MAX` over [0, 1], 11 samples,
  tetrahedral: against itself all zeros; against the table of 1.0, `max` is `[inf; 3]` and
  `worst` is `[0.2, 0.1, 0.0]`; trilinear against the table of 1.0 gives a finite
  `max_combined`.
- **T7 `compare_digest`:** FNV-1a 64 (offset `0xCBF2_9CE4_8422_2325`, prime
  `0x0000_0100_0000_01B3`) over each neighbouring corpus pair (57), trilinear then tetrahedral,
  20 samples, each `Comparison`'s fields as little-endian `u32` bits in the order `max`, `p99`,
  `max_combined`, `p99_combined`, `worst`, `samples`, equals `0x313D_0707_2526_0EE3`, one literal
  for every target; prints `COMPARE digest = 0x313D070725260EE3`.

In the prototype the file took 7 s in a debug build and 0.2 s in release.

**Nearest wrong behaviours** (design checklist lines 1 and 13). Each ran against the prototype as
a scratch edit of `src/compare.rs`, with `cargo test --release --test compare`; the build runs
each again and restores it.

| # | Edit | Fails |
|---|---|---|
| M1 | p99 at rank `floor(99 n / 100)` | T1, T4 |
| M2 | p99 taken at rank `n` (the maximum) | T1, T3, T4 |
| M3 | no same-bits case: `|x - y|` always (then NaN to `inf`) | T6 |
| M4 | combined as the sum of the three channels | T1, T5, T6 |
| M5 | default domain `a`'s input domain, not the union | T1, T2, T5 |
| M6 | the grid of `samples + 1` points with its last dropped | T1, T3, T4, T5, T6 |
| M7 | the difference signed: `x - y` | T1, T2, T3, T4, T5 |
| M8 | `samples` accepted up to 255 | T5 |
| M9 | `worst` updated on a tie (`>=`), so the last point | T1, T2, T5, T6 |
| M10 | `a` always evaluated tetrahedral | T1, T2, T6 |
| M11 | each channel's p99 set to the combined p99 | T1, T3 |
| M12 | a `Shaped` cube's input domain taken from its 3D table | T1, T2 |
| M13 | an overflowing union falls back to `a`'s domain | T5 |

**Fuzz properties** (in `fuzz/fuzz_targets/compose.rs`, on the two cubes it decodes, after its
compose checks; one more byte picks `samples` from 0, 1, 130 or 2 to 9 and one bit the
interpolation; the domain is the default):
- **C1:** a `samples` outside 2 to 129 gives exactly `CompareError::Samples`; otherwise either both
  orders give the same `CompareError::Domain` or both give `Ok`.
- **C2:** on `Ok`, `compare(a, b)` and `compare(b, a)` agree in every field's bits.
- **C3:** `compare(a, a)` and `compare(b, b)` are all zeros.
- **C4:** on `Ok`, `samples` is `samples^3`; every figure is at least 0 (or `+inf`); each `p99` is
  at most its `max` (by `total_cmp`); `max_combined` is the largest `max`; `p99_combined` is at
  least each `p99`.
- **C5:** two calls give the same bits.

A failed property panics with `compare property failed: <C-name and reason>`. The test-only hook
`LUT_RS_FUZZ_FAULT=compare` (read in the target, as its other hooks are) makes C2 compare against
`compare(b, a)` with one bit of `max[0]` flipped, so C2 must fire. Show it red with a 60-second
host run (exit 1, the message) and a 60-second run without it clean (design checklist line 7);
also a 300-second run of `compose` without it. No gate self-test case is added, as for SPEC-036
and SPEC-037.

The fuzz limits hold, by arithmetic: at most 9 samples per axis, so 729 points and 11,664 bytes of
lists per call, against `-malloc_limit_mb=2`.

Before the handoff, the design checklist in AGENTS.md §15 was walked: lines 1 and 13 (the table
above, run against the prototype); 3 (the corpus probe, finding 2); 5 (the corpus count asserted
through the shared loader); 7 (the hook); 9 (the claims appear in the rustdoc, the contract, the
README and the CHANGELOG); 11 (every rule step has a test: 1 T5, 2 T1 and T4, 3 T6, 4 T3, 5 T2 and
T4, 6 T4); 12 (every figure above is from the probe). Line 14 does not apply: there is no speed
criterion; the times in finding 4 are information.

## Non-Goals

- Perceptual or colour-space differences (they need a colour space; downstream code).
- A new numeric rule: `compare` uses `Cube::eval` and adds none to DEC-006.
- Comparing applied images or pixel buffers (callers can apply both cubes themselves).
- Checking that the two cubes share an encoding (the caller can read `Cube::encoding`).
- A Euclidean or other combined figure besides the largest channel difference.
- A new DEC: the rule is recorded here and in `docs/api-contract.md`, as for `resample` and
  `compose`; it is not a stored format.

## Notes for the Implementer

- The rule is normative. If the code, the oracle and the rule disagree, stop and report.
- The prototype is gone; the figures above are what it gave. If T1's or T2's count or T7's digest
  comes out different, stop (`[?]`): the rule must not move to fit a test.
- Moving the corpus loader into `tests/support/corpus.rs` must leave `tests/canonical.rs`'s three
  printed lines and its digest unchanged; run it before and after the move.
- `Domain` is `Copy`; `select_nth_unstable_by(idx, f32::total_cmp)` returns the value at the rank.
- Keep `compare` free of any arithmetic besides rule 7's.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Little. The design prototyped `compare` and ran all thirteen mutants against it (checklist
   line 13), so every printed count, the digest and every mutant row matched at build and verify
   on the first try. One wording slip: the spec said `CompareError` implements `std::error::Error`
   under `std`, copied from memory rather than from `src/error.rs`, where every error implements
   `core::error::Error` unconditionally. The code followed the crate; the spec was fixed at ship.

2. **Does any template, constraint, or decision need updating?**
   — Not changed now; recorded in `guidance/signals.yaml`:
   - `spec-error-trait-pattern` (lesson, N=1, new): a spec that adds an error type should name
     the crate's actual pattern (`Display` and `core::error::Error`, no feature gate).
   - `outputs-gate-side-files`: applied, not a new case. This spec listed
     `ci/package-files.txt` and the `wasm-test` line in its Outputs, and the build needed no
     deviation for either.

   No new DEC.

3. **Is there a follow-up spec I should write now before I forget?**
   — Two small fuzz tidies, for a later patch rather than a spec: in
   `fuzz/fuzz_targets/compose.rs`, C3 is skipped when the union of the two domains is a `Domain`
   error, though it could run on each cube alone; and one `figures.clone()` there is unneeded.

4. **Where was the worst defect caught?**
   — none
   *(The build reported no surprise and verify found no defect; one of verify's own mutants, the
   dropped NaN-to-infinity step, survives because evaluation never returns NaN today, and is
   accepted as residue. The spec's error-trait wording was a doc slip, fixed at ship.)*

5. **What can a user do now that they couldn't before?**
   — A pipeline that resamples, combines or re-exports a LUT can now check, in one call, how far
   the result drifted from the original, and get the same answer on every platform.
     Technical: `compare(a, b, &CompareOptions) -> Result<Comparison, CompareError>` evaluates
     both cubes over a `samples`³ grid (2 to 129, default 68) of the per-channel union of their
     input domains, and reports max and p99 per channel and combined, the first worst point and
     the sample count. p99 is nearest rank under `total_cmp`; NaN counts as infinity. 68 avoids
     node coincidences (a 17- and a 33-point bake of one look show 0 over 17, 33, 65 or 129
     samples, 0.0445 over 68). 68 samples take about 6 ms on an Apple M4 Pro; memory is 16 bytes
     a sample. Digest `0x313D070725260EE3` pinned on x86_64, aarch64 and wasm32; fuzz C1 to C5
     in `compose`.
