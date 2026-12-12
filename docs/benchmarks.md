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

Two binaries run the paths (PATCH-001). `lut-rs-bench run` prints the six apply lines and
`lut-rs-bench-parse run` prints the `parse_65` line, each `<path>\t<rate>\t<unit>\t<digest>` and
nothing else. They share the workload code in `bench/src/workload.rs` (a library target), and
`lut-rs-bench` also has `compare`.

### Why the parse path has a binary of its own

Some CPUs are sensitive to where code sits. In one binary, a change to evaluation code moves the
unchanged parser, and the standard library's `f32` parsing it calls, to other addresses, and the
gate can report a slowdown on `parse_65` that the change did not cause. On pull request #122
(SPEC-024, which changes no parser code) an AMD EPYC 9V45 runner failed `parse_65` twice at 0.888
and 0.885, each side steady over its five rounds, while the same code measured 1.00 to 1.07 on five
other x86_64 jobs and both aarch64 jobs. The parse binary references no evaluation or apply code, so
the linker's dead-code removal (`--gc-sections`, the default for Rust on Linux and macOS) leaves all
of it out, and a change to evaluation code cannot move the parser. The reverse holds too: the apply
binary no longer contains the parse workload.

The gate builds and runs both binaries on each side, in each round (see below), and writes their
lines to one result file per side, so `compare`, its thresholds and the result files are unchanged.
The gate self-test shows the split with `nm`: `bench-parse-isolated` (the parse binary holds no
evaluation or apply symbol) and `bench-parse-placement` (the parse functions keep their addresses
when the evaluation code of a copy grows).

**Known limit.** The split separates the parser from evaluation code. Placement within one family
can still move: a change to the tetrahedral code can move the trilinear code, and so move a
trilinear path's ratio. Function and loop alignment flags do not help `parse_65`, because its time
is in the precompiled standard library, which they do not reach.

## Running it

```sh
just bench                                  # one run of the workload on the working tree
BENCH_BASE=origin/main ./ci/gates.sh bench  # the regression gate: this tree against a base commit
```

## The regression gate: same-job A/B

`ci/gates.sh bench` needs `BENCH_BASE`, a commit. It builds both binaries of the base commit and of the working tree
on the same machine and runs them interleaved, five rounds (odd rounds run the base first, even
rounds the head first; a side's turn runs its apply binary and then its parse binary). Then `lut-rs-bench compare` takes each path's median rate on each side and
**fails the run if any path's head median is below 0.90 of its base median**, or if any output
digest differs. A digest that differs between the rounds of one side fails as "nondeterministic",
a path that vanished fails as "missing", and a new path is reported as "new, no baseline". At
exactly 0.90 a path passes. The decision is a pure function in `bench/src/compare.rs`, with its own
unit tests.

The base is built from a detached worktree of `BENCH_BASE` with the head's `bench/` sources copied
in, so both sides run the same workload code and the base commit needs no bench crate of its own.

**Why same-job A/B and not a stored baseline.** Hosted runners differ in hardware between jobs, and
absolute throughput of the same code swung between 4% and 65% within and between runs on the design
host, so a gate against a stored number would need a threshold of at least 25%. Two builds of
identical code, run interleaved in one process on one machine, agreed within about 1%. The
measured numbers below are recorded for reporting only: the gate never compares against them.

In CI the `bench` job runs on x86_64 and aarch64 for every pull request that changes more than
docs. On a pull request the base is the base branch's tip; on a push to main it is the commit
before the push. The gate self-test (`ci/gates-selftest.sh`) shows it red three times, each beside
a passing control (and checks the two-binary split, as above):
- `bench-slowdown` (every pixel goes through the per-pixel code twice) fails all six apply paths as
  slower and not `parse_65`.
- `bench-bit-moved` (every `u16` result code below 65535 is one higher) fails `tetrahedral_u16_rgb`
  and `trilinear_u16_rgb` as "output changed".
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
  every run so far.
- **aarch64 runner:** `ubuntu-24.04-arm`, Neoverse-N2.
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
