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
