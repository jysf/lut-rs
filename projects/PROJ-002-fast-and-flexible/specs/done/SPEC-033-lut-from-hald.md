---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-033
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, punch-list]  # every verify outcome, oldest first, appended by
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
  related_specs: [SPEC-031, SPEC-032]  # [SPEC-NNN]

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
value_link: "Delivers STAGE-006's Hald input: a 3D table from Hald CLUT pixels the caller decoded, checked against ffmpeg's `haldclut`."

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
      handoff: HANDOFF-096
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 17604367
      estimated_usd: 3.14
      duration_minutes: 67
      recorded_at: 2026-12-23
      notes: "Re-summed by the orchestrator from the builder transcript (claude-sonnet-5-5, 89 messages: 178 input, 255,512 cache-write, 17,271,014 cache-read, 77,663 output); 67 min from the harness. Every stated figure held on this host; no STOP. Gates 12 of 12, gates-selftest 86 passed (0 failed, 0 skipped), oracle 132 of 132."
    - cycle: verify
      handoff: HANDOFF-097
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 22338439
      estimated_usd: 6.91
      duration_minutes: 75
      recorded_at: 2026-12-23
      notes: "Cost re-summed by the orchestrator from the verifier transcript (claude-opus-5-5, 114 messages: 228 input, 256,994 cache-write, 22,020,109 cache-read, 61,108 output); 75 min from the harness. Verify at 6b3e752: PUNCH LIST of 3. The library, tests, fuzz target and docs hold; the ffmpeg oracle fails in both oracle jobs on x86_64 (number_1e37 level 8, floor_low, 130 of 132) and hald_ffmpeg_interp cannot go red in container mode. tokens_total left null for the orchestrator to re-sum from the transcript; duration from the session clock (about 75 min, 46 of them the gates self-test)."
    - cycle: build
      handoff: HANDOFF-098
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 7908226
      estimated_usd: 1.41
      duration_minutes: 57
      recorded_at: 2026-12-24
      notes: "Cost re-summed by the orchestrator from the rework transcript (claude-sonnet-5-5, 63 messages: 130 input, 156,495 cache-write, 7,727,083 cache-read, 24,518 output); 57 min from the harness. Fixes done and pushed at e812e87; native and three CI jobs pass the Hald check; the ubuntu-24.04-arm job fails in Install Rust (runner rustup clippy conflict), so the per-platform FINDINGS figures and the arm figure wait for the orchestrator. tokens_total left for the orchestrator to sum from the transcript."
    - cycle: verify
      handoff: HANDOFF-099
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 10333186
      estimated_usd: 3.77
      duration_minutes: 22
      recorded_at: 2026-12-24
      notes: "Cost re-summed by the orchestrator from the verifier transcript (claude-opus-5-5, 69 messages: 138 input, 196,192 cache-write, 10,098,263 cache-read, 38,593 output); 22 min from the harness. Verify round 2 at 6869e1a: PUNCH LIST of 1 (FINDINGS text on platform variation). All three round-1 items closed; oracle native 120 of 120, self-test 21 of 21, gates 12 of 12. Tokens measured mid-session from the verifier transcript (61 messages: 122 input, 184,670 cache-write, 8,588,437 cache-read, 27,364 output), before the final handback edits; the orchestrator may re-sum. USD at the component rates implied by HANDOFF-097's figures."
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-23
      notes: "orchestrator design session, main-loop, not separately metered (the haldclutsrc rgb48le probe, the 11-look ffmpeg sweep on aarch64, the 1/65536 and interpolation probes, the design and HANDOFF-096/097), plus the round-2 design (number_1e37 dropped by user decision, HANDOFF-098)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-24
      notes: "orchestrator ship session, main-loop, not separately metered: the oracle.yml rustup fix (0e617dd), HANDOFF-099, the verify-round-2 punch-list fix in FINDINGS (user decision: fix at ship, no third round), the spec's --in flag text, reflection, signals, archive."
  totals:
    tokens_total: 58184218
    estimated_usd: 15.23
    session_count: 6
shipped_at: 2026-12-24
---

# SPEC-033: `lut_from_hald`

## Context

STAGE-006 (PROJ-002), third of three backlog specs; independent of SPEC-031 and SPEC-032.
Some looks arrive as Hald CLUT images. The crate has no image dependency and keeps none, so the
caller decodes and passes pixels. The brief's API is `pub fn lut_from_hald(level: u16, rgb:
&[[f32; 3]]) -> Result<Lut3d, HaldError>;`. The layout is a fact from provenance P-07 (verified):
level `L` gives a cube of size `N = L^2` from `L^6` pixels in an `L^3` by `L^3` image, red
fastest, so levels 2 to 16 fit the 3D size limit. The independent check is ffmpeg's `haldclut`
filter (run, never read), and ffmpeg's `haldclutsrc` makes the identity image the harness starts
from.

## Goal

`lut_from_hald` exists with `HaldError` typed (level out of range, wrong pixel count, non-finite
value), the pixels become the table bit for bit, a table written out as a Hald image and read back
is exact, whole-image agreement with ffmpeg's `haldclut` (interpolation chosen explicitly) holds
within DEC-009's ffmpeg bound on images the oracle harness makes, each check is shown red against
a deliberate layout fault on a non-identity look, and a `lut_from_hald` fuzz target runs clean in
CI.

## What the design probe found

Probes ran on 2026-12-23 on this host (aarch64 macOS, ffmpeg 9.0.2 from `oracle/native.sh`, the
pinned build) with scratch code that builds a `Lut3d` from Hald pixels by the rule below
(`Lut3d::from_table` over the pixels divided by 65535).

1. **`haldclutsrc` must be made in 16 bits.** Its default output is `rgb24`; converted to `rgb48le`
   afterwards it is off by up to 548 codes from `k * 65535 / (N - 1)`. With `format=rgb48le` inside
   the graph (`haldclutsrc=level=L,format=rgb48le`) it is exact at levels 2, 4 and 16 (where `N - 1`
   divides 65535) and within 1 code at levels 3, 6 and 8 (worst 0.875, 0.857 and 1.0 codes), never
   above. The layout is red fastest, then green, then blue, read row-major, as P-07 says.
2. **ffmpeg's `haldclut` agrees with lut-rs on the same pixels.** Eleven unit-domain 3D looks (the
   list below), made into Hald images by ffmpeg (`haldclutsrc`, then `lut3d` with the look,
   tetrahedral, all in `rgb48le`) at levels 2, 3, 4, 6, 8 and 16, then applied to the seed-20 256
   by 256 image of `oracle/per_image.sh` by `haldclut` and by lut-rs (`apply_u16`, and `apply_f32`
   on `v / 65535`), both interpolations: 132 of 132 comparisons within 1 code, and `x - b` (the
   round-down floor of DEC-009's ffmpeg row) in [-0.015084, 1.020335] (worst low
   `out_of_range` at level 2, worst high `out_of_range` at level 16, both tetrahedral), inside
   `oracle/per_image.sh`'s bound [-0.05, 1.05]. The 132 comparisons took 8 seconds natively.
   **Round 2 (verify punch list item 1):** the probe ran on aarch64 only. On x86_64 (CI's
   `ubuntu-24.04` native and container oracle jobs, ffmpeg 9.0.2) ffmpeg makes different Hald images,
   and `tier1/number_1e37.cube` at level 8 gives `x - b` down to -0.173768 (tetrahedral) and
   -0.160677 (trilinear), outside the floor, while the code check passes. lut-rs only copies the
   image ffmpeg made. Decision (2026-12-24): `number_1e37` is dropped from the Hald look list rather
   than the floor widened for every look; a 16-bit Hald image clips it to [0, 1] anyway, so
   `out_of_range` already covers a clipped look. The list is 10 looks, 120 comparisons.
3. **The two comparisons are both needed, and the layout faults are large.** Reading the pixels
   blue fastest or reading the image transposed moves up to 65,535 codes at every level. Dividing
   by 65536 instead of 65535 stays within 1 code (the code check passes) but gives `x - b` down to
   -1.008 (the floor check fails). Applying lut-rs trilinear against ffmpeg tetrahedral moves 6,692
   codes on `iridas_acescg_to_srgb_17` at level 2 and 1,918 at level 8, but stays within 1 code on
   `gamma2_17` and `invert_17`, whose channels are independent (trilinear and tetrahedral agree
   there). So the interpolation and layout red cases use `iridas_acescg_to_srgb_17`.
4. **What a 16-bit Hald image cannot check.** `tier1/domain_and_range.cube` is refused by ffmpeg's
   `lut3d` (not unit domain) and is left out. An `rgb48le` image holds only [0, 1], so ffmpeg clips
   `out_of_range` and `number_1e37` when it makes their Hald images: the oracle checks [0, 1] only.
   (`number_1e37` is not in the look list from round 2: see probe 2.)
   `lut_from_hald` keeps any finite value (a float Hald image can hold more); T1 and T5 check that.
5. **An identity table cannot catch every layout fault.** Swapping the red and blue axes and also
   the red and blue output channels maps the identity to itself (signal
   `identity-table-misses-layout-mutant`), so the identity check below is extra, and the layout
   red cases run on a non-identity look.
6. **Fuzz memory.** The gate's `-malloc_limit_mb=2` allows an exact pixel count only up to level 7
   (117,649 pixels, 1.41 MB per buffer); level 8 needs 3.1 MB. Levels 8 to 16 therefore appear in
   the fuzz target with wrong counts only, and an implementation that allocates the table before
   the count check crashes the target there: the memory limit also checks the order.
7. **Time.** `fuzz-derived` took 21.5 of its 60 minutes with `resample` and `compose`; a third
   target adds about 10.5. The Hald oracle is a few seconds natively, so the oracle jobs (about
   18.5 of 30 minutes since SPEC-032) gain little.

## Inputs

- **Files to read:** `src/model/lut3d.rs` (`from_table`, the table order), `src/error.rs`
  (`TableError` and `SizeError` as patterns), `src/compose.rs` and `src/lib.rs` (a new file and its
  re-exports); `tests/resample.rs` (`XorShift`, FNV); `fuzz/fuzz_targets/compose.rs` (decoding, the
  fault hook); `oracle/per_image.sh`, `examples/oracle_image.rs`, `oracle/oracle.py` (`gen-image`,
  `ffmpeg-apply`, `compare`, `compare-floor`), `oracle/compose.sh` (counts and self-test hooks);
  `.github/workflows/ci.yml` (`fuzz-derived`), `oracle.yml`, `fuzz-long.yml`; `ci/gates.sh`
  (`gate_wasm_test`, comments that list targets); `ci/package-files.txt`.
- **Decisions:** DEC-006 (numeric contract), DEC-009 (oracles, the ffmpeg row's bounds), DEC-010
  (fuzz), DEC-014 (fuzz crate, the malloc limit).
- **Provenance:** P-07 (the layout, facts only), in `docs/provenance.md`.
- **External tools:** ffmpeg's `haldclutsrc`, `lut3d` and `haldclut` through `oracle/run.sh`
  (native or container), run, never read.

## Outputs

- **New function** in a new file `src/hald.rs`, re-exported at the crate root (`pub use
  hald::lut_from_hald;`, and `HaldError` added to the `error` re-export):
  ```rust
  pub fn lut_from_hald(level: u16, rgb: &[[f32; 3]]) -> Result<Lut3d, HaldError>;
  ```
  The rule, which also goes into DEC-006 as a dated bullet (wording below) and into the rustdoc:
  1. `level` outside 2 to 16 returns `HaldError::Level { level, min: 2, max: 16 }`, whatever the
     pixels are.
  2. `rgb.len()` other than `level^6` returns `HaldError::Length { expected: level^6, found:
     rgb.len() }`. Both checks run before anything is allocated.
  3. The first non-finite value in pixel order, then channel order, returns `HaldError::NonFinite
     { index, channel }`, `index` counting pixels (not floats).
  4. Otherwise the result is a `Lut3d` of size `N = level^2` over `Domain::UNIT` whose entry
     `r + N*g + N*N*b` is pixel `r + N*g + N*N*b`, bit for bit: no scaling, clamping or rounding,
     so `-0.0` and values outside [0, 1] are kept. In the `L^3` by `L^3` image read row-major, node
     `(r, g, b)` is at column `x = r + N*(g % L)` and row `y = g / L + L*b`.
  The rustdoc states what the caller passes: the image's pixels row-major, decoded to `f32` (an
  8-bit image as `v / 255`, a 16-bit one as `v / 65535`), and that an 8-bit image holds only 256
  levels per channel. No panic path: a `from_table` error after the checks is mapped, not
  unwrapped.
- **New error** in `src/error.rs`, `#[derive(Debug, Clone, PartialEq, Eq)]`, `#[non_exhaustive]`,
  with `core::error::Error` (no source) and `Display`:
  ```rust
  pub enum HaldError {
      Level { level: u16, min: u16, max: u16 },      // "Hald level {level} is outside the supported range {min} to {max}"
      Length { expected: usize, found: usize },     // "Hald image has {found} pixels but {expected} are required"
      NonFinite { index: usize, channel: u8 },      // "Hald pixel {index} has a non-finite value in channel {channel}"
  }
  ```
  Each variant and field has a doc comment, as `TableError`'s do.
- **DEC-006 bullet** (after the Compose bullet, dated 2026-12-23, SPEC-033): "**Hald.**
  `lut_from_hald(level, rgb)` checks the level (2 to 16), then the pixel count (`level^6`), both
  before allocating, then the first non-finite value in pixel order. The result is a size `level^2`
  table over the unit domain whose entry `r + N g + N^2 b` is pixel `r + N g + N^2 b` of the image
  read row-major (P-07: red fastest), bit for bit, with no scaling, clamping or rounding. Agreement
  with ffmpeg's `haldclut` is checked on 16-bit images within one code and DEC-009's round-down
  floor, at levels 2, 3, 4, 6, 8 and 16 (SPEC-033)."
- **Fuzz target** `fuzz/fuzz_targets/lut_from_hald.rs` and its `[[bin]]` in `fuzz/Cargo.toml`.
- **CI:** `fuzz-derived`'s fuzz step runs `FUZZ_TARGETS: resample compose lut_from_hald`; its name
  stays. `fuzz-long.yml`: `lut_from_hald` added to all five `matrix.target` lists and to the
  summary step's `FUZZ_TARGETS`. The comments in `ci/gates.sh` and `ci.yml` that list the derived
  targets name all three. `gate_wasm_test`'s release line gains `--test hald`.
  `ci/package-files.txt` gains `src/hald.rs`.
- **Oracle:** `oracle/hald.sh [--selftest]`, a look list `oracle/hald_looks.tsv`,
  `examples/oracle_hald.rs`, and two `oracle/oracle.py` subcommands.
  - `hald_looks.tsv`: one tier-relative look per row, `#` comment lines allowed; the 10 rows, in
    this order: `tier1/gamma2_17.cube`, `tier1/invert_17.cube`, `tier1/saturation_half_17.cube`,
    `tier1/swap_rb_17.cube`, `tier1/identity_33.cube`, `tier1/out_of_range.cube`,
    `tier2/iridas_acescg_to_srgb_17.cube`,
    `tier2/iridas_srgb_to_g22_17.cube`, `tier2/resolve_3d_acescg_to_srgb_17.cube`,
    `tier3/green_to_white.cube`. The header comment says why `domain_and_range` is left out and that
    `out_of_range` is clipped to [0, 1] in its Hald image (probe 4), and why `number_1e37` is left
    out (round 2: on x86_64 ffmpeg's Hald image of it fails the floor at level 8, probe 2).
  - `oracle.py hald-make --level L [--lut F] --out H`: runs `haldclutsrc=level=L,format=rgb48le`,
    then, with `--lut`, `lut3d=file=F:interp=tetrahedral`, then `format=rgb48le`, one frame of
    `rgb48le`, and checks the output is `6 * L^6` bytes; without `--lut` it is the identity. The
    graph it ran is printed as `ffmpeg-graph=...`; a path needing escaping is refused, as in
    `ffmpeg-apply`.
  - `oracle.py hald-apply --level L --hald H --in X --size 256x256 --interp I --out Y`: the image
    and the Hald image as two `rgb48le` inputs, `[0:v]format=rgb48le[a];[1:v]format=rgb48le[b];
    [a][b]haldclut=interp=I,format=rgb48le`, one frame, output size checked, graph printed.
  - The example: `oracle_hald apply <level> <hald.rgb48le> <in.rgb48le> <out.u16> <out.f32>
    <trilinear|tetrahedral>` decodes the Hald image as `v / 65535`, calls `lut_from_hald`, and
    writes `apply_u16` and `apply_f32` (on `v / 65535`) as `oracle_image` does; `oracle_hald
    identity <level> <hald.rgb48le>` calls `lut_from_hald` on the decoded identity image and checks
    every node: `|round(entry * 65535) - k * 65535 / (N - 1)| <= 1` per channel (in `f64`),
    printing `IDENTITY level=<L> worst_codes=<x>` and exiting 1 with `reason=identity` above 1
    code. A `HaldError` exits 2 with `reason=hald`. `LUT_RS_ORACLE_FAULT`, read in the example:
    `hald-swap` (apply mode: pixels re-ordered blue fastest before the call), `hald-transpose`
    (apply mode: the image read transposed), `hald-scale` (apply mode: decoded as `v / 65536`),
    `hald-trilinear` (apply mode: trilinear whatever is asked), `hald-codes-up` (apply mode, round
    2: 2 codes added to every `apply_u16` output, saturating; `apply_f32` untouched, so only the
    code check sees it), `hald-bump=<codes>` (apply mode:
    `codes / 65535` added to every `apply_f32` output), `identity-swap` (identity mode: pixels
    re-ordered blue fastest); an unknown value exits 2 with `reason=harness`.
  - The script: `EXPECTED_LOOKS=10` (`reason=look_count got <n> wanted <m>`), a check that no row
    repeats (`reason=look_repeat`, naming the row), `LEVELS` default `2 3 4 6 8 16`,
    `EXPECTED_LEVELS=6`. The image is `oracle.py gen-image --seed 20` at 256 by 256, as in
    `per_image.sh`. For each level: the identity check (`hald-make` without `--lut`, the example's
    identity mode). For each look and level: `hald-make`, then for each of tetrahedral and
    trilinear `hald-apply` and the example's apply mode, then `oracle.py compare --kind u16
    --max-codes 1` and `oracle.py compare-floor --scale 65535 --low -0.05 --high 1.05`, with
    per_image.sh's arguments. No skip file: a 16-bit Hald table holds [0, 1], so no output reaches
    the overflow skip of per_image.sh. After the loops, in this order: `reason=comparison_count`
    unless comparisons equal selected looks x `EXPECTED_LEVELS` x 2; `reason=identity_count`
    unless identity checks equal `EXPECTED_LEVELS`; `reason=level_count got <n> wanted 6` unless
    the distinct levels run are `EXPECTED_LEVELS`. The last line is `HALD looks=<n> levels=<n>
    comparisons=<n> pass=<n> identity=<n> identity_worst=<codes> worst_low=<x-b> worst_high=<x-b>
    worst_look=<name> worst_level=<L> worst_interp=<name>`. Exit 0 only if every check passed, 1 on
    a failed comparison or count, 2 on a usage or tool error. A failed comparison reports the
    compare tool's reason (`max_codes`, `floor_low`, `floor_high`).
  - For its self-test only: `HALD_LOOKS` (another look list), `HALD_LEVELS` (spaces or commas),
    `HALD_ONLY` (check only these row numbers, 1-based, after the look count and repeat checks on
    the whole list), `HALD_FFMPEG_FAULT=trilinear` (`hald-apply` runs trilinear when tetrahedral is
    asked: the fault on ffmpeg's side, signal `red-case-both-sides`). Round 2 (punch list item 2):
    the hook is read in `hald.sh`, which passes `--interp trilinear` to `hald-apply`, as
    `per_image.sh` does with `PERIMAGE_FFMPEG_INTERP`; `oracle.py` does not read it, so the case goes
    red in the container job too.
  Both jobs in `oracle.yml` run `./oracle/hald.sh` and `./oracle/hald.sh --selftest` after the
  compose steps, and `oracle.yml`'s `paths` list gains the new files.
- **Tests:** `tests/hald.rs` (below).
- **Docs:** `docs/api-contract.md` (a Hald section: signature, the layout with both index forms,
  the rule, the errors and their messages, what the caller decodes, the 8-bit note, "agreement with
  `haldclut` checked on 16-bit images, [0, 1] only"); `oracle/FINDINGS.md` (a Hald section: what
  `haldclutsrc` makes and why the graph sets `rgb48le`, the 10 looks and why `number_1e37` is out, the per-platform worst quoted
  as the maximum over every run, which faults each comparison catches); `docs/fuzzing.md` (target
  row, the second job's list); `CHANGELOG.md` (Unreleased, Added); the brief's `lut_from_hald` line
  in `docs/brief/lut-rs-technical-brief.md` gets "(SPEC-033)".

## Acceptance Criteria

- [ ] **Pixels become entries, red fastest:** at levels 2 to 7 the result has size `level^2`, the
  unit domain, and every entry equals its pixel bit for bit, including `-0.0` and values outside
  [0, 1]; the 2D position formula picks the same pixel for every node; level 16 is accepted with
  16,777,216 pixels (native only). *(T1, T1b)*
- [ ] **Level errors, checked first:** levels 0, 1, 17, 255, 256 and 65535 return `HaldError::Level
  { level, min: 2, max: 16 }` whatever the count or values, including counts that would match
  `level^6` and pixels holding NaN. *(T2)*
- [ ] **Count errors, before non-finite:** wrong counts at levels 2 to 5 and 16 return
  `HaldError::Length { expected: level^6, found }`, also when the pixels hold NaN. *(T3)*
- [ ] **Non-finite, the first in pixel then channel order**, with `index` in pixels. *(T4)*
- [ ] **Round trip:** a table written as a Hald image by the 2D formula and read back is identical,
  for random tables at levels 2 to 6 and for the identity. *(T5)*
- [ ] **Cross-platform:** a digest of T6's results is pinned and passes on x86_64 and aarch64
  (`test` jobs) and wasm32 (`wasm-test`, debug and release). *(T6)*
- [ ] **Messages:** the three `Display` strings above, pinned in T2, T3 and T4.
- [ ] **ffmpeg agreement:** `oracle/hald.sh` passes in both oracle jobs with `looks=10 levels=6
  comparisons=120 pass=120 identity=6` (round 2), and `--selftest` shows each red case with its reason next to
  its control (below).
- [ ] **Fuzz:** `lut_from_hald` runs clean for 10 minutes in `fuzz-derived`, and `fuzz-long.yml`
  lists it in all five chunks and the summary.
- [ ] **Docs and DEC:** the DEC-006 bullet, api-contract section, FINDINGS, fuzzing.md, CHANGELOG
  and the brief line are written; `just decisions-index --check` passes.
- [ ] **Safety held:** no new `unsafe`, panic path or dependency; `just gates` passes.

## Failing Tests

**`tests/hald.rs`** (new; integration test, `std` allowed). Every test reads no file, so all run
under wasm32 except T1b, which is `#[cfg(not(target_arch = "wasm32"))]` (16.7 million pixels).
Copy `XorShift` and FNV-1a 64 from `tests/resample.rs`. `N = L * L` and `W = L * L * L` below.

- `"hald_entries_are_pixels_red_fastest"` (T1): for `L` in 2 to 7, pixel `i` is
  `[i as f32 / 4.0, -(i as f32) * 3.0, if i == 0 { -0.0 } else { 1.0e30 / i as f32 }]`. Asserts
  `size() == N`, `domain() == Domain::UNIT`, and for every node `(r, g, b)`, with `i = r + N*g +
  N*N*b`: `table()[i]`'s bits equal pixel `i`'s, and pixel `(g / L + L*b) * W + r + N*(g % L)` is
  pixel `i` (the 2D formula of P-07, written out in the test). Nearest wrong, each shown red by the
  builder: blue fastest; the image read transposed (`x*W + y`); a clamp to [0, 1]; a scale (any
  factor other than 1); `-0.0` written as `0.0` (bits compared); a domain other than unit; size `W`
  or `L`.
- `"hald_level_16_accepted"` (T1b, native only): 16,777,216 pixels, pixel `i` = `[i as f32 /
  16_777_216.0, 0.0, 1.0]`; `Ok`, size 256, and entries 0, 1, 255, 256, 65,536 and 16,777,215 equal
  their pixels.
- `"hald_level_out_of_range"` (T2): `(level, count)` = (0, 0), (1, 1), (1, 0), (17, 0), (17, 64),
  (255, 0), (256, 0), (65535, 0), and (0, 64) and (1, 64) with every value NaN: each returns
  `HaldError::Level { level, min: 2, max: 16 }`. `(17, 0)`'s `to_string()` is "Hald level 17 is
  outside the supported range 2 to 16". Nearest wrong: the count checked first ((0, 0) and (1, 1)
  match `level^6`, so a count-first check gives `Ok` or `Size`); a non-finite scan first ((0, 64),
  (1, 64)); limits 1 to 16 or 2 to 17.
- `"hald_pixel_count"` (T3): for `L` in 2 to 5 and counts 0, `L^6 - 1`, `L^6 + 1`, `(L - 1)^6`,
  `(L + 1)^6`: `HaldError::Length { expected: L^6, found: count }`; level 16 with 0 and with 4,096
  pixels: `Length { expected: 16_777_216, .. }`; level 2 with 63 NaN pixels: `Length { expected:
  64, found: 63 }`, whose `to_string()` is "Hald image has 63 pixels but 64 are required". Nearest
  wrong: the non-finite scan before the count; `expected` as floats (`3 * L^6`); `L^3` or `L^4`.
- `"hald_non_finite_reports_first"` (T4): level 3 (729 pixels, all 0.5 except): (a) pixel 0 channel 0
  NaN → `{ index: 0, channel: 0 }`; (b) pixel 728 channel 2 `+inf` → `{ 728, 2 }`; (c) pixel 500 =
  `[1.0, -inf, NaN]` and pixel 700 channel 0 NaN → `{ 500, 1 }`, whose `to_string()` is "Hald pixel
  500 has a non-finite value in channel 1"; (d) pixel 499 channel 2 NaN and pixel 500 channel 0 NaN
  → `{ 499, 2 }`. Nearest wrong: channels scanned before pixels (d gives `{ 500, 0 }`); the last
  instead of the first (c gives 700); `index` in floats (1,501 for c).
- `"hald_round_trip_through_image"` (T5): for `L` in 2 to 6, a size-`N` unit-domain `Lut3d` with
  values from `XorShift(0x5EED_C033)` in [-0.25, 1.25] (`unit() * 1.5 - 0.25`) and entry 0 channel
  1 set to `-0.0`, written into a `W` by `W` image by the 2D formula (a helper that fills
  `image[y][x]`, then flattens row by row), then read with `lut_from_hald(L, ..)`: size, domain and
  every entry's bits equal the original's. The same for `Lut3d::identity(N)`. Nearest wrong: any
  of T1's layout faults.
- `"hald_digest"` (T6): FNV-1a 64 over the little-endian bits of every entry of `lut_from_hald(L,
  p)` for `L` in 2, 3 and 5, `p` from `XorShift(0x5EED_D033)` in [-0.25, 1.25], three `unit()` calls
  per pixel in r, g, b order, levels in that order with one generator. The pinned constant is
  computed once on the build host and must pass unchanged in CI on x86_64, aarch64 and wasm32.

**`oracle/hald.sh --selftest`** cases, each asserting exit code and `reason`, each next to its
control (checklist 4); every fault case runs all six levels on one row:
- `hald_control`: rows 1 and 7 (`HALD_ONLY=1,7`; row 7 is `iridas_acescg_to_srgb_17` from round 2), exit 0, `reason=ok`; the summary line agrees with
  the per-comparison lines (as `compose_control`).
- `hald_swap`, `hald_transpose`, `hald_interp`: `hald-swap`, `hald-transpose`, `hald-trilinear` on
  row 7 (`iridas_acescg_to_srgb_17`), each exit 1, `reason=max_codes`; control: row 7, exit 0.
- `hald_scale`: `hald-scale` on row 7, exit 1, `reason=floor_low` (the code check passes, probe 3);
  control: row 7.
- `hald_codes_up` (round 2, punch list item 3): `hald-codes-up` on row 1, exit 1,
  `reason=max_codes`, with every floor check passing (the case asserts both); control: row 1, exit
  0. A driver that ignores the code check's exit status passes every other case; this one catches
  it.
- `hald_ffmpeg_interp`: `HALD_FFMPEG_FAULT=trilinear` on row 7, exit 1, `reason=max_codes`, in
  both oracle jobs; control: row 7.
- `hald_bump_over` and `hald_bump_under`: row 1 (`gamma2_17`, worst `x - b` 1.0085) with
  `hald-bump=0.06` (exit 1, `reason=floor_high`) and `hald-bump=0.03` (exit 0).
- `hald_identity_swap`: `identity-swap`, exit 1, `reason=identity`; control: no fault, exit 0.
- `hald_look_count`: a copy of the list without its last row, exit 1, `reason=look_count`, `got 9
  wanted 10`; `hald_look_repeat`: row 10 replaced by row 1, exit 1, `reason=look_repeat`; control:
  the real list.
- `hald_level_count` and `hald_level_repeat`: `HALD_LEVELS=2,3,4,6,8` on row 1 gives
  `reason=comparison_count` (got 10 wanted 12); `HALD_LEVELS=2,3,4,6,8,8` gives
  `reason=level_count` (got 5 wanted 6); `HALD_LEVELS=2,3,4,6,8,16` exit 0.
- `hald_unknown_fault` and its control: `LUT_RS_ORACLE_FAULT=bogus` exits 2, `reason=harness`.
These run where ffmpeg runs: natively in the `native` oracle job and in the container job; not in
`cargo test`, not on wasm32 (checklist 6).

**`fuzz/fuzz_targets/lut_from_hald.rs`**: a level from one byte (0 to 17, 255, 256 or 65535); a
count mode from one byte: exact `L^6` (used only when `2 <= L <= 7`, otherwise read as the next
mode), `L^6 - 1` and `L^6 + 1` (likewise only for `2 <= L <= 7`), 0, or a count of 0 to 4,096 from two
bytes; pixel values from the remaining bytes as little-endian `f32` words, cycled to fill the count
(0.0 if there are none); one flag bit replaces every non-finite value by 0.5, so `Ok` is reached
often. Asserts: no panic; two calls give the same bits or the same error; a level outside 2 to 16
gives exactly `Level { level, min: 2, max: 16 }`; otherwise a count other than `L^6` gives exactly
`Length { expected: L^6, found: count }`; otherwise the first non-finite value by the target's own
scan gives exactly `NonFinite { index, channel }`; otherwise `Ok` with size `L^2`, the unit domain
and every entry's bits equal to its pixel's. It keeps the `LUT_RS_FUZZ_FAULT` hook (copy `fault()`).
With `-malloc_limit_mb=2`, an implementation that allocates before the count check crashes on
levels 8 to 16 (probe 6).

Checklist walk (AGENTS.md §15): 1 nearest wrong behaviours are named per test above; 2 no token
rule; 3 ffmpeg and the corpus were probed (findings 1 to 4); 4 the oracle's red cases are listed
with reasons and controls, the layout ones on a non-identity look and one on ffmpeg's side; 5 the
look list is pinned by `EXPECTED_LOOKS=10` and the repeat check, the levels by `EXPECTED_LEVELS=6`
and a distinct count, the comparisons by their count; 6 the oracle cases need ffmpeg (native or
container), T1b needs native memory; 7 the test-only hooks are `LUT_RS_ORACLE_FAULT` (the example,
exit 2 on an unknown value), `HALD_LOOKS`, `HALD_LEVELS`, `HALD_ONLY` and `HALD_FFMPEG_FAULT`; 8
re-read: each Output has a test or a check above; 9 no claim changes: `HaldError` is the brief's
name (`grep -rn HaldError` finds the technical brief's line 259 and STAGE-006's scope and backlog, all consistent); 10
`hald_interp` and the layout cases use row 7 (row 8 before round 2), where trilinear and tetrahedral differ, not rows 1 or
2 (probe 3); 11 "every look" claims cover the 10 listed looks at the six levels only, and the
ffmpeg figures are claimed for the seed-20 image, not as bounds beyond it.

## Non-Goals

- Decoding or encoding Hald images in the crate.
- Writing a `Lut3d` out as a Hald image as public API (a test helper writes pixels).
- Hald levels whose size exceeds the 3D size limit (above 16).
- A domain argument or any domain other than unit (a Hald image has none).
- Checking float Hald images against ffmpeg (the oracle uses 16-bit images, probe 4).

## Notes for the Implementer

- Order of work: T1 to T6 and the oracle's self-test cases first, red (the tests do not compile;
  the self-test runs against a stub script); then the function; then the fuzz target and CI; then
  the oracle; docs last.
- The function is a few checks on top of `Lut3d::from_table`: resist any per-level special case.
- Allocate only after the level and count checks (probe 6); copy the slice into the box after them.
- `haldclutsrc` must be followed by `format=rgb48le` inside the graph (probe 1).
- The `fuzz-derived` job's name says "10 minutes each" and stays; only its target list changes.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Run the design probe's ffmpeg sweep on every platform the oracle jobs use, not one host. The
   probe ran on aarch64 only. On x86_64, ffmpeg 9.0.2 makes a different Hald image of the clipped
   `number_1e37` look, which failed the floor at level 8 in CI, and that cost a second build and
   verify round. At ship I made the same mistake in prose: I wrote that the comparison did not
   vary by platform from the summary line alone. The per-comparison figures differ between macOS
   and Linux on 74 of 120 lines (verify round 2). The library itself never changed after the
   first build.

2. **Does any template, constraint, or decision need updating?**
   — Not changed now; recorded in `guidance/signals.yaml`:
   - `oracle-worst-varies-by-runner` is now N=2, for the ffmpeg differences between platforms.
   - `prose-figure-not-from-pin` is now N=2, for the "does not vary" sentence and the "125 of
     132" figure.
   - `hald-oracle-coverage` (process-debt): the look list is pinned by row count, not content,
     so `number_1e37` swapped in for row 10 passes on aarch64. Levels are pinned by count. A
     fault hook read in `oracle.py` again is caught only by the CI container job. `src/hald.rs`
     has an unreachable `_ =>` arm.
   - `runner-stable-half-updated` (process-debt): ci.yml's 20 install lines lack the uninstall
     step that oracle.yml now has.

   The user still has to add `gate fuzz (derived tables, ...)` to the main ruleset's required
   checks.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-033 is the last spec in STAGE-006, so the stage can close next. The
   oracle work left open (`compose-oracle-coverage`, `hald-oracle-coverage`,
   `resample-oracle-size-pin`, and pinning look and pair rows by content) is one patch's worth.
   It is a candidate for the stage close.

4. **Where was the worst defect caught?** — verify
   *(The x86_64 oracle failure showed up in CI and was named as a defect by verify round 1; the
   code and tests were right.)*

5. **What can a user do now that they couldn't before?**
   — A colour look saved as a Hald image (the square "colour chart" picture many photo and video
   tools export) can be loaded as a 3D table and applied, instead of having to convert it to a
   .cube file in another tool first.
     Technical: `lut_from_hald(level, rgb) -> Result<Lut3d, HaldError>`, levels 2 to 16 (table
     size `level^2`, `level^6` pixels). The checks run in order: level, then count, both before
     any allocation, then the first non-finite value in pixel then channel order. The pixels are
     copied bit for bit over `Domain::UNIT`, red fastest. It agrees with ffmpeg 9.0.2's
     `haldclut` within 1 code in 16 bits on 10 looks at 6 levels and both interpolations (120 of
     120, floor `x - b` in [-0.0151, 1.0203]) on x86_64, aarch64, macOS and the container. It is
     bit-identical across platforms (T6 digest) and fuzzed in CI.
