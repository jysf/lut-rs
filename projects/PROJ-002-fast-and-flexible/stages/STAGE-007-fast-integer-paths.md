---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-007                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-002                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-25
shipped_at: 2026-12-27

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >-
    The "fast integer paths without giving up any v0.1 guarantee" half of the thesis:
    `apply_u8` and `apply_u16` get precomputed fast paths that equal the general path
    (`apply_f32` then quantise) bit for bit, shown exhaustively for `u8` and by a written
    coverage argument for `u16`, measured faster per CPU, with no new `unsafe`, panic path
    or dependency.
  delivers:
    - "Faster `apply_u8` and `apply_u16` for batch and server pipelines, with the same signatures and the same output bits"
    - "A recorded speed-up per CPU in `docs/benchmarks.md`, from the existing bench suite, whose pinned output digests do not move"
    - "Strided `apply_*` for decoders that pad each row, so callers no longer loop row by row"
  explicitly_does_not:
    - "Change any output bit of any `apply_*`, or any rule in DEC-006 (the fast paths implement the existing integer-path rule; if one cannot, it is not shipped)"
    - "Add `unsafe`, SIMD intrinsics, threads or a dependency"
    - "Precompute the whole 2^24-entry `u8` output cube (48 MiB per table and interpolation)"
    - "Add YUV or video-range input (the roadmap item stays as it is)"
    - "Start `compare`, `canonical_bytes` or the release (STAGE-008)"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions:
    - tokens_total: 105461894
      estimated_usd: 46.51
      recorded_at: 2026-12-27
      notes: "Opus 5.5 orchestrator session, 2026-12-25 to 2026-12-27: the main transcript after the STAGE-006 close commit (615 message ids, each once at its largest output), priced at claude-opus-5-5 list rates (input 1,328, 1h cache write 2,139,860, cache read 102,880,180, output 440,526). Covers PATCH-004's orchestration, the STAGE-007 frame, the designs of SPEC-034 to SPEC-036 with their prototypes, the handoffs, reconciliation and ship of all three, SPEC-035's CI experiment, and this close. A floor: taken during the close."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-007: Fast integer paths

## What This Stage Is

`apply_u8` and `apply_u16` get faster without a second numeric path to trust. An
integer sample has only 256 or 65,536 values, and every step before the interpolation
works on one channel at a time: the conversion `v / max`, a 1D shaper, the domain
mapping and the cell selection (`map` and `cell` in `src/eval.rs`). So those steps can be
computed once per channel value, into tables, and looked up per pixel, with the same
operations in the same order, so the result equals the general path bit for bit. A `D1`
body under a uniform strength is per channel all the way through, so its whole output can
be a table. The stage also adds a strided `apply_*` for buffers with row padding, which
SPEC-027 left to callers.

## Why Now

STAGE-006 and PATCH-004 have landed, so the numeric contract has stopped moving: DEC-006
gained its three derived-table rules and no evaluation rule changed. The project brief put
the fast paths after the general path on purpose, so that one path was verified first; it
is, and the bench suite with its same-job slowdown gate is in place to measure them.
STAGE-008's release needs this stage's speed figures in `docs/benchmarks.md`.

## Success Criteria

- **Bit identity, `u8`:** for every accepted corpus table (`D1`, `D3` and `Shaped`), both interpolations, the fast `apply_u8` equals the general path on all 2^24 RGB inputs, under strength 1, a strength inside (0, 1) and a per-pixel slice, for `Layout::Rgb`; `Rgba` and `Bgra` over a stated sample (SPEC-034 design, 2026-12-25: the layouts differ only in where the samples are read and written).
- **Bit identity, `u16`:** each per-channel table equals the general path's per-channel step on all 65,536 values for every accepted corpus table, which with the shared interpolation code is the written coverage argument; a stated sample of whole pixels (the edges, the node values of each size, and a seeded random set) is checked against the general path on top.
- **Shown red:** each equality test is shown red against a deliberate fault in a table (an off-by-one index, a fraction computed by another formula, a swapped channel), with a passing control.
- **Speed recorded:** the bench suite's pinned output digests do not move, the same-job slowdown gate passes, and `docs/benchmarks.md` records the fast paths' speed-up per CPU seen, as v0.1's table does. A path that is not faster on a CPU is recorded, not hidden; bit identity wins over speed.
- **Strided:** a strided `apply_*` equals applying each row's samples with the contiguous `apply_*`, never reads or writes the padding, and returns a typed error for a stride shorter than a row or a buffer too short for its rows, before any write.
- **Safety held:** no new `unsafe`, panic path or dependency; `no_std + alloc` builds and wasm32 and aarch64 output is bit-identical to x86_64; the existing fuzz targets pass, and `apply` fuzzing covers the fast paths and the strided form.
- **Docs:** the rustdoc of each `apply_*`, `docs/api-contract.md`, `docs/video.md` (row stride) and the CHANGELOG describe what changed, including any change to the "no allocation" line.

## Scope

### In scope
- A fast `u8` path inside `apply_u8`: per-channel tables on the stack (about 6 KiB), for `D1`, `D3` and `Shaped` bodies, uniform and per-pixel strength.
- A fast `u16` path for `apply_u16`, with the same signature. Where its 65,536-entry tables live (built per call above a size threshold, or a reusable prepared type) is SPEC-035's design decision (user decision 2026-12-25).
- A strided form of `apply_f32`, `apply_u16` and `apply_u8`, its error variant or variants, and the `raw_video` example and `docs/video.md` updated to use it.
- Equality tests, their red cases, bench records, and fuzz coverage for the new paths.

### Explicitly out of scope
- Any change to an output bit or a DEC-006 rule; a fast path that cannot match is dropped, not adjusted.
- `unsafe`, SIMD intrinsics, `core::arch`, threads, or a dependency (dev-dependencies included).
- The full 2^24-entry `u8` cube, or any table larger than the `u16` per-channel set.
- A fast `f32` path (its input is not a small set of values).
- YUV, video range and planar layouts.
- `compare`, `canonical_bytes` and the release (STAGE-008).

## Spec Backlog

Ordered. IDs assigned by `just frame-stage STAGE-007` on 2026-12-25, after the user confirmed the list.

- [x] SPEC-034 (shipped on 2026-12-25) [M] Fast `u8` path: per-channel tables on the stack for `D1`, `D3` and `Shaped`, exhaustive 2^24 equality per corpus table and interpolation, red cases, bench speed-up recorded
- [x] SPEC-035 (shipped on 2026-12-26) [L] Fast `u16` path: 65,536-entry per-channel tables on the heap, built per call for buffers of at least 2^18 pixels; `D1` bodies on every target, `Shaped` and tetrahedral plain `D3` on Apple targets only (amended at ship on the user's decision of 2026-12-26, after CI measured the 3D tables slower on the Neoverse-N2 and mixed on x86_64), per-channel exhaustive equality as the coverage argument plus a whole-pixel corpus sample, CI and host figures recorded; depends on SPEC-034
- [x] SPEC-036 (shipped on 2026-12-27) [M] Strided `apply_*`: `Rows { width, height, stride }` and `apply_{f32,u16,u8}_strided`, stride in samples, `ApplyError::Stride` and `RowsLength` checked before the strength slice and before any write, per-pixel strength one value per image pixel, equality with the contiguous `apply_*` per row and padding untouched, the fast paths' tables once per call (design 2026-12-26: the row loop in its own `#[inline(never)]` functions, because folding it into the contiguous loop cost 5% on the tetrahedral integer paths), fuzz strided mode, `docs/video.md` updated; `raw_video`'s frame loop unchanged (its pipe has no padding)

**Count:** 3 shipped / 0 active / 0 pending

SPEC-035 follows SPEC-034 (`depends_on`), because it reuses the table code. SPEC-036
does not depend on either and can run in parallel; if it lands first, the fast paths are
built behind it.

**Follow-ups from SPEC-035 (not specs yet; decide at the stage close):**
- Permanent `D1` and `Shaped` `u16` bench paths. CI's bench has only plain `D3` bodies, which take
  the general path on Linux, so the `D1` tables are unmeasured in CI and the Apple-only tables
  are measured on the host alone. The experiment branch `exp/spec-035-table-bench` has the four
  paths and their digests.
- Apple bench runs on two more Macs (the user's), which may widen or narrow the Apple routing.

**Follow-ups from SPEC-036 (not specs yet; decide at the stage close):**
- A strided bench path. The strided forms' speed is checked by a host 1080p timing only (strided
  0.89 to 1.07 times contiguous); CI's bench measures the contiguous paths. Could join the `D1`
  and `Shaped` bench paths above.
- From SPEC-035's verify: run `just decisions-audit --changed origin/main` in the verify cycle.

## Design Notes

- **One rule, two implementations.** The fast paths add no numeric rule. DEC-006's integer-path bullet stays as it is, with at most a note that the fast paths implement it. Each table entry is computed with the existing private functions (`map`, `cell`, the shaper's 1D step, `v as f32 / max`), never a rewritten copy, so there is one definition of each step.
- **Where identity can break.** The tables are exact only if the per-pixel code after them is the general path's code: the same `trilinear` and `tetrahedral`, the same blend and the same quantiser. A design that inlines or reorders any of them for speed has to show it bit-identical on its own.
- **Strength.** Strength 0 skips the pixel and strength 1 writes the quantised output, as now. A `D1` full output table is valid only under a uniform strength, because the blend reads the strength; a per-pixel slice uses the per-channel step tables and the general blend.
- **Exhaustive tests cost time.** 2^24 inputs per table, per interpolation and per strength case is slow in a debug build. The `u8` design measures it, and runs the exhaustive test in release mode or in its own CI job, with the cost checked against the hosted job cap (signal `hosted-job-cap-includes-setup`).
- **Speed is measured per CPU.** Hosted runners draw different CPUs (signal `runner-cpu-not-pinned`), so the record is per CPU seen and the gate stays the same-job slowdown gate; no absolute rate is gated.
- **Red cases.** Each equality test is shown red on more than an identity table (signal `identity-table-misses-layout-mutant`), with order mutants written before the first verify round (`order-mutants-first-round`), and a channel-swap mutant run on `Bgra`.
- **Signed zero and NaN.** Integer inputs are finite, but the blend can still give `-0.0` or a non-finite value for a table with huge entries; the quantiser maps both, so the claim is on the quantised output, and any `f32` intermediate claim says whether it holds for `-0.0` (signal `signed-zero-in-exactness-claims`).
- **Strided shape.** The design picks the form (a separate method or a stride argument) and the error names; a stride is in samples, not bytes, since the buffer is already typed.

## Dependencies

### Depends on
- STAGE-006 and PATCH-004: the settled DEC-006 contract and the oracle list pins.
- PROJ-001: the general `apply_*` path (SPEC-019, SPEC-020), SPEC-024's evaluation, the bench suite and its slowdown gate (DEC-010), the corpus and the `apply` fuzz target.
- The user: the `gate fuzz (derived tables, 10 minutes each, then the memory bound)` check added to the `main` ruleset's required checks (open since SPEC-031).

### Enables
- STAGE-008: the release ships the fast paths and their recorded speed-ups.
- Video and batch callers: strided input without a per-row loop.

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1d (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. Each success criterion:
  - **Bit identity, `u8`:** met (SPEC-034). The fast path equals the general path on all 2^24 RGB inputs for the 58 accepted corpus tables, both interpolations and three strength cases (348 cases, in the release `test` gate on x86_64 and aarch64); `Rgba` and `Bgra` over a stated sample.
  - **Bit identity, `u16`:** met (SPEC-035). Every table entry equals the general path's per-channel step for the 58 corpus tables, plus 580 whole-pixel cases.
  - **Shown red:** met. Each spec ran its nearest-wrong mutants, all caught by the tests named after the build's mutation step; SPEC-034's design had named two wrong catchers, found at build.
  - **Speed recorded:** met, with a routing change. `u8` is 1.05 to 1.74 times faster depending on CPU and interpolation. `u16` with a 1D table is 5.9 to 7.0 times faster in CI. The 3D `u16` tables were slower on the Neoverse-N2 and mixed on x86_64, so they run on Apple only (user decision 2026-12-26), and the record says so. No digest moved and the gate passed on every PR.
  - **Strided:** met (SPEC-036). Bit for bit equal to the contiguous call per row (3,600 cases), padding untouched, typed errors before any write; strided runs 0.89 to 1.07 times the contiguous call at 1080p on the host.
  - **Safety held:** met. No new `unsafe`, panic path or dependency; the `u16` tables use fallible allocation (`try_reserve_exact`), and the rustdoc's allocation line says so. The release tests run on x86_64, aarch64 and wasm32. The `apply` fuzz target covers the fast paths and has a strided mode with a fault hook shown red.
  - **Docs:** met. Rustdoc, `docs/api-contract.md`, `docs/video.md` (row stride), `docs/benchmarks.md` and the CHANGELOG for each spec.
- **How many specs did it actually take?** Three, as planned, and no patch.
  - **Cost:** 104.4M tokens and $28.77 across the specs: SPEC-034 28.0M, SPEC-035 44.7M, SPEC-036 31.7M, against 90M estimated. Orchestration added about 105.5M ($46.51), which includes the three designs and their prototypes, and PATCH-004's orchestration.
  - **Size:** SPEC-034 and SPEC-036 were sized M and took M. SPEC-035 was sized M and took L, because of the CI experiment at ship.
  - **Verify:** SPEC-034 was approved in its first round. SPEC-035 got a punch list fixed at ship, then failed CI's aarch64 bench at ship. SPEC-036 got a punch list (a speed criterion), a rework and a second round.
- **How many outlines survived unchanged?** 2 of 3. SPEC-035 was amended at ship: the 3D `u16` tables became Apple-only.
- **What changed between starting and shipping?** The code was bit-identical on every first build; every rework was about speed, a figure measured on too few CPUs or too few runs.
- **Lessons that should update AGENTS.md, templates, or constraints?** Landed 2026-12-27 on the user's approval:
  - **Design checklist line 13, "Run the mutants":** run every listed nearest-wrong mutant against the design prototype, with each edit where verify will place it, and name as a catcher only a test that failed. [`mutant-catcher-not-probed`]
  - **Design checklist line 14, "Speed on the CPUs that gate it":** a design that routes on a speed result runs its probe's bench paths in a throwaway same-job CI experiment on both CI CPUs before the build, and a spec that refactors a hot loop puts the refactor in its own commit with every bench path measured right after it. [`host-only-speed-claim`, `shared-definition-inlining`]
  - **Line 14's timing clause:** a timing acceptance criterion is checked over at least 10 runs that alternate which call goes first, and reported as a range. [`single-run-speed-figure`] Not landed as a build rule (user decision 2026-12-27): only a spec with a timing criterion needs it, so it is a clause of line 14 instead, at no cost to the build's cold read.
- **Signals dispositioned at this close?** Every stage-close signal was walked on 2026-12-27 (20).
  - **Codified:** `mutant-catcher-not-probed` (line 13); `shared-definition-inlining`, `host-only-speed-claim` and `single-run-speed-figure` (line 14).
  - **Watch, carried to the STAGE-008 close:**
    - N=2: `order-mutants-first-round`, `red-case-both-sides`, `runner-cpu-not-pinned` (a new x86_64 CPU drawn on SPEC-036's run, read only as ratios), `signed-zero-in-exactness-claims`, `nan-bits-differ-by-platform`, `identity-table-misses-layout-mutant` and `output-filter-truncates-reads`.
    - N=1: `spec-test-names-mode`, `fuzz-limits-by-arithmetic`, `char-class-complement`, `grep-tab-bsd-vs-gnu`, `sampled-max-is-lower-bound`, `hosted-job-cap-includes-setup`, `single-target-selftest-misses-cross-target` and `release-bumps-sibling-lockfiles`. STAGE-008's 24-hour fuzz run, `canonical_bytes` and release spec are the likely next cases for four of them.
  - **Deferred with its trigger:** `compose-oracle-pairs` (no spec touched the compose oracle).
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - Speed was the hard part of a speed stage, not correctness: no output bit was ever wrong, but two of three specs needed rework on a speed figure. A speed claim needs the same evidence standard as a numeric one: every CPU that gates it, and enough runs to give a range.
  - Apple speed comes first (user decision 2026-12-26), but CI runs on Linux only, so Apple-only routing is measured on one host. More Macs would firm it up.

### Carried to STAGE-008

- **Deferred to the STAGE-008 frame (user decision 2026-12-27):** permanent `D1` and `Shaped` `u16` bench paths and a strided bench path (SPEC-035 and SPEC-036 follow-ups). Today nothing in CI guards the `D1` `u16` fast path or the strided forms against a slowdown, but STAGE-008's work does not touch the apply loops, and a Linux bench cannot measure the Apple-only tables. The frame decides whether the release spec adds them.
- Apple bench runs on the user's two other Macs, recorded in `docs/benchmarks.md` when run; not blocking.
- The SPEC-035 follow-up "run `just decisions-audit` in verify" is closed: `guidance/cycles/verify.md` already has it, and SPEC-036's verify ran it.
- The user adds `gate fuzz (derived tables, 10 minutes each, then the memory bound)` to the `main` ruleset's required checks (open since SPEC-031).
