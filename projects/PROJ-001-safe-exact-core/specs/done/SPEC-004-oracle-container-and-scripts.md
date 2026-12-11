---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-004
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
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
  constraints: [oracles-shown-red, provenance-and-clean-room, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-002, SPEC-005]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-001]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-001's <capability>". Optional; null is acceptable.
value_link: "Advances STAGE-001's delivery of external oracles that are shown red before they are trusted."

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
  tokens_estimate: 15000000
  sessions:
    - cycle: design
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-012
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 14972715
      estimated_usd: 3.38
      duration_minutes: 75
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete build subagent transcript (88 messages, each message.id counted once at its largest output, 14:19 to 14:47 UTC), replacing the 9,551,667 floor the builder took before its final commits and CI wait. The rework turn after verify round 1 (4,221,254 tokens) is recorded as the second build session. Container built and self-tested on linux/aarch64; x86_64 exercised in CI. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a06f674984e493ba1 (each message.id once): input 179, output 85,109, cache write 5m 433,033 / 1h 0, cache read 14,454,394."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 4221254
      estimated_usd: 0.63
      duration_minutes: 20
      recorded_at: 2026-12-03
      notes: "Rework after verify round 1. Re-summed by the orchestrator from the complete builder transcript: 18 unique message ids after 14:47 UTC, each counted once at its largest output, through the last delivered message. The builder's own figure for this turn was 3,948,171, taken before it answered a later request for its report. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a06f674984e493ba1 (each message.id once): input 42, output 14,461, cache write 5m 27,517 / 1h 0, cache read 4,179,234."
    - cycle: verify
      handoff: HANDOFF-013
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3766876
      estimated_usd: 2.06
      duration_minutes: 6
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (31 messages, each message.id counted once at its largest output), replacing the 3,462,201 floor. Reviewed PR 24 at dc9335e; container self-test 48 ok on linux/aarch64, CI oracle job green on x86_64. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a3d6f57610372ba75 (each message.id once): input 61, output 29,554, cache write 5m 151,068 / 1h 0, cache read 3,586,193."
    - cycle: verify
      handoff: HANDOFF-014
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3578775
      estimated_usd: 1.91
      duration_minutes: 10
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (32 messages, each message.id counted once at its largest output), replacing the 2,882,494 floor. Approved PR 24 at d4fad3f; container self-test 56 ok on linux/aarch64; oracle and CI workflows green at d4fad3f. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a7543a2a5d6133fe4 (each message.id once): input 63, output 26,364, cache write 5m 140,571 / 1h 0, cache read 3,411,777."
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
    tokens_total: 26539620
    estimated_usd: 7.98
    session_count: 6
shipped_at: 2026-12-03
---

# SPEC-004: Oracle container and comparison scripts

## Context

DEC-009 requires ffmpeg and OpenColorIO (OCIO) to be run, never read or linked, in a pinned container in CI, with interpolation always selected explicitly, and every comparison shown red. No parser or interpolator can be trusted until a comparison can fail. This spec builds the container and the comparison scripts, answers the two open default-interpolation questions, and measures what "identity" really costs in each tool, because the design probe found that the frame's goal of "an identity LUT at zero error" is not what either tool does (see "Verified at design time").

It adds no library code, no Rust dependency and no `cargo test` step. It depends on SPEC-001 (CI gates) and on SPEC-002 (provenance rows P-10 and P-11, which it updates).

## Goal

`oracle/` holds a pinned container definition and a standard-library Python tool that applies a LUT through OCIO (per sample, `f32`) and through ffmpeg (`lut3d` and `lut1d`, whole image, `u16`) with the interpolation named explicitly, and compares two outputs, printing maximum and 99th-percentile error. A self-test shows each comparison passing on a control and failing, for the stated reason, on a deliberate fault. The measured default-interpolation findings and the identity baseline are written to `oracle/FINDINGS.md`.

## Verified at design time (AGENTS.md section 12 probe)

Run on 2026-12-03 on the author's Mac, with ffmpeg 9.0.2 (Homebrew) and OCIO 2.6.0 (the `opencolorio` Python wheel, via `uv`). These are not the pinned container versions: the build agent re-measures everything below inside the container and records the result.

- **OCIO default interpolation.** On a size-2 LUT with a non-affine corner, `INTERP_DEFAULT` and `INTERP_LINEAR` give the trilinear values; `INTERP_BEST` and `INTERP_TETRAHEDRAL` give the tetrahedral values. At the point (0.25, 0.5, 0.75) the blue output is 0.765625 (trilinear) and 0.75 (tetrahedral); at (0.7, 0.2, 0.4) it is 0.442 and 0.4; at (0.2, 0.7, 0.9) it is 0.907 and 0.9. `INTERP_NEAREST` on a 3D file gave the trilinear values, so it is not a usable selector for 3D LUTs.
- **ffmpeg default interpolation.** `lut3d` with no `interp` option gives the same bytes as `interp=tetrahedral`, and differs from `interp=trilinear`, on the same size-2 LUT. `pyramid` and `prism` match tetrahedral at the one pixel tried (not studied further).
- **The OCIO command-line tools cannot select interpolation.** `ociochecklut` takes a file and a pixel only. Per-sample comparisons therefore use the Python bindings (`FileTransform.setInterpolation`); the command-line tools are used only for accept/reject checks in later specs.
- **Identity is not at zero error in either tool.** A 17-point and a 33-point identity cube (9 decimal digits) through OCIO, 2000 random points: maximum absolute error 8.9e-8 to 1.3e-7, both interpolations, sizes 2, 17, 33. Through ffmpeg `lut3d` on 256 by 256 random `rgb48le` pixels: maximum error 1 code value, exact fraction 0.9919 (trilinear) and 0.9804 to 0.9813 (tetrahedral), sizes 17 and 33. The second number is below DEC-009's "at least 99.9% exact" for the same-interpolation `u16` row, so that tolerance cannot hold for even the identity on this ffmpeg. It goes to `guidance/questions.yaml` for the architect; this spec does not edit DEC-009.
- **Not probed.** The container itself (the Docker daemon was not running); Linux builds of either tool; ffmpeg `lut1d` and 1D cubes in either tool; float pixel formats in ffmpeg; out-of-domain inputs; `pyramid` and `prism` beyond one pixel.

## Inputs

- **Files to read:** `decisions/DEC-009-oracles-provenance-corpus.md`, `decisions/DEC-012-ci-gates-and-wasm-test-strategy.md`, `docs/provenance.md` (rows P-10, P-11), `docs/brief/lut-rs-technical-brief.md` (sections "Verification" and the open questions), `.github/workflows/ci.yml` and `ci/gates.sh` (style of the existing gates), `justfile`, `AGENTS.md`.
- **External tools, run only:** ffmpeg and OCIO (the `opencolorio` Python wheel, which also provides `ociochecklut` and `ocioconvert`). Do not read their source for any reason. Their own `-h` and `--help` output and published documentation may be read.
- **Web access:** needed to find an image digest and download release artefacts. If a download cannot be verified (checksum, signature or published digest), say so in the handback and do not pin it.

## Outputs

- **Files created:**
  - `oracle/Dockerfile`: the container. Base image by digest (never a floating tag), ffmpeg and OCIO at exact versions, Python 3 with no third-party package except the OCIO wheel, no network at run time.
  - `oracle/PINS`: `KEY=value` lines, one per pin (`BASE_IMAGE`, `FFMPEG_VERSION`, `OCIO_VERSION`, `PYTHON_VERSION`, plus a checksum or digest for each downloaded artefact). The Dockerfile reads its versions from here, and the self-test compares the running tools against it.
  - `oracle/oracle.py`: the tool, standard library plus `PyOpenColorIO`, subcommands below.
  - `oracle/selftest.sh`: runs the cases in "Failing Tests" and exits non-zero on the first wrong result.
  - `oracle/run.sh`: `docker build` and `docker run` of the self-test and of any one subcommand; `ORACLE_HOST=1` runs on the host's own tools for development only (the CI job never sets it).
  - `oracle/FINDINGS.md`: the default-interpolation findings, the identity baselines and the versions they were measured on, each with the command that reproduces it.
  - `.github/workflows/oracle.yml`: builds the container and runs the self-test, on `workflow_dispatch` and on pull requests that touch `oracle/**` or this workflow. It does not run on every change and it is not part of `cargo test`.
- **Files modified:**
  - `justfile`: recipe `oracle-selftest` calling `oracle/run.sh selftest`.
  - `docs/provenance.md`: P-10 and P-11 name the pinned versions in `Source`, put the tool's licence in `Terms` (never the letters `GPL` in `Source`, the ledger test rejects them), and go from `planned` to `verified` only if the agent ran the tool's own help output (`ffmpeg -h filter=lut3d`, the OCIO Python docstring or `--help`) and says so, with the date, in `Checked`; otherwise they stay `planned` with `-`.
  - `guidance/questions.yaml`: add the identity-baseline question (below); in `ocio-default-interp` add a note with the pinned-version answer (the architect closes it).
  - `docs/architecture.md` or `README.md`: one line pointing at `oracle/`, only if either already lists the top-level directories.
- **Subcommands of `oracle.py`** (all take explicit arguments; none has a default interpolation):
  - `versions`: prints `ffmpeg=<v>` and `ocio=<v>` lines and exits 0.
  - `gen-identity --dims {1,3} --size N --out FILE`: writes an identity `.cube` with 9 decimal digits.
  - `gen-points --lut FILE --seed S --count C --out FILE`: writes little-endian `f32` RGB triples: every grid node, every cell centre of the first cell along each axis, `C` seeded uniform points in the domain and eight out-of-domain points. The seeded points use `random.Random(S).random()`.
  - `gen-image --width W --height H --seed S --out FILE`: writes `rgb48le` pixels, uniform random codes plus every grid-node code for a size given by `--nodes N` (only when `N - 1` divides 65535).
  - `ocio-eval --lut FILE --interp {linear,tetrahedral} --points FILE --out FILE`: applies the file through `FileTransform` with that interpolation, `f32` in and out.
  - `ffmpeg-apply --filter {lut3d,lut1d} --lut FILE --interp NAME --in FILE --size WxH --out FILE`: `rgb48le` in and out. `NAME` must be one the filter documents; any other is a usage error (exit 2).
  - `compare A B --kind {f32,u16} [--max-abs X] [--max-codes N] [--min-exact F]`: see below.
- **Output line.** `compare` prints exactly one summary line `ORACLE kind=<k> n=<count> max=<v> p99=<v> exact=<frac> verdict=<pass|fail> reason=<text>` where `count` is the number of components compared, `max` and `p99` are the largest and 99th-percentile absolute error (`f32` in value units, `u16` in codes), and `exact` is the fraction of components with zero error. The 99th percentile is nearest-rank on the ascending absolute errors: element `ceil(0.99 * n) - 1`. `reason` is `ok` or the name of the first violated bound among `max_abs`, `max_codes`, `min_exact`, `nonfinite`.
- **Exit codes.** `0` pass; `1` a tolerance was exceeded or a value is non-finite; `2` a harness or tool error (unreadable file, unequal lengths, bad argument, tool failed). A missing tolerance flag means that bound is not checked and the line says `reason=ok`.
- **New flags and defaults.** None has a default interpolation. `--max-abs`, `--max-codes` and `--min-exact` default to unchecked.

## Acceptance Criteria

- [ ] `oracle/Dockerfile`, `PINS`, `oracle.py`, `selftest.sh`, `run.sh` and `FINDINGS.md` exist; `just oracle-selftest` exits 0 inside the container; `.github/workflows/oracle.yml` is green on the PR (or, if CI cannot start, the handback says so and the architect runs it).
- [ ] The base image is pinned by digest and each downloaded artefact by checksum; no `latest` tag, no unpinned package; versions are in `PINS` and the self-test fails if the running tools differ from them.
- [ ] Every failing case in "Failing Tests" fails for the stated reason (exit code and `reason` checked), and each has a passing control.
- [ ] `FINDINGS.md` records, on the container's own versions: what OCIO `INTERP_DEFAULT` and `INTERP_BEST` resolve to for 3D LUTs, what ffmpeg `lut3d` does with no `interp`, and the identity baselines for OCIO and ffmpeg (maximum error and exact fraction, per size and interpolation, 1D and 3D), each with its command.
- [ ] `guidance/questions.yaml` has the identity-baseline question with the measured numbers.
- [ ] `docs/provenance.md` rows P-10 and P-11 updated as above; `cargo test --locked` (including `provenance_ledger`) and `just gates` still pass.
- [ ] No `cargo test` step runs an oracle; nothing under `src/` or `tests/` changes except possibly none; no Rust dependency added; everything committed is public-friendly (DEC-011).
- [ ] No tool source was read; no tool output beyond fixtures generated by the scripts is committed.

## Failing Tests

`oracle/selftest.sh` is the test. Each case runs the named command and asserts the exit code **and** the `reason` text (so a case cannot pass or fail for the wrong reason, the lesson of SPEC-001 and SPEC-003). Fixtures are generated by the scripts into a temporary directory; none is committed. Sizes used for `u16` faults satisfy `N - 1` divides 65535 so every node falls on an integer code (`N = 16`, node 8 is code 34952).

- `pins_match`: `oracle.py versions` equals `PINS`. Red if a pin is edited without rebuilding.
- `p99_definition`: two `f32` files of 200 values whose differences are `i/1000` for `i = 0..199` give `p99=0.197` and `max=0.199` (nearest rank; an interpolated or off-by-one definition gives 0.198 or 0.19702).
- `compare_exit_codes`: equal files exit 0 with `exact=1.0`; unequal lengths exit 2 with `reason=length`; a NaN in either file exits 1 with `reason=nonfinite`; an unreadable path exits 2.
- `ocio_identity_f32`: identity size 17, both interpolations, `--max-abs 1e-6`: exit 0. The measured maximum is recorded in `FINDINGS.md`.
- `ocio_node_fault_red` and control: identity size 17 with node (8,8,8) raised by 2e-5 against the identity expectation, `--max-abs 1e-5`: exit 1, `reason=max_abs`, `max` between 1.9e-5 and 2.1e-5. Control: raised by 5e-6: exit 0.
- `ocio_interp_distinguished`: on the non-affine size-2 LUT from the probe (corner `1 1 0.5`), `linear` against `tetrahedral` at `--max-abs 1e-5` exits 1 with `reason=max_abs` and `max` about 0.0156; `linear` against `linear` exits 0. Also assert `INTERP_DEFAULT` equals `linear` and `INTERP_BEST` equals `tetrahedral` on that LUT (the recorded finding; red if a newer OCIO changes it).
- `ffmpeg_identity_u16`: identity size 17 and 33 (3D) and the 1D identity, both interpolations in turn, `--max-codes 1 --min-exact 0.97`: exit 0. (If the 1D baseline is worse than this, STOP and ask; do not loosen it silently.)
- `ffmpeg_node_fault_red` and control: `N = 16` identity with node (8,8,8) moved by 2 codes against the unmodified identity run, `--max-codes 1`: exit 1, `reason=max_codes`, `max=2`. Control: moved by 1 code: exit 0 with `max=1`. The image includes the node's exact code.
- `ffmpeg_interp_distinguished`: the non-affine size-2 LUT through ffmpeg with `trilinear` against `tetrahedral`, `--max-codes 1`: exit 1, `reason=max_codes`; and the no-`interp` run equals `tetrahedral` exactly (`max=0`). This is the recorded ffmpeg finding.
- `ffmpeg_exact_fraction_finding`: ffmpeg identity size 17 tetrahedral against the input, `--min-exact 0.999`: exit 1, `reason=min_exact` (the measured fact that DEC-009's 99.9% cannot hold even for the identity). If the container's ffmpeg reaches 0.999 this case is red; then record that in `FINDINGS.md` and the question, and change the case with the architect.
- `ocio_unknown_interp`, `ffmpeg_unknown_interp`: an interpolation name the tool does not document exits 2 with a usage message, never falls back to a default.

## Non-Goals

- No Rust code, no `cargo test` integration, no dependency of any kind in the crate.
- No comparison of any lut-rs output yet (no parser or evaluator exists); the harness compares tools with each other and with the input.
- No committed fixtures and no corpus (SPEC-005); the corpus will reuse these scripts.
- No `ocio` or `lut-cube` dev-dependency (each needs its own decision).
- No change to DEC-009's tolerances; findings go to `guidance/questions.yaml`.
- No Core Image comparison, no GPU comparison.
- No tool is read, copied from or linked, and no tool binary is committed.

## Notes for the Implementer

- Pin first, then measure. Choose OCIO `2.6.0` from the wheel and ffmpeg `9.0.2` if both can be obtained and verified on Linux for the container's architecture; otherwise pin what you can verify and say so. The design probe numbers are from macOS arm64; Linux x86_64 and aarch64 may differ in the last bit. Report the bounds you measured; the self-test bounds in this spec (1e-6, 1 code, 0.97) have headroom over the probe but are not guaranteed.
- If `docker` is unavailable or its daemon is not running where you work, develop with `ORACLE_HOST=1` on host tools, say in the handback that the container build was not exercised locally, and rely on CI. Never mark the container criterion done from a host run.
- `ffmpeg-apply` must make the format explicit (`-f rawvideo -pix_fmt rgb48le`) and must not let ffmpeg pick a default pixel format or filter option.
- Keep `oracle.py` standard library only apart from `PyOpenColorIO`: no numpy, no `unsafe` equivalents. It is tooling, not shipped code, but it still must not hide a failure: any tool error is exit 2 with the message on stderr.
- For the node-fault cases, generate the faulty LUT by editing the identity text, not by a second code path that could share a bug with the thing being checked.
- Do not weaken a case to make it pass. If a bound in "Failing Tests" does not hold on the container's tools, stop, record the measurement in `guidance/questions.yaml` and the handback, and ask.
- Branch `feat/spec-004-oracle-container`, one PR, description from `just pr-body SPEC-004 build`.

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback and the two verify rounds; edit if you disagree.*

1. **What would I do differently next time?**
   — At design, for every check ask "can the check tell the right tool call from a wrong one that gives the same output?" Round 1 found six mutants that survived because the pinned tools' defaults give the same bytes as the explicit settings (interpolation never observable), two bound comparisons had no at-the-bound control, and a failed tool run could be hidden by a stale output file. The design probe did catch the larger error earlier: the frame promised "identity at zero error", and measuring showed neither tool does that.

2. **Does any template, constraint, or decision need updating?**
   — Recorded as signals, not edited now: (a) value-independent checks (a printed filter graph, an interpolation read back from the transform) close output-equivalent mutants, but a print that can differ from what is passed still survives, and a just-over case at 1e-4 does not catch an added slack of 1e-5; (b) a self-reported cost is a floor again: the first build turn was 9,551,667 against 14,972,715 re-summed. DEC-009's 99.9% exact bound for ffmpeg `u16` cannot hold even for an identity LUT; that and the 1D finding are open questions for the architect, not edited here.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-005 reuses `oracle.py` and should tighten `compare_max_abs_just_over` and `compare_min_exact_just_over` to a margin near the representable limit, and may observe ffmpeg's own parse of `interp` instead of the printed graph. The architect decides the tolerances (`identity-baseline`, `oracle-identity-baseline`) before SPEC-004's numbers are used as release gates.

4. **Where was the worst defect caught?** — verify (an ffmpeg failure could be masked by a stale output file of the right size; found by mutation, not by the build's own tests).

5. **What can a user do now that they couldn't before?**
   — none directly; this spec delivers a pinned container and a tool that applies a LUT through OCIO and ffmpeg with the interpolation named explicitly and prints maximum and p99 error, each comparison shown failing for its stated reason. It records what each tool's default interpolation is and how far from exact an identity LUT really comes out.

