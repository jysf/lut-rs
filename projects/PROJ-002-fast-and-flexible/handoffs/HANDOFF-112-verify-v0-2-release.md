---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-112
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-30
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-039

project:
  id: PROJ-002
  stage: STAGE-008
repo:
  id: lut-rs

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 6987548               # REAL combined count — what cost-audit reads
  estimated_usd: 8.72              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 48
  branch: release/v0.2.0
  pr: null
  completed_at: 2026-12-30         # YYYY-MM-DD
  notes: "re-summed by the orchestrator from the verifier transcript (32 message ids: input 64, cache creation 1,321,549 (all 5m), cache read 5,616,643, output 49,292), priced at claude-opus-5-5 list rates (claude-opus-5-6 ran; its own rates were not checked); duration from the harness (2,904,071 ms). Judged at be548ad (packaged files, gates and docs as at c41590e). The punch list is text only; no code finding."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-30
---

# HANDOFF-112: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `SPEC-039` to `claude-opus-5-6` (acting as
verifier) for the **independent verify** of the v0.2 release. You did not write this; the build was
HANDOFF-109 (claude-sonnet-5-6). Judge the pushed branch against the spec, not against the
builder's report. After your verdict the user publishes, and a publish cannot be undone.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-039-v0-2-release.md`. Its Acceptance
  Criteria and "Nearest wrong behaviour" are your checklist.
- **The build's report:** HANDOFF-109's `## Handback`. Claims to check, not facts.
- **The diff:** `git diff 6620b27..HEAD` on `release/v0.2.0`. Code, docs and gates were last
  changed at `c41590e`; later commits change only the spec, timeline and handoffs.
- **CI on `c41590e`:** CI run 52900286938, oracle run 52900290423. CI run 52883691693 on `76fdcbc`
  failed in the self-test (the README line number), fixed in `c41590e`.
- **24-hour run:** 52653359955 on `6620b27`, summary job 163704534133.

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh:
run word-list loops under `sh`. Run long commands in the background, logged to your scratch
directory; do not pipe a command you need the exit code of into `tail`. Mutants go only in scratch
copies. Never run or source `ci/gates-selftest.sh` whole: use a scratch driver for single cases.

### Decisions and constraints

- `DEC-006`, `DEC-010`, `DEC-014`, `DEC-016`, `DEC-002`, `DEC-001`, `DEC-011`.
- `test-before-implementation`, `zero-runtime-dependencies`, `license-policy`,
  `public-friendly-content`, `no-secrets-in-code`.

## Expected Deliverables

1. **Every acceptance criterion,** checked yourself with the result logged. That includes the dry run
   on a clean checkout without `--allow-dirty`, the clean consumer, and the package's file list.
2. **Semver:** the spec's command skips every check at 0.2.0, since 0.1 to 0.2 already counts as a
   major step. Confirm that, run it with `--release-type minor`, show it red on a planted removal,
   and judge whether the CHANGELOG's "no major check fails" is a fair statement.
3. **The version check:** the control and three cases singly, then your own mutants of
   `package_version_check` (each lockfile, a README line it could miss, the heading's date).
   `package-readme-version` expects a fixed README line number (121), which already broke once; say
   whether that should change before the release.
4. **Text against contract:** each contract sentence added to `src/lib.rs` and `README.md` against
   DEC-006, in particular that `resample` at the table's own size is a copy and the "Derived
   tables" bullet. Each figure in the CHANGELOG and README against its source, with its CPU.
5. **CHANGELOG as a user reads it:** no internal ids, nothing a crate user cannot act on presented
   as a crate fix. The `Fixed` section keeps five entries about oracles, licence, release and bench
   checks; say whether they belong in a published changelog.
6. **Evidence table and pre-flight:** open every cited job id and confirm it shows what the row says.
7. **The `apply` fuzz target:** 3,517,356 runs in the 24-hour run against 1,227,478,164 for v0.1.
   The likely cause is the tiled mode added with the faster `u16` path (about one input in 16
   processes 262,144 pixels), which has not been measured. Measure it, and say whether "24 hours
   clean" is still a fair claim for `apply` and whether the docs should mention the difference.
8. **Wrap up:** fill this handoff's handback with `verdict:` approved, punch-list or rejected, and
   list every finding with file, line, a reproduction, and whether it must be fixed before the
   publish. Commit the handoff (and nothing else) on `release/v0.2.0` and push. Leave
   `tokens_total` null with basis `transcript` for the orchestrator to re-sum.

## Out of Scope

- Fixing anything, opening the PR, `cargo publish` without `--dry-run`, any tag.
- Dispatching any workflow.
- The spec's Non-Goals, including any change under `fuzz/`.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

### Execution notes

- **Branch / PR:** `release/v0.2.0`, no PR.
- **Completed at:** 2026-12-30
- **Verdict:** ⚠ PUNCH LIST at `be548ad`. The code, version, package and evidence are sound. Two text
  changes to `CHANGELOG.md` should land before the publish, because the file is in the package and
  cannot be changed afterwards. Nothing found needs a change in `src/` or `fuzz/`, or another 24-hour run.
- **All acceptance criteria met?** Yes for what can be checked before the pull request, with the
  qualifications in the table.

### Punch list

| # | Where | Finding | Before the publish? |
|---|---|---|---|
| 1 | `CHANGELOG.md:39` | "shaped tables 1.4x to 1.6x on the M4 Pro and the EPYC" is not what was recorded. `docs/benchmarks.md:292` has 1.305 for `Shaped`, trilinear, on the EPYC (1.41 on the M4 Pro), so the range is 1.3x to 1.6x. Reproduce: `sed -n 288,294p docs/benchmarks.md`. (The Neoverse-N2 row is 0.800 and 0.865, so "0.8x" is better as "0.8x to 0.9x".) | **Yes**, packaged |
| 2 | `CHANGELOG.md:45-49` | Five of the six `Fixed` entries (oracle lists, licence check, release checks, two on the benchmark gate) are about this repository's checks. A crate user reads `Fixed` as defects in the crate, and none of these was in it. Remove them. Keep line 44 (finite output up to `1e37`), without its clause on the `eval` fuzz target. | **Yes**, packaged |
| 3 | `docs/fuzzing.md:127-144` | The v0.2 section does not say that `apply` did 349 times fewer runs than in v0.1, or why. Add two sentences (figures below). | No, not packaged; best in the same change, since the README and CHANGELOG claim rests on it |
| 4 | `ci/gates-selftest.sh:638` | `package-readme-version` expects `README\.md:121`, so any line added above the install lines fails CI. Shown: three lines added at the top of the README fail the case with the check correct. `README\.md:[0-9]+ says lut-rs 0\.0` passes there and still fails against a check that reads only the first match. | No; needed first if the README is edited above line 121 |
| 5 | `docs/fuzzing.md:17` | The `apply` row says "a parsed 3D LUT applied to generated pixels". The target also builds 1D, 3D and shaped tables and has a tiled and a strided mode. | No |
| 6 | `CHANGELOG.md:7` | The date is 2026-12-30. The spec corrects a different publish date at ship, but the packaged copy would keep the old one. If the publish is on another day, change the date in the commit that is published. | Only if the day differs |

### Acceptance criteria

| Criterion | Result |
|---|---|
| 24-hour run | Pass. Run 52653359955 on `main` at `6620b27`, 41 of 41 jobs green; the eight lines in `docs/fuzzing.md` equal those in job 163704534133. `git diff 6620b27 HEAD -- src/ fuzz/fuzz_targets/ fuzz/src/` has only `//!` lines. Chunk jobs took 4 h 49 m to 4 h 55 m |
| Version check | Pass. The gate prints the version line with 3 lockfiles; the control and the three cases pass singly, each for its own cause; CI self-test job 163773232364: 91 passed, 0 failed, 0 skipped |
| Semver | Pass with `--release-type minor`: "202 checks: 202 pass, 58 skip". As written in the spec: "0 checks: 0 pass, 260 skip" |
| Docs | Pass. The `docs` gate is green; no stale string left; every v0.2 item in Outputs is named in the crate docs, and in the README (the strided forms there as "`_strided` forms"); every speed figure names a CPU; one figure is wrong (item 1) |
| Only comment changes in `src/` | Pass against `origin/main` (`6620b27`) |
| Dry run | Pass on a clean clone of `be548ad`, no `--allow-dirty`: "Packaged 36 files, 395.1KiB (105.2KiB compressed)", "aborting upload due to dry run". `sha1` equals `HEAD`, no `dirty` key, and the list equals `ci/package-files.txt` |
| Clean consumer | Pass from the package built at `be548ad`: the README example; `compare` of a cube and its `resample`, `canonical_bytes` 59,007 bytes; the `no_std` lib on `thumbv7m-none-eabi` and `wasm32-unknown-unknown` |
| Evidence table | Pass. Every cited job was opened and shows what its row says. One limit: the `bench` jobs compare with the parent commit, whose `src/` is the same, so they show the gate passing and not the speed-up; the row says so |
| Pre-flight | Pass. The `[now]` items hold at `be548ad`; the `[cut]` items have commands |
| Checks | `just gates` on a clean clone: exit 0, 2,990 passed, 0 failed, 34 ignored, tree clean. `just validate`, `just decisions-index --check` and `just cost-audit` pass. CI on a pull request is not checked, because there is none |

### Semver

Confirmed: at 0.2.0 the command as written skips every check, and it stays green with `Interp` made
`pub(crate)`. With `--release-type minor` that removal is red (`enum_missing`), and so is
`Lut3d::to_rgba_f16_bits_saturating` made `pub(crate)` (`inherent_method_missing`). It is also clean
against the 0.1.0 published on crates.io. `git diff v0.1.0 HEAD -- src/` removes no public item, and
the two new `ApplyError` variants are on a `#[non_exhaustive]` enum. The CHANGELOG sentence is fair:
it is true of the run that checks something. Someone repeating it needs `--release-type minor`.

### The version check: mutants

Twenty mutants of `package_version_check`, run on the control, the three cases and 21 more inputs. The
check itself gave the right answer on every stale lockfile (each of three), each of the three README
lines, a missing `lut-rs` entry, a README with no install line, and headings with no date, "Unreleased"
or trailing text.

- **Killed by the control or the three cases (10):** `fuzz/Cargo.lock` dropped; first `version =` line
  of a lockfile; first README match only; plain README form only; major version only compared; each
  of the three `bad=1` removed; final return removed; `X.Y` replaced by the full version.
- **Survive the self-test (10), accepted:** root or `bench/` lockfile dropped (`--locked` in the
  `package` and `bench` gates fails on each, shown); last README match only; table README form only;
  no-install-line test removed; lockfile name matched by prefix; heading date, end anchor, start
  anchor or escaped dots removed. The shipped check has none of these faults; the self-test would not
  notice one introduced later.
- **Forms the check does not read, none in the README today:** `lut-rs="0.1"`, an indented line,
  `version` not the first key, `[dependencies.lut-rs]`, `cargo add lut-rs@0.1`. It also accepts an
  impossible date and a heading below an older one. Accepted.

### Text against contract

Each sentence of the "Derived tables" bullet holds, by reading `resample`, `compose` and
`lut_from_hald` against DEC-006 and by running it from the packaged crate: `resample` 17 to 33 equals
`eval` at every node; at its own size (14) it is a copy, where a re-bake would change 378 of 2,744
entries; `compose` at the first table's size equals the two cubes in turn at every node; a level 2 Hald
keeps every bit, `-0.0` included. "Same bits everywhere" and the README's copy match DEC-006. The other
figures agree with `docs/benchmarks.md`, `docs/api-contract.md` or the oracle logs (39 `resample` files,
11 `compose` pairs, 120 Hald comparisons). "92 to 137 MP/s" for `apply_u8` is the builder's
run; the table in `docs/benchmarks.md` has 133.8 and 134.9 from the independent one. Accepted as "about".

### The `apply` fuzz target

**Measured in CI (x86_64, 10-minute job, same flags):** 3,262,547 runs at `d5e47ba`, the merge just
before the tiled mode; 17,001 to 23,649 in six runs since (23,649 on `c41590e`).

**Measured on an Apple M4 Pro, 600 s each, gate flags, other work running:**

| Build | Runs | Runs a second |
|---|---|---|
| as released, two seeds | 53,060 and 46,013 | 88 and 77 |
| tiled mode off, two seeds | 683,610 and 739,230 | 1,137 and 1,230 |
| tiled and strided modes off | 9,675,400 | 16,099 |

So the tiled mode is the cause, and the strided mode costs a further factor of about 14. A copy with
counters, two seeds, 2,220 s each, gives the mix. It is not one input in 16: libFuzzer keeps and mutates
the inputs that reach new code, so tiled inputs are 26% to 32% of runs and 97% of the time.

| Mode | Share of runs | Of the 3,517,356 runs in 24 hours (inferred) |
|---|---|---|
| no cube built, returns at once | 42% to 44% | about 1.5 million |
| ordinary only | 12% to 16% | 0.4 to 0.55 million |
| tiled | 26% to 32% | 0.9 to 1.1 million, about 0.4 million on 1D tables |
| strided | 14% to 15% | about 0.5 million |

The last column assumes the CI mix equals the local one. The CI corpus was not downloaded, so that is
not checked. Off Apple targets only 1D tables take the `u16` table path, so on the CI runner only those
0.4 million tiled runs reached it. The ordinary checks also run on every tiled and strided input, so they ran about 2 million times.

**Coverage:** in v0.1 `apply` coverage was flat (1,861) from the end of chunk 1. In v0.2 it still
rose in chunk 5 (2,489 to 2,490, features 11,356 to 11,438), so the run had not levelled off.

**Judgement.** "24 hours clean" is true, and it meets DEC-010, which asks for time. It is much less
search than the same words meant for v0.1: about one 10-minute job at the old speed. It does not
block the release: the integer paths are also checked on all 2^24 `u8` inputs and all 65,536 `u16`
values for 58 tables. This verify also ran the released `src/` with the tiled mode off
(9.5 million runs, six seeds) and with both off (46.1 million, three seeds), all clean, on Apple
aarch64 only. `docs/fuzzing.md` should state the difference (item 3); the README and CHANGELOG
sentences can stay. After the release, make tiled inputs rarer or give them their own target.

### Not checked

- CI on a pull request, crates.io and docs.rs for 0.2.0: they do not exist yet.
- The 24-hour run's own mix of modes, and any fuzz rate on x86_64 beyond the CI logs.
- The speed figures were compared with their records, not measured again.
- `cargo semver-checks --baseline-rev` failed in a scratch clone because of this session's
  `GIT_CEILING_DIRECTORIES`; it ran in the worktree, and against an archive of `v0.1.0` in the clone.

### Cost self-report

- **Tokens (total):** null; the orchestrator re-sums it from the transcript.
- **Estimated USD:** null
- **Duration (minutes):** 50, wall clock, mostly fuzz runs
- **Source of the number:** none available in the session

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none in verify. The builder's deviations are recorded in HANDOFF-109 and hold.
- **Follow-up work identified:** a cheaper tiled mode for `apply`; `--release-type minor` in the release
  template; self-test cases for the root and `bench/` lockfiles and for the first README line.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "About one input in 16" for the tiled mode describes the bytes, not what the fuzzer runs.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start the fuzz measurements first; they set the length of the session.

4. **Which kind of context problem was the worst one above?**
   — fidelity
