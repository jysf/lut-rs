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

## Per-sample agreement (SPEC-017)

lut-rs `Cube::eval` (trilinear) against OpenColorIO 2.6.0 (`INTERP_LINEAR`), at 512 points per accepted
corpus file: 8 corners, 96 nodes, 96 cell centres, 96 edge points, 24 out-of-domain points, 8 special
inputs (NaN, infinities, -0.0, 1e30, -1e30) and 184 random ones, fixed per file name (the seed is the
FNV-1a hash of the file name). The accepted set is the 43 tier-1 files that lut-rs and OpenColorIO both
accept, plus the 5 tier-2 and 2 tier-3 files: 50 files, 1,536 components each. The metric is
`e = |a - o| / max(1, |o|)` (`a` lut-rs, `o` OpenColorIO), relative above magnitude 1 and absolute
below it; the bound is `e <= 1e-6`. A shaped file also passes a component with
`|a - o| <= slack + 2 ulp(o)`, where `slack` is how far the 3D table's output moves when the shaper's
output moves by up to 2 ULP on any axis (`slack_used` counts the components that pass only by that rule).
`max` and `p99` are of `e` over the finite pairs, and `exact` is the fraction of components equal bit for
bit. Reproduce with `oracle/per_sample.sh` (`ORACLE_MODE=container` for the reference environment).

Every file passes. Without the slack, the shaped file `resolve_shaper_3d_17.cube` fails (its 3D table has
entries as low as -1,347 and jumps of about 1,000 between neighbours, so a 1 ULP difference in the shaper's
output moves the result by far more than 1e-6); the slack is used on 71 of its 1,536 components (4.6%). Every
non-shaped file is at most 2.4e-7 (`tier2/iridas_acescg_to_srgb_17.cube`), about 4 times inside the bound.
Out-of-domain points and the special inputs are inside these figures: lut-rs and OpenColorIO give the same
NaN, the same infinities and the same `-0.0` handling.

Table: the container job of CI run 48178412483 (the reference environment, linux/x86_64).

| File | max e | p99 e | exact | slack_used |
|---|---|---|---|---|
| `tier1/blank_lines.cube` | 1.19209e-07 | 5.96046e-08 | 0.892578 | 0 |
| `tier1/comment_indented.cube` | 1.19209e-07 | 5.96046e-08 | 0.898438 | 0 |
| `tier1/comment_indented_tab.cube` | 5.96046e-08 | 5.96046e-08 | 0.891276 | 0 |
| `tier1/comment_mentions_lut_rs.cube` | 1.19209e-07 | 5.96046e-08 | 0.905599 | 0 |
| `tier1/comment_non_ascii.cube` | 1.19209e-07 | 5.96046e-08 | 0.88737 | 0 |
| `tier1/comments.cube` | 1.19209e-07 | 5.96046e-08 | 0.895833 | 0 |
| `tier1/crlf.cube` | 1.19209e-07 | 5.96046e-08 | 0.89974 | 0 |
| `tier1/domain_only.cube` | 1.19209e-07 | 5.96046e-08 | 0.92513 | 0 |
| `tier1/encoding_after_data.cube` | 1.19209e-07 | 5.96046e-08 | 0.897135 | 0 |
| `tier1/encoding_duplicate.cube` | 1.19209e-07 | 5.96046e-08 | 0.894531 | 0 |
| `tier1/encoding_malformed.cube` | 1.19209e-07 | 5.96046e-08 | 0.891276 | 0 |
| `tier1/encoding_unknown_side.cube` | 1.19209e-07 | 5.96046e-08 | 0.893229 | 0 |
| `tier1/encoding_valid.cube` | 1.19209e-07 | 5.96046e-08 | 0.897786 | 0 |
| `tier1/encoding_version.cube` | 1.19209e-07 | 5.96046e-08 | 0.896484 | 0 |
| `tier1/gamma2_17.cube` | 1.19209e-07 | 5.96046e-08 | 0.959635 | 0 |
| `tier1/identity_17.cube` | 5.96046e-08 | 5.96046e-08 | 0.932292 | 0 |
| `tier1/identity_1d_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/identity_1d_2.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/identity_2.cube` | 1.19209e-07 | 5.96046e-08 | 0.917318 | 0 |
| `tier1/identity_33.cube` | 5.96046e-08 | 5.96046e-08 | 0.944661 | 0 |
| `tier1/input_range_1d.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/input_range_only.cube` | 1.19209e-07 | 5.96046e-08 | 0.925781 | 0 |
| `tier1/input_range_unused.cube` | 1.19209e-07 | 5.96046e-08 | 0.886068 | 0 |
| `tier1/invert_17.cube` | 1.19209e-07 | 5.96046e-08 | 0.981771 | 0 |
| `tier1/keyword_case.cube` | 1.19209e-07 | 5.96046e-08 | 0.889974 | 0 |
| `tier1/long_line.cube` | 1.19209e-07 | 5.96046e-08 | 0.892578 | 0 |
| `tier1/long_line_250.cube` | 1.19209e-07 | 5.96046e-08 | 0.905599 | 0 |
| `tier1/no_trailing_newline.cube` | 1.19209e-07 | 5.96046e-08 | 0.895833 | 0 |
| `tier1/number_1e37.cube` | 1.68677e-07 | 1.12491e-07 | 0.865234 | 0 |
| `tier1/number_leading_dot.cube` | 1.19209e-07 | 5.96046e-08 | 0.860677 | 0 |
| `tier1/number_leading_zeros.cube` | 2.11407e-07 | 1.04602e-07 | 0.856771 | 0 |
| `tier1/number_negative_zero.cube` | 1.19209e-07 | 5.96046e-08 | 0.875651 | 0 |
| `tier1/number_plus_sign.cube` | 1.19209e-07 | 5.96046e-08 | 0.908203 | 0 |
| `tier1/number_trailing_dot.cube` | 1.19209e-07 | 5.96046e-08 | 0.902995 | 0 |
| `tier1/out_of_range.cube` | 2.10271e-07 | 1.37566e-07 | 0.778646 | 0 |
| `tier1/saturation_half_17.cube` | 1.19209e-07 | 1.19209e-07 | 0.684896 | 0 |
| `tier1/shaper_3d.cube` | 1.19209e-07 | 5.96046e-08 | 0.889974 | 0 |
| `tier1/shaper_3d_reversed.cube` | 1.19209e-07 | 5.96046e-08 | 0.902344 | 0 |
| `tier1/shaper_ranges.cube` | 1.19209e-07 | 5.96046e-08 | 0.837891 | 0 |
| `tier1/swap_rb_17.cube` | 5.96046e-08 | 5.96046e-08 | 0.947917 | 0 |
| `tier1/title_quoted.cube` | 1.19209e-07 | 5.96046e-08 | 0.889323 | 0 |
| `tier1/title_unquoted.cube` | 1.19209e-07 | 5.96046e-08 | 0.892578 | 0 |
| `tier1/whitespace_padding.cube` | 1.19209e-07 | 5.96046e-08 | 0.889323 | 0 |
| `tier2/iridas_acescg_to_srgb_17.cube` | 2.36437e-07 | 1.19209e-07 | 0.671224 | 0 |
| `tier2/iridas_srgb_to_g22_17.cube` | 1.19209e-07 | 5.96046e-08 | 0.917969 | 0 |
| `tier2/resolve_1d_srgb_to_g22_17.cube` | 5.96046e-08 | 5.96046e-08 | 0.878255 | 0 |
| `tier2/resolve_3d_acescg_to_srgb_17.cube` | 2.21313e-07 | 1.19209e-07 | 0.680339 | 0 |
| `tier2/resolve_shaper_3d_17.cube` | 8.55112e-05 | 4.55943e-06 | 0.401693 | 71 |
| `tier3/green_to_white.cube` | 1.19209e-07 | 1.19209e-07 | 0.705729 | 0 |
| `tier3/gyroflow_legal_to_full.cube` | 1.18564e-07 | 5.96046e-08 | 0.878906 | 0 |

Other runners of the same run (same bound, same 50 files, all pass):

- `ubuntu-24.04` (x86_64) is identical to the container, line for line.
- `macos-15` differs only in the exact fractions of three files (`resolve_1d_srgb_to_g22_17`
  0.874 against 0.878, `gyroflow_legal_to_full` 0.878 against 0.879, `resolve_shaper_3d_17` 0.400 against
  0.402) and in `slack_used` for the shaper file (70 against 71); every max and p99 of `e` is the same.
- `ubuntu-24.04-arm` (aarch64) differs on most files in the last bit: more components are exact (0.93 to
  0.97 for the 3D identity family against 0.89 to 0.93), some maxima are lower and a few are higher. The
  worst non-shaped file is `tier1/out_of_range.cube` at 4.17e-7 (2.10e-7 in the container), still within
  the bound by a factor of 2.4. The shaper file has max e 8.53e-5 and `slack_used` 70.
- Local run on macOS arm64 (native mode) before CI: worst non-shaped 2.36e-7, shaper `slack_used` 70.

## Per-sample agreement, tetrahedral (SPEC-018)

lut-rs `Cube::eval` with `Interp::Tetrahedral` against OpenColorIO 2.6.0 (`INTERP_TETRAHEDRAL`), on the
same 50 accepted files and 512 points per file as the trilinear table above, with the same metric and
bound (`e = |a - o| / max(1, |o|) <= 1e-6`, with the 2 ULP shaper slack on the shaped file only, now worked
out through the tetrahedral table). The five 1D-only files have one interpolation, so OpenColorIO is
asked for linear on them (`ocio-eval` refuses tetrahedral for a 1D file) and lut-rs ignores `interp`, as
`Cube::eval` does. `tier1/shaper_3d_reversed.cube` (3D size keyword before the 1D one) is now read as a 3D
file by the harness's header reader, and passes. Reproduce with `oracle/per_sample.sh --interp tetrahedral`
(`ORACLE_MODE=container` for the reference environment). The summary line names the interpolation:
`PERSAMPLE ... interp=tetrahedral`.

Every file passes. The 43 files without a shaper are at most 1.79e-7 on any runner
(`tier1/out_of_range.cube`, on macos-15 and ubuntu-24.04-arm; 1.19e-7 or lower in the container), about 5.6
times inside the bound. The shaped file `tier2/resolve_shaper_3d_17.cube` needs its slack: max e is 1.27e-4
raw (`slack_used` 54 of 1,536 components, 3.5%, in the container; 51, 3.3%, on macOS and aarch64), and
without the slack it fails, as it does for trilinear. A tetrahedral run with the slack worked out through
the trilinear table fails the same file (`persample_tetra_slack_wrong_interp`). CLF's literal strict
tests would fail 9 of these files (the design probe: e = 17.6 on `resolve_shaper_3d_17`, 4.0 on
`out_of_range`).

Table: the container job of CI run 48217496643 (job 148008988879; linux/x86_64, the reference environment).

| File | max e | p99 e | exact | slack_used |
|---|---|---|---|---|
| `tier1/comment_indented.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/comment_indented_tab.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/comment_mentions_lut_rs.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/comment_non_ascii.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/comments.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/crlf.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/domain_only.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/encoding_after_data.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/encoding_duplicate.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/encoding_malformed.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/encoding_unknown_side.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/encoding_valid.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/encoding_version.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/gamma2_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/identity_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/identity_1d_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/identity_1d_2.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/identity_2.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/identity_33.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/input_range_1d.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/input_range_only.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/input_range_unused.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/invert_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/keyword_case.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/long_line.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/long_line_250.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/no_trailing_newline.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/number_1e37.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/number_leading_dot.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/number_leading_zeros.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/number_negative_zero.cube` | 0 | 0 | 0.992188 | 0 |
| `tier1/number_plus_sign.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/number_trailing_dot.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/out_of_range.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/saturation_half_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/shaper_3d.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/shaper_3d_reversed.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/shaper_ranges.cube` | 5.96046e-08 | 5.96046e-08 | 0.860677 | 0 |
| `tier1/swap_rb_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/title_quoted.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/title_unquoted.cube` | 0 | 0 | 1.0 | 0 |
| `tier1/whitespace_padding.cube` | 0 | 0 | 1.0 | 0 |
| `tier2/iridas_acescg_to_srgb_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier2/iridas_srgb_to_g22_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier2/resolve_1d_srgb_to_g22_17.cube` | 5.96046e-08 | 5.96046e-08 | 0.878255 | 0 |
| `tier2/resolve_3d_acescg_to_srgb_17.cube` | 0 | 0 | 1.0 | 0 |
| `tier2/resolve_shaper_3d_17.cube` | 0.000126958 | 4.9306e-06 | 0.691406 | 54 |
| `tier3/green_to_white.cube` | 0 | 0 | 1.0 | 0 |
| `tier3/gyroflow_legal_to_full.cube` | 1.18564e-07 | 5.96046e-08 | 0.878906 | 0 |

Other runners of the same run (same bound, same 50 files, all pass):

- `ubuntu-24.04` (x86_64) is identical to the container, line for line (job 148008989462).
- `macos-15` (job 148008989337) and `ubuntu-24.04-arm` (job 148008989261) differ from the container in 12
  or 13 files: more components are bit-exact in the container's files than there (the container gives
  exact 1.0 on the 3D identity family; the other two give 0.99 to 0.996), because OpenColorIO's arithmetic
  differs from lut-rs by one rounding on those platforms. Every difference is at most 1.79e-7 (the
  worst non-shaped file, `tier1/out_of_range.cube`), and the shaper file has max e 1.27e-4 with
  `slack_used` 51.

## Per-image agreement with ffmpeg (SPEC-020)

`oracle/per_image.sh` runs `apply_u16` on a generated 256x256 image against ffmpeg's `lut3d` or `lut1d`
(40 files; 10 are excluded and re-checked each run, see `oracle/ffmpeg_exclusions.tsv`). A file passes when
the u16 codes are within 1 of ffmpeg's and `x - b` lies in [-0.05, 1.05] (x is the f32 output times 65535,
clamped to [0, 65535]; b is ffmpeg's code). ffmpeg rounds down and lut-rs rounds half up.

**Skipped samples.** The first CI run failed on `tier1/number_1e37.cube` on x86_64 only (`ubuntu-24.04` and
the container): ffmpeg gave codes near 0 on the red channel where lut-rs saturates to 65535, while ffmpeg on
aarch64 Linux and macOS saturates too. The likely cause is ffmpeg's float to integer conversion overflowing,
which x86 and ARM handle differently. By the user's decision of 2026-12-09, samples where lut-rs's
unclamped f32 output times 65535 is non-finite, or at least 2^31 in magnitude, are skipped by both
comparisons and counted (`skipped=<n>` on each ORACLE line and in the PERIMAGE line). The count depends
only on lut-rs's output, so it is the same on every platform; the self-test pins it.

| file | trilinear | tetrahedral |
|---|---|---|
| `tier1/number_1e37.cube` | 65535 | 21882 |
| the other 39 files | 0 | 0 |

`tier1/whitespace_padding.cube` and `tier1/keyword_case.cube` are valid 3D files of size 2, not 1D:
ffmpeg's `lut3d` refuses them ("3D LUT is empty") and `lut1d` says "1D LUT is empty". They stay excluded as
`refused`.

PERIMAGE lines (macOS arm64 local run; the CI runners are listed below):

```
PERIMAGE files=40 pass=40 worst_low=-0.021232 worst_high=1.017063 worst_file=tier1/out_of_range.cube excluded=10 skipped=65535 interp=trilinear
PERIMAGE files=40 pass=40 worst_low=-0.036797 worst_high=1.024241 worst_file=tier1/out_of_range.cube excluded=10 skipped=21882 interp=tetrahedral
```

CI (head `62670a3`, oracle run 48444124504): every job passes. `ubuntu-24.04` (native), the container and
`ubuntu-24.04-arm` give `worst_low=-0.023212 worst_high=1.026481` (trilinear) and `worst_low=-0.047389
worst_high=1.024241` (tetrahedral); `macos-15` gives the local figures above. All four print `skipped=65535`
(trilinear) and `skipped=21882` (tetrahedral), so the skip count is the same on every platform.

## Harness pins (SPEC-021)

Two gaps of SPEC-020 and SPEC-017 are closed, so each threshold the v0.1 release cites has a red case on both sides.

**`FLOOR_HIGH` and `FLOOR_LOW`, within 0.001.** `examples/oracle_image.rs` has `floor_up:<codes>` (an `f32`
number of codes added to every `f32` output, possibly negative; bare `floor_up` stays 0.1) and
`floor_out:<n>` (2 codes added to the first `n` `f32` outputs, in buffer order). The cases run a constant
table of `0.00001678` per channel through `PERIMAGE_EXTRA_DIR`. Measured on the host (macOS arm64, ffmpeg
from Homebrew), for both interpolations:

| quantity | value |
|---|---|
| `c` as read by lut-rs (`f32`) | 1.6780000806e-5 |
| lut-rs output times 65535 (`x`) | 1.0996773528 |
| ffmpeg's code `b` | 1, under trilinear and tetrahedral |
| `x - b` with no fault (`min_d`, `max_d`) | 0.099677, 0.099678 (trilinear); 0.099677, 0.099677 (tetrahedral) |

The two ends of `min_d` and `max_d` differ by 1e-6 at most (rounding inside lut-rs's `lerp`), and the
cases give each a window, not a value. A table with a larger `c` does not work: at `c = 0.0003` and `0.3`
ffmpeg's code moves from sample to sample (`min_d` 0.660497, `max_d` 0.660507 at 0.0003; 0.494922 and
0.506641 at 0.3), so `x - b` is not the same on every sample. `c` is small on purpose: the `f32` grid
there is 1e-7 codes, so `floor_up:<d>` can place `x - b` within 1e-6 of any target.

| case | `floor_up` | `x - b` printed | reason |
|---|---|---|---|
| `perimage_floor_high_inside` | 0.949823 | 1.049500 | `ok` |
| `perimage_floor_high_outside` | 0.950823 | 1.050500 | `floor_high` |
| `perimage_floor_low_inside` | -0.149177 | -0.049500 | `ok` |
| `perimage_floor_low_outside` | -0.150177 | -0.050500 | `floor_low` |

Each constant is therefore pinned to 0.0005 on each side (the cases fail for 1.049 and 1.051, and for -0.049
and -0.051). The cases use trilinear; tetrahedral prints the same `x - b` (to 1e-6) on a constant table.

**`DIFFERS_MIN_OUTSIDE`, exactly.** `tier1/identity_17.cube` agrees with ffmpeg (`outside=0`), so listing
it as `differs` is a moved row. With `floor_out:<n>` exactly `n` samples are 2 codes high, which is over
the bound: `n = 1000` gives `got=agrees (outside=1000)` and the row is moved; `n = 1001` gives
`got=differs outside=1001` and the row holds. The threshold is 1000 and the comparison is `-gt`.

**The negative shaper.** `oracle/per_sample.sh --selftest` writes a shaped file to its temporary directory
(`crafted_negative_shaper.cube`): a 17-entry shaper whose outputs span [-1, 1] (red and blue linear, green
the sign-keeping square), and a 5 by 5 by 5 table over [-1, 1] that is 1000 plus 1000 times a quadratic.
446 of the 512 sample points have a negative shaper output. The slack is bit for bit the one built
independently with `f32::next_up` and `f32::next_down` on the shaper's output (a throwaway program, not
committed): max slack 6.1e-4 (trilinear) and 4.9e-4 (tetrahedral), against the 1000 a sign slip gives. The
checksums are pinned in `persample_run_golden`: file 1409842056; trilinear `out.f32` 3924650486 and
`slack.f32` 1321941849; tetrahedral `out.f32` 3544694894 and `slack.f32` 1480592579. The offset of 1000 is
needed: on a table that is only scaled by 1000, the 2 ULP steps always give the largest change, so
dropping either 1 ULP step survived; at magnitudes of 1000 to 2250 the output moves in whole `f32` steps,
rounding is not monotone in the shaper step, and the 1 ULP step is the largest at 7 (-1) and 5 (+1)
components of the 1536 (trilinear), 3 and 8 (tetrahedral). A shaper with no negative output leaves
`ex_step_sign` and `ex_step_neg_rebuild` unseen (the slack checksums are equal with and without them).

## Resample agreement with `ociobakelut --cubesize` (SPEC-031)

`oracle/resample.sh` resamples every checked corpus file to sizes 2, 9, 33 and 65 with lut-rs
(`Lut3d::resample`, tetrahedral) and compares each with `ociobakelut --lut F --cubesize M --format
resolve_cube`, read back by `oracle.py cube-table`, within DEC-009's 1e-6 (`e = |a - o| / max(1, |o|)`).

**What OCIO bakes.** `ociobakelut` resamples tetrahedrally and has no interpolation option. On
`iridas_acescg_to_srgb_17` to 33 it is within 9.5e-7 of lut-rs tetrahedral and 0.12 from trilinear, so the
check is only a check of the tetrahedral path. `--format resolve_cube` writes 6 decimals, which is the
rounding floor of the comparison (5e-7 per entry); identity tables land on exact decimals at these sizes, so
their `e` is 0.

**The domain caveat.** `ociobakelut` ignores a source `DOMAIN_*` or `LUT_3D_INPUT_RANGE` and always writes
over [0, 1], so a file with another domain (`domain_only`, `input_range_only`) does not compare. The example
skips those, 1D files and shaped files. The checked set is 39 files: every accepted file (tier 1 where lut-rs
and OCIO accept, all of tiers 2 and 3) that is a plain 3D table over [0, 1]. The design probe counted 38
because it covered tiers 1 and 2 only; `tier3/green_to_white.cube` is the 39th.

**Measured** (macOS arm64, native mode, OCIO 2.6.0), 156 comparisons (the run fails with `reason=comparison_count` unless exactly files x 4 sizes ran):

```
RESAMPLE files=39 pass=39 worst=6.55651e-07 worst_file=tier3/green_to_white.cube worst_size=65
```

The worst is at most 6.56e-7 on every platform run. aarch64 (macOS and Linux) gives 6.56e-7; x86_64 CI
runners gave 5.07e-7 (`saturation_half_17` at size 9) on one run and 6.56e-7 on another, with the same OCIO
2.6.0. lut-rs's output is bit-identical across platforms (T6), so the difference is OCIO on different runner
CPUs. The worst over tiers 1 and 2 alone was 5.96e-7 (`iridas_acescg_to_srgb_17` and
`resolve_3d_acescg_to_srgb_17` to 65). The bound has margin on both sides in the self-test: on
`identity_17` (worst `e` 0), a bump of 1.5e-6 fails (`reason=compare`) and 0.9e-6 passes.

**Shown red** (`oracle/resample.sh --selftest`, each next to its control): `resample_interp` (lut-rs
trilinear against OCIO tetrahedral, `iridas_acescg_to_srgb_17`), `resample_bump_over` and
`resample_bump_under`, `resample_file_count` (a manifest copy with one row marked rejected: 38 files, wanted
39), `resample_unknown_fault`, and `resample_cube_table_bad_row` and `_bad_count` for `oracle.py cube-table`
(exit 2, `reason=row` and `reason=count`).

**Lists pinned by content** (PATCH-004). The count of 39 files and the four sizes are also pinned by content
in `oracle/LIST_PINS`: the sha256 of the sorted checked file names (`reason=list_pin`) and the sizes that
ran (`reason=size_set`). Shown red: `resample_size_repeat` (`2,9,33,33`), `resample_size_other`
(`2,9,33,64`), each of which keeps both counts, and `resample_file_swap` (a manifest copy that makes one
checked file not checked and `comment_trailing` checked, so 39 files still run).

## Compose agreement with chained `ociobakelut` (SPEC-032)

`oracle/compose.sh` composes the 11 pairs of `oracle/compose_pairs.tsv` at sizes 2, 9, 33 and 65 with lut-rs
(`compose`, tetrahedral) and compares each with `ociobakelut --lut F --lut G --cubesize M --format
resolve_cube`, read back by `oracle.py cube-table`, within DEC-009's 1e-6 (`e = |a - o| / max(1, |o|)`).

**What OCIO bakes.** The chained bake applies F then G at each node of a size-M table over [0, 1],
tetrahedrally; it has no interpolation option. Trilinear differs by up to 0.14 on the ACEScg pairs at sizes
33 and 65, so the check is only a check of the tetrahedral path. At size 9 or 17 a pair of 17-point tables
can agree under either interpolation (the nodes coincide), which is why the red interpolation case uses a
pair whose differences show at 33 and 65. OCIO bakes the same table lut-rs does, so its agreement does not
say the composite is close to sequential application: that loss is large for real looks (`docs/api-contract.md`).

**The pairs.** Five D3 then D3 (rows 1 to 5), two D1 then D3 (rows 6 and 7), two D3 then D1 (rows 8 and
9) and two Shaped then D3 (rows 10 and 11). The file header lists the two kinds left out.

**Measured** (macOS arm64, native mode, OCIO 2.6.0), 44 comparisons (the run fails with
`reason=comparison_count` unless exactly pairs x 4 sizes ran, and `reason=size_count` unless the sizes are four
different ones):

```
COMPOSE pairs=11 pass=11 worst=7.15256e-07 worst_pair=tier3/green_to_white.cube+tier2/iridas_srgb_to_g22_17.cube worst_size=65
```

CI (oracle run 50899912900, head `528ee71`, OCIO 2.6.0) gives, per platform: `ubuntu-24.04` (x86_64)
7.15256e-7, `ubuntu-24.04-arm` 6.55651e-7, `macos-15` 7.15256e-7 and the container (linux/x86_64) 7.15256e-7.
The worst over every run is 7.15256e-7, on `green_to_white` then `iridas_srgb_to_g22_17` at size 65. The bound has margin on both sides in the self-test: on `identity_1d_17` then
`invert_17` (worst `e` 0), a bump of 1.5e-6 fails (`reason=compare`) and 0.9e-6 passes.

**Two pairs disagree beyond 1e-6 and are recorded, not checked.**
(a) `gyroflow_legal_to_full` then `resolve_3d_acescg_to_srgb_17`: 1.01e-6 at size 9, 1.19e-6 at 33, 1.67e-6 at
65. The 1D step alone agrees within 3.6e-7; a difference of under one ULP in its output is amplified by the
steep 3D table after it. (b) Any pair whose `then` is `resolve_shaper_3d_17` (its shaper spans [-0.0069,
222.86] in 1,024 entries): 4.6e-6 to 7.5e-6, the same cause as the evaluation finding above. The 2-ULP slack
of the per-sample check still leaves 88 failing components of (a) at size 65 and thousands of (b) when applied
at the nodes here, so these pairs stay out of the list.

**Shown red** (`oracle/compose.sh --selftest`, each next to its control): `compose_interp` (lut-rs trilinear
against OCIO tetrahedral, row 1), `compose_order` (`then` before `first`, row 4: `invert_17` then
`gamma2_17`, which does not commute), `compose_bump_over` and `compose_bump_under`, `compose_pair_count` (a
list of 10 rows: got 10 wanted 11), `compose_size_count` (three sizes: `reason=comparison_count`, got 3 wanted
4), `compose_size_repeat` (`2,9,33,33`: `reason=size_count`, got 3 wanted 4), `compose_domain` (the example on
a first table with a `DOMAIN_MIN`/`DOMAIN_MAX`: exit 2, `reason=domain`) and `compose_unknown_fault`.

**Lists pinned by content** (PATCH-004). The 11 pairs and the four sizes are also pinned by content in
`oracle/LIST_PINS`: the sha256 of the pair rows (`reason=list_pin`) and the sizes that ran
(`reason=size_set`). Shown red: `compose_pair_substitute` (row 5 replaced by row 1: 11 rows, every count
holds) and `compose_size_other` (`2,9,33,64`).

## Hald agreement with ffmpeg's `haldclut` (SPEC-033)

`oracle/hald.sh` checks `lut_from_hald` against ffmpeg's `haldclut` filter (run, never read). For each of the
10 looks of `oracle/hald_looks.tsv` and each of the levels 2, 3, 4, 6, 8 and 16 (sizes 4, 9, 16, 36, 64 and
256), ffmpeg makes the Hald image, then the seed-20 256 by 256 image of `per_image.sh` goes through `haldclut`
and through lut-rs (`lut_from_hald` on the image decoded as `v / 65535`, then `apply_u16` and `apply_f32`), for
tetrahedral and trilinear: 120 comparisons. Each is compared as `per_image.sh` does (DEC-009's ffmpeg row):
`compare --kind u16 --max-codes 1` and `compare-floor` with `x - b` in [-0.05, 1.05].

**What `haldclutsrc` makes.** Its default output is `rgb24`; converted to `rgb48le` afterwards it is off by up to
548 codes from `k * 65535 / (N - 1)`. The harness therefore puts `format=rgb48le` inside the graph
(`haldclutsrc=level=L,format=rgb48le`, then `lut3d=file=F:interp=tetrahedral,format=rgb48le` for a look). In
16 bits the identity is exact at levels 2, 4 and 16 (where `N - 1` divides 65535) and within one code at
levels 3, 6 and 8 (worst 0.875, 0.857 and 1.0 codes); `oracle_hald identity` checks every node of each level
against `k * 65535 / (N - 1)` at one code. The layout is red fastest, then green, then blue, read row-major, as
P-07 says.

**What it cannot check.** `tier1/domain_and_range.cube` is refused by ffmpeg's `lut3d` (not over the unit
domain) and is left out. A 16-bit image holds only [0, 1], so ffmpeg clips `out_of_range` when it makes its
Hald image: for that row the check covers [0, 1] only. `lut_from_hald` keeps any finite value (a float Hald image
can hold more); `tests/hald.rs` checks that, and no ffmpeg comparison does.

**Why `number_1e37` is not listed (round 2).** The first CI run (run 51515811635) failed on x86_64 only: ffmpeg
9.0.2 makes a different Hald image of `tier1/number_1e37.cube` there than on aarch64 Linux (the x86_64 and
aarch64 Linux jobs differed only on that file's lines, 9 of its 12 comparisons), and at level 8 `x - b` fell to -0.173768 (tetrahedral) and -0.160677 (trilinear), below the
floor of -0.05, with the code check passing (max 1 code). lut-rs reads the image ffmpeg made and is
bit-identical across platforms. The file's Hald image is degenerate (clipped to 0 and 1), so the row measures
little; the look was dropped rather than the floor widened (decision of 2026-12-24). It is the same file as the
x86-only `per_image.sh` effect in "Skipped samples" above, from a different cause there (an overflow skip).

**Measured** (macOS arm64, native mode, ffmpeg 9.0.2), 120 comparisons in about 1 minute 25 seconds (the run
fails with `reason=comparison_count` unless exactly looks x 6 levels x 2 interpolations ran, `reason=identity_count`
unless six identity checks ran, and `reason=level_count` unless the levels are six different ones):

```
HALD looks=10 levels=6 comparisons=120 pass=120 identity=6 identity_worst=1.0000 worst_low=-0.015084 worst_high=1.020335 worst_look=tier1/out_of_range.cube worst_level=16 worst_interp=tetrahedral
```

The code check gives a worst of 1 code on every comparison. The worst low `x - b` is `out_of_range` at level 2
and the worst high is `out_of_range` at level 16, both tetrahedral, inside [-0.05, 1.05]. CI (run 51674815517, at 0e617dd) printed
this same summary line on all four oracle jobs: ubuntu-24.04 (x86_64), ubuntu-24.04-arm, macos-15 and the
container. The per-comparison figures do vary by platform. The three Linux jobs agree line for line. macos-15 (and
this host) differ from them on 74 of the 120 lines, in `min_d` and `max_d`, by up to about 0.003: for example,
`gamma2_17` at level 2, tetrahedral, gives `min_d=-0.002797 max_d=1.004558` on Linux and
`-0.005750 1.004611` on macOS. This comes from the macOS and Linux builds of the same ffmpeg 9.0.2 tarball, and every line
is within the bound. The summary maxima agree because the worst rows are the clipped `out_of_range` look on every
platform.

**Why both comparisons.** Dividing by 65536 instead of 65535 stays within one code (the code check passes) and
gives `x - b` down to -1.008, which only the floor check fails. Reading the pixels blue fastest, or the image
transposed, moves up to 65,535 codes at every level. Trilinear against ffmpeg tetrahedral moves 6,692 codes on
`iridas_acescg_to_srgb_17` at level 2 and 1,918 at level 8, but stays within one code on `gamma2_17` and
`invert_17`, whose channels are independent, so the layout and interpolation red cases use the ACEScg look
(row 7). An identity table cannot catch every layout fault: swapping the red and blue axes and also the red and
blue output channels maps the identity to itself, so the identity check is extra and the layout cases run on a
non-identity look.

**Shown red** (`oracle/hald.sh --selftest`, 23 lines: 16 cases and 7 controls): `hald_swap` (pixels read blue
fastest), `hald_transpose` and `hald_interp` (lut-rs trilinear against ffmpeg tetrahedral), each on row 7,
exit 1, `reason=max_codes`; `hald_scale` (`v / 65536`: `reason=floor_low` while the code check passes);
`hald_ffmpeg_interp` (`HALD_FFMPEG_FAULT=trilinear`, read by the driver, which asks `hald-apply` for trilinear when tetrahedral is wanted, so it works in container mode;
`oracle/run.sh` removes the variable from the environment of `oracle.py` and the tools in host and native mode, so a hook read in `oracle.py` fails this case there too:
`reason=max_codes`); `hald_bump_over` and `hald_bump_under` (0.06 code above `gamma2_17`'s worst `x - b` of
1.0085 fails with `reason=floor_high`, 0.03 passes); `hald_identity_swap` (`reason=identity`);
`hald_codes_up` (`hald-codes-up`: `apply_u16` output 2 codes high on row 1, exit 1, `reason=max_codes` with every floor line passing; shown red against a driver that ignores the code check's exit status); `hald_look_count` (a list of 9 rows: got 9 wanted 10), `hald_look_repeat`, `hald_level_count` (five levels:
`reason=comparison_count`, got 10 wanted 12), `hald_level_repeat` (`2,3,4,6,8,8`: `reason=level_count`, got 5
wanted 6) and `hald_unknown_fault` (exit 2, `reason=harness`).

**Lists pinned by content** (PATCH-004). The 10 looks and the six levels are also pinned by content in
`oracle/LIST_PINS`: the sha256 of the look rows (`reason=list_pin`) and the levels that ran
(`reason=level_set`). Shown red: `hald_look_substitute` (row 10 replaced by `tier1/number_1e37.cube`: 10
rows, no repeat) and `hald_level_other` (`2,3,4,6,8,15`).

