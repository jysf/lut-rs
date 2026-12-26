---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-102
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-25
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-034

project:
  id: PROJ-002
  stage: STAGE-007
repo:
  id: lut-rs

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 16622592               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-034-fast-u8-path
  pr: null
  completed_at: 2026-12-25               # YYYY-MM-DD
  notes: "Build complete after the architect amended M3 (spec commit 5f11d4e): M3 is caught by T3a (table-build reading), T3b and T2, not T1. tokens_total is left for the orchestrator to re-sum from the transcript."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-25
---

# HANDOFF-102: Fast `u8` path (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-034` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- one definition of each per-channel step: `Lut3d::locate_channel` and `Lut3d::interpolate`,
  `Lut1d::eval_channel`, called by the existing `eval`s, with no output bit moved;
- the fast path in a new private `src/fast_u8.rs`, called by `apply_u8` for every body and
  strength, its tables built per call on the stack;
- T1 (`tests/apply_u8_exhaustive.rs`, release only, every 2^24 input for the 58 corpus tables),
  T2 (in `tests/apply_int.rs`) and T3 (unit tests), the `test` gate's release line, `just
  u8-exhaustive`;
- the nine nearest wrong behaviours, each built, caught and restored;
- rustdoc, api-contract, the DEC-006 sentence, benchmarks.md (host figures), the toolchain brief
  line and the CHANGELOG.

Branch: `feat/spec-034-fast-u8-path`, cut from `origin/main` and already checked out.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-034-fast-u8-path.md`. Read "What the
  design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer" twice. The test
  list (58 tables: `D1` 5, `D3` 48, `Shaped` 5), the 348 cases, T1's last line, the mutant table
  and the DEC-006 sentence are fixed there; do not change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **The general path you must reproduce:** `src/apply.rs` (`check`, `apply_samples`,
  `apply_pixel`, `blend`, `clamp_strength`, `Sample`, `quantise`), `src/model/lut3d.rs` (`eval`,
  `locate`, `tetrahedral_at`, `corners`), `src/model/lut1d.rs` (`eval`), `src/model/cube.rs`
  (`Cube::eval`), `src/eval.rs` (`map`, `cell`, `trilinear`).
- **Tests to copy from:** `tests/apply_int.rs` (`cubes()`, `run_matrix`, `ref_quantise`),
  `tests/resample.rs` (`corpus_tables`), `src/gpu.rs:454` (release-only `ignore`),
  `tests/write.rs:476` (threads), `tests/corpus/tier1/MANIFEST.tsv` (the `lenient` column).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool. T1 runs in release only: `just u8-exhaustive`. The bench crate runs with `cd
bench && cargo run --release --locked -- run`; measure the merge base (a clean `git worktree` of
`origin/main`) and your branch on the same host, each twice, and quote both runs.

### Decisions that apply

- `DEC-006`: the integer-path rule the fast path implements; it gains one dated sentence.
- `DEC-010`: the bench suite, its pinned digests and the same-job slowdown gate.

### Constraints that apply

- `test-before-implementation`: T1 to T3 are written before the fast path; they pass on the
  general path, and the mutants show they bite.
- `numeric-contract-operations`: only the existing functions, in the same order.
- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

### Prior related work

- SPEC-020 (the integer paths and their definition), SPEC-024 (`tetrahedral_at`), PATCH-004
  (the tetrahedral overflow T3b's `f32::MAX` table relies on).

## Expected Deliverables

- **Tests first:** T1, T2 and T3 written and passing on the general path before the fast path;
  say so in the first commit's message.
- **The refactor** (`locate_channel`, `interpolate`, `eval_channel`) in its own commit, with
  `just gates` green and every digest unchanged.
- **The fast path** and `apply_u8` calling it; T1 to T3 green; `ci/package-files.txt` gains
  `src/fast_u8.rs`; the `test` gate's release line gains `--test apply_u8_exhaustive`; `just
  u8-exhaustive` in `app.just`.
- **Nearest wrong behaviours:** M1 to M9 from the spec's table, each a scratch edit, the test
  that catches it named with its failure line, restored. M8 is caught only by T3b.
- **Bench:** two host runs on `main` and two on the branch, both `u8` lines and their digests,
  recorded in `docs/benchmarks.md` ("After SPEC-034", host only; CI figures come at ship).
- **Docs:** as the spec's Outputs list.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`; T1's threaded host
  time and the release `test` gate's time before and after.
- Push the branch. Do not open the PR.

## Out of Scope

- `apply_u16` and `apply_f32` (SPEC-035), strided apply (SPEC-036), the interpolation code itself, any output bit
  or DEC-006 rule, the `apply` fuzz target's logic, and `unsafe`, SIMD, threads or a dependency in
  `src/`.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-034-fast-u8-path`, pushed, no PR (the design PR comes first).
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** yes on the host; CI per-CPU bench figures and the CI `bench` job come at ship.
- **Commits** (after de797d3): 431c72d test (T1, T2, gate wiring, `just u8-exhaustive`); 090642d refactor (`locate_channel`, `interpolate`, `eval_channel`); 6501a76 test (fast_u8 tables, T3, stub `apply`); 4b09972 feat (fast path); 4bb73ac chore (stopped at M3); 5f11d4e design (architect's amendment); then T3b overflow pixel, the inline-hint perf fix, and the docs commit (see `git log`).
- **T1 to T3 green on the general path first:** at 431c72d `apply_u8` was still the general path, and T1 gave `U8_EXHAUSTIVE tables=58 cases=348 pixels=5838471168 mismatches=0` (18.38 s test body, threaded) with T2 `apply_u8_sample_every_layout` green; at 6501a76 T3a and T3b were green with the module's `apply` a stub calling `apply_samples`.
- **T1 with the fast path:** the same last line, 16.60 s threaded on the host (12 threads, Apple M4 Pro). Final tree: whole release `test` gate line (`--lib` and six test binaries, incl. T1) 36.9 s warm; before (merge base, no T1, cold compile) 13.4 s.
- **Nearest wrong behaviours** (scratch edits, each restored; T1 = release `apply_u8_exhaustive`, T2 = `apply_u8_sample_every_layout`, lib = `fast_u8` unit tests):
  - M1: T1 (`invert_17 Tetrahedral PerPixel: first pixel 1588 ... gave [127,128,128], wanted [128,128,128]`), T3a (`x[3]`), T2 (`pixel 906 sample 2 gave 66 wanted 65`).
  - M2: T1 (`gamma2_17 Tetrahedral PerPixel: first pixel 0 ... gave [1,1,1], wanted [0,0,0]`), T3a (`at[0][0]`), T2 (`gave 24 wanted 0`).
  - M3: caught by T3a (table-build reading: `f[1][1]`), T3b (`Rgb Trilinear Uniform(1.0)`) and T2 (`pixel 0 sample 0 gave 94 wanted 79`); T1 passes it, as the architect's amendment (spec commit 5f11d4e) records: no D3 or Shaped corpus table has per-channel-different domains, so green's and blue's tables coincide. The lookup reading (`look(&cells.f[2], g)`) is caught by T3b and T2 only.
  - M4: T1 (`shaper_ranges Tetrahedral PerPixel: first pixel 0 gave [0,0,0], wanted [64,64,64]`), T3a (`f[0][0]`), T2 (`gave 0 wanted 71`).
  - M5 (in `d1`, byte table built with `s = 1`): T1 (`input_range_1d Trilinear Uniform(0.37): first pixel 0 gave [64,64,64], wanted [24,24,24]`), T3b (`Rgb Trilinear Uniform(0.37)`), T2 (`gave 255 wanted 142`). T3a does not catch this edit: it calls `Curves::build` with its own `s`; the spec names T3a for M5.
  - M6: T1 (`input_range_1d Trilinear PerPixel: first pixel 2 gave [65,64,64], wanted [25,24,24]`), T3b (`Rgb Trilinear PerPixel(...)`), T2 (`gave 240 wanted 184`).
  - M7: T2 (`Bgra Trilinear pixel 1 sample 0 gave 29 wanted 58`), T3b (`Bgra Trilinear Uniform(1.0)`); T1 passes (Rgb only), as the spec says.
  - M8: T3b only (`Rgb Tetrahedral Uniform(0.0)`), after T3b was given a size-2 all-`f32::MAX` table over [0,1] x [0,2] x [0,1] and the pixel [51, 51, 0] (maps to (0.2, 0.1, 0.0), where PATCH-004 overflows) planted first in every buffer: with a random-pixel-only T3b and a unit-style domain no pixel overflowed and M8 passed. T1 and T2 pass it.
  - M9: T1 (`blank_lines Tetrahedral PerPixel: first pixel 3 gave [0,0,0], wanted [3,0,0]`), T3b (`Rgb Trilinear PerPixel(...)`), T2 (`pixel 1 sample 0 gave 0 wanted 55`).
- **Bench** (host, Apple M4 Pro, `cd bench && cargo run --release --locked -- run`, alternating; both u8 lines with digests):
  - `main` (de797d3) run 1: `tetrahedral_u8_rgb` 92.724 `0x0d0116f1d1ab0c3e`, `trilinear_u8_rgb` 38.343 `0x993e868c46c0a7c1`; run 2: 91.836 and 37.977, same digests.
  - Branch run 1: `tetrahedral_u8_rgb` 137.794 `0x0d0116f1d1ab0c3e`, `trilinear_u8_rgb` 45.713 `0x993e868c46c0a7c1`; run 2: 136.152 and 44.498, same digests.
  - Every other digest unchanged; u16 and f32 paths within 4% of `main` (tetrahedral `f32`: 113.7 and 120.8 against 115.3 and 116.2).
- **Gates:** `just gates` green on the final tree (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs, agents; no SKIP), and green after the refactor commit (8:17). `just validate` ok (39 artifacts), `just decisions-index --check` ok (15 decisions). Not run here: the fuzz and CI `bench` jobs, the `gates-selftest`.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 16,622,592, re-summed by the orchestrator from the builder transcript (three runs: the build, the resumed build, and the reflection at ship)
- **Estimated USD:** 4.15
- **Duration (minutes):** 34 (harness)
- **Source of the number:** harness transcript, re-summed by the orchestrator

### Drift and new artifacts

- **New decisions emitted:**
  - none. The inline hints could merit a DEC (a performance constraint on source layout, found by measurement), but they change no behaviour and are recorded in `docs/benchmarks.md`; the architect may decide.
- **Deviations from spec:**
  - T3 could not precede the refactor (it needs `locate_channel` and `eval_channel`): order was T1 and T2, refactor, T3 with a stub `apply`, fast path.
  - Items widened to `pub(crate)`: in `src/apply.rs` `Layout::channels`, `Layout::is_bgr`, `clamp_strength`, `blend`, `check`, `Cube::apply_samples` and the `Sample` trait; in `src/model/lut3d.rs` `Lut3d::locate`.
  - Beyond the spec: `#[inline]` and `#[inline(always)]` hints on `Lut3d::eval`, `locate`, `interpolate`, `tetrahedral_at`, `corners`, `locate_channel`, a private `place` helper, and `Lut1d::eval_channel`, and one arm per interpolation in `Lut3d::eval`. The refactor alone had cut `apply_u16` and `apply_f32` tetrahedral by about 25% on the host (inlining of the shared loops moved; no bit moved); the hints restore them. Putting `#[inline]` on `eval::trilinear` brought the loss back, so those stay unhinted.
  - T3b: an overflow table with the domain [0,1] x [0,2] x [0,1] and a planted pixel replaces the plain all-`f32::MAX` table (see M8).
  - M5 is caught by T1, T3b and T2 as an edit in `d1`, not by T3a.
  - The spec's `task.cycle` and `task.blocked` were not touched (only the timeline and this handoff are in scope); `tokens_total` is null for the orchestrator to re-sum.
- **Follow-up work identified:**
  - A guard against inlining drift: the same-job bench gate catches it only at CI; a note in the toolchain brief that any change to `Lut3d::eval` or the `eval` steps needs a host bench of the u16 and f32 paths. SPEC-035 and SPEC-036 should measure `apply_u16` and `apply_f32` before and after their own refactors.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The M3 row: T1 was named as a catcher, but no corpus D3 or Shaped table has per-channel-different domains, so it cannot catch it; this stopped the build for an architect decision. Also the M8 test: a plain all-`f32::MAX` table did not overflow on random pixels, and the spec did not give the PATCH-004 pixel in `u8` terms.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A performance constraint: the refactor alone made `apply_u16` and `apply_f32` about 25% slower through inlining, and the spec said the bench gate only after the fast path. A line on measuring the other paths after the refactor commit would have found it at once.

3. **If you did this task again, what would you do differently?**
   — Run the host bench right after the refactor commit, before writing the fast path, and probe the corpus for per-channel domains and the overflow pixel when running the first mutants, not at M3 and M8.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — fidelity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
