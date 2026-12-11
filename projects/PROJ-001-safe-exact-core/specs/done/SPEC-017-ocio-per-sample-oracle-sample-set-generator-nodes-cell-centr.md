---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-017
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-003
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-006, DEC-009, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [oracles-shown-red, zero-runtime-dependencies, test-before-implementation, public-friendly-content, provenance-and-clean-room]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-004, SPEC-006, SPEC-016, SPEC-018]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-016]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-003's <capability>". Optional; null is acceptable.
value_link: "per-sample OCIO agreement for Cube::eval on the whole accepted corpus, the evidence behind STAGE-003's OCIO claim and DEC-009's measured tolerance"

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
  tokens_estimate: 50000000
  sessions:
    - cycle: build
      handoff: HANDOFF-051
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 33657913
      estimated_usd: 7.11
      duration_minutes: 80
      recorded_at: 2026-12-08
      notes: "Re-summed by the orchestrator after the merge from the full build transcript (subagent file agent-a1748773e54da43dc, 143 messages, each message.id once with its largest output_tokens): 33,657,913. The builder reported a floor of 30,500,000 before its final commit and push. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a1748773e54da43dc (each message.id once): input 292, output 150,952, cache write 5m 938,686 / 1h 0, cache read 32,567,983."
    - cycle: verify
      handoff: HANDOFF-052
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 16501700
      estimated_usd: 6.66
      duration_minutes: 100
      recorded_at: 2026-12-08
      notes: "Re-summed by the orchestrator after the merge from the full verify transcript (subagent file agent-a11d5c9397e9168ac, 95 messages, each message.id once with its largest output_tokens): 16,501,700. The verifier reported a floor of 14,584,923 before its final commit. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a11d5c9397e9168ac (each message.id once): input 218, output 72,923, cache write 5m 399,655 / 1h 0, cache read 16,028,904."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-08
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 50159613
    estimated_usd: 13.77
    session_count: 3
shipped_at: 2026-12-08
---

# SPEC-017: OCIO per-sample oracle: sample-set generator (nodes, cell centres, edges, out-of-domain), comparison script printing max and p99, about 500 samples per accepted corpus file including the Resolve shaper files, shown red; DEC-009's OCIO row amended from measurement (needs trilinear)

## Context

Part of STAGE-003 (Evaluation) in PROJ-001. DEC-009 promises OCIO agreement per sample, but SPEC-004 measured only identity tables, and the corpus's Resolve shaper files were deferred from STAGE-002. SPEC-016 shipped `Cube::eval` (trilinear, shaper then 3D). This spec checks it, sample by sample, against OpenColorIO on every corpus file that both lut-rs and OCIO accept.

## Goal

A sample-set generator and a comparison driver check about 500 samples per accepted corpus file against OCIO 2.6.0 with linear (trilinear) interpolation. They print the maximum and p99 per file and fail on a tolerance chosen by the user on 2026-12-08: relative above magnitude 1, plus a slope allowance for shaper files. Each comparison rule is shown red against its own fault, next to a passing control. The measurements go into `oracle/FINDINGS.md`, and the build proposes the exact DEC-009 and brief wording. Those edits are made at ship, with the user's approval.

## Verified at design time (AGENTS.md section 15 probe)

Each fact was checked on `main` at `3b8daa2`, on macOS arm64 with the native oracle (`oracle/run.sh versions`: ffmpeg 9.0.2, OCIO 2.6.0). The probe crate is not committed. STOP if any fact has moved or differs.

1. **The accepted set is 50 files.**
   - 43 tier-1 rows in `tests/corpus/tier1/MANIFEST.tsv` have `lenient` in {`accept`, `accept+warn`} and `ocio` = `accept`.
   - Tier 2 has 5 files and tier 3 has 2 (`tests/corpus/tier2/*.cube`, `tests/corpus/tier3/*.cube`).
   - 8 tier-1 files that lut-rs accepts are rejected by OCIO, so they are out of the set: `domain_and_range`, `video_range`, `domain_and_shaper`, `comment_trailing`, `keyword_unknown`, `lone_cr`, `bom`, `keyword_after_data`.
2. **`oracle.py`'s header reader fails on two accepted files.** `read_cube_header` (`oracle/oracle.py` line 46) opens the file as ASCII (line 51) and matches keywords case-sensitively (line 56). So `ocio-eval` exits 2 on `keyword_case.cube` (lower-case keywords) and on `comment_non_ascii.cube` (UTF-8 in a comment), before OCIO is called.
3. **An absolute 1e-5 tolerance fails on HDR values.** The probe used a 500-point set per file: 8 corners, 96 nodes, 96 cell centres, 96 edge points, 24 out-of-domain points and 180 random ones, with no specials. It compared lut-rs `Cube::eval` with `ocio-eval --interp linear`:
   - `number_1e37.cube`: max `|a - o|` = 6.3e29, because its outputs are near 1e37. Relative to `|o|` that is 2.3e-7.
   - `resolve_shaper_3d_17.cube`: max `|a - o|` = 9.8e-4, with outputs up to about 1,347 in magnitude.
4. **Relative above magnitude 1, every other file agrees within 3e-7.** With `e = |a - o| / max(1, |o|)`:
   - 47 of the 48 files OCIO could read have max `e` at most 2.95e-7. The worst is `out_of_range.cube`.
   - Identity, swap, invert and the domain files have max `e` of 1.19e-7, p99 5.96e-8. The 1D files have 0.
   - The outlier is `resolve_shaper_3d_17.cube`: max `e` = 4.64e-5, and 7 of 1,500 components exceed 1e-5.
5. **The shaper outlier is slope, not disagreement.** That file's 3D table has entries as low as -1,347 and jumps of about 1,000 between neighbouring nodes. 65 of its 1,500 components (4.3%) exceed 1e-6 relative. Every one of them is within the slack below: `|a - o|` is at most the slack plus `2 * ulp(o)`. So a difference of at most 2 ULP in the value the shaper hands to the 3D table explains every difference. The slack is tight: moving the shaper's red output by 4 ULP before the 3D table (a fault) fails both rules on 468 of 1,500 components, and by 16 ULP on 648. The tier-1 shaper files (`shaper_3d`, `shaper_3d_reversed`, `shaper_ranges`) are within 1.2e-7 relative without the slack.
6. **Which files can tell the interpolations apart.** OCIO tetrahedral against lut-rs trilinear differs by up to 0.118 on `tier2/iridas_acescg_to_srgb_17` (p99 0.022) and 0.016 on `tier3/green_to_white`. It differs by at most 1.2e-7 on `gamma2_17` and `saturation_half_17`, which are separable or affine, so those two cannot show a wrong interpolation.
7. **A ULP metric is unsuitable.** `out_of_range.cube` reaches 148 ULP at 2.95e-7 relative, because its outputs are near zero. The relative-with-floor metric avoids that.
8. **Special inputs agree exactly.** On `invert_17`, `shaper_3d`, `identity_1d_17` and `domain_only`, lut-rs and OCIO give bit-identical outputs for NaN on one channel, `+inf`, `-inf`, `-0.0`, `1e30` and `-1e30`. Out-of-domain points (24 per file) are inside the figures in fact 4.
9. **The API the example needs is public.** `parse` and `ParseOptions` (`src/parse/reader.rs` line 54). `Cube::eval` (`src/model/cube.rs` line 103). `Lut1d::eval` (`src/model/lut1d.rs` line 125). `Lut3d::eval` (`src/model/lut3d.rs` line 112). `Body::Shaped { shaper, lut }`, and `domain()`, `size()`, `Domain::lo()` and `Domain::hi()`.
10. **Where the oracle runs.** `.github/workflows/oracle.yml` runs on `oracle/**`, `tests/corpus/**` and its own file (lines 20 to 24). It has three native jobs (`ubuntu-24.04`, `ubuntu-24.04-arm`, `macos-15`) and one container job. The container has no Rust toolchain; `oracle/run.sh` mounts a host directory with `ORACLE_MOUNT`.
11. **The tolerance texts.** DEC-009's tolerance line is `decisions/DEC-009-*.md` line 44 ("OCIO, same interpolation, `f32` at most 1e-5 absolute"). The brief has it at line 435 (table) and line 492 (LUT-005 row).

## Inputs

- **Files to read:** `oracle/oracle.py`, `oracle/run.sh`, `oracle/selftest.sh` (case style: exit code and `reason`), `oracle/FINDINGS.md`, `tests/corpus/tier1/MANIFEST.tsv`, `tests/corpus/README.md`, `.github/workflows/oracle.yml`, `examples/write_samples.rs` (example style and lint allowances), `src/model/cube.rs`, `src/eval.rs`.
- **External tools:** the pinned OCIO 2.6.0 through `oracle/run.sh` (native by default; container with `ORACLE_MODE=container`). No network beyond what `oracle/native.sh` already uses.

## Outputs

- **Files created:**
  - `examples/oracle_samples.rs`, std only. It writes the sample set, runs lut-rs, and writes the slack.
  - `oracle/per_sample.sh`, POSIX sh. It is the driver over the accepted set, and has a `--selftest` mode.
- **Files modified:**
  - `oracle/oracle.py`:
    - the header reader is fixed (fact 2);
    - `compare` gains `--max-rel` and `--slack`;
    - `ocio-eval` is unchanged otherwise.
  - `oracle/selftest.sh`: cases for the new `compare` options.
  - `.github/workflows/oracle.yml`: the driver and its self-test run in all four jobs; the paths gain `src/**`, `examples/oracle_samples.rs` and `Cargo.toml`.
  - `oracle/FINDINGS.md`: a "Per-sample agreement (SPEC-017)" section.
- **Not modified here:** DEC-009 and the brief. The build writes the proposed wording in its handback, and the edits are made at ship with the user's approval.

## Behaviour

### The sample set (`cargo run --release --example oracle_samples -- points <cube> <out.f32> <classes.txt>`)

- **Reading.** The file is read with `parse` in lenient mode (`ParseOptions::default()`).
- **The sampled stage.**
  - For `Body::D1` and `Body::D3`, the sampled domain and size are the table's.
  - For `Body::Shaped`, they are the shaper's, because the shaper is applied to the input. Nodes and cell centres are the shaper's.
- **The seed.** It is the FNV-1a 64-bit hash of the file name (base name, bytes), XORed with `0x5EED_0017_0CE0_0017`, and fed to a xorshift64. So the set is fixed per file and independent of the path.
- **Positions.** A position `t` on an axis becomes a coordinate `lo + t * (hi - lo)`, computed in `f64` and rounded once to `f32`.
- **Classes, in this order, 512 points:**

  | Class | Count | Points |
  |---|---|---|
  | `corner` | 8 | every combination of `lo` and `hi` per axis |
  | `node` | 96 | each axis at a random node index |
  | `centre` | 96 | each axis at a random cell centre, `(i + 0.5) / (N - 1)` |
  | `edge` | 96 | random `t`, with one random axis at exactly 0 or 1 |
  | `ood` | 24 | random `t`, with one random axis at `-d` or `1 + d`, `d` uniform in [1e-3, 0.5] |
  | `special` | 8 | NaN on red; NaN on green; `+inf`; `-inf`; `-0.0`; `1e30`; `-1e30` (each on red, others at the domain's middle); and all three channels at `lo` with `-0.0` where `lo` is 0 |
  | `random` | 184 | random `t` on every axis |

- **Output.** The points are written as little-endian `f32` RGB triples. `classes.txt` gets one line per class, `<class> <count>`, in the order above.

### lut-rs and the slack (`... -- run <cube> <points.f32> <out.f32> <slack.f32>`)

- **Output.** `out.f32` is `Cube::eval(point, Interp::Trilinear)` per point, as little-endian `f32`.
- **The slack.** `slack.f32` has one `f32` per output component.
  - For `Body::Shaped`:
    - let `m = shaper.eval(point)` and `base = lut.eval(m, Trilinear)`;
    - for each axis of `m`, and each of -2, -1, +1 and +2 ULP on that axis (stepping the bit pattern away from or towards zero as the sign requires), evaluate `lut.eval`;
    - the slack of each output component is the largest `|change|` seen.
  - For every other body, the slack is 0.
  - The `run` mode asserts `base == cube.eval(point)` bit for bit and exits 2 if not. That keeps the slack tied to the path that was compared.
- **Fault hooks, for the self-test only.** The environment variable `LUT_RS_ORACLE_FAULT` selects one. When it is unset or empty, no fault applies; any other unknown value is an error (exit 2).
  - `bump:<x>`: the first finite output component `v` of each point becomes `v + x * max(1, |v|)`.
  - `shaper-ulp:<k>`: on `Body::Shaped`, `m` is moved by `k` ULP on red before `lut.eval`, without changing the slack.
  - `drop-class:<name>`: the `points` mode writes no points of that class, and still lists the class's count in `classes.txt` as it was written (0).
  - `nan-out`: the first output component of point 0 becomes NaN.

### Comparison (`oracle.py compare <a> <b> --kind f32 --max-rel <x> [--slack <file>]`)

- **Per component**, with `a` from lut-rs and `o` from OCIO:
  - If both are NaN, or both are the same infinity, it passes.
  - If exactly one is non-finite, or they are different infinities, it fails with `reason=nonfinite`.
  - Otherwise let `e = |a - o| / max(1, |o|)`, in `f64`. The component passes if `e <= x`. It also passes if a slack file is given and `|a - o| <= slack + 2 * ulp(o)`, with `ulp(o)` the gap from `|o|` to the next `f32` up.
- **Output.** One line, in the existing `ORACLE` format with three new fields: `ORACLE kind=f32 n=<n> max=<max e> p99=<p99 e> exact=<fraction a == o bit for bit> slack_used=<count passing only by slack> verdict=<pass|fail> reason=<ok|max_rel|nonfinite>`.
  - `max` and `p99` are of `e`, over finite pairs. p99 is the nearest-rank element, as in the existing `compare`.
  - `--max-rel` and `--max-abs` cannot be given together (exit 2).
  - The slack file must have the same length as the outputs (exit 2, `reason=length`).
- **Existing callers are unchanged.** `compare` without `--max-rel` behaves exactly as now, so every existing self-test case keeps its result.

### The header reader

- `read_cube_header` reads the file as bytes and decodes it as Latin-1, so no byte fails.
- It matches the four keywords (`LUT_1D_SIZE`, `LUT_3D_SIZE`, `DOMAIN_MIN`, `DOMAIN_MAX`) case-insensitively.
- It recognises `LUT_1D_INPUT_RANGE` and `LUT_3D_INPUT_RANGE` only so as not to misread them; it does not use them.
- Its only uses stay `ocio-eval`'s 1D tetrahedral refusal and `gen-points`.

### The driver (`oracle/per_sample.sh [--interp trilinear]`)

1. **The file list.** It derives the accepted set from `MANIFEST.tsv` (lenient accepts and `ocio` = `accept`), then adds every `.cube` file in tier 2 and tier 3.
   - The total must be 50, a constant in the script. A different count exits 1 with `reason=file_count` and both numbers.
   - `PERSAMPLE_MANIFEST` may name another manifest; it exists for the self-test only.
2. **Build.** It builds the example once (`cargo build --release --example oracle_samples`).
3. **Per file:**
   - It runs `points`, and checks `classes.txt` against the table above. A mismatch exits 1 with `reason=sample_classes`.
   - It runs `run`, then `oracle/run.sh ocio-eval --interp linear`, then `oracle/run.sh compare --max-rel 1e-6`. Shaped files also get `--slack`.
   - It prints the file's tier-relative name and its `ORACLE` line.
4. **Summary.** The last line is `PERSAMPLE files=<n> pass=<n> worst=<max e> worst_file=<name> slack_used=<total>`. The exit code is 0 only if every file passed.
5. **Interpolation.** `--interp` accepts only `trilinear` (the default). Anything else exits 2. SPEC-018 adds `tetrahedral`.
6. **Container mode.** With `ORACLE_MODE=container`, the points, outputs and slack are written under a directory mounted with `ORACLE_MOUNT`, and the example runs on the host.

### The tolerance

The bound is `max_rel = 1e-6`. It is DEC-009's 1e-5 tightened ("to tighten after the first CI run"), with about 3× headroom over the probe's 2.95e-7. The slack applies to `Body::Shaped` only.

STOP and ask the architect if any of these happen:
- any non-shaped file exceeds 1e-6 on any runner;
- a shaped file needs the slack on more than 10% of its components (the probe saw 4.3%);
- any file needs a different bound on a different runner.

## Nearest wrong behaviour

Each item must be built as a mutant or a fault, and must fail.

1. **Absolute instead of relative.** `e` computed as `|a - o|` fails `number_1e37` and the shaper file (fact 3). Computed as `|a - o| / |o|` without the floor, it blows up near zero. A self-test case shows each.
2. **The floor on the wrong side.** `max(1, |a|)` instead of `max(1, |o|)`: show it changes a verdict with a crafted pair, where `a` is large and wrong, `o` is small, and the result would pass.
3. **Slack applied to every file.** A `bump` fault on a non-shaped file must still fail, so the slack must not turn on for `D1` or `D3`.
4. **Slack that swallows real faults.** `shaper-ulp:16` on `resolve_shaper_3d_17` must fail. With no fault, the same file must pass. And with the slack removed it must fail (fact 4), so the slack is shown to be needed, not decorative.
5. **Slack from the wrong stage.** A slack computed by moving the shaper's input instead of its output gives zero for many components (seen in the design probe). With it, the shaper file fails. The spec's slack moves `m`.
6. **Wrong OCIO interpolation.** `ocio-eval --interp tetrahedral` against lut-rs trilinear, on `tier2/iridas_acescg_to_srgb_17`, must fail. It is neither separable nor affine; fact 6 shows why `gamma2_17` or `saturation_half_17` would not do.
7. **A missing class.** `drop-class:node` must fail with `reason=sample_classes`.
8. **A dropped file.** A manifest copy with one accepted row changed to `reject` in the `ocio` column must fail with `reason=file_count`.
9. **Non-finite mismatch.** `nan-out` must fail with `reason=nonfinite`. And NaN against NaN must pass: the specials class depends on it.
10. **The header reader.** Reverting either half of the fix (ASCII decoding, case-sensitive match) must make the driver fail on `comment_non_ascii` or `keyword_case`.

## Acceptance Criteria

- [ ] `oracle/per_sample.sh` passes on the accepted set of 50 files, 512 points each, in native mode on macOS arm64 locally. In CI it passes in all three native jobs and in the container job, and prints per-file `ORACLE` lines and the `PERSAMPLE` summary.
- [ ] `oracle/per_sample.sh --selftest` shows every "Nearest wrong behaviour" item red with the stated `reason`, each next to a passing control. It runs in every oracle job.
- [ ] The new `compare` cases in `oracle/selftest.sh` pass, and every existing case keeps its result.
- [ ] `oracle/FINDINGS.md` has a "Per-sample agreement (SPEC-017)" table with one row per file, from the container job (the reference environment):
  - max and p99 of `e`;
  - the exact fraction;
  - `slack_used`.
  It also notes any native runner that differs.
- [ ] The handback proposes the exact replacement text for DEC-009 line 44's OCIO clause and for the brief's lines 435 and 492.
- [ ] Gates:
  - `cargo test --locked`, `just gates`, `just validate` and `just decisions-index --check` pass;
  - the example compiles under the crate's lints, with reasoned `#[allow]`s as in `write_samples.rs`;
  - no new dependency.

## Failing Tests

Write these first. Each must fail before the implementation exists, for its own reason.

- **`oracle/per_sample.sh --selftest`** (new). Cases, each asserting the exit code and the `reason`:
  - `persample_control`: no fault, the whole set → exit 0.
  - `persample_bump_over`: `bump:2e-6` on `saturation_half_17` → exit 1, `max_rel`.
  - `persample_bump_under`: `bump:5e-7` on the same file → exit 0.
  - `persample_slack_not_global`: `bump:2e-6` on `identity_17` → exit 1, `max_rel`.
  - `persample_shaper_fault`: `shaper-ulp:16` on `resolve_shaper_3d_17` → exit 1, `max_rel`.
  - `persample_shaper_needs_slack`: `resolve_shaper_3d_17` compared without `--slack` → exit 1, `max_rel`.
  - `persample_wrong_interp`: OCIO tetrahedral on `iridas_acescg_to_srgb_17` → exit 1, `max_rel`.
  - `persample_missing_class`: `drop-class:node` → exit 1, `sample_classes`.
  - `persample_file_count`: a damaged manifest copy → exit 1, `file_count`.
  - `persample_nonfinite`: `nan-out` → exit 1, `nonfinite`.
  - `persample_unknown_interp`: `--interp cubic` → exit 2.
  - `persample_unknown_fault`: `LUT_RS_ORACLE_FAULT=bogus` → exit 2.
  - `persample_header_reader`: `keyword_case` and `comment_non_ascii` each reach OCIO (exit 0 for both).
- **`oracle/selftest.sh`** (added cases):
  - `compare_rel_floor`: a pair with `o = 1000`, `a = 1000.0005` → `e = 5e-7`, pass at 1e-6. The same with `o = 0.001`, `a = 0.0010005` → `e = 5e-7`, pass. An absolute reading of the first would be 5e-4 and fail.
  - `compare_rel_floor_side`: `a = 1000`, `o = 0.5` → fail, `max_rel`. With `max(1, |a|)` it would pass.
  - `compare_nan_both`: NaN against NaN → pass. NaN against 0 → fail, `nonfinite`.
  - `compare_inf`: `+inf` against `+inf` → pass. `+inf` against `-inf` → fail, `nonfinite`.
  - `compare_slack`: a component outside `max_rel`, inside `slack + 2 ulp` → pass, `slack_used=1`. Just outside → fail.
  - `compare_rel_and_abs`: `--max-rel` with `--max-abs` → exit 2.
  - `compare_slack_length`: a slack file one value short → exit 2, `length`.

Which can show each case: all run on the host in native mode, and in the container job (the example on the host, OCIO in the image). None needs the network after provisioning.

## Verify plan (for the first verify round)

- **Mutants:**
  - every "Nearest wrong behaviour" item;
  - each comparison in `compare`'s new path (`<=` against `<`, the floor, the `2 * ulp`);
  - each class count;
  - the seed;
  - the file-count constant.
  Apply `red-case-both-sides`, `harness-red-end-to-end` and `equivalence-needs-two-faults`.
- **Re-measure independently.** Compute `e` for at least five files (including `resolve_shaper_3d_17`, `number_1e37` and `out_of_range`) with your own script from the raw `.f32` files, and check the `ORACLE` lines and the FINDINGS table.
- **The slack's independence.** Check that the slack is computed from `lut.eval` on the shaper's output, and that `run` refuses when the composed result differs from `Cube::eval`.
- **CI.** Read the four oracle jobs' logs for the `PERSAMPLE` lines.
- **The proposed DEC-009 and brief wording.** It must state the metric, the bound, the slack rule and the sample. It must not claim more than was measured.

## Non-Goals

- Tetrahedral, and the ffmpeg per-sample check (SPEC-018 and SPEC-020).
- Changing `Cube::eval` or anything under `src/`. A disagreement found here is reported, not fixed in this spec.
- Editing DEC-009 or the brief. That happens at ship, with the user.
- Making the oracle jobs required checks (`guidance/questions.yaml`, `native-oracle-dec`).
- The tier-4 corpus (empty list).

## Notes for the Implementer

- **Write points and outputs in binary.** Write them as little-endian `f32`, never as text, so no rounding enters between the two tools.
- **Self-test style.** Follow `oracle/selftest.sh`: assert the exit code and the `reason`, and pair every red case with a control.
- **The example builds in `cargo test`.** Keep it std-only. It must not be built for `thumbv7m`.
- **Container mode.** OCIO runs in the image while the example runs on the host, so keep the paths under `ORACLE_MOUNT`.
- **The sandbox rejects shell lines containing the word "eval"** (`sandbox-rejects-eval-word`). Put such commands in a script file.
- **Constraints to tick in the PR:** `oracles-shown-red`, `zero-runtime-dependencies`, `test-before-implementation`, `public-friendly-content`, `provenance-and-clean-room` (OCIO is run, never read).

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-051) and the verify round (HANDOFF-052); edit if you disagree.*

1. **What would I do differently next time?**
   — Ask for a separate tests-first commit. The builder's red runs against a stub driver were real but the stub was never committed, so the verifier could reproduce only the `compare` half. Also find the tolerance texts to edit with a grep for the figure, not a reading: fact 11 named brief lines 435 and 492 in the wrong file and missed line 488. The design probe's absolute-error finding and the slope explanation held through build and verify unchanged. The spec came in at 50.16M against a 50M estimate.

2. **Does any template, constraint, or decision need updating?**
   — **DEC-009** line 44's OCIO clause now states the measured per-sample rule (relative above magnitude 1, 1e-6, the 2 ULP shaper slack), and the brief's lines 435, 488 and 492 match. Both edits were approved by the user on 2026-12-08. **Signals** in `guidance/signals.yaml`:
   - New process-debt `tolerance-text-from-grep`: a spec that edits a stated figure should list its places from a grep, not a reading.
   - `commutative-mutant-not-a-kill` gains SPEC-017 evidence: green before red passes the OCIO oracle, because only the rounding moves; SPEC-016's digests pin the order.
   - `equivalence-needs-two-faults` gains SPEC-017 evidence: `ex_assert_removed` and `drv_slack_always`, both claims held under a second fault.
   - `estimate-low-by-half` gains SPEC-017 evidence (50M estimated, 50.16M actual).
   **For the user (optional):** the PERSAMPLE summary's `worst` (8.55e-5) is the shaper file's raw e, above the 1e-6 bound on a passing run. FINDINGS explains it; a separate field would stop the line being misread.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Small follow-up: pin the slack of a crafted shaped file with negative shaper outputs in `persample_run_golden`, which kills `ex_step_sign` and `ex_step_neg_rebuild` (the verifier showed either mutant inflates that file's slack to 1000). SPEC-018 adds `--interp tetrahedral` to the driver.

4. **Where was the worst defect caught?** — build

5. **What can a user do now that they couldn't before?**
   — Check `Cube::eval` against OpenColorIO 2.6.0 sample by sample, 512 points on each of the 50 accepted corpus files, on four CI runners. Every file without a shaper agrees within 2.4e-7 (4.2e-7 on arm); the steep Resolve shaper file passes with the 2 ULP shaper slack on 4.6% of its components.
