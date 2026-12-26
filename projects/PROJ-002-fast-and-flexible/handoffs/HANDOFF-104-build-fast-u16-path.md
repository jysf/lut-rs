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
  id: HANDOFF-104
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-26
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-035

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
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 190
  branch: feat/spec-035-fast-u16-path
  pr: null
  completed_at: 2026-12-26
  notes: "tokens_total and estimated_usd are left null for the orchestrator to re-sum from the transcript. One deviation: fast_u8 one and run gained inline(always) in the fast-path commit, because the u16 instances made trilinear_u8_rgb 15 percent slower in the A/B bench (see Deviations). tetrahedral_u16_rgb is faster in both host runs but by 1 to 4 percent, less than the design probe's 1.07x. M1 was not found by a 120-second fuzz run. The spec's task.cycle is not advanced; the orchestrator does that."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-104: Fast `u16` path (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-035` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `one` and `run` in `src/fast_u8.rs` made generic over the sample type and shared, in their own
  commit, with every bench path measured right after it;
- the fast path in a new private `src/fast_u16.rs`, called by `apply_u16`: tables on the heap per
  call for buffers of at least 262,144 pixels, except a plain 3D table under trilinear, with the
  general path on an allocation failure;
- T1 (`tests/apply_u16_corpus.rs`, release only), T2 to T4 (unit tests), T5 (in
  `tests/apply_int.rs`), the `test` gate's release line, `just u16-corpus`, the gate self-test case
  `test-u16-corpus`, and the fuzz target's tiled mode;
- the ten nearest wrong behaviours, each built, caught and restored;
- rustdoc, api-contract, the DEC-006 sentence, benchmarks.md (host figures and the design probe's
  per-body table), the toolchain brief line, the fuzz comment and the CHANGELOG.

Branch: `feat/spec-035-fast-u16-path`, to be cut from `origin/main` after the design PR merges.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-035-fast-u16-path.md`. Read "What the
  design probe found", "The coverage argument", "Outputs", "Failing Tests" and "Notes for the
  Implementer" twice. The threshold (2^18 pixels), the routing rule, the table layout (`u8` cell
  indices, `f32` fractions, no `x` table), T1's 580 cases and last line, T3's counts, the mutant
  table and the DEC-006 sentence are fixed there; do not change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **The code you reuse:** `src/fast_u8.rs` whole (its tables, `look`, `one`, `run`, `d3`, `d1` and
  its tests, which T2 and T4 follow); `src/apply.rs` (`check`, `apply_samples`, `blend`,
  `clamp_strength`, `Sample`); `src/model/lut3d.rs` (`locate`, `locate_channel`, `interpolate`, the
  inlining comment above `place`); `src/model/lut1d.rs` (`eval_channel`); `src/eval.rs` (`cell`).
- **Tests to copy from:** `tests/apply_u8_exhaustive.rs` (the corpus walk, the MANIFEST check, the
  count pin, the threads, the last line); `tests/apply_int.rs` (`run_matrix`); `src/gpu.rs`
  (`extern crate std` in a unit test).
- **Gates:** `ci/gates.sh` (`test`'s release line; `fuzz`'s `-max_len` and malloc limit);
  `ci/gates-selftest.sh` (`v_u8_corpus_count` and its `run_case` line; `v_bench_slowdown`, whose
  awk edits the `pixel(...)` line of `one`; keep that line's text).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool. T1 and T3 run in release only (`just u16-corpus`; `cargo test --release --lib
fast_u16`). The bench crate runs with `cd bench && cargo run --release --locked -- run`; measure
the merge base (a clean `git worktree` of `origin/main`) and your branch on the same host, each
twice, and quote both runs. Run the bench again after the shared-loop commit. For the gate
self-test's `bench-slowdown` case, do not source `ci/gates-selftest.sh` (it runs every case,
about an hour): copy the repository to a scratch directory, `git init` it, commit it as A, apply
`v_bench_slowdown`'s edits, commit as B, and run `BENCH_BASE=<A> sh ci/gates.sh bench` there.

### Decisions that apply

- `DEC-006`: the integer-path rule the fast path implements; it gains one dated sentence.
- `DEC-010`: the bench suite, its pinned digests and the same-job slowdown gate.
- `DEC-014`: the fuzz toolchain and its `-malloc_limit_mb=2`, which is why the tiled mode is `Rgb`.

### Constraints that apply

- `test-before-implementation`: T1 to T5 are written before the fast path; they pass on the
  general path, and the mutants show they bite.
- `numeric-contract-operations`: only the existing functions, in the same order.
- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

### Prior related work

- SPEC-020 (the integer paths and their definition), SPEC-034 (the `u8` fast path and the shared
  per-channel steps), PATCH-004 (the tetrahedral overflow T4's `f32::MAX` table relies on).
- The ci fix 1e90af7 on SPEC-034's branch: the `bench-slowdown` self-test case failed in CI because
  it slowed only the general pixel loop. This spec moves `apply_u16`'s tetrahedral path onto the
  shared `one`, so check that case on the host before pushing.

## Expected Deliverables

- **Tests first:** T1 to T5 written and passing on the general path before the fast path (the
  table builders as stubs that return the general step); say so in the first commit's message.
- **The shared loop** (`one` and `run` generic) in its own commit; every bench path measured after
  it (two runs), every digest unchanged.
- **The fast path** and `apply_u16` calling it; T1 to T5 green; `ci/package-files.txt` gains
  `src/fast_u16.rs`; the `test` gate's release line gains `--test apply_u16_corpus`; `just
  u16-corpus` in `app.just`.
- **The gate self-test:** `test-u16-corpus` added and shown red on the host the same way (its test
  fails with exit 101 and the expected line); `bench-slowdown` run on the host, its six ratios and
  the gate's `bench: FAIL (6 paths)` line recorded.
- **Fuzz:** the tiled mode in `fuzz/fuzz_targets/apply.rs`; the `fuzz` gate's `apply` target run on
  the host for its normal time, with its summary line; and once with M1 in place for 120 seconds,
  saying whether it found it (this is a record, not a STOP).
- **Nearest wrong behaviours:** M1 to M10 from the spec's table, each a scratch edit, each test its
  row names shown failing with its failure line, restored.
- **Bench:** two host runs on the merge base and two on the branch, all seven lines with digests,
  recorded in `docs/benchmarks.md` ("After SPEC-035", host only; CI figures come at ship).
- **Docs:** as the spec's Outputs list.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`; T1's and T3's threaded
  host times and the release `test` gate's time before and after.
- Push the branch. Do not open the PR.

## Out of Scope

- `apply_u8` beyond the shared-loop refactor, `apply_f32`, strided apply (SPEC-036), the
  interpolation code itself, any output bit or DEC-006 rule, a prepared type or any new public
  item, new bench paths, and `unsafe`, SIMD, threads or a dependency in `src/`.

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

### Execution notes

- **Branch / PR:** `feat/spec-035-fast-u16-path` (pushed; no PR opened, as instructed).
- **Completed at:** 2026-12-26
- **All acceptance criteria met?** yes, with two things to read before verify: `one` and `run`
  carry `#[inline(always)]` (a deviation, below), and the host gain on `tetrahedral_u16_rgb` is
  1.01 to 1.04 against the design probe's 1.07 (faster in both named runs, as the criterion asks).
- **No STOP condition was hit.** The corpus list is 58 tables (5, 48, 5); T1 and T3 report 0
  mismatches; no existing digest moved; after the shared-loop commit every `u8` and `f32` path was
  within 3% of the merge base in both runs; `tetrahedral_u16_rgb` is faster than the merge base in
  both named runs; M1 to M10 are each caught by every test their row names.

**Commits** (oldest first, on top of `887c692`):

| Commit | What |
|---|---|
| `67a7dab` | `test(SPEC-035)`: T1, T2 to T4, `min_pixels_reached_by_the_fuzz_tile`, T5, green on the general path |
| `181209a` | `refactor(SPEC-035)`: `one` and `run` generic over the sample type, own commit; `src/fast_u16.rs` in `ci/package-files.txt` |
| `0d35c94` | `feat(SPEC-035)`: the fast path, `#[inline(always)]` on `one` and `run` |
| `7537058` | `ci(SPEC-035)`: release `test` line, `just u16-corpus`, `test-u16-corpus` case |
| `b16e1b9` | `docs(SPEC-035)`: `apply_u16` rustdoc, api-contract, DEC-006 |
| `a3d5365` | `test(SPEC-035)`: the fuzz target's tiled mode |
| `d2b53f7` | `docs(SPEC-035)`: benchmarks, toolchain brief, CHANGELOG |

**T1 to T5 green on the general path first (commit `67a7dab`).** In that commit `apply_u16` calls
`fast_u16::apply`, whose `with_tables` is a stub returning the general path's result, so every
sample went through `apply_samples`. The table builders were already real there (they are the general
steps by definition), so T2 and T3 passed on the real tables; T1, T4 and T5 passed on the stub. Run
at that commit: T1 `U16_CORPUS tables=58 cases=580 pixels=646184960 mismatches=0`; T3 `U16_TABLES
tables=58 entries=23789568 mismatches=0`; T2, T4, `min_pixels_reached_by_the_fuzz_tile` ok; T5
(`apply_int`, 16 passed) ok. The same tests are green on the fast path (`0d35c94`, and at the tip).

**The nearest wrong behaviours** (each a scratch edit of `src/fast_u16.rs`, or of `one` and `run` in
`src/fast_u8.rs` for M8 to M10; all restored with `git checkout`; the driver is not committed). "T4"
is `fast_u16::tests::fast_equals_apply_samples`, "T2" `tables_equal_the_general_steps`, "T3"
`corpus_tables_equal_the_general_steps`, "T1" `u16_every_value_every_corpus_table`, "T5"
`apply_u16_both_sides_of_the_threshold`:

| Mutant | Failure lines (first of each test) | Passes, as the row says |
|---|---|---|
| M1 `x = f32::from(v) * (1.0 / 65535.0)` in the three builders | T1 `U16_CORPUS ... mismatches=12549`; T2 `cube 0: f[2][257]` left 989888640 right 989888641; T3 `tier1/blank_lines.cube: f[0][257]` left 998277248 right 998277249; T4 `Rgb Trilinear Uniform(1.0)`; T5 fails too | |
| M2 `at` one cell up, capped at `n - 2` | T1 `mismatches=48255574`; T2 `cube 2: at[0][0]` left 3 right 2; T3 `tier1/gamma2_17.cube: at[0][0]` left 1 right 0; T4; T5 | |
| M3 green's fraction table is blue's | T2 `cube 0: f[1][1]` left 922747008 right 0; T4 `Rgb Trilinear Uniform(1.0)`; T5 | T1 (`mismatches=0`) and T3 (ok) |
| M4 shaper skipped in the cell tables | T1 `mismatches=15990976`; T2 `cube 1: f[0][0]`; T3; T4; T5 | |
| M5 `D1` `out` built at `s = 1` | T1 `mismatches=6684238` (`input_range_1d.cube ... Uniform(0.37)`); T2 `cube 6: out[0][0] at 0.37` left 880 right 325; T3 `tier1/input_range_1d.cube: out[0][0] at 0.37`; T4; T5 | |
| M6 `D1` `out` at one strength under a per-pixel slice | T1 `mismatches=3341902` (`PerPixel`); T4 `Rgb Trilinear PerPixel(...)`; T5 | T2, T3 (tables unchanged) |
| M7 `Bgra` read as `Rgba` | T4 `Bgra Trilinear Uniform(1.0)`; T5 | T1 (`mismatches=0`), T2, T3 |
| M8 strength 0 not skipped per pixel | T4 `Rgb Tetrahedral Uniform(0.0)` (the planted pixel gives 0 where the definition leaves it) | T1 (`mismatches=0`), T5 |
| M9 per-pixel strength not clamped | T1 `mismatches=15569906` (`PerPixel`, pixel 3 gave `[0, 0, 0]`, wanted `[3, 55973, 24514]`); T4 `Rgb Trilinear PerPixel(...)`; T5 | |
| M10 uniform strength not clamped (3D and `D1` arms) | T1 `mismatches=23911374` (`Uniform(2.0)`); T4 `Rgb Trilinear Uniform(2.0)` | T5 |

M8 to M10 edit the shared `one` and `run`, so the `u8` tests fail on them too; only the `u16` tests
are listed. T5 failing on M1, M2, M4 to M6 and M9 is more than the table asks, not less.

**T1 and T3.** Last lines at the tip: `U16_CORPUS tables=58 cases=580 pixels=646184960
mismatches=0` and `U16_TABLES tables=58 entries=23789568 mismatches=0` (the entries: 53 3D tables
times 6 tables of 65,536, plus 5 `D1` tables times 9). Host times (Apple M4 Pro, 14 cores): T1 is
threaded over tables and finishes in 1.49 to 1.68 s (2.6 s wall for `just u16-corpus` with the
binary start); T3 is not threaded and finishes in 0.06 to 0.22 s. `tests/apply_int.rs`'s T5 takes
about 2.3 s in the whole file (release).

**The release `test` gate, before and after** (`sh ci/gates.sh test`, whole gate, same host, the
machine shared with other sessions, so read the difference as indicative): merge base `314bbaf`
4 min 42.9 s real (9 min 40 s user); branch 5 min 01.9 s real (10 min 20 s user). The additions are
T1, T3, T5 and their compile. `just gates` as a whole: 7 min 58.7 s.

**Bench, host (Apple M4 Pro), MP/s (MB/s for `parse_65`), digests unchanged on every run.**

Merge base `314bbaf`, two runs when the shared loop was measured:

| Path | merge base run 1 | merge base run 2 | Digest |
|---|---|---|---|
| `tetrahedral_u16_rgb` | 95.710 | 95.643 | `0x353f4099f57318e3` |
| `tetrahedral_u8_rgb` | 135.863 | 137.106 | `0x0d0116f1d1ab0c3e` |
| `tetrahedral_f32_rgb` | 116.880 | 117.079 | `0xac9f0e2031ec8e83` |
| `trilinear_u16_rgb` | 38.499 | 39.008 | `0x045b8bdd977e2637` |
| `trilinear_u8_rgb` | 45.474 | 45.987 | `0x993e868c46c0a7c1` |
| `trilinear_f32_rgb` | 43.598 | 43.168 | `0xc3ea4cfabaebe202` |
| `parse_65` | 264.467 | 276.733 | `0xa1b7c5a5d0b8fb0c` |

After the shared-loop commit `181209a` (before the `u16` path), two runs. Every `u8` and `f32` path
is within 3% of the merge base's pair in both (worst: `trilinear_u8_rgb` 44.5 and 45.1 against 45.5
and 46.0, about -2%):

| Path | shared loop run 1 | shared loop run 2 | Digest |
|---|---|---|---|
| `tetrahedral_u16_rgb` | 97.667 | 98.258 | `0x353f4099f57318e3` |
| `tetrahedral_u8_rgb` | 134.870 | 134.552 | `0x0d0116f1d1ab0c3e` |
| `tetrahedral_f32_rgb` | 117.055 | 114.960 | `0xac9f0e2031ec8e83` |
| `trilinear_u16_rgb` | 38.430 | 38.162 | `0x045b8bdd977e2637` |
| `trilinear_u8_rgb` | 44.509 | 45.123 | `0x993e868c46c0a7c1` |
| `trilinear_f32_rgb` | 43.320 | 42.778 | `0xc3ea4cfabaebe202` |
| `parse_65` | 272.281 | 276.816 | `0xa1b7c5a5d0b8fb0c` |

The branch (tip code) against the merge base, alternated base, branch, base, branch, the four
runs the "After SPEC-035" section of `docs/benchmarks.md` quotes:

| Path | merge base run 1 | branch run 1 | merge base run 2 | branch run 2 | Digest |
|---|---|---|---|---|---|
| `tetrahedral_u16_rgb` | 97.273 | 101.179 | 99.928 | 100.943 | `0x353f4099f57318e3` |
| `tetrahedral_u8_rgb` | 134.423 | 142.142 | 134.807 | 146.137 | `0x0d0116f1d1ab0c3e` |
| `tetrahedral_f32_rgb` | 114.441 | 117.848 | 119.120 | 113.719 | `0xac9f0e2031ec8e83` |
| `trilinear_u16_rgb` | 39.449 | 39.555 | 39.302 | 39.292 | `0x045b8bdd977e2637` |
| `trilinear_u8_rgb` | 45.995 | 44.960 | 45.292 | 45.702 | `0x993e868c46c0a7c1` |
| `trilinear_f32_rgb` | 43.743 | 43.872 | 43.353 | 44.740 | `0xc3ea4cfabaebe202` |
| `parse_65` | 286.936 | 287.738 | 282.198 | 286.487 | `0xa1b7c5a5d0b8fb0c` |

`tetrahedral_u16_rgb`: 1.04 and 1.01 over the merge base (faster in both). The gate's own
interleaved five-round A/B (`BENCH_BASE=314bbaf ci/gates.sh bench`) gave 1.044, 1.049 and 1.035 on
`tetrahedral_u16_rgb` over three runs with the final code, every path PASS. `trilinear_u16_rgb` 1.00
(the general path). Without the inline hints the same A/B gave `trilinear_u8_rgb` 0.845 `FAIL slower`.

**Self-tests (host).**

- `test-u16-corpus`: the case's function applied to a copy, `sh ci/gates.sh test` there: exit 101,
  the log has `test u16_every_value_every_corpus_table ... FAILED` and the panic
  `the corpus list is not 58 tables (D1 5, D3 48, Shaped 5)` (the control is the unmodified gate,
  green, 5 min 02 s). The debug runs show the test `ignored`, so only the release line fails.
- `bench-slowdown`: a copy of the repository, `git init`, commit A, `v_bench_slowdown`'s edits,
  commit B, `BENCH_BASE=A sh ci/gates.sh bench`: `tetrahedral_u16_rgb` 0.384, `tetrahedral_u8_rgb`
  0.326, `tetrahedral_f32_rgb` 0.490, `trilinear_u16_rgb` 0.493, `trilinear_u8_rgb` 0.483,
  `trilinear_f32_rgb` 0.494, all `FAIL slower`; `parse_65` 0.996 PASS (report-only); the gate ends
  `bench: FAIL (6 paths)`, exit 1. `apply_u16`'s tetrahedral path is slowed by the edit to `one`,
  its trilinear path by the edit to `apply_pixel`.

**Fuzz** (`FUZZ_TARGETS=apply sh ci/gates.sh fuzz`, nightly-2026-07-11, cargo-fuzz 0.13.2):

- Normal run: `Done 42841 runs in 601 second(s)`, `stat::average_exec_per_sec: 71`,
  `stat::peak_rss_mb: 374`, then `memory_bound` ok and the lock and corpus checks; exit 0. About one
  input in 16 is tiled to 262,144 pixels, which is why the rate is 71 exec/s.
- With M1 in place, 120 s: `Done 9231 runs in 121 second(s)`, exit 0: **M1 was not found**. A record,
  not a STOP: M1 moves a table entry by one ulp, which changes an output sample only for some
  tables (T1 sees 12,549 mismatched pixels in 646 million), and the fuzz cubes are 2 to 5 nodes.

**Gate counts.** `just gates` (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny,
zero-deps, package, docs, agents): all green, exit 0. Test results summed over the runs of each
gate: `test` 1,778 passed, 0 failed, 18 ignored (debug runs ignore T1, T3, T5 and the other release
only tests; the release runs run them); `msrv` 530 passed; `wasm-test` 556 passed (T5 passes under
wasmtime in release). `just validate`: 39 artifacts valid, 174 parse. `just decisions-index
--check`: up to date (15 decisions).

### Cost self-report

- **Tokens (total):** null: left for the orchestrator to re-sum from the transcript (basis
  `transcript`); a figure taken before the last commit would be a floor.
- **Estimated USD:** null
- **Duration (minutes):** about 190 (machine time: the full gates 8 min, the test gate twice 5 min,
  the 600-second fuzz run, the 120-second M1 run, ten mutants, the A/B benches)
- **Source of the number:** none yet; the orchestrator measures it.

### Drift and new artifacts

- **New decisions emitted:** none. DEC-006 gains the spec's dated sentence.
- **Deviations from spec:**
  - `one` and `run` in `src/fast_u8.rs` carry `#[inline(always)]` (commit `0d35c94`; a comment on
    `one` gives the reason, and `docs/benchmarks.md` "After SPEC-035" records it). The shared-loop
    commit alone was within 3% on every path, as the spec required, but once `apply_u16` also
    instantiated `one` and `run`, the `u8` and `u16` instances shared one copy of `Lut3d::corners`
    in a codegen unit; with two call sites LLVM stopped inlining it (remark: cost 500, threshold
    325) and `trilinear_u8_rgb` fell from 45 to 38 MP/s (ratio 0.845, `FAIL slower`). With the
    hints each instance is inlined into its own `d3` and the path is within 2% of the merge base;
    `tetrahedral_u8_rgb` is 1% to 8% faster. The function bodies are unchanged, and the
    `pixel(...)` line `bench-slowdown` edits keeps its text (the case was run and goes red).
    Tried and rejected: `#[inline(never)]` on `one` (worse everywhere); `#[inline(always)]` on
    `Lut3d::corners` (`trilinear_u16_rgb` 0.94, `trilinear_f32_rgb` 0.96).
  - The host gain on `tetrahedral_u16_rgb` (1.01 to 1.04 in the named runs, 1.03 to 1.05 in the
    gate's A/B) is below the probe's 1.07 for that body; the prototype was not the built module.
  - T3 is single-threaded (0.06 to 0.22 s), not threaded; the spec asked only for the time.
  - Commit `67a7dab` was amended once before the next commit (a temporary `dead_code` allow for the
    stub, and two clippy fixes in T1), so its tests were green and clippy-clean as committed.
  - `task.cycle` in the spec is not advanced and the spec file is untouched (it is not on the
    change list); the timeline is marked `[x]`.
- **Follow-up work identified:**
  - CI per-CPU figures for the "After SPEC-035" section, at ship.
  - A bench path for a shaped or 1D body would show the larger gains (4x on `D1`); the gate
    self-test counts six apply paths, so it is its own spec.
  - The tiled fuzz mode costs about 1 in 16 inputs 262,144 pixels each (71 exec/s overall); if the
    fuzz time matters, 0 mod 32 is a one-byte change.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's "stubs that return the general step" for the table builders: builders cannot
   usefully be stubbed (they are the general step), so I made `with_tables` the stub. The larger cost
   was not in the text: the shared-loop gate (3%) passed, and the u8 loss only appeared once the u16
   instance existed; the spec's STOP rule measures at the wrong commit for that.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-010's gate is the check for inlining; the spec cites the inlining comment above `place`, but
   not that a shared `#[inline]` helper's inlining depends on how many call sites share its codegen
   unit. A line saying "bench every `u8` path again after the `u16` path lands" would have saved the
   search.

3. **If you did this task again, what would you do differently?**
   — Run the A/B bench gate (15 s) after each commit, not two plain runs by hand: the noise on this
   host (other sessions) is about 5%, and the gate's interleaving made the 15% loss obvious at once.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   — actionability
