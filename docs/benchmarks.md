# Benchmarks

The throughput suite lives in `bench/`, a separate unpublished crate (`lut-rs-bench`) that
depends on `lut-rs` and nothing else, as `fuzz/` does (DEC-014). It uses `std::time::Instant` and
no external crate (DEC-001), and forbids `unsafe`. It is built with the default release profile and
no `RUSTFLAGS`, so it measures what a user's release build gets. The decisions behind it are
DEC-010 (benchmarks in v0.1 and the regression gate) and the brief's "Performance" section.

## The workload

Fixed and deterministic, so two runs on any machine do the same work.

- **Table.** `Lut3d::bake(33, Domain::default(), f)` with
  `f([r, g, b]) = [g * g, r * 0.7 + b * 0.3, (1.0 - r) * b]`.
- **Pixels.** 1,000,000 RGB pixels (3,000,000 samples). The `u16` samples come from xorshift64 with
  seed 12345 (one step per sample, the low 16 bits). The `u8` buffer is each `u16` sample shifted
  right by 8, and the `f32` buffer is each `u16` sample divided by 65535.0.
- **Paths**, in this order: `tetrahedral_u16_rgb`, `tetrahedral_u8_rgb`, `tetrahedral_f32_rgb`,
  `trilinear_u16_rgb`, `trilinear_u8_rgb`, `trilinear_f32_rgb`, `parse_65`. The apply paths use
  `Layout::Rgb` and `Strength::Uniform(1.0)`.
- **`parse_65`.** A 65-cubed table of the same function, written with `Precision::Fixed(6)` in the
  Adobe dialect (7,414,890 bytes), parsed with `ParseOptions::default()`.
- **Timing.** Per path, one untimed warm-up and 7 timed repetitions; the value is the best
  repetition. Each apply repetition copies the pristine buffer into a work buffer before the clock
  starts and times one `apply_*` call through `std::hint::black_box`. Apply rates are in
  megapixels/s, the parse rate in MB/s of input.
- **Output digest.** FNV-1a 64 over the little-endian bytes of the last repetition's output (for
  the parse, over the `f32` bits of the parsed table). The unit tests of `bench/src/workload.rs`
  pin the digests of the inputs and of the seven outputs, on both architectures in CI.

`lut-rs-bench run` prints one line per path, `<path>\t<rate>\t<unit>\t<digest>`, and nothing else.

## Running it

```sh
just bench                                  # one run of the workload on the working tree
BENCH_BASE=origin/main ./ci/gates.sh bench  # the regression gate: this tree against a base commit
```

## The regression gate: same-job A/B

`ci/gates.sh bench` needs `BENCH_BASE`, a commit. It builds the base commit and the working tree
on the same machine and runs them interleaved, five rounds (odd rounds run the base first, even
rounds the head first). Then `lut-rs-bench compare` takes each path's median rate on each side and
**fails the run if any path's head median is below 0.90 of its base median**, or if any output
digest differs. The one exception is `parse_65`, whose speed is report-only: it is measured and
printed but does not fail the run (see "Decision, 2026-12-17" below); its output is still gated. A digest that differs between the rounds of one side fails as "nondeterministic",
a path that vanished fails as "missing", and a new path is reported as "new, no baseline". At
exactly 0.90 a path passes. The decision is a pure function in `bench/src/compare.rs`, with its own
unit tests.

The base is built from a detached worktree of `BENCH_BASE` with the head's `bench/` sources copied
in, so both binaries run the same workload code and the base commit needs no bench crate of its own.

**Why same-job A/B and not a stored baseline.** Hosted runners differ in hardware between jobs, and
absolute throughput of the same code swung between 4% and 65% within and between runs on the design
host, so a gate against a stored number would need a threshold of at least 25%. Two builds of
identical code, run interleaved in one process on one machine, agreed within about 1%. The
measured numbers below are recorded for reporting only: the gate never compares against them.

In CI the `bench` job runs on x86_64 and aarch64 for every pull request that changes more than
docs. On a pull request the base is the base branch's tip; on a push to main it is the commit
before the push. The gate self-test (`ci/gates-selftest.sh`) shows it red three times, each beside
a passing control:
- `bench-slowdown` (every pixel goes through the per-pixel code twice) fails all six apply paths as
  slower and not `parse_65` (whose speed is report-only; see below).
- `bench-bit-moved` (every `u16` result code below 65535 is one higher) fails `tetrahedral_u16_rgb`
  and `trilinear_u16_rgb` as "output changed". The case checks those two rows and that the gate
  failed, not an exact path count, so a noisy third path does not fail the self-test. On any failed
  case the self-test prints the comparison table.
- `bench-check-fails` (the workload applies with `Layout::Rgba`) passes the comparison, because both
  sides run the head's bench sources, and still fails the gate on the bench crate's pinned unit tests.
  A failed fmt, clippy or unit-test check is recorded, the comparison still runs so its report prints,
  and the gate fails at the end.

## Recorded measurements

Medians of the head side's five rounds in one gate run, each round the best of 7 repetitions. These
are reports, not baselines. The CI figures are from the first green `bench` jobs of SPEC-023 (commit `569729b`), 2026-12-11; the host figures are from the same code the same day.

| Path | Unit | Host (Apple M4 Pro) | x86_64 runner | aarch64 runner |
|---|---|---|---|---|
| `tetrahedral_u16_rgb` | MP/s | 30.5 | 20.8 | 18.3 |
| `tetrahedral_u8_rgb` | MP/s | 30.4 | 20.7 | 18.6 |
| `tetrahedral_f32_rgb` | MP/s | 35.5 | 24.9 | 20.2 |
| `trilinear_u16_rgb` | MP/s | 35.2 | 23.4 | 17.0 |
| `trilinear_u8_rgb` | MP/s | 34.8 | 23.4 | 17.5 |
| `trilinear_f32_rgb` | MP/s | 39.7 | 30.6 | 19.4 |
| `parse_65` | MB/s | 271.4 | 196.5 | 143.4 |

- **x86_64 runner:** `ubuntu-latest`, Intel Xeon 6975P-C for the figures above. It is a shared
  server VM, not the brief's "recent x86-64 desktop", so it is a floor for that row of the brief's
  table, not the desktop figure. `ubuntu-latest` does not pin a CPU: four runs on 2026-12-11 drew four,
  and tetrahedral `u16` (identical apply code) measured:

  | CPU | Run | Tetrahedral `u16` MP/s |
  |---|---|---|
  | AMD EPYC 7763 | 48753528490 | 14.2 |
  | Intel Xeon Platinum 8573C | 48836373603 | 19.2 |
  | Intel Xeon 6975P-C | 48746718004 | 20.8 |
  | AMD EPYC 9V45 | 48761981783 | 24.0 |

  So compare absolute x86_64 figures only between runs on the same CPU model (each `bench` job logs
  it), or use the gate's ratios, which come from one machine. The aarch64 runner drew Neoverse-N2 in
  every SPEC-023 run; it drew a Neoverse-V3 once during SPEC-024 (below), so it is not pinned either.
- **aarch64 runner:** `ubuntu-24.04-arm`, Neoverse-N2 in SPEC-023's runs.
- **Host:** the build machine (Apple M4 Pro), with other work running, so its timings fluctuate.

### Against the brief's targets

| Target (brief, "Performance") | Result | Met? |
|---|---|---|
| Tetrahedral `u16` RGB at least 50 MP/s on one x86-64 core | 20.8 MP/s on the x86_64 runner's Xeon 6975P-C; 14.2 to 24.0 across the four runner CPUs seen (host: 30.5) | **Not met** |
| aarch64: reported, target set after the first run | 18.3 MP/s on the aarch64 runner | Reported |
| `f32` path within 2x of `u16` | tetrahedral `f32` 24.9 against `u16` 20.8 on x86_64; faster than `u16` on all three machines | Met |
| Parse a 65-cubed file: reported | 196.5 MB/s on x86_64 (7.4 MB in about 38 ms) | Reported |

The 50 MP/s target is reported only: the gate never fails on it. It is the measurement SPEC-024
optimises against, and the question `throughput-target` in `guidance/questions.yaml` stays open
until then.

## After SPEC-024

SPEC-024 evaluates tetrahedral interpolation from the four corners it uses (`c000`, the two middle
corners of the path and `c111`, through one base index and the strides 1, `N` and `N * N`) and
chooses the tetrahedron from a constant 8-entry case table indexed by the three fraction
comparisons, with no data-dependent branch. Weights, sum and their order are unchanged, so no output
bit moved: every pinned digest, including the bench crate's, passed on both architectures. Trilinear
and the `apply_*` loop are unchanged. An attempt to lift the dispatch out of the pixel loop gained
2% on the host's tetrahedral `u16` (under the 3% bar) and was dropped.

Head medians of the `bench` jobs of pull request #122, from code commit `7a9c7a9` on (later commits
change documentation only, so every run below measures the same code), 2026-12-11 and 2026-12-12. The job is `ubuntu-latest` with a CPU the runner draws; the gate
ratio is head over base from the same job.

### Per CPU, tetrahedral `u16` against 50 MP/s

| Runner CPU | Run, job | Head median MP/s | Head/base | At least 50? |
|---|---|---|---|---|
| AMD EPYC 9V74 | 48893375233, 150365530430 | 33.7 | 1.987 | No |
| Intel Xeon Platinum 8573C | 48893375233, 150390686676 | 28.5 | 1.724 | No |
| AMD EPYC 9V74 | 48893375233, 150391131534 | 33.7 | 1.978 | No |
| AMD EPYC 9V74 | 48893375233, 150391572555 | 33.8 | 1.990 | No |
| AMD EPYC 7763 | 48893375233, 150391994757 | 27.6 | 1.967 | No |
| AMD EPYC 9V45 | 48904128235, 150402680638 | 43.2 | 1.887 | No |
| AMD EPYC 9V45 | 48904128235, 150442804455 | 42.2 | 1.891 | No |
| AMD EPYC 7763 | 48932802551, 150499046713 | 27.7 | 1.965 | No |
| Neoverse-N2 (aarch64) | 48893375233, 150365530435 | 37.3 | 2.052 | not a target |
| Neoverse-V3 (aarch64) | 48932802551, 150499046737 | 46.3 | 2.314 | not a target |
| Apple M4 Pro (host) | local gate | 93.9 | 2.859 | not a target |

The target is **not met** on any x86_64 CPU seen: four models, from 27.6 MP/s (AMD EPYC 7763) to
43.2 (AMD EPYC 9V45), a gain of 1.7x to 2.0x over the same-job base on each. The same code gives 2.9x on the host, so the host's
ratio does not carry over to these runners. The job ids are those of the run's attempts: each
re-run of the x86_64 `bench` job drew its own machine.

**Decision, 2026-12-11.** The user dropped the 50 MP/s target (DEC-010 amended). This table is the v0.1
throughput record, and the same-job slowdown gate is the only ongoing check; no absolute figure is
gated, because the runner's CPU is not fixed.

### `parse_65` on the AMD EPYC 9V45

After the documentation commits, the x86_64 `bench` job of run 48904128235 drew an AMD EPYC 9V45
twice (attempts 1 and 2) and failed both times on `parse_65`: head over base 0.888 and 0.885. Attempt 1's
sides were steady across their five rounds (base 261 to 276 MB/s, head 231 to 234; medians 262.4 and
233.0), and attempt 2's medians were 256.9 and 227.3, so it is not noise between rounds. It is not a parser change either: built for `x86_64-unknown-linux-gnu` with the
runner's compiler (rustc 1.100.1), every parse function of the library has the same instructions at
base `03d8dbd` and head `15b5978`. What changed is the evaluation code beside it (`Lut3d::eval` grew
from 12 to 474 instructions, `eval_with` and the two `eval` helpers were inlined into it), which moves
the unchanged parser, and the standard library's `f32` parsing it calls, to other addresses in the one
`lut-rs-bench` binary. The EPYC 9V45 is sensitive to that placement; the six other x86_64 jobs and the
aarch64 jobs of the same code measured `parse_65` at 1.00 to 1.07. The same placement effect shows on
the Apple M4 Pro host, about 6% (verify: 0.928 and 0.940, with identical parse functions in the
`aarch64-apple-darwin` build).

This is a known limit of the gate: on some CPUs it cannot tell a change in where unchanged code
sits from a real slowdown, by about 11% on `parse_65`. Until 2026-12-17, a red `parse_65` on a change
that did not touch the parser was checked against the parser's machine code before it was believed;
since then its speed is report-only (below). Linking the
parse path into its own binary did not remove the effect on Linux (6 of 21 parser symbols still
moved when evaluation code grew), and pinning the link order would tie the bench to one linker, so
the gate was left as it was, and SPEC-024 went ahead on this finding even where its x86_64 `bench`
check was red (user decision 2026-12-12).

**Decision, 2026-12-17.** `parse_65` raised false alarms twice more (PATCH-001, SPEC-027, run
49607291073: 0.897 with no library or bench change), so its speed is now report-only (DEC-010
amended, PATCH-002). The gate still measures it and prints its ratio, rendered `PASS slower
(report-only)` when it is under 0.90, and the report names the report-only paths. A changed output,
nondeterminism or a missing `parse_65` still fails the gate; only "slower" stops counting. Every other
path keeps the 0.90 threshold. The list is `REPORT_ONLY` in `bench/src/compare.rs`. A spec that
changes the parser must remove `parse_65` from that list (or give it a threshold) as part of the
spec, so the change is gated.

Tetrahedral `u16` on the EPYC 9V45: 43.2 and 42.2 MP/s (1.89x), under the dropped 50 MP/s figure
like the other x86_64 CPUs.

### Gate ratios, head over base, every path

| Path | EPYC 9V74 (run 1) | Xeon 8573C | EPYC 7763 | Neoverse-N2 | Host |
|---|---|---|---|---|---|
| `tetrahedral_u16_rgb` | 1.987 | 1.724 | 1.967 | 2.052 | 2.859 |
| `tetrahedral_u8_rgb` | 1.979 | 1.751 | 1.964 | 2.051 | 2.758 |
| `tetrahedral_f32_rgb` | 2.525 | 2.618 | 2.275 | 2.367 | 3.036 |
| `trilinear_u16_rgb` | 0.977 | 1.013 | 0.987 | 1.137 | 1.009 |
| `trilinear_u8_rgb` | 0.952 | 1.020 | 0.993 | 1.124 | 1.003 |
| `trilinear_f32_rgb` | 0.909 | 1.021 | 0.976 | 1.158 | 1.010 |
| `parse_65` | 1.003 | 1.071 | 1.002 | 1.025 | 1.020 |

Trilinear and parse did not change; their ratios are the gate's noise, and none is below the 0.90
threshold. Tetrahedral `f32` reaches 50.4 to 51.8 MP/s on the EPYC 9V74 and the Xeon 8573C and 37.3
on the EPYC 7763; the `u16` path is slower than `f32` by the cost of the integer conversion (three
divisions on the way in and the quantiser on the way out), which this spec leaves as it is.

## After SPEC-034

SPEC-034 tables the steps of `apply_u8` that read one channel (the conversion, a shaper's 1D step,
the domain mapping and the cell, or a 1D table's whole output) once per call for the 256 sample
values, and looks them up per pixel (`src/fast_u8.rs`); the interpolation, blend and quantiser are
the general path's own functions. No output bit moved: every bench digest below is the one on `main`
(`tetrahedral_u8_rgb` `0x0d0116f1d1ab0c3e`, `trilinear_u8_rgb` `0x993e868c46c0a7c1`, the others
unchanged). `apply_u8` equals the definition on all 2^24 RGB inputs for the 58 accepted corpus tables
(`just u8-exhaustive`, 348 cases).

The refactor that gives the general and fast paths one definition of each step first moved the
inlining of the shared `apply_*` loops: `tetrahedral_u16_rgb` and `tetrahedral_f32_rgb` fell about
25% on the host (a 10% loss fails the gate). Inline hints on the evaluation steps and one arm per
interpolation in `Lut3d::eval` restored them; the figures below are after that.

Host figures (Apple M4 Pro, release, `cd bench && cargo run --release --locked -- run`), from the
independent verify (HANDOFF-103): two runs each on clean worktrees of the merge base (`de797d3`,
identical to `main` in code) and the branch (`ac37aa9`), alternated, MP/s. Every digest was the same on
all four runs.

| Path | `main` run 1 | `main` run 2 | SPEC-034 run 1 | SPEC-034 run 2 | Ratio (run 1, run 2) |
|---|---|---|---|---|---|
| `tetrahedral_u8_rgb` | 92.2 | 91.3 | 133.8 | 134.9 | 1.45, 1.48 |
| `trilinear_u8_rgb` | 37.5 | 37.9 | 44.9 | 44.6 | 1.20, 1.18 |
| `tetrahedral_u16_rgb` | 94.8 | 94.5 | 96.2 | 95.8 | 1.01, 1.01 |
| `tetrahedral_f32_rgb` | 117.1 | 116.2 | 117.4 | 116.8 | 1.00, 1.01 |
| `trilinear_u16_rgb` | 38.1 | 37.9 | 37.9 | 38.1 | 0.99, 1.01 |
| `trilinear_f32_rgb` | 42.2 | 42.5 | 42.7 | 42.4 | 1.01, 1.00 |

CI, the pull request's same-job A/B `bench` jobs (head over base, run 51859830430 on #172, base
`9266bff`, the merge of the design PR, identical in code to `de797d3`); both passed the gate:

| Path | x86_64, AMD EPYC 9V45 (job 160332136187) | aarch64, Neoverse-N2 (job 160332136183) |
|---|---|---|
| `tetrahedral_u8_rgb` | 1.743 | 1.397 |
| `trilinear_u8_rgb` | 1.094 | 1.051 |
| `tetrahedral_u16_rgb` | 1.024 | 0.969 |
| `trilinear_u16_rgb` | 1.000 | 0.965 |
| `tetrahedral_f32_rgb` | 1.005 | 0.966 |
| `trilinear_f32_rgb` | 0.997 | 0.964 |

On aarch64 every `u16` and `f32` path ran about 3.5% slower with no change to its own code: inside the
gate's 10%, but consistent across the four paths. It is the cost of the shared definitions under that
CPU's inlining, and the margin a later change to `src/model/lut3d.rs` has left there.

## After SPEC-035

SPEC-035 gives `apply_u16` a table path (`src/fast_u16.rs`). For a buffer of at least 262,144
pixels it computes the steps that read one channel (the shaper, the domain mapping and the cell, or
a 1D table's whole output) once per call for the 65,536 sample values into tables on the heap (at
most 960 KiB, freed before the call returns), and looks them up per pixel. The pixel loop is the
`u8` path's (`fast_u8::run`). No output bit moved: every bench digest below is the one on `main`.

Which bodies take the tables depends on the target, because the same tables were faster on some
CPUs and slower on others (`fast_u16::tables_pay`, pinned by the unit test
`tables_pay_as_measured`):

| Body | Apple targets | Other targets |
|---|---|---|
| `D1` | tables | tables |
| `Shaped` | tables | general path |
| Plain `D3`, tetrahedral | tables | general path |
| Plain `D3`, trilinear | general path | general path |

The output bits are the same either way. The split is `cfg!(target_vendor = "apple")`, decided at
compile time; Apple speed came first (user decision 2026-12-26). CI's bench runs on Linux, so it
measures the general path for every 3D body, and only a host bench measures the Apple arm.

**The measurements.** Same-job A/B, five interleaved rounds, 2^20 random pixels, ratio of the
table path to the general path. The first column is the host; the others are CI's bench jobs on a
throwaway branch (`exp/spec-035-table-bench`, run 52014256508) that added four `u16` paths to the
bench and compared the SPEC-035 code against the same bench on `main`. The plain `D3` row on the CI
CPUs is PR #174's first CI run (run 52006922779), where the table path was used for it.

| Path | Apple M4 Pro (host) | AMD EPYC (x86_64) | Neoverse-N2 (aarch64) |
|---|---|---|---|
| plain `D3`, tetrahedral (`tetrahedral_u16_rgb`) | 1.035 to 1.066 | 0.919 (EPYC 7763) | 0.516 |
| `Shaped`, tetrahedral | 1.64 | 1.579 (EPYC 9V74) | 0.800 |
| `Shaped`, trilinear | 1.41 | 1.305 | 0.865 |
| `D1`, uniform strength 0.75 | 4.6 | 7.013 | 5.910 |
| `D1`, per-pixel strength | 2.46 | 2.128 | 1.819 |

The experiment's bodies: the bench's 33-node table, and a 1024-entry curve `[t^2, sqrt(t), 1 - t]`
alone (`D1`) and as that table's shaper (`Shaped`); the per-pixel slice cycles 0, 1/6, ..., 1. The
host figures for the four extra paths are single runs of the experiment branch's two commits.

The likely cause of the 3D losses is the cache: the cell tables (960 KiB) are read next to the
cube's own table (421 KiB at 33 nodes), which the N2's 1 MiB per-core L2 does not hold together,
while the M4 Pro's large shared L2 does. x86_64 is mixed (the EPYC 9V74 gained on `Shaped`, the
EPYC 7763 lost on plain `D3`; GitHub's runners vary between them), so it takes the general path
too. This was not probed further.
A `D1` body has no 3D table beside its tables, and gains on every CPU. The Apple figures are from
one Mac; two more are a follow-up.

Two things to know when changing this code:

- `one` and `run` in `src/fast_u8.rs` are `#[inline(always)]`. Without it, once the `u16` path
  instantiated them too, the `u8` and `u16` instances sat in one codegen unit and shared one copy of
  `Lut3d::corners`, which then had two call sites and stopped being inlined (LLVM's inline remark:
  cost 500, threshold 325). `trilinear_u8_rgb` lost 15% in the same-job A/B bench (0.845, a gate
  failure). With the hint each instance is inlined into its own `d3` and `trilinear_u8_rgb` is back
  within 2% of the merge base. On Apple the `tetrahedral_u16_rgb` gain depends on it too (0.989
  without the hint, in verify).
  It settles an LLVM inlining decision, so the bench gate on each CI CPU is what checks it.
- The shared-loop refactor alone (commit `181209a`, before the `u16` path) was within 3% of the
  merge base on every path in both host runs.

CI's same-job A/B of the final code (commit `4fa3fbe` against the merge base `314bbaf`, PR #174,
run 52021627558) measured every path within noise on both CPUs. On Linux every bench path is a plain
`D3` body, so both runs measure the general path; the Apple-only tables are measured on the host
only.

| Path | x86_64 (AMD EPYC 7763) | aarch64 (Neoverse-N2) |
|---|---|---|
| `tetrahedral_u16_rgb` | 0.990 | 1.014 |
| `tetrahedral_u8_rgb` | 1.005 | 1.016 |
| `tetrahedral_f32_rgb` | 0.996 | 1.009 |
| `trilinear_u16_rgb` | 0.999 | 0.999 |
| `trilinear_u8_rgb` | 1.017 | 1.031 |
| `trilinear_f32_rgb` | 1.003 | 1.001 |
| `parse_65` | 0.978 | 0.993 |

### The design probe, per body

Measured at design time with a prototype in a scratch copy of the crate (never committed; a plain
port of `src/fast_u8.rs` with the tables in `Vec`s, then the layout this spec kept: `u8` cell
indices and `f32` fractions in separate tables, the conversion `v / 65535.0` per pixel, no `x`
table), on 1 MP buffers (8 MP gave the same ratios within 0.03), same host, MP/s, general to
table path:

| Body, interpolation | Random pixels | Smooth gradient |
|---|---|---|
| `D3`, tetrahedral | 100.4 to 107.4 (1.07x) | 104.7 to 144.1 (1.38x) |
| `D3`, trilinear | 40.5 to 38.8 (0.96x) | 48.1 to 45.1 (0.94x) |
| `Shaped`, tetrahedral | 60.2 to 103.5 (1.72x) | 62.2 to 138.3 (2.22x) |
| `Shaped`, trilinear | 27.4 to 38.8 (1.42x) | 32.9 to 45.4 (1.38x) |
| `D1`, uniform strength (the `out` table) | 141.4 to 646.5 (4.57x) | 151.7 to 1041.8 (6.87x) |

The threshold, fast over general on random pixels, tetrahedral at strength 1:

| Pixels | 8,000 | 16,000 | 32,000 | 64,000 | 128,000 | 256,000 |
|---|---|---|---|---|---|---|
| `D3` | 0.26 | 0.46 | 0.65 | 0.77 | 0.91 | 0.98 |
| `D1` | 0.14 | 0.28 | 0.53 | 1.00 | 1.80 | 2.83 |
| `Shaped` | 0.18 | 0.46 | 0.73 | 1.04 | 1.38 | 1.50 |

One threshold of 2^18 = 262,144 pixels keeps every body at or above about break-even on random
pixels. These are prototype figures; CI's per-CPU figures for the built module are added when the
spec ships.

## After SPEC-036

SPEC-036 adds `apply_f32_strided`, `apply_u16_strided` and `apply_u8_strided`: a buffer of `height`
rows of `width` pixels, each row starting `stride` samples after the one before. No output bit
moved: every bench digest is the one on `main` (`tetrahedral_u16_rgb` `0x353f4099f57318e3`,
`tetrahedral_u8_rgb` `0x0d0116f1d1ab0c3e`, `tetrahedral_f32_rgb` `0xac9f0e2031ec8e83`,
`trilinear_u16_rgb` `0x045b8bdd977e2637`, `trilinear_u8_rgb` `0x993e868c46c0a7c1`,
`trilinear_f32_rgb` `0xc3ea4cfabaebe202`, `parse_65` `0xa1b7c5a5d0b8fb0c`); the gate checks them. A
strided call has no bench path: the 1080p timing below is a host record.

### The row loop is its own function (design probe)

A prototype in a scratch worktree of `origin/main` at `ffa04c4` (never pushed) first made every
`apply_*` one row loop, the contiguous call being one row, in `fast_u8::run` and
`Cube::apply_samples`. Every test passed, but in two host gate runs against `ffa04c4`
`tetrahedral_u16_rgb` was 0.957 and 0.959 and `tetrahedral_u8_rgb` 0.952 and 0.952: a real loss,
inside the gate (a control with only the new error variants measured at `main`'s rates). Two other
shapes lost the same: a row iterator with no closure (96.9 and 133.9 MP/s against `main`'s 102.6
and 142.8 in the bench's `run` mode), and a flat branch for one row beside the row loop in the same
function (93.8 and 135.4). LLVM's inline remarks show the same decisions for `Lut3d::corners`,
`interpolate` and the pixel closures in all of them, so the cost is in the loop's code generation,
not a missed inline. The shape that holds keeps `fast_u8::run` and the general pixel loop as they
were and puts the row loop in its own `#[inline(never)]` functions that call them once per row
(`fast_u8::run_rows`, `Cube::apply_rows`, reached through `fast_u8::drive`). Probe figures, two
host gate runs against `ffa04c4`: every path 0.984 to 1.019. This is signal
`shared-definition-inlining` (N=2) again.

The build repeated the shape-that-loses as a mutant (M10: `fast_u8::run` as one row of
`for_rows`, scratch edit, one host gate run against the merge base): `tetrahedral_u16_rgb` 0.955,
`tetrahedral_u8_rgb` 0.927 and `trilinear_u8_rgb` 0.836 (a gate failure), `tetrahedral_f32_rgb` 0.987, and
`trilinear_u16_rgb`, `trilinear_f32_rgb` and `parse_65` 1.003 to 1.005 (within 1.3% of the base).

### The host gate, after the refactor commit and on the branch

`BENCH_BASE=ace5e47 sh ci/gates.sh bench` on the Apple M4 Pro host (`ace5e47` is the merge base,
`main` after the design PR; identical in code to `ffa04c4`). Ratio is head over base; MP/s, and MB/s
for `parse_65` (speed report-only).

After the refactor commit (`7fed4fe`: `Rows`, `check_rows`, `for_rows`, `Cube::apply_rows`,
`fast_u8::drive` and `run_rows`, the `rows` parameter; `one`, `run` and the general pixel loop
unchanged; no public strided method yet):

| Path | Run 1 base | Run 1 head | Run 1 ratio | Run 2 base | Run 2 head | Run 2 ratio |
|---|---|---|---|---|---|---|
| `tetrahedral_u16_rgb` | 101.352 | 101.749 | 1.004 | 101.137 | 100.726 | 0.996 |
| `tetrahedral_u8_rgb` | 139.605 | 142.071 | 1.018 | 139.659 | 141.592 | 1.014 |
| `tetrahedral_f32_rgb` | 117.375 | 114.103 | 0.972 | 117.247 | 116.941 | 0.997 |
| `trilinear_u16_rgb` | 38.842 | 38.891 | 1.001 | 38.537 | 38.472 | 0.998 |
| `trilinear_u8_rgb` | 44.933 | 44.612 | 0.993 | 44.942 | 44.718 | 0.995 |
| `trilinear_f32_rgb` | 43.383 | 43.401 | 1.000 | 43.254 | 43.561 | 1.007 |
| `parse_65` | 282.854 | 276.526 | 0.978 | 280.876 | 281.815 | 1.003 |

On the branch (the strided forms, the fuzz mode and the docs; the `src/` of the final commit):

| Path | Run 1 base | Run 1 head | Run 1 ratio | Run 2 base | Run 2 head | Run 2 ratio |
|---|---|---|---|---|---|---|
| `tetrahedral_u16_rgb` | 101.382 | 101.717 | 1.003 | 101.004 | 101.461 | 1.005 |
| `tetrahedral_u8_rgb` | 140.108 | 140.749 | 1.005 | 138.710 | 139.877 | 1.008 |
| `tetrahedral_f32_rgb` | 118.717 | 116.262 | 0.979 | 118.039 | 116.509 | 0.987 |
| `trilinear_u16_rgb` | 39.317 | 39.201 | 0.997 | 39.023 | 39.046 | 1.001 |
| `trilinear_u8_rgb` | 44.852 | 45.219 | 1.008 | 44.545 | 45.070 | 1.012 |
| `trilinear_f32_rgb` | 44.084 | 43.915 | 0.996 | 43.954 | 43.915 | 0.999 |
| `parse_65` | 286.783 | 284.032 | 0.990 | 280.750 | 279.250 | 0.995 |

Every path is at or above 0.97 in both runs of both tables (the lowest is `tetrahedral_f32_rgb`:
0.972 in the first run after the refactor, and 0.997 in the second).

### The 1080p timing

A scratch program (not committed), release, the host: a contiguous 1920 x 1080 `Rgb` buffer, the
same image with a stride of 5,824 samples (64 samples of padding) through the strided form, and a
loop of the contiguous form over the same padded rows, tetrahedral, strength 1; best of 15
repetitions, milliseconds. The `D1` is 1,024 entries `[x * x, x.sqrt(), 1 - x]`, the `D3` is
`Lut3d::identity(33)`. The strided image holds the contiguous image's pixels in its rows.

**The first build missed the criterion.** The build's own two runs (restore outside the timer,
contiguous measured first) gave a `D1` `u16` strided/contiguous ratio of 1.078 and 1.007 and
passed it; the independent verify then measured 1.05 to 1.24 over 20 runs on three harness
variants, and 10 alternating runs here, on the code of commit `a7db24d`, gave 1.050 to 1.119
(contiguous 3.06 to 3.15 ms, strided 3.27 to 3.43 ms; 2 of 10 above 1.10). The other three cells
were within 4% (`D3` `u8` 0.955 to 0.986, strided faster).

**The cause.** In `run_rows`, which is out of line, the pixel closure arrived through a
reference: `drive` passed `&pixel`, and the `u16` 1D closure held references to the three `Vec`
tables. The row loop's code loaded each table's pointer from memory for every lookup (three loads
per pixel, against none in the contiguous loop, where the `Vec` headers are locals of the inlined
`d1`), because a store to the pixel buffer may alias them. One row (`Rows { width: 2073600, height:
1, .. }`), a stride equal to the row and `#[inline(always)]` on `run_rows` were all as slow
(3.2 to 3.5 ms), so the padding, the row count and the out-of-line call were not the cause. Two
changes alone did not help (`for_rows` inlined; the closure holding slices, still through a
reference); passing the closure by value alone did not either (1.07 to 1.14).

**The fix** (commit `c3497c5`). `drive` and `run_rows` take the closure by value (`impl Fn(..) +
Copy`: every pixel closure captures shared references and slices, so each is `Copy`), and the
`u16` 1D closure captures the three tables' slices by value instead of references to the `Vec`s.
`one`, `run` and the general pixel loop are unchanged. The `D3` closures are now copied too, which
cost the `D3` strided figures 3% to 7% (below).

**Ten alternating runs per harness style on the fixed code** (the order alternates by run:
contiguous first on even runs, strided first on odd runs; each cell is best of 15). Restore outside
the timer, then restore inside the timer. Ranges over the ten runs, ms and ratio:

| Cell | Contiguous | Strided (restore outside) | Ratio (outside) | Contiguous (inside) | Strided (inside) | Ratio (inside) |
|---|---|---|---|---|---|---|
| `D1` `u16` | 2.93 to 3.02 | 2.74 to 2.88 | 0.914 to 0.960 | 3.11 to 3.27 | 2.92 to 3.03 | 0.918 to 0.965 |
| `D1` `u8` | 1.14 to 1.21 | 1.21 to 1.22 | 1.004 to 1.071 | 1.27 to 1.30 | 1.22 to 1.30 | 0.940 to 1.017 |
| `D3` `u16` | 20.39 to 20.78 | 21.26 to 21.68 | 1.031 to 1.048 | 20.56 to 21.03 | 21.35 to 21.81 | 1.031 to 1.048 |
| `D3` `u8` | 15.49 to 15.63 | 16.45 to 16.61 | 1.056 to 1.065 | 15.38 to 15.81 | 16.38 to 16.82 | 1.048 to 1.066 |

Every strided figure is within 10% of its contiguous one in all 20 runs (the largest ratio is
1.071, `D1` `u8`). The loop of contiguous calls over the padded rows (unchanged code, build runs
on the earlier commit) took 15.05 to 15.11 ms (`D1` `u16`), 2.79 to 2.98 ms (`D1` `u8`), 21.22 to
21.57 ms (`D3` `u16`) and 15.42 to 15.45 ms (`D3` `u8`): row by row loses the `u16` tables (each
row of 1,920 pixels is far below the 262,144-pixel threshold) and rebuilds the `u8` tables per
row. The design probe's figures (`D1` `u16` 3.87 to 3.90 contiguous, 3.58 to 3.63 strided) were
taken on a differently loaded machine and a different code shape. With the table decision on one
row's pixels (M9: `pixels = rows.width`, measured before the fix), the `D1` `u16` strided figure
was 14.64 and 14.53 ms, the row-by-row one.

### The host gate after the rework

The fix commit `c3497c5` against `ace5e47`, two runs (run 1, run 2): every path at or above 0.97.

| Path | Run 1 base | Run 1 head | Run 1 ratio | Run 2 base | Run 2 head | Run 2 ratio |
|---|---|---|---|---|---|---|
| `tetrahedral_u16_rgb` | 99.651 | 99.538 | 0.999 | 99.436 | 99.725 | 1.003 |
| `tetrahedral_u8_rgb` | 138.349 | 137.347 | 0.993 | 137.359 | 137.481 | 1.001 |
| `tetrahedral_f32_rgb` | 114.825 | 112.755 | 0.982 | 115.330 | 114.066 | 0.989 |
| `trilinear_u16_rgb` | 37.182 | 36.951 | 0.994 | 37.115 | 36.993 | 0.997 |
| `trilinear_u8_rgb` | 43.258 | 43.378 | 1.003 | 43.340 | 43.364 | 1.001 |
| `trilinear_f32_rgb` | 41.550 | 41.604 | 1.001 | 41.627 | 41.576 | 0.999 |
| `parse_65` | 266.243 | 263.766 | 0.991 | 265.661 | 266.028 | 1.001 |

CI's same-job A/B of the branch (PR #176, run 52153902645, the branch at `f9bb794` against `main`
at `ace5e47`), ratios head over base; both jobs print `bench: PASS` and no digest moved. This
run's x86_64 runner was an Intel Xeon 6975P-C, not the AMD EPYC 7763 of earlier runs.

| Path | Intel Xeon 6975P-C (x86_64) | Neoverse-N2 (aarch64) |
|---|---|---|
| `tetrahedral_u16_rgb` | 0.994 | 0.996 |
| `tetrahedral_u8_rgb` | 0.997 | 0.996 |
| `tetrahedral_f32_rgb` | 1.008 | 0.997 |
| `trilinear_u16_rgb` | 1.016 | 1.007 |
| `trilinear_u8_rgb` | 1.000 | 0.998 |
| `trilinear_f32_rgb` | 0.990 | 1.006 |
| `parse_65` (report-only) | 1.106 | 0.996 |

The strided forms themselves are not in CI's bench; their speed is the host 1080p timing above.
