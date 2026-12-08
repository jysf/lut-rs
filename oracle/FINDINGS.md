# Oracle findings

Measured on 2026-12-03 inside the pinned container (`oracle/PINS`): ffmpeg 9.0.2 built from the
release tarball (gcc 12, no external libraries, static), OpenColorIO 2.6.0 (PyPI wheel) and
Python 3.12.12, on linux/aarch64 (a local Docker build). The CI job builds the same pins on
linux/x86_64 and may differ in the last bit; the same ffmpeg version built with clang on macOS gave a
slightly different tetrahedral exact fraction (0.981 against 0.978 here), so exact fractions depend
on the build and the self-test bounds keep headroom.

Every number comes from `oracle/selftest.sh baselines`, which runs the commands below for each size
and interpolation and prints one `ORACLE` summary line each. Reproduce with

    oracle/run.sh selftest baselines

(`just oracle-selftest` runs the asserting self-test). Fixtures are generated into a temporary
directory; none is committed. `max` and `exact` are as defined by `oracle.py compare` (`f32` in value
units, `u16` in codes, `exact` the fraction of components with zero error).

## Default interpolation

| Tool and input | Finding | Command |
|---|---|---|
| OCIO 2.6.0, 3D `.cube` | `INTERP_DEFAULT` equals linear (trilinear); `INTERP_BEST` equals tetrahedral. They differ by 0.015625 at (0.25, 0.5, 0.75) on the size-2 non-affine LUT. | `oracle.py ocio-eval --interp default`, `best`, `linear`, `tetrahedral`, then `compare` (cases `ocio_default_is_linear`, `ocio_best_is_tetrahedral`) |
| OCIO 2.6.0, probe points | blue output at (0.25,0.5,0.75), (0.7,0.2,0.4), (0.2,0.7,0.9): linear 0.765625, 0.442, 0.907; tetrahedral 0.75, 0.4, 0.9 (same as the design probe) | case `ocio_interp_distinguished (probe point values)` |
| ffmpeg 9.0.2 `lut3d`, `interp` omitted | bit-identical to `interp=tetrahedral` (max 0 over 256 by 256 pixels), different from `trilinear` (max about 8000 codes on the non-affine size-2 LUT) | `oracle.py ffmpeg-apply --filter lut3d --interp omit` (case `ffmpeg_default_is_tetrahedral`) |
| ffmpeg 9.0.2 `lut1d`, `interp` omitted | `ffmpeg -h filter=lut1d` documents `linear` as the default; not measured | |

`INTERP_NEAREST` on a 3D file was not re-run (the design probe found it gives the trilinear values);
`ocio-eval` accepts only `linear`, `tetrahedral`, `default` and `best`. OCIO warns and substitutes
another interpolation when `tetrahedral` is requested for a 1D LUT; `ocio-eval` refuses that
combination (exit 2) instead of falling back (case `ocio_1d_tetrahedral_refused`). Out-of-domain
inputs: `linear` and `tetrahedral` agree within 1.2e-7 (case `ocio_ood_linear_vs_tetrahedral`); the
identity checks drop those eight points because OCIO clamps to the domain.

## Identity baselines (what "identity" really costs)

Identity `.cube` with 9 decimal digits (`gen-identity`). OCIO: every grid node, the first-cell
centres, 2000 seeded points. ffmpeg: a 256 by 256 `rgb48le` image of seeded uniform codes. Each
output is compared with its input.

### OCIO (`f32`), max error / exact fraction

| LUT | linear | tetrahedral |
|---|---|---|
| 3D size 2 | 0 / 1.0 | 5.96e-8 / 0.9498 |
| 3D size 17 | 0 / 1.0 | 5.96e-8 / 0.9934 |
| 3D size 33 | 0 / 1.0 | 5.96e-8 / 0.9991 |
| 1D size 2, 17, 33, 1024 | 0 / 1.0 | refused for 1D |

All are inside the self-test bound of 1e-6. (macOS host run: up to 1.19e-7; design probe: 8.9e-8 to
1.3e-7.)

### ffmpeg `lut3d` (`u16`), max error in codes / exact fraction

| LUT | trilinear | tetrahedral | pyramid, prism | nearest |
|---|---|---|---|---|
| 3D size 2 | 1 / 0.9922 | 1 / 0.9675 | 1 / 0.9922 | 32767 |
| 3D size 17 | 1 / 0.9922 | 1 / 0.9784 | 1 / 0.9922 | 2048 |
| 3D size 33 | 1 / 0.9922 | 1 / 0.9789 | 1 / 0.9922 | 1024 |

The maximum is 1 code everywhere, but the exact fraction is 0.968 to 0.979 for tetrahedral and 0.992
for trilinear: **below DEC-009's "at least 99.9% exact" even for the identity LUT.** Case
`ffmpeg_exact_fraction_finding` asserts that (exit 1, `reason=min_exact` at 0.999) and its control
passes at 0.97. Raised as `identity-baseline` in `guidance/questions.yaml`.

### ffmpeg `lut1d` (`u16`), max error in codes (and exact fraction where within 1 code)

| LUT | nearest | linear | cosine | cubic | spline |
|---|---|---|---|---|---|
| 1D size 2 | 32767 | 1 / 0.9922 | 6899 | 1 / 0.9922 | 3154 |
| 1D size 17 | 2048 | 1 / 0.9922 | 432 | 607 | 304 |
| 1D size 33 | 1024 | 1 / 0.9922 | 216 | 304 | 152 |
| 1D size 1024 | 33 | 1 / 0.9265 | 7 | 10 | 5 |

**The spec's 1D bound (at most 1 code, at least 0.97 exact, "both interpolations") does not hold
beyond `linear` at sizes 17 and 33.** At size 1024 even `linear` is 0.9265 exact; the other four
interpolations are not identities on an identity table at the sizes tried (cubic reaches 607 codes
at size 17). The bound was not loosened. The self-test asserts the identity bound for `linear` at
sizes 17 and 33, pins two failures as findings (`ffmpeg_1d_1024_identity_finding`,
`ffmpeg_1d_cubic_identity_finding`), and the architect decides in `identity-baseline`.

## Node-fault sensitivity (shown red)

| Tool | Fault | Result |
|---|---|---|
| OCIO, size 17 | node (8,8,8) raised by 2e-5, bound 1e-5 | exit 1, `reason=max_abs`, max 2.0027e-5, both interpolations |
| OCIO, size 17 | node (8,8,8) raised by 5e-6 (control) | exit 0, max 5.0068e-6 |
| ffmpeg, N=16 | node (8,8,8) moved by 2 codes, bound 1 | exit 1, `reason=max_codes`, max 2, both interpolations |
| ffmpeg, N=16 | node (8,8,8) moved by 1 code (control) | exit 0, max 1 |

## Native mode (SPEC-006)

`oracle/run.sh` runs the same pinned versions without Docker: `oracle/native.sh` builds ffmpeg 9.0.2
from the checksummed tarball with the flags in `oracle/PINS` and installs the hashed OpenColorIO 2.6.0
wheel into a venv, both in a cache directory (`oracle/native.sh --help`). Everything above was measured
in the container (Debian 12, gcc 12); the numbers below come from native builds and are what differs.

### Measured (2026-12-03)

| Where | Compiler | Python (wheel) | Cold (provision + self-test) | Warm (cache hit) |
|---|---|---|---|---|
| macOS 26 arm64, 14 cores, local | Apple clang 21 | 3.14.4 (cp314) | ffmpeg 47.8 s, wheel 6.8 s, self-test 5 s | `check` 0.07 s, self-test 5.0 s, no network |
| `ubuntu-24.04` runner (x86_64, 4 cores) | gcc 13.3.0 | 3.12.3 (cp312) | job 4 min 49 s and 3 min 24 s (provision step 4 min 12 s and 2 min 53 s) | job 40 s (provision step 4 s) |
| `macos-15` runner (arm64) | Apple clang 17.0.0 | 3.14 (cp314), see below | job 5 min 47 s (provision step 4 min 17 s) | job 1 min 35 s (provision step 10 s) |
| native, Linux aarch64 (`ubuntu-24.04-arm` runner; run 47950916301, job 147088464773, 2026-12-08 UTC) | gcc 13.3.0 | 3.12 (cp312 wheel) | job 3 min 27 s (provision step 2 min 29 s: ffmpeg build about 2 min 20 s, wheel 4 s; native-selftest step 38 s) | not measured (first run, cold cache) |
| `container` job, for comparison | gcc 12 | 3.12.12 | job 3 min 0 s to 3 min 17 s (no layer cache between runs) | not applicable |

Acceptance bounds were 10 minutes cold and 3 minutes warm per runner: met by a wide margin. The design
budget (5 minutes cold, 1 minute warm) was met on `ubuntu-24.04` and missed on `macos-15` (5 min 47 s
cold, 1 min 35 s warm; the warm time is the native-selftest step, 21 s, plus checkout, the cache
restore, the baselines and the tier-2 steps). The cold times vary by about a minute between runs.
The cache (`actions/cache`, key from the OS, architecture and a hash of `PINS` and `native.sh`) only
saves time: `check` recomputes the binary's sha256 and compares the manifest with `PINS` every run.

The `macos-15` image's default `python3` is 3.15, which has no OpenColorIO 2.6.0 wheel. `native.sh` tries
`python3`, then `python3.14`, `python3.13` and `python3.12`, and uses the first whose minor has a pinned
hash (it used 3.14 there). The first CI run failed on this: it was the design's open question about the
macOS runner's Python.

### Exact fractions, ffmpeg `lut3d` tetrahedral identity (u16, 256 by 256 seeded image)

The self-test bound is 0.97 exact.

| Build | size 2 | size 17 | size 33 | headroom (smallest) |
|---|---|---|---|---|
| macOS arm64, clang 21 (local), clang 17 (`macos-15`) | 0.967514 | 0.981181 | 0.981603 | 0.011 at 17 |
| Linux x86_64, gcc 13.3 (`ubuntu-24.04`) | 0.967514 | 0.978399 | 0.978872 | 0.008 at 17 |
| native, Linux aarch64, gcc 13.3 (`ubuntu-24.04-arm`, run 47950916301) | 0.967514 | 0.978399 | 0.978872 | 0.008 at 17 |
| container, gcc 12, aarch64 (above) | 0.9675 | 0.9784 | 0.9789 | 0.008 at 17 |

The native Linux aarch64 run printed the same fractions as native x86_64 (both gcc 13.3), and the trilinear
identity was 0.992157 at every size. Its tier-2 check (`regen_tier2.sh --check`, default native mode) matched
two of the five files byte for byte (`iridas_srgb_to_g22_17`, `resolve_1d_srgb_to_g22_17`) and reported the other
three as informational host differences, the files `tests/corpus/README.md` lists as host-differs
(`iridas_acescg_to_srgb_17`, `resolve_3d_acescg_to_srgb_17`, `resolve_shaper_3d_17`). No pin was changed; the
aarch64 wheel and tarball hashes in `oracle/PINS` held.

The size 2 value is the same in every build; the differences are in the larger tables, as before. The
trilinear identity is 0.992157 on every build and size. No bound was loosened and none needed to be.
The `macos-15` run printed the same fractions as the local macOS run (clang 17 and clang 21).

### Linked libraries on macOS

`otool -L` of the native `ffmpeg` (also recorded in the cache `MANIFEST`) lists the macOS system
libraries `libSystem`, `CoreFoundation`, `CoreVideo` and `CoreMedia`, on the local machine and on the
`macos-15` runner. `--disable-autodetect` does not remove them, so "static, no external libraries"
holds for third-party code only. `--disable-videotoolbox --disable-audiotoolbox` built, passed the whole
self-test and left the list unchanged (the binary differs only by the configure string), so it was not
adopted.

### Same build in different directories

Two builds of the tarball in two caches at different paths and path lengths gave byte-identical
`ffmpeg` binaries (sha256 `61eddf5b...`, `cmp` clean): `native.sh` builds in a directory with a fixed
name relative to the cache, and the binary embeds no build path. Adding `--prefix=/opt/ffmpeg` and
`-ffile-prefix-map=<cache>=/cache` made the two builds differ, because ffmpeg embeds its configure line
(`--extra-cflags` with the cache path) in the binary. It was not adopted; the plain build is already
path-independent. The sha256 of the built binary is not pinned (it differs by compiler), only recorded
in the manifest.

### Corpus tier 2 on native builds

`tests/corpus/regen_tier2.sh --check` re-bakes the tier-2 files with the native `ociobakelut`. On
`ubuntu-24.04` all five files equal the committed (container) bytes. On macOS the same three files as
before differ (`iridas_acescg_to_srgb_17`, `resolve_3d_acescg_to_srgb_17`, `resolve_shaper_3d_17`;
`tests/corpus/README.md`). The script follows the run's mode (`oracle/run.sh --mode`): native and
host are lenient for the files whose sidecar says `host_differs: yes` and report them as
informational; the `container` job is strict. So the native job, and a local run on macOS in the
default mode, need no variable (SPEC-013). `CORPUS_ASSUME_HOST=1` or `0` still overrides the mode.

### What only the container shows

The Debian 12 and gcc 12 reference build; tier-2 bytes on every file; and that the self-test needs
no network once built (`--network none`). Native mode cannot show the last one. See
`guidance/questions.yaml`, `native-oracle-dec`.
