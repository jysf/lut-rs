---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-006
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-001
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-009, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [oracles-shown-red, public-friendly-content, zero-runtime-dependencies]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-004, SPEC-005]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-004, SPEC-005]                     # SPEC-005 edits the same oracle files; build after it ships

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-001's <capability>". Optional; null is acceptable.
value_link: "Infrastructure enabling STAGE-001's oracle checks to run on every developer machine and CI runner from checksummed inputs, without Docker."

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
  tokens_estimate: 12000000
  sessions:
    - cycle: design
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "separate design session, not separately metered"
    - cycle: build
      handoff: HANDOFF-016
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 37434672
      estimated_usd: null
      duration_minutes: 42
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete build subagent transcript (148 messages before the first rework turn, each message.id counted once at its largest output), replacing the 35,418,350 floor. The two rework turns after verify rounds 1 and 2 (7,591,380 and 5,745,693) are recorded as separate build sessions in the spec; this handback.tokens_total is the first build session only. estimated_usd null: list rates were not available."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 7591380
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "Rework 1 after verify round 1. Re-summed by the orchestrator from the complete builder transcript (21 unique message ids in this turn, each counted once at its largest output). estimated_usd null: rates not applied."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 5745693
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "Rework 2 after verify round 2. Re-summed by the orchestrator from the complete builder transcript (15 unique message ids in this turn, each counted once at its largest output). estimated_usd null: rates not applied."
    - cycle: verify
      handoff: HANDOFF-019
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13413400
      estimated_usd: null
      duration_minutes: 60
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (81 messages, each message.id counted once at its largest output), replacing the 11,530,113 floor. Reviewed PR 33 at b55c5b3; verdict punch list. estimated_usd null: rates not applied."
    - cycle: verify
      handoff: HANDOFF-020
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 8259083
      estimated_usd: null
      duration_minutes: 15
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (57 messages, each message.id counted once at its largest output), replacing the 6,449,733 floor. Reviewed PR 33 at df99bf8; verdict punch list. estimated_usd null: rates not applied."
    - cycle: verify
      handoff: HANDOFF-021
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 8024224
      estimated_usd: null
      duration_minutes: 11
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete verify round 3 subagent transcript (57 messages, each message.id counted once at its largest output), replacing the 7,089,240 floor. Reviewed PR 33 at f1b671d; verdict approved. estimated_usd null: rates not applied."
    - cycle: ship
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "main-loop, not separately metered"
  totals:
    tokens_total: 80468452
    estimated_usd: 0.00
    session_count: 8
shipped_at: 2026-12-03
---

# SPEC-006: Native oracle mode

## Context

SPEC-004 shipped the oracle (`oracle/`): ffmpeg 9.0.2 and OpenColorIO 2.6.0, pinned in `oracle/PINS` and run in a Docker container (DEC-009). Two things followed in practice. The container is heavy on a developer machine (Docker Desktop reserved up to 24 GB), so every later spec has run the oracle with `ORACLE_HOST=1` on whatever ffmpeg and OCIO the host happened to have, which `pins_match` only checks by version number. And CI is the only place the pinned versions are actually built.

The container does nothing that a script cannot do: the `Dockerfile` downloads a tarball, checks its sha256, runs `./configure && make ffmpeg`, and installs one hashed wheel with `pip --require-hashes`. This spec runs those same pinned steps directly, into a cache directory, on a Linux CI runner and on macOS, and makes that the default mode of `oracle/run.sh`. The container stays, as an option and as one CI job (see "What the container still does").

Specs involved: SPEC-004 (shipped; the thing being changed), SPEC-005 (test corpus; designed and merged, build in progress). **SPEC-005's build edits two files this spec also edits, `oracle/selftest.sh` and `.github/workflows/oracle.yml`, and its scripts call `oracle/run.sh` with `ORACLE_HOST=1`. This spec therefore builds after SPEC-005 ships** (`depends_on: [SPEC-005]`) and starts from SPEC-005's shipped versions of both files, not from today's.

## Goal

`oracle/run.sh` runs the self-test and every subcommand on tools it provisioned itself from the pinned, checksummed inputs (ffmpeg built from the release tarball, OCIO installed from the hashed wheel into a virtual environment), on macOS arm64, Linux x86_64 and Linux aarch64, with no Docker. CI runs that native mode on an Ubuntu and a macOS runner, with the build cached, and keeps the container as a separate job.

## Verified at design time (AGENTS.md section 12 probe)

Run on 2026-12-03 on macOS 26 arm64 (14 cores, Apple clang 21), no Docker started. The Linux runner numbers are read from existing CI logs, not measured here.

- **ffmpeg builds natively from the pinned tarball, fast.** `ffmpeg-9.0.2.tar.xz` from ffmpeg.org matched `FFMPEG_SHA256` in `oracle/PINS` (`shasum -a 256 -c`). The Dockerfile's `./configure` line (`--disable-autodetect --disable-doc --disable-debug --disable-ffplay --disable-ffprobe --disable-x86asm --enable-static --disable-shared`) and `make -j14 ffmpeg`: download 3 s, configure 25 s, make 27 s. Only needs `curl`, `xz`, `tar`, `make` and a C compiler. The binary reports `ffmpeg version 9.0.2`.
- **The ffmpeg binary links macOS system frameworks** even with `--disable-autodetect` (`otool -L` lists libSystem, CoreFoundation, CoreVideo, CoreMedia). They are system libraries, not third-party code, and the `lut3d`/`lut1d` filters do not use them, but "static, no external libraries" is not literally true on macOS. The build tries `--disable-videotoolbox --disable-audiotoolbox` and keeps them only if the build and the self-test still pass; otherwise it records the linked libraries in the cache manifest and says so in `oracle/FINDINGS.md`.
- **The OCIO wheel installs by hash into a venv in 3.4 s.** `python3.13 -m venv`, then `pip install --no-cache-dir --no-deps --only-binary :all: --require-hashes -r req.txt` with the cp313 macOS arm64 hash from PyPI gave `PyOpenColorIO.GetVersion() == 2.6.0`. The same command with an all-zero hash failed with `Expected sha256 000...` and installed nothing. PyPI lists one wheel per Python minor and platform (`cp312` to `cp314` for macOS arm64, macOS x86_64, manylinux x86_64, manylinux aarch64, Windows). `PINS` today holds only the two cp312 Linux hashes, so a native mode needs more `PINS` lines. A host with only Python 3.13 or 3.14 (as the development machine has) cannot use the cp312 hash. Hashes fetched from the PyPI JSON on the same day:

  | key (proposed) | file tag | sha256 |
  |---|---|---|
  | `OCIO_WHEEL_SHA256_CP312_MACOS_ARM64` | cp312 macosx_11_0_arm64 | `8cdf54595a1b6d9843aee7b4a5bf58b8e9b16436ef207adfc8677cbe1000ecb1` |
  | `OCIO_WHEEL_SHA256_CP313_MACOS_ARM64` | cp313 macosx_11_0_arm64 | `b9981290081e818860de7726aa2163e59e3ec24c125e69aa3102070cbb8595ca` (installed and imported) |
  | `OCIO_WHEEL_SHA256_CP313_X86_64` | cp313 manylinux2014 x86_64 | `8b12eb9a2887dae884f4304fb70085d87a4008e9902209bc6361fd046e3feb65` |
  | `OCIO_WHEEL_SHA256_CP313_AARCH64` | cp313 manylinux2014 aarch64 | `69e08ecdd57f3eaaacd1007784b9f420f743143b01cb5b104baf682b8577940c` |

  The existing `OCIO_WHEEL_SHA256_X86_64` and `_AARCH64` are the cp312 manylinux hashes. Each x86_64 tag has **two** manylinux wheels (`manylinux2014` and `manylinux_2_28`) with different hashes; with the 2014 hash and both platform tags allowed, `pip download --require-hashes` picked the 2014 wheel, so a single pinned hash is enough. macOS x86_64 is not covered (no runner or developer need); it is refused with a clear message.
- **The self-test passes on a natively built ffmpeg.** With that ffmpeg (clang, from the tarball) and the cp313 venv, `sh oracle/selftest.sh` ran all 56 cases green in 3.8 s (`ORACLE_HOST=1`, `FFMPEG` and `ORACLE_PYTHON` set). Identity exact fractions for tetrahedral on that build: size 2 0.9675, size 17 0.9812, size 33 0.9816. In the container (gcc 12, aarch64): 0.9675, 0.9784, 0.9789. The self-test bound is 0.97, so the headroom is 0.011 native and 0.008 container; the identical size-2 value shows the difference is in the larger tables only. No bound needs to change.
- **Same-path rebuilds: two builds of the same tarball in the same directory with the same flags gave byte-identical `ffmpeg` binaries (sha256 `bf798edc...`, `cmp` clean); the same build in a different directory gave a different binary (`0e863b83...`), so the binary depends on the build path. The build therefore builds in a fixed directory name relative to the cache and tries `--prefix=/opt/ffmpeg` with `-ffile-prefix-map` for the build directory; it keeps that only if two different cache locations then give identical bytes, and records the result either way. This is a nice-to-have (the sha is not pinned), not an acceptance criterion.**
- **Linux CI cost, from the SPEC-004 run history.** The whole container job (image build including a gcc 12 ffmpeg build on a 4-core x86_64 `ubuntu-latest` runner, then the self-test) took 2 min 48 s (run 47132579055). A native Linux build is the same compile without the image and pull steps, so the budget in this spec is 5 minutes for a cold run and 1 minute for a cache hit. **Not measured:** the macOS runner build time. The probe machine has 14 cores; a standard hosted macOS arm64 runner has fewer, so the build is expected to take a few minutes cold (27 s of `make` scales to roughly 2 to 3 minutes on 4 cores). The build records the measured value.
- **`ubuntu-latest` is not stable.** The runner-images README now lists `ubuntu-latest` as Ubuntu 26.04 (x64). The existing job uses `ubuntu-latest`, which is harmless for a container (the toolchain is inside the image) and wrong for a native build (the compiler and Python are the runner's). The native job names its runners (`ubuntu-24.04`, which ships Python 3.12; `macos-15`, arm64).
- **Not probed:** a native build on Linux (no Linux machine here; the CI run is the probe); whether Linux native `exact` fractions fall inside the same bounds (expected, from the container's x86_64 CI pass, but the compiler differs: gcc 13 against gcc 12); the macOS runner's Python versions. A Docker run was deliberately not started.

## Design

### Modes

`oracle/run.sh` selects a mode from `ORACLE_MODE` (`native`, `container`, `host`); the default is `native`. `ORACLE_HOST=1` keeps working as an alias for `host` (SPEC-005's scripts use it). An unknown value exits 2 naming it. `oracle/run.sh --mode` prints the mode it resolved and exits 0, so tests can assert the default without running anything.

- `native`: call `oracle/native.sh provision` (idempotent, silent when the cache verifies), then run `selftest.sh` or `oracle.py` with `FFMPEG` set to the cached binary and `ORACLE_PYTHON` to the venv's python. **No silent fallback to the container:** if provisioning fails (unsupported platform, a missing tool, no network on a cold cache, a checksum mismatch), exit 2 with the reason and the line `use ORACLE_MODE=container` to try the container.
- `container`: today's behaviour, unchanged.
- `host`: today's `ORACLE_HOST=1` behaviour, unchanged: the host's own `ffmpeg` and Python, versions checked against `PINS` by `pins_match`, for development only.

### `oracle/native.sh`

POSIX `sh`, standard tools only (`curl`, `tar`, `xz`, `make`, a C compiler, `python3`, `shasum -a 256` or `sha256sum`). Subcommands: `provision`, `check`, `paths` (prints `FFMPEG=` and `ORACLE_PYTHON=` lines), and `--help`. It sources `oracle/PINS`.

1. **Cache location.** `${ORACLE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/lut-rs-oracle}`. Nothing is written outside it. Layout: `dl/` (the tarball and the wheel, kept so a rebuild needs no network), `ffmpeg-<version>-<os>-<arch>/` (`bin/ffmpeg` and `MANIFEST`), `venv-<ocio>-<cpXYZ>-<os>-<arch>/`.
2. **ffmpeg.** Download `ffmpeg-$FFMPEG_VERSION.tar.xz` into `dl/` (URL `https://ffmpeg.org/releases/...`; `ORACLE_FFMPEG_URL` overrides it **for tests only**, so the red cases can use a `file://` tarball). Check the sha256 against `FFMPEG_SHA256` **before** extraction; on mismatch delete the download and exit 1 with `reason=tarball_sha256`. Build in a temporary directory inside the cache with the Dockerfile's exact `./configure` flags (one shared definition: the flags move to a `FFMPEG_CONFIGURE` line in `PINS` and the Dockerfile receives it as a build argument, so the two cannot drift), then `mv` the finished directory into place. A half-built directory therefore never has the final name.
3. **MANIFEST.** Written next to the binary: tarball sha256, the configure flags, `cc --version` first line, `uname -sm`, the sha256 of the built `bin/ffmpeg`, and on macOS the `otool -L` list. It is the record of exactly what was built.
4. **`check`** recomputes the binary's sha256 and compares it with the manifest, and compares the manifest's tarball sha256 and configure flags with the current `PINS`. A binary that was modified, a cache built for other pins, or a missing manifest all fail (exit 1, `reason=binary_sha256` or `reason=stale_pins` or `reason=no_manifest`). `provision` rebuilds on a failed `check` instead of trusting the cache. This is what makes the CI cache safe: the cache is an accelerator, never an authority.
5. **The venv.** Pick the wheel hash from `PINS` by the running Python's tag (`cp312`, `cp313`, `cp314`) and the platform. Python minors without a `PINS` hash, and platforms without one, exit 2 with `reason=python_minor` or `reason=unsupported_platform` and the list of supported combinations. Create the venv, download the wheel into `dl/` with `pip download --no-deps --only-binary :all: --require-hashes`, then install it from `dl/` with `--no-index --find-links`. The venv contains `opencolorio` and pip only. A failed hash leaves no venv under the final name.
6. **Pins and the binary's own checksum.** The sha256 of the built `ffmpeg` is **not** put in `PINS`: different compilers produce different binaries (the probe's rebuilds show which differences are only paths, and the container and macOS builds differ in the last bit of tetrahedral output). The pinned inputs (tarball and wheel hashes, the configure flags) plus the manifest are the reproducibility record; the self-test bounds are what proves behaviour.

### `pins_match` and Python

`selftest.sh`'s Python check compares the running Python with `PYTHON_VERSION` exactly (3.12.12). Native mode runs whatever Python the machine has (3.12.3 on `ubuntu-24.04`, 3.13 or 3.14 on a developer machine), so `pins_match` compares the minor version in native mode, and the exact version only in container mode. The tool-version check (ffmpeg, OCIO) is unchanged and still has its two edited-pin red cases.

### CI (`.github/workflows/oracle.yml`)

Two jobs, both triggered as today (pull requests touching `oracle/**` or the workflow, and `workflow_dispatch`):

- `native`: matrix `ubuntu-24.04` and `macos-15`. Restore the cache (`actions/cache`, pinned by full commit SHA as `actions/checkout` is; key `oracle-native-<os>-<arch>-<hash of oracle/PINS and oracle/native.sh>`), run `oracle/run.sh selftest`, then print `selftest baselines` in a log group. The cache path is the default `~/.cache/lut-rs-oracle`. Any step SPEC-005 adds to the oracle job (`regen_tier2.sh --check`, `fetch_selftest.sh`) runs here too.
- `container`: the existing job, `ORACLE_MODE=container ./oracle/run.sh selftest`, on `ubuntu-24.04`. It stays because it is the one place the exact Debian 12 and gcc 12 environment is built. Where SPEC-005's tier-2 byte check differs between native and container output, **the container job is the one that fails** and the native job reports the difference without failing (tier-2 bytes are the container's, per SPEC-005).

Neither job sets `ORACLE_HOST`. The workflow's header comment is updated to say so.

## What the container still does

1. It is the byte reference for any committed tool-generated file whose bytes depend on the build (SPEC-005 tier 2).
2. It is the reference environment for `oracle/FINDINGS.md` numbers (Debian 12, gcc 12, Python 3.12.12, no network at run time).
3. It proves the self-test needs no network once built (`--network none`), which native mode cannot show.

It is not what developers or the default CI path run any more, and nothing requires Docker to be installed to work on the crate. A developer who wants it runs `ORACLE_MODE=container oracle/run.sh selftest`. DEC-009's sentence "run in a pinned container in CI" is the thing this changes; see "Notes for the Implementer".

## Inputs

- **Files to read:** `oracle/Dockerfile`, `oracle/PINS`, `oracle/run.sh`, `oracle/oracle.py` (`ffmpeg_path`, `import_ocio`, `cmd_versions`), `oracle/selftest.sh` (`pins_ok`, the `pins_match` block, how `ORACLE_HOST` is used), `oracle/FINDINGS.md`, `.github/workflows/oracle.yml`, `decisions/DEC-009-oracles-provenance-corpus.md`, `decisions/DEC-011-public-friendly-content.md`, `decisions/DEC-012-ci-gates-and-wasm-test-strategy.md`, `app.just`, `guidance/questions.yaml`.
- **SPEC-005 as shipped:** its versions of `oracle/selftest.sh` and `.github/workflows/oracle.yml`, and `tests/corpus/regen_tier2.sh`. Read them before editing; do not rebase over them blindly.
- **External:** `https://ffmpeg.org/releases/ffmpeg-9.0.2.tar.xz` (checksummed), PyPI `opencolorio` 2.6.0 wheels (hashed), `actions/cache` (the release's commit SHA, looked up when building).

## Outputs

- **Files created:**
  - `oracle/native.sh`: provision, check, paths (above).
  - `oracle/native-selftest.sh`: the red cases below (the cases need no ffmpeg build except the one provisioning case; they use a tiny `file://` tarball with a known checksum and a stub `./configure` where possible).
- **Files modified:**
  - `oracle/run.sh`: the three modes, `--mode`, and the no-fallback rule. Keeps `ORACLE_HOST=1`.
  - `oracle/PINS`: the new wheel hashes (table above, plus cp314 if the build chooses to support it; each hash re-fetched from PyPI at build time and compared with the table), a `FFMPEG_CONFIGURE` line, and a `NATIVE_PYTHON_MINORS` line. Comment lines say which are used by the container and which by native mode.
  - `oracle/Dockerfile`: receives `FFMPEG_CONFIGURE` as a build argument (no default, as the other arguments) instead of a literal flag list; `oracle/run.sh` passes it.
  - `oracle/selftest.sh`: `pins_match` compares the Python minor in native mode (exact in container mode). Keep SPEC-005's tightened margins and mutants exactly as they ship.
  - `oracle/FINDINGS.md`: a section "Native mode": the probe's measured times, the exact fractions per platform and compiler, the macOS linked libraries, and the first CI run's native Linux and macOS numbers.
  - `.github/workflows/oracle.yml`: the two jobs above.
  - `app.just`: `oracle-selftest` runs the default (native) mode; `oracle-selftest-container` runs `ORACLE_MODE=container`.
  - `AGENTS.md` section 5 (Testing): oracle comparisons run natively from checksummed inputs; the container is an option and a CI job. `guidance/questions.yaml`: the DEC question below.
  - `.gitignore`: nothing (the cache is outside the repository).
- **New decision:** a new DEC (number from the repo's `decisions/INDEX.md`, next free) recording the execution change to DEC-009; written in the build, `status: proposed`, for the architect to accept. The build does not edit DEC-009.
- **New flags / environment:** `ORACLE_MODE` (`native` default, `container`, `host`), `ORACLE_CACHE` (default `${XDG_CACHE_HOME:-$HOME/.cache}/lut-rs-oracle`), `ORACLE_FFMPEG_URL` (tests only, default the ffmpeg.org release URL), `ORACLE_NO_PROVISION=1` (fail with `reason=not_provisioned` instead of building; for CI steps and tests). `ORACLE_HOST=1` is unchanged.

## Acceptance Criteria

- [ ] On macOS arm64 with no Docker installed or running, `oracle/run.sh selftest` provisions into the cache and all self-test cases pass; the second run does not touch the network and finishes in under 30 seconds.
- [ ] On `ubuntu-24.04` and `macos-15` the `native` CI job passes with a cold cache in at most 10 minutes and with a warm cache in at most 3 minutes (measured, recorded in `oracle/FINDINGS.md`; if a cold macOS build exceeds 10 minutes the spec is blocked and says so rather than raising the limit).
- [ ] The `container` CI job still passes, unchanged in behaviour.
- [ ] `oracle/run.sh --mode` prints `native` by default, `host` with `ORACLE_HOST=1`, `container` with `ORACLE_MODE=container`; an unknown mode exits 2 naming the value.
- [ ] A failed provision never starts Docker and never leaves a usable-looking cache entry.
- [ ] Every red case below fails for its stated reason, with a passing control.
- [ ] SPEC-005's self-test margins, mutants and workflow steps are still present and still pass.
- [ ] `oracle/FINDINGS.md` records the native-mode numbers; no existing bound is loosened (if a case needs a bound change, the build stops and records it in `guidance/questions.yaml`).
- [ ] Nothing committed contains a home path or username (DEC-011); no Rust dependency or `src/` change; `just gates` and `cargo test --locked` still pass.

## Failing Tests

`oracle/native-selftest.sh` (shell; each case asserts the exit code and the `reason=` text, as `oracle/selftest.sh` does). Run it before the implementation and watch each fail (the script does not exist, then `native.sh` does not exist).

- `native_tarball_checksum_red`: a `file://` tarball with one byte changed: exit 1, `reason=tarball_sha256`, the download deleted, no `ffmpeg-*` directory under the cache. Control: the unchanged tarball passes the checksum step. At-the-bound: a tarball whose checksum differs in only the last hex digit of `FFMPEG_SHA256` fails the same way.
- `native_wheel_hash_red`: a `PINS` copy with one hex digit of the host wheel's hash changed: exit 1, `reason=wheel_hash`, no venv under the final name. Control: the real hash installs and `PyOpenColorIO.GetVersion()` equals `OCIO_VERSION`. (Needs network; the script prints `SKIP native_wheel_hash_red: no network` and exits non-zero with `NETWORK_REQUIRED=1`, so CI cannot skip it silently.)
- `native_cache_tamper_red`: provision once with a stub build, append one byte to `bin/ffmpeg`: `check` exits 1 with `reason=binary_sha256`; `provision` rebuilds and `check` passes. Control: untouched passes. A second case deletes `MANIFEST`: `reason=no_manifest`.
- `native_stale_pins_red`: a `PINS` copy with `FFMPEG_VERSION` or `FFMPEG_CONFIGURE` edited: `check` exits 1, `reason=stale_pins`; with the real `PINS` it passes.
- `native_no_silent_fallback`: with a stub `docker` first on `PATH` that writes a marker file, and a `PATH` without a C compiler: `oracle/run.sh selftest` exits 2 with `reason=missing_tool` naming `cc` and the text `ORACLE_MODE=container`; the marker file does not exist.
- `native_unsupported_python_red`: a `python3` stub reporting minor 3.9: exit 2, `reason=python_minor` listing the supported minors. A stub reporting each supported minor passes this check (controls).
- `mode_selection`: the four `--mode` cases in "Acceptance Criteria", including `ORACLE_HOST=1` winning over nothing else and `ORACLE_MODE=bogus` exiting 2.
- `ci_never_sets_host`: `oracle.yml` has jobs named `native` and `container`, no `ORACLE_HOST` anywhere, and the native job's runners are not `ubuntu-latest` or `macos-latest`. Red: a copy with `ORACLE_HOST: 1` added fails with `reason=ci_sets_host`; a copy with `runs-on: ubuntu-latest` on the native job fails with `reason=floating_runner`.
- `oracle/selftest.sh` `pins_match` (existing cases): in native mode a Python 3.12.3 passes and a 3.11 fails with the minor named; container mode still requires exactly 3.12.12. The two edited-pin red cases stay.

## Non-Goals

- No change to any comparison logic, tolerance or finding (`oracle.py` compare, `identity-baseline`, `oracle-identity-baseline`). Bounds that native mode cannot meet are recorded, not loosened.
- No Windows, no macOS x86_64, no Linux distribution other than the Ubuntu runner and a developer's own.
- No package manager installs (no `apt`, no Homebrew): ffmpeg comes from the tarball only, so a developer's Homebrew ffmpeg is never the oracle.
- No removal of the Dockerfile or the container job; no Docker memory tuning.
- No pinning of the built binary's sha256 in `PINS` (builds differ by compiler).
- No Rust dependency, no `src/` change, no change to `cargo test` or `ci/gates.sh`.
- No edit to DEC-009 or DEC-012; the new DEC and a question carry the change.

## Notes for the Implementer

- **Builds after SPEC-005 ships.** `oracle/selftest.sh` and `.github/workflows/oracle.yml` are edited by both; read SPEC-005's shipped files first. If SPEC-005 is still open, stop (`task.blocked: true`).
- Use `ORACLE_HOST=1` and the host's own tools only for the parts of development that do not need native mode; the point of this spec is to exercise the cache build, which does not need Docker. Do not start Docker. The `container` job is covered by CI, not run locally.
- Keep the self-test's meaning identical across modes: a case that is green in `host` mode and red in `native` mode is a finding, not something to fix by editing the case.
- The probe's tarball download used `curl` against ffmpeg.org; the signing-key note in `PINS` still applies (verify the detached signature when changing `FFMPEG_SHA256`).
- `actions/cache` must be pinned by full commit SHA with a version comment, as `actions/checkout` is. Look up the SHA for the release when building (it was `55cc8345863c7cc4c66a329aec7e433d2d1c52a9` for v6.1.0 on 2026-12-03; confirm).
- On macOS the compiler comes from the Xcode command line tools; `native.sh` checks for `cc` and `make` and names the missing one.
- The DEC question (add to `guidance/questions.yaml`, id `native-oracle-dec`): DEC-009 says external oracles "run in a pinned container in CI". Native mode pins the same versions from the same checksums, but the compiler and OS userland come from the runner. Whether the container job must stay required in CI is the architect's call; this spec keeps it and does not make either job a required check.
- Cost: sum your transcript after your last commit, push and CI wait, or label it a floor. Do not append your own build session to `cost.sessions`; `just handback-sync SPEC-006` does.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`: `type: lesson` (with its N-count) for a recurring
   coding pattern, `type: process-debt` for tooling/process friction. A close
   then forces the decision. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — <answer | none>

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback and the three verify rounds; edit if you disagree.*

1. **What would I do differently next time?**
   — Probe the runner images' Python versions at design (macos-15's `python3` is 3.15, which has no wheel, and the first CI run failed on it), and name the test-only hooks and their exit codes in the spec. Round 2 found that a stop hook which exits 0 can end a real self-test early with a pass; it should have been designed to exit with a code no real run produces and to be shown red when a caller sets it. Also settle which self-test cases need the network at design: the builder said the venv repair case needed it, and verify showed it does not.

2. **Does any template, constraint, or decision need updating?**
   — Recorded as signals, not edited now: (a) a builder's claim that a red case needs the network should be probed with a copy of a provisioned cache; (b) a test-only hook that stops a script early should exit with a code no real run produces; (c) `gh run view --log` can drop whole step logs, so read the job logs through the API before claiming a step ran or was not skipped; (d) a harness-only mutant shows nothing alone and needs a paired real fault; (e) the self-reported cost is a floor again (build 35.4M reported, 37.4M re-summed). DEC-013 stays `proposed` until the architect decides whether the container job stays required (`native-oracle-dec`); DEC-009's "run in a pinned container in CI" no longer matches practice.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec now. Non-blocking, for STAGE-002 or a patch: harden `nested()` to check the hook's message in passing cases; key `tests/corpus/regen_tier2.sh` host leniency to the native mode, so the default developer run on macOS no longer needs `CORPUS_ASSUME_HOST=1`; and run Linux aarch64 native mode once (its wheel hashes are pinned but it has never run).

4. **Where was the worst defect caught?** — verify (round 1: six rules no case showed red; round 2: the stop hook that could pass a real run early and a repair path nothing exercised; both found by mutation, not by the build's own tests).

5. **What can a user do now that they couldn't before?**
   — Run the colour-LUT comparison oracle on a laptop or a CI runner with no container tool and no Docker memory cost: the first run builds the pinned ffmpeg and installs the hashed OCIO wheel into a cache in about a minute locally, then a run takes seconds, and the exact fractions match the container's within the documented bounds on macOS and Linux.

