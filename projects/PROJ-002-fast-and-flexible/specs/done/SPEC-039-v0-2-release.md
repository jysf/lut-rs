---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-039
  type: release                    # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-002
  stage: STAGE-008
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-28

references:
  decisions: [DEC-001, DEC-002, DEC-006, DEC-010, DEC-011, DEC-014, DEC-015, DEC-016]
  constraints: [test-before-implementation, zero-runtime-dependencies, license-policy, public-friendly-content, no-secrets-in-code]
  related_specs: [SPEC-025, SPEC-026, SPEC-028, SPEC-029, SPEC-031, SPEC-032, SPEC-033, SPEC-034, SPEC-035, SPEC-036, SPEC-037, SPEC-038]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-037, SPEC-038]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-008's <capability>". Optional; null is acceptable.
value_link: "Puts v0.2 in users' hands: every new function documented and checked with evidence, all eight fuzz targets run 24 hours clean on the released code, and a package ready for the user to publish as 0.2.0."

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
  tokens_estimate: 25000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-28
      notes: "orchestrator design session, main-loop, not separately metered (probes on a scratch copy of main at 98b747c: cargo-semver-checks against v0.1.0 green and shown red on a planted removal, the 0.2.0 bump of the three lockfiles, the package list and the dry run, the crate docs and README read for every v0.2 function and stale line)."
    - cycle: build
      handoff: HANDOFF-109
      agent: claude-sonnet-5-6
      interface: claude-code
      basis: transcript
      tokens_total: 9539177
      estimated_usd: 3.63
      duration_minutes: 254
      recorded_at: 2026-12-30
      notes: "re-summed by the orchestrator from the builder transcript (51 message ids: input 108, cache creation 895,423 (all 5m), cache read 8,590,206, output 53,440), priced at claude-sonnet-5-5 list rates (claude-sonnet-5-6 ran; its own rates were not checked); duration from the harness (15,240,783 ms), wall clock including CI waits. PR not opened. Deviations are listed in the Handback section; the main one is that cargo semver-checks needs --release-type minor at 0.2.0, or it skips every check."
    - cycle: verify
      handoff: HANDOFF-112
      agent: claude-opus-5-6
      interface: claude-code
      basis: transcript
      tokens_total: 6987548
      estimated_usd: 8.72
      duration_minutes: 48
      recorded_at: 2026-12-30
      notes: "re-summed by the orchestrator from the verifier transcript (32 message ids: input 64, cache creation 1,321,549 (all 5m), cache read 5,616,643, output 49,292), priced at claude-opus-5-5 list rates (claude-opus-5-6 ran; its own rates were not checked); duration from the harness (2,904,071 ms). Judged at be548ad (packaged files, gates and docs as at c41590e). The punch list is text only; no code finding."
    - cycle: ship
      agent: claude-opus-5-6
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-31
      notes: "orchestrator ship session, main-loop, not separately metered: the verify punch list fixed, the build PR opened, the [cut] checks on the published crate, reflection, signals, archive."
  totals:
    tokens_total: 16526725
    estimated_usd: 12.35
    session_count: 4
shipped_at: 2026-12-31
---

# SPEC-039: v0.2 release

## Context

The last spec of STAGE-008 and of PROJ-002. Every v0.2 feature has shipped (SPEC-028 to SPEC-038,
PATCH-002 to PATCH-005). `src/` last changed at the PATCH-005 merge, `de70479` (2026-12-28), and
the fuzz targets at the SPEC-038 merge, `98b747c`, so a 24-hour run on `de70479` or a later commit
with the same `src/` and `fuzz/` tests the code being released. The first full run (52396250210,
on `98b747c`) found the `compare` symmetry bug PATCH-005 fixed, so it is not the evidence. The
crate is `0.1.0` on crates.io (tag `v0.1.0` at `73375c9`). The `[Unreleased]` CHANGELOG section
holds the v0.2 entries as each spec wrote them, with spec ids and one contributor-process entry.

This is a release spec, shipped in two phases like SPEC-026:
- **Phase 1, reversible (this spec's build PR):** the version, docs, changelog, evidence and one
  small check that keeps the stated version in step.
- **Phase 2, irreversible (the user):** `cargo publish` and the tag (user decision 2026-12-09,
  unchanged). No agent runs `cargo publish` or pushes a tag.

The spec ships after the cut, so the ship cycle can check the published crate.

## Goal

lut-rs is ready to publish as 0.2.0:
- all eight fuzz targets have run 24 hours clean on the released code, recorded in `docs/fuzzing.md`;
- the crate docs and the README describe every v0.2 function, and the numeric contract states
  the derived-table rules;
- a 0.2.0 changelog, outward-facing;
- every `Cargo.lock` that pins the crate says 0.2.0, and a check fails when one does not;
- every PROJ-002 success criterion is checked with evidence;
- `cargo semver-checks` against 0.1.0 and `cargo publish --dry-run` are clean.

It ends with the commands for the user to publish and tag.

## Release Scope

- **Version / tag:** `0.2.0`, tag `v0.2.0`, as the PROJ-002 brief names it. `cargo semver-checks`
  finds no breaking change against 0.1.0 (below), so a `0.1.1` would also be valid semver; the
  brief's `0.2.0` is kept because the release adds a large surface and a new compatibility
  promise (DEC-016's canonical format), and a user opts in by writing `lut-rs = "0.2"`.
- **What's included:** the shipped specs and patches of STAGE-005 to STAGE-008. `just
  release-notes` gave 11 notes from 11 specs at design (three are "none": CI gates and contributor
  process only).
- **Delivery shape:** a source crate on crates.io, docs built by docs.rs. No binary, no signing,
  no service.

## Verified at design time

Probed on a scratch copy of `origin/main` at `98b747c`:
- **Semver against 0.1.0 is clean.** `cargo semver-checks --baseline-rev v0.1.0` (cargo-semver-checks
  installed on the host): "202 checks: 202 pass, 58 skip", "no semver update required". Shown red:
  with `pub use eval::Interp` made `pub(crate)`, against a `git archive v0.1.0` copy as
  `--baseline-root`, it reported "1 major and 0 minor checks failed" naming `enum lut_rs::Interp`.
  `git diff --stat v0.1.0 HEAD -- src/`: 13 files, 2,168 insertions, 72 deletions.
- **The version bump touches four files.** `version = "0.2.0"` in `Cargo.toml`, then `cargo update
  -p lut-rs --offline` in the root, `bench/` and `fuzz/` rewrote one line in each `Cargo.lock`
  (`Cargo.lock`, `bench/Cargo.lock`, `fuzz/Cargo.lock`). No other `Cargo.lock` exists outside
  `target/`.
- **The package list is unchanged.** At 0.2.0, `cargo package --list --locked` equals
  `ci/package-files.txt` (36 paths). `cargo publish --dry-run --locked` on the committed scratch
  tree: "Packaged 36 files, 392.1KiB (104.3KiB compressed)", "Verifying", "Compiling lut-rs
  v0.2.0", "Uploading", "warning: aborting upload due to dry run".
- **Stale or missing in the docs:**
  - `README.md` lines 94, 101 and 102 say `"0.1"` in the install lines.
  - The README's Features list has no entry for `resample`, `compose` or `lut_from_hald`, and its
    "Checked" entry says "Each of the five fuzz targets ran 24 hours clean".
  - The README does not say `apply_u8` and `apply_u16` are tabled per call, or link the
    measurements.
  - `src/lib.rs` "What the crate does" stops at v0.1: no `resample`, `compose`, `lut_from_hald`,
    strided apply, `compare` or `canonical_bytes`. Its numeric contract has no line for the derived
    tables (DEC-006's Resample, Compose and Hald rules) and says "Evaluation, applying and
    writing" are bit-identical.
  - `CHANGELOG.md` `[Unreleased]` names SPEC, PATCH and DEC ids, and its `### Changed` holds one
    contributor-process entry (the per-cycle read files, SPEC-030) that is not about the crate.
- **The 24-hour workflow already covers all eight targets.** `.github/workflows/fuzz-long.yml`'s
  five chunk matrices and the summary's `FUZZ_TARGETS` list `parse parse_structured
  parse_write_parse eval apply resample compose lut_from_hald`. It has run in full once, with the
  first five (run 49021168841, each chunk 4 h 49 m to 4 h 50 m against the 6-hour cap and the
  330-minute timeout); the three derived-table targets have never run in it, not even a trial. The
  10-minute `fuzz-derived` job's compose peak RSS is 446 to 463 MB (SPEC-038 verify), against the
  2,048 MB limit.

- **The version check, prototyped** (a standalone `sh` script with the function below, run from the
  repository root):
  - on `main` (0.1.0): `package: version 0.1.0 stated in 3 lockfiles, 3 README lines and the
    CHANGELOG`, exit 0;
  - on the scratch copy at 0.2.0 with the lockfiles bumped and nothing else: red with
    `README.md:94`, `:101` and `:102 says lut-rs 0.1, Cargo.toml says 0.2` and `CHANGELOG.md has no
    heading for 0.2.0`;
  - with the README and a `## [0.2.0] - 2026-12-29` heading fixed (the control): green, then each
    case red for its own line: `fuzz/Cargo.lock pins lut-rs 0.0.9, Cargo.toml says 0.2.0`,
    `README.md:102 says lut-rs 0.0, Cargo.toml says 0.2`, `CHANGELOG.md has no heading for 0.2.0`;
  - two mutants of the check: reading only the first README match passes the line-102 case
    ("1 README lines", exit 0), so that case is red against it; taking the first `version =` line
    of each lockfile fails the control (`version = 4` read as the pin).

## The check

Transcribe this into `ci/gates.sh` as `package_version_check`, called at the start of
`gate_package_in` with its temporary directory as `$1` (the prototype wrote its scratch file in the
repository root; the gate writes it under `$1`). It reads `Cargo.toml`, the three lockfiles,
`README.md` and `CHANGELOG.md` from the current directory, as `gate_package_in` does.

```sh
package_version_check() {
    v=$(sed -n 's/^version = "\([^"]*\)"$/\1/p' Cargo.toml | sed -n '1p')
    [ -n "$v" ] || { printf 'package: no version in Cargo.toml\n' >&2; return 1; }
    m=$(printf '%s\n' "$v" | sed 's/^\([0-9]*\.[0-9]*\).*/\1/')
    bad=0
    for lock in Cargo.lock bench/Cargo.lock fuzz/Cargo.lock; do
        found=$(awk 'p { if ($0 ~ /^version = /) { gsub(/^version = "|"$/, ""); print; exit } } $0 == "name = \"lut-rs\"" { p = 1 }' "$lock")
        if [ "$found" != "$v" ]; then
            printf 'package: %s pins lut-rs %s, Cargo.toml says %s\n' "$lock" "${found:-nothing}" "$v" >&2
            bad=1
        fi
    done
    readme_lines=0
    grep -n -E '^lut-rs = (\{ version = )?"' README.md >"$1/readme-versions" || true
    while IFS= read -r line; do
        n=${line%%:*}
        found=$(printf '%s\n' "$line" | sed 's/^[0-9]*:lut-rs = \({ version = \)\{0,1\}"\([^"]*\)".*/\2/')
        readme_lines=$((readme_lines + 1))
        if [ "$found" != "$m" ]; then
            printf 'package: README.md:%s says lut-rs %s, Cargo.toml says %s\n' "$n" "$found" "$m" >&2
            bad=1
        fi
    done <"$1/readme-versions"
    if [ "$readme_lines" -eq 0 ]; then
        printf 'package: README.md has no lut-rs install line\n' >&2
        bad=1
    fi
    if ! grep -q -E "^## \[$(printf '%s' "$v" | sed 's/\./\\./g')\] - [0-9]{4}-[0-9]{2}-[0-9]{2}\$" CHANGELOG.md; then
        printf 'package: CHANGELOG.md has no heading for %s\n' "$v" >&2
        bad=1
    fi
    [ "$bad" -eq 0 ] || return 1
    printf 'package: version %s stated in 3 lockfiles, %s README lines and the CHANGELOG\n' "$v" "$readme_lines"
}
```

## The 24-hour run (before the build)

The run tests the released code, so it runs on `main` before the build, and the build records it.
In order:
1. **Trial.** Push a branch `fuzz-long/trial-v020` from `main` (60-second chunks, about 15 minutes):
   all 40 chunk jobs and the summary green, with eight `fuzz-summary:` lines. Never merge it; delete
   it after.
2. **Full run.** `gh workflow run fuzz-long.yml --ref main` (default `chunk_seconds` 17280). About 25
   hours. Each target needs five chunk records, no crash, the corpus chain unbroken and at least
   86,400 fuzzed seconds.
3. **If a chunk job nears the cap** (a derived-table chunk over 5 h 30 m, setup included; signal
   `hosted-job-cap-includes-setup`), stop and report: the chunk size is re-planned, not raised.
4. **A crash** is a defect in released code: it becomes its own patch before the cut, and the run
   is repeated after it.

The orchestrator dispatches 1 and 2 on the user's word; the build starts after the summary job is
green. The commit the run tested and the build's head must have the same `src/`, `fuzz/fuzz_targets/`
and `fuzz/src/` except comment lines (an acceptance criterion).

## Inputs

- **Project and stage:** the PROJ-002 brief "Success Criteria"; STAGE-008 "Success Criteria" and
  "Design Notes" (bench paths: none new, every figure labelled with where it was measured).
- **Decisions:** DEC-006 (the contract the docs state, its Resample, Compose and Hald rules),
  DEC-015 (encoding), DEC-016 (canonical bytes), DEC-010 (fuzz and bench evidence), DEC-014 (fuzz
  toolchain), DEC-002 (MSRV, versioning), DEC-001 (licences), DEC-011 (public content).
- **Evidence:** `docs/fuzzing.md`, `docs/benchmarks.md`, `docs/api-contract.md` "v0.2 additions",
  `oracle/`, each shipped spec's Reflection Q5.
- **Template:** SPEC-026 (this spec follows its sections), `projects/_templates/release-spec.md`.

## Outputs

- **Version:** `Cargo.toml` `version = "0.2.0"`, and the `lut-rs` line in `Cargo.lock`,
  `bench/Cargo.lock` and `fuzz/Cargo.lock` (by `cargo update -p lut-rs --offline` in each). Nothing
  else in `Cargo.toml` changes.
- **A version check in the `package` gate** (`ci/gates.sh`, `package_version_check` as "The check"
  gives it, called first in `gate_package_in`): with `V` the `Cargo.toml` version and `M` its `X.Y`,
  - each of the three lockfiles has `name = "lut-rs"` followed by `version = "V"`; otherwise
    `package: <file> pins lut-rs <found>, Cargo.toml says V`;
  - every README line matching `lut-rs = "` or `lut-rs = { version = "` says `M`; otherwise
    `package: README.md:<line> says lut-rs <found>, Cargo.toml says M`;
  - `CHANGELOG.md` has a heading `## [V] - YYYY-MM-DD`; otherwise
    `package: CHANGELOG.md has no heading for V`;
  - on success it prints `package: version V stated in 3 lockfiles, N README lines and the CHANGELOG`.
  POSIX sh, no new tool. It reads the files, never edits them.
- **Self-test cases** in `ci/gates-selftest.sh`, each red for its own cause in a scratch copy:
  - `package-lock-version`: `fuzz/Cargo.lock`'s `lut-rs` line set to `0.0.9`; expects
    `package: fuzz/Cargo.lock pins lut-rs 0\.0\.9`;
  - `package-readme-version`: the last README install line (`features = ["std"]`, line 102 at
    design) set to `"0.0"`; expects `package: README\.md:[0-9]+ says lut-rs 0\.0` (any line number,
    so an edit above the install lines does not break it);
  - `package-changelog-version`: the `## [V]` heading renamed `## [V-rc]`; expects
    `package: CHANGELOG\.md has no heading for`.
  The existing `package-include-control` stays the control; its expected line is unchanged.
- **`src/lib.rs` crate docs (doc comments only):**
  - **Numeric contract:** "Same bits everywhere" names evaluation, applying, writing, the derived
    tables, `compare` and `canonical_bytes`. Add one bullet, **Derived tables**: `resample` and
    `compose` are a bake of evaluation at the new nodes (each entry equals evaluation at its node,
    bit for bit), and `lut_from_hald` keeps every pixel's bits; link DEC-006.
  - **What the crate does:** add, with intra-doc links, **Derive** (`Lut3d::resample`, `compose`,
    `lut_from_hald`, `HaldError`), the strided forms and `Rows` under Apply, the fast integer paths
    in one clause (same bits, tabled per call), **Compare** (`compare`, `CompareOptions`,
    `Comparison`, `CompareError`) and **Hash a look** (`Cube::canonical_bytes`,
    `Cube::CANONICAL_VERSION`, DEC-016 by absolute URL).
  - The example and the other sections stay.
- **`README.md`:** the install lines say `"0.2"`; Features gains **Derive tables** (`resample`,
  `compose`, `lut_from_hald`, one line each with the figure its CHANGELOG entry states) and a
  sentence on the faster integer paths with `docs/benchmarks.md`; "Checked" says all eight fuzz
  targets ran 24 hours clean (after the run) and links `docs/fuzzing.md`. Every speed figure names
  the CPU it was measured on.
- **`docs/fuzzing.md`:** a section "The run that serves as v0.2 evidence", in the shape of the v0.1
  one: run id, commit, dates, and the eight `fuzz-summary:` lines copied from the summary job. The
  v0.1 section stays. Update "Each chunk took ..." if the derived targets' chunk times fall outside
  4 h 49 m to 4 h 50 m.
- **`CHANGELOG.md`:** `[Unreleased]` becomes `## [0.2.0] - <the date the build PR opens>`, with a
  fresh empty `[Unreleased]` above it. A two-sentence preamble in the 0.1.0 style. Outward-facing:
  no SPEC, PATCH or DEC ids in the text (links to a DEC by URL may stay), and the contributor-process
  entry removed. Grouped under `Added` (Derived tables, Apply, Compare, Canonical bytes), `Changed`
  (faster integer paths) and `Fixed`, keeping every figure and the CPU it was measured on. A
  `### Breaking / action required` saying: none in the API (semver checks against 0.1.0 clean);
  depend on `"0.2"` to get it.
- **This spec's "Success Criteria Evidence" and "Release Pre-Flight",** filled at build.

## Acceptance Criteria

- [x] **24-hour run:** `docs/fuzzing.md` names a `fuzz-long` run on `main` with every one of the eight
  targets clean at 86,400 s or more, and its summary lines. `git diff <run sha> HEAD -- src/
  fuzz/fuzz_targets/ fuzz/src/` changes only `//!` and `///` lines.
- [x] **Version check:** `./ci/gates.sh package` passes and prints the version line with 3 lockfiles.
  The three new self-test cases are red for their own causes (run singly, see Notes) and the CI
  `gates self-test` job passes.
- [x] **Semver:** `cargo semver-checks --baseline-rev v0.1.0 --release-type minor` on the build head
  (without the flag, 0.1 to 0.2 counts as major and every check is skipped): no major check
  fails. Its summary line goes in the handback.
- [x] **Docs:** `./ci/gates.sh docs` passes. The crate docs and README name every v0.2 public item
  listed in Outputs; grep each stale line under "Verified at design time" and record the grep
  (none left). Every speed figure in `README.md` and `CHANGELOG.md` names a CPU.
- [x] **Only comment changes in `src/`:** `git diff origin/main HEAD -- src/` changes only `//!` and
  `///` lines.
- [x] **Dry run:** `cargo publish --dry-run --locked` on a clean checkout of the build head, without
  `--allow-dirty`; the file count, size and "aborting upload due to dry run" in the handback.
- [x] **Clean consumer** `[now]`: a fresh `cargo new` crate outside the repository, path dependency on
  the unpacked `target/package/lut-rs-0.2.0`, runs the README example and a `main.rs` that calls
  `compare` on a cube and its `resample` and prints `canonical_bytes().len()`; with `default-features
  = false` a `#![no_std]` lib calling `compare` and `canonical_bytes` builds for
  `thumbv7m-none-eabi` and `wasm32-unknown-unknown`.
- [x] **Evidence table:** every PROJ-002 success criterion has a row with evidence that resolves (a CI
  run and job id on the build head, a doc section, a gate). "Published on crates.io" is `[cut]`.
- [x] **Pre-flight:** every item `[now]` with evidence, `[cut]` with the command for ship, or `N/A`
  with the reason.
- [x] **Checks:** `just gates`, `just validate`, `just decisions-index --check` pass; CI green on the
  build PR, with the run ids of the test (x86_64, aarch64), wasm, nostd, msrv, deny, zero-deps,
  package, docs, fuzz, fuzz-derived, bench and oracle jobs recorded.

## Failing Tests

Written first:
- **`package_version_check`** lands with its three self-test cases, green on `main` (0.1.0, README
  `"0.1"`, a `## [0.1.0]` heading).
- **Then the bump alone is red:** commit `Cargo.toml` at 0.2.0 with the root `Cargo.lock` only;
  `./ci/gates.sh package` fails naming `bench/Cargo.lock` and `fuzz/Cargo.lock`, the README lines
  and the CHANGELOG (record the lines). The next commits bump the two lockfiles, the README and the
  CHANGELOG, and it passes.
- The three self-test cases each red for their own cause, each next to the passing control.

## Nearest wrong behaviour

1. **A version stated in one place only.** A lockfile, a README install line or the CHANGELOG
   heading left behind: the three self-test cases.
2. **The check passing on the wrong lines.** A check that reads only the first README match, or
   the first `version =` line of a lockfile, passes while a later one is stale: the README case
   edits the last of the three install lines, and the lockfile case the `lut-rs` entry, which is
   not the first package in `fuzz/Cargo.lock` (line 73 at design).
3. **A breaking change shipped as minor.** `cargo semver-checks` against `v0.1.0`, shown red at
   design.
4. **Code change in a release PR.** A non-comment `src/` or fuzz edit would make the 24-hour run
   describe other code: the comment-only criteria.
5. **A stale or overreaching claim.** "five fuzz targets", `"0.1"`, a derived-table promise
   stronger than DEC-006 (for example "`compose` equals sequential application" without "at the
   nodes"), a speed figure with no CPU: the greps, and the verifier reads each contract sentence
   against DEC-006.
6. **A changelog that reads as internal notes.** SPEC ids or the contributor-process entry in the
   published CHANGELOG: grep `SPEC-\|PATCH-` in the 0.2.0 section (none).
7. **Publishing from a dirty tree:** the cut runs on a clean checkout without `--allow-dirty`, and
   ship reads `.cargo_vcs_info.json`.

## Release Notes

*Seed for `CHANGELOG.md` and the PR body; outward-facing, no SPEC ids.*

**Headline:** lut-rs 0.2.0 adds derived tables, faster integer paths, padded-row buffers, a numeric
comparison of two LUTs and a content hash form, with the same bits on every supported platform.

- Resample a 3D table to a new size, compose two cubes into one 3D table, and build a 3D table from
  a decoded Hald CLUT image; each entry follows a stated rule, checked against OpenColorIO or ffmpeg.
- `apply_u8` and `apply_u16` (large buffers) are faster, with the same output bits.
- Apply to buffers whose rows are padded, in one call.
- `compare` reports the maximum and p99 difference of two LUTs, the same on every platform.
- `Cube::canonical_bytes` gives one versioned byte string per look, for hashing and cache keys.
- **Checked:** all eight fuzz targets ran 24 hours clean; output bit-identical on x86_64, aarch64
  and wasm32; zero runtime dependencies, `no_std + alloc`, no `unsafe`, MSRV 1.90.

**Breaking / action required:** none in the API (`cargo semver-checks` against 0.1.0: no major
check fails). Depend on `lut-rs = "0.2"`.

## Release Pre-Flight

Filled at build; `[now]` is verified in the build with evidence, `[cut]` by the ship cycle after the
user publishes.

- [x] **1. Version / tag integrity and build provenance:** `[now]` `Cargo.toml` and the three
  lockfiles say 0.2.0 (the `package` gate); on a clean checkout of the build head, `cargo package
  --locked` writes `.cargo_vcs_info.json` with `sha1` equal to `HEAD` and no `"dirty"`. `[cut]`:
  exactly one tag `v0.2.0`, pointing at the published commit on `main`; the published
  `.cargo_vcs_info.json` `sha1` equals it; crates.io shows 0.2.0.
  - `[now]` done: CI run 52900286938 job `package` 163773153966 prints "package: version 0.2.0
    stated in 3 lockfiles, 3 README lines and the CHANGELOG". On a clean checkout at `c41590e`,
    `cargo package --locked` wrote `.cargo_vcs_info.json` with `git.sha1`
    `c41590e86c5561e825d2be2b48dfe8e978c59907`, equal to `HEAD`, and no `"dirty"` key. Later commits
    on the branch change only the spec, timeline and handoff, none of which is packaged.
  - `[cut]` done 2026-12-31: crates.io shows 0.2.0, not yanked; the published `.cargo_vcs_info.json`
    has `sha1` `bcbaf0c463bb04b0e87db77899eebaed7442fdd9` and no `"dirty"`; the one `v0.2.0` tag on
    GitHub points at that commit, the merge of the build PR on `main`; the 33 unmodified files and
    `Cargo.toml.orig` are byte-identical to it.
  - `[cut]` command for ship: `git tag --points-at <published sha>`, then the published crate's
    `.cargo_vcs_info.json` against it.
- [x] **2. Artifact trust on a clean host:** N/A, a source crate.
- [x] **3. Distribution-channel trust:** `[cut]` `cargo new smoke && cargo add lut-rs@0.2.0` resolves
  from crates.io and the README example runs; docs.rs builds 0.2.0 and its front page opens with the
  numeric contract, which has the Derived tables bullet.
  - `[cut]` done 2026-12-31: a fresh `cargo new` crate resolved `lut-rs@0.2.0` from crates.io and the
    README example ran (exit 0); docs.rs built 0.2.0, and its front page opens with the numeric
    contract, Derived tables bullet included.
- [x] **4. Data isolation:** N/A, a library.
- [x] **5. Runtime smoke on a clean host:** `[now]` the clean-consumer criterion; `[cut]` the same from
  crates.io.
  - `[now]` done: a fresh `cargo new` crate in a scratch directory outside the repository, with a
    path dependency on the unpacked `target/package/lut-rs-0.2.0` from `76fdcbc` (the packaged files
    are the same at `c41590e`): the README example ran (exit 0); a second binary calling `compare`
    on a cube and its `resample` ran and printed `canonical_bytes len=59007` (exit 0); with
    `default-features = false`, a `#![no_std]` lib calling `compare` and `canonical_bytes` built for
    `thumbv7m-none-eabi` and `wasm32-unknown-unknown`.
  - `[cut]` done 2026-12-31: item 3, and a `#![no_std]` lib on `lut-rs@0.2.0` with `default-features =
    false` built for `thumbv7m-none-eabi` and `wasm32-unknown-unknown`.
  - `[cut]` command for ship: item 3, and the same `no_std` build from crates.io.
- [x] **6. Rollback:** a publish cannot be undone; `cargo yank --version 0.2.0` stops new resolution
  and leaves 0.1.0 in place. Documented, not exercised.

`cargo publish --dry-run --locked` on the clean tree at `c41590e` (no `--allow-dirty`): "Packaged 36
files, 395.1KiB (105.2KiB compressed)", "Verifying", "Compiling lut-rs v0.2.0", "Uploading",
"warning: aborting upload due to dry run". Repeated on a clean clone at `eb9c85f`, after the verify's
CHANGELOG fixes: "Packaged 36 files, 394.0KiB (104.7KiB compressed)", the same last line. The files
changed since `c41590e` are the CHANGELOG, `docs/fuzzing.md`, one self-test pattern and project files;
the pull request's CI runs cover them.

## Success Criteria Evidence

Filled at build, one row per PROJ-002 success criterion. CI run 52900286938 (workflow CI) and run
52900290423 (workflow oracle) were dispatched on the build head `c41590e`; all jobs are green.

| Criterion (PROJ-002 brief) | Evidence | Timing |
|---|---|---|
| Fast paths equal the general path, speed-up per CPU, same-job gate passes | `test` jobs 163773153915 (x86_64) and 163773153828 (aarch64): `u8_every_input_every_corpus_table` (all 2^24 inputs, 58 tables, both interpolations), `u16_every_value_every_corpus_table` and `corpus_tables_equal_the_general_steps`, in release; the `u16` coverage argument and the per-CPU speed-ups are in `docs/benchmarks.md` "After SPEC-034" and "After SPEC-035"; `bench` jobs 163773232295 (AMD EPYC 7763) and 163773232313 (Neoverse-V3) pass (a dispatched run compares with the parent commit, whose `src/` is the same; the pull request's run compares with `main`) | `[now]` |
| Derived tables: DEC-006 rule, fuzz target, oracle shown red with a control | DEC-006 "Resample", "Compose" and "Hald"; `fuzz-derived` job 163773232352 (`resample`, `compose`, `lut_from_hald`); oracle run 52900290423 jobs 163773166016 (ubuntu-24.04), 163773166229 (ubuntu-24.04-arm), 163773165618 (macos-15) and 163773166027 (container), each running the self-tests with their faults and controls (`oracle/resample.sh`, `oracle/compose.sh`, `oracle/hald.sh`) | `[now]` |
| Compare and canonical bytes bit-identical on three targets; canonical format in a DEC | `compare_digest` and `canonical_digest` pass in `test` jobs 163773153915 (x86_64) and 163773153828 (aarch64) and `wasm-test` 163773153896; DEC-016 records the format, version byte and change policy | `[now]` |
| Safety held: every target 10 minutes in CI and 24 hours before release; typed errors; no `unsafe`, panic path or dependency | `fuzz` job 163773232379 (five targets) and `fuzz-derived` 163773232352 (three); `docs/fuzzing.md` run 52653359955, all eight clean at 86,405 s; `clippy` 163773153918 (deny-level panic lints, with `#![forbid(unsafe_code)]`); `zero-deps` 163773153844; the new errors `HaldError`, `CompareError`, `ApplyError::Stride` and `ApplyError::RowsLength` are typed | `[now]` |
| Release: 0.2.0 on crates.io, `MIT OR Apache-2.0`, empty `[dependencies]`, MSRV 1.90, `no_std` and wasm32 green, docs for every new function | `Cargo.toml`; `msrv` 163773153974, `nostd` 163773153829, `wasm-build` 163773153786, `wasm-test` 163773153896, `zero-deps` 163773153844, `deny` 163773153585, `package` 163773153966 and `docs` 163773153818 jobs; crate docs (`src/lib.rs`) and `README.md`; the dry run above. `[cut]` done 2026-12-31: crates.io shows 0.2.0 (Cut Record) | `[now]` + `[cut]` |
| Carry-over closed: `bench-bit-moved` count, `package` and `docs` gaps, deny on dev-dependencies | `gates self-test` job 163773232364 (91 passed, 0 failed, 0 skipped), with `bench-bit-moved` (PATCH-002), the `package-*` and `docs-*` cases (SPEC-028) and the `licence-dev*` and `deny-dev-*` cases (SPEC-029) | `[now]` |

## The cut (for the user, after the build PR merges and verify approves)

Run on a clean checkout of `main` at the commit to publish:

```bash
git switch main && git pull --ff-only
git status --porcelain          # must print nothing
cargo publish --dry-run --locked
cargo publish --locked
git tag -a v0.2.0 -m "lut-rs 0.2.0"
git push origin v0.2.0
```

The CHANGELOG is in the package, so its heading must carry the publish date before the publish. If
the date has changed, correct it in a commit on `main` first and publish that commit. After the
publish, tell the orchestrator, and ship runs the `[cut]` checks.

## Non-Goals

- Running `cargo publish` or pushing a tag (the user does).
- Any behaviour, API or performance change; a defect found here becomes its own patch before the
  cut, and the 24-hour run repeats after it.
- New CI bench paths (user decision 2026-12-27; discussed at PROJ-002's close).
- A `semver` gate in CI, a GitHub Release page or release automation.
- The fuzz tidies SPEC-038 left (C3 per cube, one `clone`): they would change a fuzz target after
  the 24-hour run.
- v0.3 work.

## Notes for the Implementer

- Read SPEC-026 whole: this spec follows it, and its evidence table and pre-flight are the shape to
  copy.
- **Self-test cases singly.** Never run or source `ci/gates-selftest.sh` whole (about an hour). Run a
  new case with a scratch driver that copies the script's helper functions (everything above the
  first `run_case` line) and then only the new `run_case`/`run_control` lines, and quote its output.
  The CI `gates self-test` job runs them all.
- **CI on the build head.** `ci.yml` runs on pull requests and `main`, `oracle.yml` on pull requests
  that touch its paths; both take `workflow_dispatch`. The build dispatches both on its branch head
  (`gh workflow run <file> --ref release/v0.2.0`) for the evidence table's run ids, and the PR's own
  runs confirm them later.
- `cargo publish --dry-run` needs the crates.io index; if the network is down, say so, record
  `cargo package --locked` and leave the dry run to the verifier.
- Commit before the dry run you record; never `--allow-dirty`.
- Public-friendly (DEC-011): no host paths, user names or emails in docs, changelog or evidence.
- **STOP and report** if:
  - the 24-hour summary is not green, or no run on `main` with the released `src/` exists;
  - a doc fix needs a non-comment change in `src/`;
  - `cargo semver-checks` reports a major failure;
  - the package list changes, or the dry run fails for a reason metadata cannot fix;
  - an evidence row cannot be filled from a CI run, a doc or a gate.

## Cut Record

*One line, appended at ship after the user's publish.*

- 2026-12-31: `lut-rs` 0.2.0 live on crates.io (published 09:10 UTC by the user), tag `v0.2.0` at
  `bcbaf0c` (the merge of PR #185), the published `.cargo_vcs_info.json` `sha1` equal to the tag with
  no `"dirty"`; 36 files, 107,188 bytes compressed; a fresh crate with `cargo add lut-rs@0.2.0` ran
  the README example (exit 0) and built `no_std` for thumbv7m and wasm32; docs.rs built 0.2.0,
  contract first.
- The tag was first pushed before the build PR merged, on `6620b27` (still version 0.1.0). Nothing
  was published from it and no workflow runs on tags. The user turned the `release tags` ruleset off,
  replaced the tag on GitHub, and turned the ruleset back on (active again, checked at ship).

---

## Reflection

*Appended during **ship**. Drafted by the orchestrator from HANDOFF-109 and HANDOFF-112; edit if you disagree.*

1. **What would I do differently next time?**
   — Write "The cut" so each step checks the one before. It assumed the build PR was merged and did
   not say to check; the steps were run while the PR was open, so the publish had nothing new to
   send and the tag landed on 0.1.0 code. The steps should stop unless `Cargo.toml` on `main` says
   the new version, and the tag should name the published commit. Also run the semver command at the
   new version during design: it was probed at 0.1.0, and at 0.2.0 it skips every check without
   `--release-type minor`. The estimate was 25M tokens against 16.53M metered.

2. **Does any template, constraint, or decision need updating?**
   — No decision. Recorded in `guidance/signals.yaml`:
   - `release-template-cut-gaps` (process-debt, new): the two gaps above, and that a `v*` tag cannot
     be moved while the ruleset is on.
   - `apply-fuzz-tiled-share` (process-debt, new): see 3.
   - `release-bumps-sibling-lockfiles`: applied, no defect. The spec listed all three lockfiles and
     the `package` gate now checks them.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now; one item for the project close. The `apply` fuzz target's tiled inputs are 26% to
   32% of its runs and 97% of its time, so 24 hours gave 3.5 million runs against 1.2 billion for
   v0.1. Make them rarer or give them their own target before the next 24-hour run.

4. **Where was the worst defect caught?** — ship
   *(The tag on the wrong commit, found when checking the publish; the published crate was not
   affected. Verify caught the worst one in the package: a wrong speed range in the CHANGELOG, which
   could not have been changed after the publish.)*

5. **What can a user do now that they couldn't before?**
   — Before, lut-rs could read, write and apply a colour look; now anyone can add `lut-rs = "0.2"` and
     also resize looks, combine two into one, build one from a Hald image, measure how far two differ,
     and apply them to 8-bit and 16-bit images faster.
     Technical: 0.2.0 on crates.io (tag `v0.2.0` at `bcbaf0c`, `.cargo_vcs_info.json` `sha1` equal), 36
     files, zero dependencies, `no_std + alloc`, MSRV 1.90; no breaking change against 0.1.0 (`cargo
     semver-checks --release-type minor`: 202 pass, 58 skip); all eight fuzz targets 24 hours clean on
     the released code (run 52653359955); output bit-identical on x86_64, aarch64 and wasm32. Speed
     figures per CPU are in `docs/benchmarks.md`.
