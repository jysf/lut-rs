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
  id: HANDOFF-106
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-26
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-036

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
  tokens_total: 21089922           # REAL combined count — what cost-audit reads
  estimated_usd: 4.53              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 46
  branch: feat/spec-036-strided-apply
  pr: null
  completed_at: 2026-12-26         # YYYY-MM-DD
  notes: "Tokens and cost re-summed by the orchestrator from the builder transcript (95 messages: 63 build, 32 rework); duration from the harness (29 + 17 minutes). No STOP rule fired at build. Verify round 1 measured D1 u16 strided at 1.05 to 1.24x contiguous; the rework (c3497c5) passes the pixel closure to run_rows by value, after which D1 u16 strided is 0.91 to 0.97x."
  synced_at: 2026-12-27
---

# HANDOFF-106: Strided `apply_*` (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-036` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `Rows`, `apply_f32_strided`, `apply_u16_strided` and `apply_u8_strided`, and the
  `ApplyError::Stride` and `ApplyError::RowsLength` variants;
- the row loop in its own `#[inline(never)]` functions (`Cube::apply_rows`, `fast_u8::run_rows`),
  reached through `fast_u8::drive`, with `one`, `run` and the general pixel loop unchanged, in its
  own commit, every bench path measured right after it;
- T1 to T4 in `tests/apply_strided.rs`, the fuzz target's strided mode and its
  `LUT_RS_FUZZ_FAULT=strided` hook;
- the nearest wrong behaviours M1 to M11, the bench runs and the 1080p timing;
- rustdoc, api-contract, `docs/video.md`, `raw_video`'s doc line, the README, benchmarks.md and
  the CHANGELOG.

Branch: `feat/spec-036-strided-apply`, to be cut from `origin/main` after the design PR merges.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-036-strided-apply.md`. Read "What
  the design probe found", "The API", "The code shape", "Outputs", "Failing Tests" and "Notes for
  the Implementer" twice. The names, the check order, the `needed` and `row` formulas, the
  strength indexing, T1's 3,600 cases, the mutant table and the code shape are fixed there; do not
  change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **The code you change:** `src/apply.rs` (`check`, `apply_samples`, `apply_pixel`),
  `src/fast_u8.rs` (`one`, `run`, `apply`, `d3`, `d1` and the comment above `one`),
  `src/fast_u16.rs` (`apply`, `with_tables`, `d3`, `d1`, `tables_pay`, `MIN_PIXELS`),
  `src/error.rs` (`ApplyError`), `src/lib.rs`.
- **Tests to copy from:** `tests/apply_int.rs` (`XorShift`, `nonsep_lut`, `wild_lut`, `d1_cube`,
  `shaped_cube`); `tests/apply_u8_exhaustive.rs` (`#[cfg_attr(debug_assertions, ignore)]`).
- **Fuzz:** `fuzz/fuzz_targets/apply.rs` (`check_cube`, `from_end`, `per_pixel_slice`,
  `check_type`, `check_tiled`, the `fault_name` hook).
- **Gates:** `ci/gates.sh` (`bench`, `fuzz`, `test`); `ci/gates-selftest.sh` `v_bench_slowdown`
  edits the `pixel(...)` line of `one`: keep that line's text.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool.

- **The bench gate:** `BENCH_BASE=<merge base> sh ci/gates.sh bench` on your branch (it builds the
  base in its own worktree; about 4 minutes). Run it twice after the refactor commit and twice on
  the final branch, and quote all seven lines of each run.
- **The 1080p timing:** a scratch example (not committed) that times, best of 15, `apply_u16`
  and `apply_u8` on a contiguous 1920 x 1080 `Rgb` buffer, the strided form on the same image with
  stride 5,824 (64 samples of padding), and a row-by-row loop of the contiguous form, for a `D1`
  of 1,024 entries (`[x * x, x.sqrt(), 1 - x]`) and `Lut3d::identity(33)`, tetrahedral, strength
  1, each buffer restored from a copy before each repetition. The design probe's figures are in
  the spec's finding 2; yours go in `docs/benchmarks.md`.
- **The fuzz gate:** `FUZZ_TARGETS=apply FUZZ_SECONDS=300 sh ci/gates.sh fuzz` for the normal run,
  and the 60-second runs with and without `LUT_RS_FUZZ_FAULT=strided`. Do not source
  `ci/gates-selftest.sh` (about an hour).

### Decisions that apply

- `DEC-006`: the numeric contract the strided forms do not change (no new sentence).
- `DEC-010`: the bench suite, its digests and the same-job slowdown gate.
- `DEC-014`: the fuzz toolchain and `-malloc_limit_mb=2` (the strided mode allocates no more
  than the decoded buffer and a per-row copy).

### Constraints that apply

- `test-before-implementation`: T1 to T4 are written first and fail to compile or fail before the
  strided forms exist; the mutants show they bite.
- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

### Prior related work

- SPEC-019 and SPEC-020 (the apply checks and the integer definition), SPEC-027 (`raw_video`,
  `docs/video.md`), SPEC-034 and SPEC-035 (the fast paths, `one`, `run`, the inlining hints and
  signal `shared-definition-inlining`).

## Expected Deliverables

- **Tests first:** T1 to T4 written against the public names; the first commit says they do not
  compile yet (or fail) without the strided forms.
- **The refactor** (`Rows` internal plumbing, `check_rows`, `for_rows`, `apply_rows`, `drive`,
  `run_rows`, the `rows: Option<Rows>` parameters) in its own commit with every existing test
  green and every digest unchanged; then the two bench gate runs. STOP if any path is below 0.97
  in both runs.
- **The public forms** and the error variants; T1 to T4 green; T2 runs in the `test` gate's
  release line.
- **Fuzz:** the strided mode and the `strided` hook; the three host runs.
- **Nearest wrong behaviours:** M1 to M8 and M11, each a scratch edit at the place the table names,
  run against T1 to T4, the failing tests and their failure lines recorded, restored. M9 with the
  1080p timing; M10 with one bench gate run (or the bench's `run` mode against the merge base).
- **Bench:** the two final host gate runs, and the 1080p timing on the branch.
- **Docs:** as the spec's Outputs list.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`; `cargo build
  --no-default-features --target thumbv7m-none-eabi` and the wasm gates pass inside `just gates`.
- Push the branch. Do not open the PR.

## Out of Scope

- Any change to an output bit, a DEC-006 rule, `one`'s or `run`'s body, the fast paths' tables,
  threshold or `tables_pay`; a bench path; `raw_video`'s frame loop; planar or YUV layouts; a
  stride in bytes or a negative stride; `unsafe`, SIMD, threads or a dependency in `src/`.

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

- **Branch / PR:** `feat/spec-036-strided-apply`, pushed; no PR opened (the build prompt says not to).
- **Completed at:** 2026-12-26
- **All acceptance criteria met?** yes, except the two CI-only lines (the `bench` gate on both CPUs
  and the CI figures), which run in the PR and are recorded at ship. No STOP rule fired.
- **Commits** (`ace5e47..HEAD`):
  1. `bc4a0d5` test(SPEC-036): T1 to T4 for strided apply, written before the strided forms
  2. `7fed4fe` refactor(SPEC-036): the row loop in its own functions, contiguous loops untouched
  3. `2330841` feat(SPEC-036): apply_f32_strided, apply_u16_strided, apply_u8_strided and Rows
  4. `a7db24d` feat(SPEC-036): fuzz strided mode, docs and benchmark record
  5. one more commit with this handback and the timeline (the last on the branch).
- **Tests first.** `bc4a0d5` holds only `tests/apply_strided.rs` (and the timeline marker). At that
  commit `cargo test --test apply_strided --no-run` fails with 14 errors: `E0432` unresolved import
  `lut_rs::Rows`, `E0599` no method `apply_f32_strided`, `apply_u16_strided` and `apply_u8_strided`,
  and `E0599` no variant `Stride` or `RowsLength` on `ApplyError`. The refactor (`7fed4fe`) and the
  forms (`2330841`) came after it.
- **The refactor** (`7fed4fe`): `Rows`, `check_rows`, `for_rows`, `Cube::apply_line`
  (`#[inline(always)]`, the general loop's body moved, not changed), `Cube::apply_rows`
  (`#[inline(never)]`), `fast_u8::drive`, `run_rows` (`#[inline(never)]`), `fast_u8::apply_rows`,
  `fast_u16::apply_rows`, `rows: Option<Rows>` through `d3`, `d1` and `with_tables`; `one`, `run`
  and the pixel closures unchanged. It also carries the two `ApplyError` variants, because
  `check_rows` returns them (see Deviations). The full `cargo test --locked` was green with
  `tests/apply_strided.rs` set aside (it did not compile yet), digests unchanged.
- **T1 printed line:** `STRIDED cases=3600`. `tests/apply_strided.rs`: debug 0.36 s for the whole
  file (T1 0.359 s, T2 ignored in debug), release 0.18 s (T1 0.020 s, T2 included). T2 also passed
  under `wasm32-wasip1` in the release line.
- **`wasm-test` gate time**, before and after adding `--test apply_strided` to its release line:
  80.6 s and 79.0 s (both runs already ran `apply_strided` in the debug `cargo test` line; the
  release line adds 0.24 s of test time on wasmtime).

### The bench gate (`BENCH_BASE=ace5e47 sh ci/gates.sh bench`, Apple M4 Pro host)

After the refactor commit `7fed4fe`, run 1 then run 2 (path, base, head, ratio; all digests as on `main`):

```
tetrahedral_u16_rgb    MP/s      101.352     101.749   1.004  PASS   |  101.137  100.726  0.996 PASS
tetrahedral_u8_rgb     MP/s      139.605     142.071   1.018  PASS   |  139.659  141.592  1.014 PASS
tetrahedral_f32_rgb    MP/s      117.375     114.103   0.972  PASS   |  117.247  116.941  0.997 PASS
trilinear_u16_rgb      MP/s       38.842      38.891   1.001  PASS   |   38.537   38.472  0.998 PASS
trilinear_u8_rgb       MP/s       44.933      44.612   0.993  PASS   |   44.942   44.718  0.995 PASS
trilinear_f32_rgb      MP/s       43.383      43.401   1.000  PASS   |   43.254   43.561  1.007 PASS
parse_65               MB/s      282.854     276.526   0.978  PASS   |  280.876  281.815  1.003 PASS (report-only)
```

On the branch (final `src/`), run 1 then run 2:

```
tetrahedral_u16_rgb    MP/s      101.382     101.717   1.003  PASS   |  101.004  101.461  1.005 PASS
tetrahedral_u8_rgb     MP/s      140.108     140.749   1.005  PASS   |  138.710  139.877  1.008 PASS
tetrahedral_f32_rgb    MP/s      118.717     116.262   0.979  PASS   |  118.039  116.509  0.987 PASS
trilinear_u16_rgb      MP/s       39.317      39.201   0.997  PASS   |   39.023   39.046  1.001 PASS
trilinear_u8_rgb       MP/s       44.852      45.219   1.008  PASS   |   44.545   45.070  1.012 PASS
trilinear_f32_rgb      MP/s       44.084      43.915   0.996  PASS   |   43.954   43.915  0.999 PASS
parse_65               MB/s      286.783     284.032   0.990  PASS   |  280.750  279.250  0.995 PASS (report-only)
```

Every path is at or above 0.97 in every run. Recorded in `docs/benchmarks.md` "After SPEC-036".

### The nearest wrong behaviours

Each was a scratch edit in the file and place the spec's table names, run with `cargo test --release
--test apply_strided` (all four tests; T2 runs only in release), then restored (`git status` clean
after each). Failing tests and the first failure line:

| # | Failing tests | Failure line |
|---|---|---|
| M1 (`m.chunks(stride / channels)`) | T1, T2 | T1: `f32 cube 0 Rgb Trilinear strength 4 shape 3` (per-pixel, `pad 5 >= channels`) |
| M2 (chunk not cut to `..row`) | T1, T2, T3 | T3: `u16 padding 4` left 32761, right 7; T1: `f32 cube 0 Rgb Trilinear strength 0 shape 3` |
| M3 (stride checked only when `height > 1`) | T3 | `u16 error case 1: Rows { width: 3, height: 1, stride: 8 }` left `Ok(())`, right `Err(Stride { stride: 8, row: 9 })` |
| M4 (`needed = height * stride`) | T1, T2, T3 | T1: `unwrap()` on `RowsLength { len: 109, needed: 110 }` (a `tail` 0 shape); T3: `Rows { width: 2, height: 3, stride: 10 }` left `needed: 30`, right `needed: 26` |
| M5 (length checked before the stride) | T3 | `u16 error case 4: Rows { width: 3, height: 9, stride: 8 }` left `RowsLength { len: 20, needed: 73 }`, right `Stride { stride: 8, row: 9 }` |
| M6 (strength count `width`) | T1, T2, T3, T4 | T3: `StrengthLength { pixels: 2, found: 3 }`, right `{ pixels: 4, found: 3 }`; T1: `StrengthLength { pixels: 7, found: 35 }` |
| M7 (`.take(height)` dropped) | T1 | `f32 cube 0 Rgb Trilinear strength 0 shape 6` (`(4, 3, 2, 20)`) |
| M8 (`row` saturating) | T3 | `u16 error case 7: Rows { width: 18446744073709551615, height: 2, stride: 18446744073709551615 }` left `RowsLength { len: 20, needed: 18446744073709551615 }`, right `Stride { stride: ..., row: 18446744073709551615 }` |
| M11 (`Bgra` passed as `Rgba` in `run_rows`) | T1, T4 | T1: `u8 cube 0 Bgra Trilinear strength 0 shape 0` left `[129, 128, 252, 254]`, right `[255, 127, 130, 254]` |

Every one is caught by each test its row names (and by others besides: T2 and T4 also see M1, M2, M4
and M6, M11).

- **M9** (`pixels = rows.width` in `apply_u16_strided`, the table decision on one row): the 1080p
  `D1` `u16` strided figure went from 2.94 and 3.21 ms to 14.64 and 14.53 ms, the row-by-row figures
  (14.60 and 15.01 in the same runs); the `D3` identity 33 `u16` strided figure went from 19.8 ms to
  21.2 and 21.9 ms; `u8` figures unchanged. Measured, not a test.
- **M10** (`fast_u8::run` as one row of `for_rows`, for every call), one host gate run against
  `ace5e47`: `tetrahedral_u16_rgb` 0.955, `tetrahedral_u8_rgb` 0.927, `trilinear_u8_rgb` 0.836
  (`FAIL slower`), `tetrahedral_f32_rgb` 0.987, and `trilinear_u16_rgb`, `trilinear_f32_rgb` and `parse_65` 1.003 to 1.005 (so every other path is within 1.3% of the base). Measured, not a test.

### The 1080p timing (host, release, best of 15, ms, `Rgb`, stride 5,824, tetrahedral, strength 1)

| Table | `u16` contiguous | `u16` strided | `u16` row by row | `u8` contiguous | `u8` strided | `u8` row by row |
|---|---|---|---|---|---|---|
| `D1` 1,024 entries, run 1 | 2.97 | 3.21 | 15.05 | 1.17 | 1.07 | 2.98 |
| `D1` 1,024 entries, run 2 | 2.92 | 2.94 | 15.11 | 1.17 | 1.17 | 2.79 |
| `D3` identity 33, run 1 | 19.88 | 19.83 | 21.22 | 14.96 | 14.67 | 15.42 |
| `D3` identity 33, run 2 | 19.79 | 19.76 | 21.57 | 14.92 | 14.73 | 15.45 |

These two runs were not representative: the verify measured the `D1` `u16` ratio at 1.05 to 1.24, and the rework found the cause (see "Rework"; the figures there replace this table).

### The fuzz runs (`apply` target, host, `fuzz/Cargo.lock` unchanged)

- Normal run, `FUZZ_TARGETS=apply FUZZ_SECONDS=300 sh ci/gates.sh fuzz`, exit 0: `Done 28070 runs in 301
  second(s)`, `stat::average_exec_per_sec: 93`, `stat::new_units_added: 451`, `stat::peak_rss_mb: 385`
  (1,670 seed files; the strided mode is about one input in 16).
- With the hook, `FUZZ_SECONDS=60 LUT_RS_FUZZ_FAULT=strided`, exit 1: `strided property failed: the
  buffer is not the contiguous result row by row, with its padding and tail unchanged`, then
  `ERROR: libFuzzer: deadly signal`.
- Without the hook, `FUZZ_SECONDS=60`, exit 0: `Done 5834 runs in 61 second(s)`.

### Gate counts

`just gates` exit 0: `fmt`, `clippy`, `test`, `msrv`, `nostd`, `wasm-build`, `wasm-test`, `deny`,
`zero-deps`, `package`, `docs`, `agents` all ran; 155 `test result: ok` lines, 2,898 tests passed, 0
failed, 34 ignored (debug-only ignores that the release lines run); `agents: build cold read 37376
bytes in 4 files; verify cold read 37904 bytes in 4 files`. `just validate`: 39 artifacts valid, 176
parse. `just decisions-index --check`: up to date (15 decisions).

### Rework (after the verify punch list)

**Cause.** The `D1` `u16` strided call was 1.05 to 1.12 of the contiguous call (the verify saw up
to 1.24). `run_rows` is out of line and received the pixel closure as `&impl Fn`; the `u16` 1D
closure held references to the three table `Vec`s, so the row loop loaded each table's pointer
from memory for every lookup (disassembly: three extra loads per pixel; the contiguous loop keeps
the pointers in registers because `d1`'s locals are visible to the inlined `run`). The build's two
1080p runs happened to read 1.078 and 1.007 and passed. A single row, a stride equal to the row
and `#[inline(always)]` on `run_rows` were just as slow, so it was neither the padding, the row
count nor the call. Tried and not enough on their own: `for_rows` inlined; slices in the closure
(still through a reference); the closure by value (1.07 to 1.14).

**Fix** (`c3497c5`): `drive` and `run_rows` take the pixel closure by value (`+ Copy`; every pixel
closure captures only shared references and slices), and `fast_u16::d1`'s uniform-strength
closure captures the tables' slices by value. `one`, `run` and the general loop are unchanged.
Side effect: the `D3` strided figures are 3% to 7% above contiguous (they were within 2%, `D3`
`u8` 3% faster).

**1080p figures, ten alternating runs per harness style on the fixed code** (contiguous first on
even runs, strided first on odd runs, best of 15 each; ranges over the ten runs; ms, ratio
strided/contiguous). Restore outside the timer / inside the timer:

| Cell | Contiguous | Strided | Ratio, restore outside | Ratio, restore inside |
|---|---|---|---|---|
| `D1` `u16` | 2.93 to 3.02 / 3.11 to 3.27 | 2.74 to 2.88 / 2.92 to 3.03 | 0.914 to 0.960 | 0.918 to 0.965 |
| `D1` `u8` | 1.14 to 1.21 / 1.27 to 1.30 | 1.21 to 1.22 / 1.22 to 1.30 | 1.004 to 1.071 | 0.940 to 1.017 |
| `D3` `u16` | 20.39 to 20.78 / 20.56 to 21.03 | 21.26 to 21.68 / 21.35 to 21.81 | 1.031 to 1.048 | 1.031 to 1.048 |
| `D3` `u8` | 15.49 to 15.63 / 15.38 to 15.81 | 16.45 to 16.61 / 16.38 to 16.82 | 1.056 to 1.065 | 1.048 to 1.066 |

Before the fix, the same harness (restore outside, 10 runs, code of `a7db24d`): `D1` `u16` ratio
1.050 to 1.119 (2 of 10 above 1.10), the other three cells 0.955 to 1.037. After the fix every cell
is within 10% in all 20 runs (largest 1.071).

**Bench gate, two host runs on `c3497c5` against `ace5e47`** (ratio, run 1 / run 2):
`tetrahedral_u16_rgb` 0.999 / 1.003, `tetrahedral_u8_rgb` 0.993 / 1.001, `tetrahedral_f32_rgb`
0.982 / 0.989, `trilinear_u16_rgb` 0.994 / 0.997, `trilinear_u8_rgb` 1.003 / 1.001,
`trilinear_f32_rgb` 1.001 / 0.999, `parse_65` 0.991 / 1.001 (report-only); both `bench: PASS`.
Absolute figures are in `docs/benchmarks.md` "After SPEC-036".

**Tests after the fix:** `cargo test --locked` green; `tests/apply_strided.rs` 4 passed in release;
M1 to M8 and M11 re-run on the fixed code, each failing the same tests as before (M1: T1, T2; M2:
T1, T2, T3; M3: T3; M4: T1, T2, T3; M5: T3; M6: T1, T2, T3, T4; M7: T1; M8: T3; M11: T1, T4), tree
restored each time. `just gates` exit 0 on the fixed tree (all twelve gates; 155 test-result lines, 2,898 passed, 0 failed, 34 ignored in debug).

Other corrections: the M10 sentence now reads the same in `docs/benchmarks.md` and above
(`tetrahedral_f32_rgb` 0.987, the other three 1.003 to 1.005; the earlier "within 1.5%" and
"within 0.5%" were both true of different sets and are replaced by the figures); reflection Q4 is
`actionability` (Q1 names two things the handoff never said: where the error variants go, and that
no `src/` edit is allowed during a bench run).

### Cost self-report

- **Tokens (total):** null, for the orchestrator to re-sum from the transcript (basis `transcript`).
- **Estimated USD:** null.
- **Duration (minutes):** about 150 (most of it the bench gate, fuzz and `just gates` runs).
- **Source of the number:** none available inside the session.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The `ApplyError::Stride` and `RowsLength` variants (and their `Display`) are in the refactor
    commit, not the public-forms commit, because `check_rows` returns them and the refactor has to
    compile. `check_rows` carried `#[allow(dead_code)]` in that commit only; the next commit removed it.
  - `Cube::apply_line` is the existing general loop moved into an `#[inline(always)]` private
    function, as the spec's code shape says; the `u8` and `u16` `apply` now call `apply_rows(..,
    None, ..)`, and the `u16` general-path fallback for `None` calls `apply_line` directly instead of
    `apply_samples` (which would check the buffer a second time; the result is the same).
  - T1's per-pixel strengths add `i * 1e-4` to every value in [0, 1] (the spec says "in-range
    values"), so a strength of 0.0 only occurs at `i = 0`; `Uniform(0.0)` covers the zero strength.
  - M10 was run as a scratch edit that wraps `fast_u8::run`'s loop in `for_rows` as one row, the
    spec's "finding 1's first shape"; its ratios (0.955, 0.927, 0.836) are worse than the probe's
    0.95 on the tetrahedral paths and also fail `trilinear_u8_rgb`.
  - The `wasm-test` "before" time was taken with `tests/apply_strided.rs` already in the tree (it
    runs in the debug line anyway), so it measures only the release line's addition.
- **Follow-up work identified:** none.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Which commit the error variants belong to: the refactor needs `check_rows`, which returns them,
   so they cannot wait for the public-forms commit. Also, the bench gate builds the working tree, so
   no `src/` edit can happen while a gate run is in flight; the prompt could say so.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The `indexing_slicing` and `arithmetic_side_effects` denies shaped the code (`get_mut`,
   `saturating_*`), and the spec's notes already named them.

3. **If you did this task again, what would you do differently?**
   — Script the mutant runs from the start (one Python edit-run-restore loop covered M1 to M8 and
   M11 in one call) and start the final bench runs earlier, since nothing else can touch `src/`
   while they run.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — actionability
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
