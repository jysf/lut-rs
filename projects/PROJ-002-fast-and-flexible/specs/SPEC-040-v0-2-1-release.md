---
# A RELEASE SPEC is the spec for cutting a release — tagging, building the
# artifact, publishing it through each channel, and confirming it actually runs
# on a machine that didn't build it. See AGENTS.md "During ship" and
# docs/decisions/DEC-006.
#
# It uses the same task.* schema as a normal spec (so `just validate`,
# `just cost-audit`, and `just status` treat it as first-class), with
# `task.type: release`. The value it adds over a plain spec is the
# ## Release Pre-Flight checklist below: a generic, portable set of
# runtime/operational categories that every release hits, so each project
# stops re-earning the same gotchas one release at a time. This variant
# delegates the cut to an implementer via handoffs/HANDOFF-*.md.

task:
  id: SPEC-040
  type: release                    # epic | story | task | bug | chore | release
  cycle: design                    # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL: the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.

project:
  id: PROJ-002
  stage: STAGE-008
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-010, DEC-006, DEC-014, DEC-011]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-025, SPEC-038, SPEC-039]

value_link: "gets the compare fix (PATCH-006) to users of the published 0.2.0"

# Metered cycles (build/verify) require a real tokens_total on a shipped
# release — same rule as any spec. See AGENTS.md §4 and docs/cost-tracking.md.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 7000000
  sessions: []
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-040: v0.2.1 release

## Context

`compare` in the published 0.2.0 can report a maximum of 0 for two tables that differ. PATCH-006
fixed it and is merged (PR #189, `85edf41`), but crates.io still serves 0.2.0. This release gets the
fix out, and nothing else.

**Where this spec lives.** PROJ-002 and STAGE-008 are shipped and stay shipped. A release needs a
release spec, not a patch (`docs/decisions/DEC-006`), and a spec needs a stage; STAGE-008 is the
stage that released 0.2.0. This is a maintenance release added to it after its close. It reopens no
success criterion.

Two phases, like SPEC-039:
- **Phase 1, reversible (this spec's build PR):** version, changelog heading, fuzz evidence.
- **Phase 2, irreversible (the user):** publish, then tag. No agent runs `cargo publish` (other than
  `--dry-run`) or pushes a tag.

The spec ships after the cut, so ship can check the published crate.

## Release Scope

- **Version / tag:** `0.2.1`, tag `v0.2.1`. A fix with no API change is a semver patch.
- **What's included:** PATCH-006 only. Since `v0.2.0`, `src/` changed in `src/compare.rs` (code and
  rustdoc) and `src/lib.rs` (two doc comments).
- **Who gets it:** `lut-rs = "0.2"` already accepts 0.2.1, so a user needs `cargo update -p lut-rs`
  and no edit. The README install lines do not change.
- **Delivery shape:** a source crate on crates.io, docs on docs.rs.

## Fuzz evidence

**All eight targets run 24 hours on `main`, as DEC-010 says.** DEC-010 requires a clean 24-hour run
before release and makes no exception for a small change.

| Option | Wait | Rule change | What it costs |
|---|---|---|---|
| **All eight, 24 h (chosen)** | about 25 h | none | no edit: the workflow runs as it is |
| `compose` only, 24 h | about 25 h | DEC-010, and a new workflow input | saves no time: targets run in parallel, and one target's five chunks run one after another |
| CI's 10 minutes only | none | DEC-010 | the v0.2 run found a `compare` symmetry bug 44 minutes into its first chunk, which 10 minutes had missed |

**What the run does and does not show.** The `compose` target checks `compare` on 1D tables of 2 to 9
entries and 3D tables of 2 to 5 points, with 2 to 9 samples per axis: symmetry, zero against itself,
repeatability and the order of the figures. It does not reach the large tables of the reported bug;
`compare_sees_every_table_node` does. The evidence text must not claim more.

**The run:**
1. The orchestrator dispatches it on the user's word:
   `gh workflow run fuzz-long.yml --ref main`. No trial first: the workflow file and the fuzz crate
   are as they were for the last clean run (52653359955).
2. It can start before the build. `main` already holds the code to release, and this spec changes no
   `src/` or fuzz target code.
3. A crash is a defect in released code. It gets its own patch, and the run is repeated.

## Verified at design time

Probed in a scratch clone of `main` at `85edf41`, aarch64:
- **The bug and the fix, from a consumer crate:** `Lut1d::identity(65536)` against a copy with entry
  30,001 zeroed gives `max` `[0.0, 0.0, 0.0]` on the `v0.2.0` tree and
  `[0.4577859, 0.4577859, 0.4577859]` on the 0.2.1 tree.
- **The bump touches four files,** one line each: `Cargo.toml`, `Cargo.lock`, `bench/Cargo.lock`,
  `fuzz/Cargo.lock` (`cargo update -p lut-rs --offline` in each directory).
- **The version check works:** with the four files bumped, `./ci/gates.sh package` fails with
  `package: CHANGELOG.md has no heading for 0.2.1`; with the heading it passes.
- **Semver:** `cargo semver-checks --baseline-root <git archive of v0.2.0>` at 0.2.1: "202 checks: 202
  pass, 58 skip", "no semver update required". It ran its checks without `--release-type`.
  `--baseline-rev v0.2.0` failed in the scratch clone with a git ceiling-directory error, so use the
  archive form.
- **Dry run:** "Packaged 36 files, 402.3KiB (107.4KiB compressed)", "aborting upload due to dry run".
  The package list is unchanged.
- **PR #189's CI** passed every job, x86_64, aarch64 and wasm32 included, on the same `src/`.

## Outputs

- **Version:** `0.2.1` in `Cargo.toml` and the `lut-rs` line of the three lockfiles. Nothing else in
  them changes.
- **`CHANGELOG.md`:** `[Unreleased]` becomes `## [0.2.1] - <the date the build PR opens>` with an empty
  `[Unreleased]` above it. Add a two-sentence preamble: what was wrong in 0.2.0, and that gates on
  `compare` should be run again after updating. Keep the three `Fixed` entries. Add
  `### Breaking / action required`: no API change; `max` can be higher than in 0.2.0, so a pair that
  passed a limit may now fail it.
- **`docs/fuzzing.md`:** a section "The run that serves as v0.2.1 evidence" in the shape of the v0.2
  one: run id, commit, dates, the limit stated under "Fuzz evidence", and the eight `fuzz-summary:`
  lines copied from the summary job. The earlier sections stay. Correct the chunk-time range in "The
  24-hour run" if this run falls outside it. The `apply` target has the same tiled share as in v0.2,
  so its run count needs the same caveat, by reference.
- **This spec's Release Pre-Flight,** filled.

## Acceptance Criteria

- [ ] **24-hour run:** a `fuzz-long` run on `main`, all eight targets clean at 86,400 s or more, recorded
  in `docs/fuzzing.md`. `git diff <run sha> HEAD -- src/ fuzz/fuzz_targets/ fuzz/src/` is empty.
- [ ] **No code change:** `git diff origin/main HEAD -- src/ tests/ fuzz/fuzz_targets/ fuzz/src/` is empty.
- [ ] **Version:** `./ci/gates.sh package` prints `package: version 0.2.1 stated in 3 lockfiles, 3 README
  lines and the CHANGELOG`.
- [ ] **Semver:** the command above at the build head; no check fails, and the number of checks run is
  recorded and not zero.
- [ ] **Changelog:** the 0.2.1 section has no SPEC, PATCH or DEC ids in its text, and each figure in it is
  found in PATCH-006 or the contract.
- [ ] **Dry run:** `cargo publish --dry-run --locked` on a clean checkout of the build head, without
  `--allow-dirty`.
- [ ] **Clean consumer:** a fresh crate outside the repository, on the unpacked
  `target/package/lut-rs-0.2.1`, prints a `max` above 0.45 for the reported case, and the README
  example runs. A `#![no_std]` lib calling `compare` builds for `thumbv7m-none-eabi` and
  `wasm32-unknown-unknown`.
- [ ] **Checks:** `just gates` and `just validate` pass; CI is green on the build PR.

## Failing Tests

The version check is the test. Commit the `Cargo.toml` and root `Cargo.lock` bump first and record
`./ci/gates.sh package` red, naming the two other lockfiles and the missing CHANGELOG heading. The
next commits make it pass.

## Nearest wrong behaviour

1. **The fix is not in the crate.** The clean consumer runs the reported case before the cut on the
   unpacked package, and after it from crates.io.
2. **The evidence describes other code.** The two empty-diff criteria.
3. **The evidence claims too much,** for example that fuzzing covers large tables in `compare`. The
   verifier reads that sentence against `fuzz/fuzz_targets/compose.rs`.
4. **The tag lands on old code, as it first did for 0.2.0.** Each step of the cut checks the one before.
5. **A CHANGELOG date that is not the publish date.** The cut checks it, because the file is in the
   package and cannot be corrected afterwards.

## Release Notes

**Headline:** `compare` no longer reports 0 for two tables that differ at a single entry of a large
table.

- The maximum now covers every node of each cube's first table as well as the sample grid. In 0.2.0
  one wrong entry in a 65,536-entry 1D table went unseen at 98 of 100 places.
- The docs say where the maximum is exact, where it is sampled, and to use `canonical_bytes` to check
  that two tables are identical.

**Breaking / action required:** no API change. `max` can be higher than in 0.2.0; run gates on
`compare` again after `cargo update -p lut-rs`.

## Release Pre-Flight

`[now]` is checked in the build with evidence; `[cut]` at ship, after the user publishes.

- [ ] **1. Version / tag integrity and build provenance:** `[now]` the `package` gate, and `cargo package
  --locked` on a clean checkout writes `.cargo_vcs_info.json` with `sha1` equal to `HEAD` and no
  `"dirty"`. `[cut]` one tag `v0.2.1` on the published commit, equal to the published `sha1`.
- [ ] **2. Artifact trust on a clean host:** N/A, a source crate.
- [ ] **3. Distribution-channel trust:** `[cut]` `cargo add lut-rs@0.2.1` in a fresh crate resolves from
  crates.io; a crate locked to 0.2.0 with `lut-rs = "0.2"` moves to 0.2.1 on `cargo update`; docs.rs
  builds 0.2.1.
- [ ] **4. Data isolation:** N/A, a library.
- [ ] **5. Runtime smoke on a clean host:** `[now]` the clean-consumer criterion; `[cut]` the same from
  crates.io.
- [ ] **6. Rollback:** `cargo yank --version 0.2.1` stops new resolution and leaves 0.2.0. Documented, not
  exercised. Yanking 0.2.0 is not planned: the only known fault in it is `compare`'s maximum, and
  `"0.2"` resolves to 0.2.1 anyway.

## The cut (for the user, after the build PR merges)

On a checkout of `main`. Stop if a step prints `STOP` or fails.

1. Update, and check the version, the CHANGELOG date and that nothing is uncommitted:

```bash
git switch main && git pull --ff-only && grep -q '^version = "0.2.1"$' Cargo.toml && grep -q "^## \[0.2.1\] - $(date +%F)$" CHANGELOG.md && test -z "$(git status --porcelain)" && echo READY || echo STOP
```

2. Publish, only after `READY`:

```bash
cargo publish --locked
```

3. Tag, only after the publish succeeded and with nothing pulled or committed since:

```bash
git tag -a v0.2.1 -m "lut-rs 0.2.1" "$(git rev-parse HEAD)" && git push origin v0.2.1
```

If step 1 stops on the date, correct the heading on `main` through a pull request first. Then tell the
orchestrator, and ship runs the `[cut]` checks.

## Non-Goals

- Any change to `src/`, tests or fuzz targets. A defect found here becomes its own patch.
- The cleanup items set for the next project's first patch (CI bench paths, the `apply` target's tiled
  share, the small tidies).
- Changing DEC-010, or a shorter fuzz rule for small releases.
- v0.3 work.

## Notes for the Implementer

- Read SPEC-039 for the shape of each record; this spec overrides it where they differ.
- The build starts after the 24-hour summary job is green. Copy the summary lines; never retype them.
- Never run or source `ci/gates-selftest.sh` whole. No self-test case changes here.
- Public-friendly (DEC-011): no host paths, names of other products, or emails.
- **STOP and report** if the summary is not green, `src/` needs a change, the package list changes, or
  a semver check fails.

## Cut Record

*One line, appended at ship after the user's publish.*

---

## Reflection

*Appended during **ship**.*

1. **What would I do differently next release?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** `design` | `build` | `verify` | `ship` | `escaped` | `none`
   — <one word>

5. **What can a user do now that they couldn't before?**
   — <answer>
