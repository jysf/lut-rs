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
  id: HANDOFF-109
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-28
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
  status: completed
  agent: claude-sonnet-5-6
  verdict: null
  basis: transcript
  tokens_total: 9539177
  estimated_usd: 3.63
  duration_minutes: 254
  branch: release/v0.2.0
  pr: null
  completed_at: 2026-12-30
  notes: "re-summed by the orchestrator from the builder transcript (51 message ids: input 108, cache creation 895,423 (all 5m), cache read 8,590,206, output 53,440), priced at claude-sonnet-5-5 list rates (claude-sonnet-5-6 ran; its own rates were not checked); duration from the harness (15,240,783 ms), wall clock including CI waits. PR not opened. Deviations are listed in the Handback section; the main one is that cargo semver-checks needs --release-type minor at 0.2.0, or it skips every check."
---

# HANDOFF-109: v0.2 release (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-039` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- the 0.2.0 version in `Cargo.toml` and the three lockfiles;
- `package_version_check` in the `package` gate, exactly as the spec's "The check" gives it, and
  three self-test cases, written first;
- the crate docs (doc comments only), the README, the CHANGELOG 0.2.0 section and the v0.2 run in
  `docs/fuzzing.md`;
- the evidence: semver checks, the dry run, the clean consumer, the PROJ-002 evidence table and the
  pre-flight.

**Precondition:** the 24-hour `fuzz-long` run on `main` has finished with a green summary. The
orchestrator gives you its run id. If it has not, stop.

Branch: `release/v0.2.0`, cut from `origin/main` after the design PR merges.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-039-v0-2-release.md`. Read "Verified at
  design time", "The check", "Outputs", "Acceptance Criteria" and "Notes for the Implementer" twice.
- **The template it follows:** `./projects/PROJ-001-safe-exact-core/specs/done/SPEC-026-v0-1-release-the-pre-flight-checklist-every-project-success.md`,
  for the evidence table, the pre-flight and the dry-run record.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-008-compare-canonical-bytes-and-release.md`;
  **project:** `./projects/PROJ-002-fast-and-flexible/brief.md` "Success Criteria" (the evidence rows).
- **The files you change:** `Cargo.toml`, the three `Cargo.lock` files, `ci/gates.sh`
  (`gate_package_in`), `ci/gates-selftest.sh` (the `package-*` cases near line 605), `src/lib.rs`
  (the `//!` block), `README.md`, `CHANGELOG.md`, `docs/fuzzing.md`.
- **Where the evidence is:** each shipped spec in `projects/PROJ-002-fast-and-flexible/specs/done/`
  (its Reflection Q5 and the CI runs it cites), `docs/benchmarks.md`, `docs/api-contract.md` "v0.2
  additions", `oracle/`, DEC-006, DEC-016.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool.

- **Self-test cases singly:** never run or source `ci/gates-selftest.sh` whole (about an hour). A
  scratch driver: the script's lines above the first `run_case`, then only your new `run_case` lines
  and `package-include-control`, then the script's closing summary lines.
- **Semver:** `cargo semver-checks --baseline-rev v0.1.0` (installed; the tag is local after `git
  fetch --tags`).
- **Clean consumer targets:** `thumbv7m-none-eabi` and `wasm32-unknown-unknown` are installed for
  the gates.
- **CI logs:** `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`.
- No bench run: `src/` changes only in comments.

### Decisions that apply

- `DEC-006`: every contract sentence in the crate docs and README must hold under it.
- `DEC-016`: the canonical format the docs link.
- `DEC-010` and `DEC-014`: the 24-hour fuzz evidence and its toolchain.
- `DEC-002`: MSRV 1.90 and the version scheme. `DEC-001`: licences. `DEC-011`: public content.

### Constraints that apply

- `test-before-implementation`: the check and its cases land before the bump; the bump alone is
  shown red.
- `zero-runtime-dependencies`, `license-policy`, `public-friendly-content`, `no-secrets-in-code`.

### Prior related work

- SPEC-026 (the v0.1 release), SPEC-025 (the 24-hour workflow), SPEC-028 (the `package` and `docs`
  gate gaps), SPEC-029 (deny on dev-dependencies), PATCH-002 (`bench-bit-moved`).

## Expected Deliverables

- **Tests first:** `package_version_check` and the three self-test cases, green on `main`'s
  versions; then `Cargo.toml` and the root `Cargo.lock` at 0.2.0 alone, and the gate's red lines
  recorded; then the other lockfiles, the README and the CHANGELOG, and the gate green.
- **The cases singly:** the control green and each case red for its own line; and the README case
  once more by hand against a first-match-only edit of the check, recorded and restored.
- **Docs:** `src/lib.rs` (comments only), `README.md`, `CHANGELOG.md`, `docs/fuzzing.md`, as the
  spec's Outputs say; the greps from the acceptance criteria.
- **Evidence:** semver summary; the dry run on a clean checkout; the clean consumer; the evidence
  table and the pre-flight filled in the spec.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`.
- Push the branch. Do not open the PR.

## Out of Scope

- Any non-comment change in `src/`, `fuzz/fuzz_targets/` or `fuzz/src/`; `cargo publish`; a tag; a
  new CI bench path; a `semver` gate; the SPEC-038 fuzz tidies; a new DEC; a dependency.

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

- **Branch / PR:** `release/v0.2.0`, pushed; PR not opened.
- **Completed at:** 2026-12-30
- **All acceptance criteria met?** Yes for the `[now]` items, with two qualifications: the semver
  criterion is met with `--release-type minor` (below), and "CI green on the build PR" rests on
  dispatched runs on the branch head until the PR exists.
- **For `verify`:** n/a (build).

### Commits

- `6963a06` the version check in the `package` gate and three self-test cases
- `245ee66` 0.2.0 in `Cargo.toml` and the root lockfile (gate red)
- `f4a982f` the `bench/` and `fuzz/` lockfiles and the README install lines
- `826d8b5` CHANGELOG 0.2.0
- `76fdcbc` crate docs, README and `docs/fuzzing.md`
- `c41590e` the README self-test case expects line 121
- one later commit with the spec evidence, timeline and this handoff

### Precondition

`fuzz-long` run 52653359955 on `main` at `6620b27`, success; `origin/main` was that commit. The
eight `fuzz-summary:` lines were read from summary job 163704534133 and match the orchestrator's.
Of 40 chunk jobs, 39 took 4 h 49 m to 4 h 50 m and one (chunk 1, `lut_from_hald`) 4 h 55 m.

### The gate

Green on 0.1.0: `package: version 0.1.0 stated in 3 lockfiles, 3 README lines and the CHANGELOG`.

Red at step 2 (the bump alone):

```text
package: bench/Cargo.lock pins lut-rs 0.1.0, Cargo.toml says 0.2.0
package: fuzz/Cargo.lock pins lut-rs 0.1.0, Cargo.toml says 0.2.0
package: README.md:94 says lut-rs 0.1, Cargo.toml says 0.2
package: README.md:101 says lut-rs 0.1, Cargo.toml says 0.2
package: README.md:102 says lut-rs 0.1, Cargo.toml says 0.2
package: CHANGELOG.md has no heading for 0.2.0
```

After step 3 only `package: CHANGELOG.md has no heading for 0.2.0`. Green at the end:
`package: version 0.2.0 stated in 3 lockfiles, 3 README lines and the CHANGELOG`,
`package: 35 paths, as in ci/package-files.txt`, `package: every published path is named by include`.

### Self-test cases

Run singly through a scratch driver, on the final tree:

```text
PASS package-include-control
PASS package-lock-version
PASS package-readme-version
PASS package-changelog-version
package: fuzz/Cargo.lock pins lut-rs 0.0.9, Cargo.toml says 0.2.0
package: README.md:121 says lut-rs 0.0, Cargo.toml says 0.2
package: CHANGELOG.md has no heading for 0.2.0
gates-selftest: 4 passed, 0 failed, 0 skipped
```

With the check edited to read only the first README match, then restored:

```text
PASS package-include-control
FAIL package-readme-version: gate 'package' passed on the violation
package: version 0.2.0 stated in 3 lockfiles, 1 README lines and the CHANGELOG
gates-selftest: 1 passed, 1 failed, 0 skipped
```

CI `gates self-test` job 163773232364: `91 passed, 0 failed, 0 skipped`.

### Semver

`cargo semver-checks --baseline-rev v0.1.0` at 0.2.0 exits 0 but checks nothing: "0 checks: 0 pass,
260 skip", because 0.1 to 0.2 already counts as a major change. With `--release-type minor`:
"202 checks: 202 pass, 58 skip", "Summary no semver update required". Shown red with `Interp` made
`pub(crate)` in a scratch copy: "202 checks: 201 pass, 1 fail", `enum_missing`, `enum lut_rs::Interp`.

### Dry run

On the clean tree at `c41590e`, no `--allow-dirty`: "Packaged 36 files, 395.1KiB (105.2KiB
compressed)", "warning: aborting upload due to dry run". `.cargo_vcs_info.json` `sha1` equals
`c41590e`, no `"dirty"`. The package list equals `ci/package-files.txt`.

### Clean consumer

From the package built at `76fdcbc` (same packaged files): README example exit 0; `compare` of a cube
and its `resample` printed `canonical_bytes len=59007`, exit 0; the `#![no_std]` lib with
`default-features = false` built for `thumbv7m-none-eabi` and `wasm32-unknown-unknown`.

### CI

On `c41590e`: CI run 52900286938 and oracle run 52900290423, all jobs green. The job ids are in the
spec's evidence table. The first CI run, 52883691693 on `76fdcbc`, failed in `gates self-test` job
163718443129 (90 passed, 1 failed: `package-readme-version` expected line 102).

### Greps

- `grep -n -E '"0\.1"|five fuzz|Status:|Evaluation, applying and writing' README.md src/lib.rs`: no match.
- `SPEC-`, `PATCH-` and `DEC-` in the CHANGELOG 0.2.0 text, link targets aside: 0.
- Non-comment lines in `git diff origin/main -- src/`: none.
- Every speed figure in `README.md` and the 0.2.0 section names a CPU.

### Gate counts

`just gates` on `76fdcbc`: exit 0; test results summed across its runs, 2990 passed, 0 failed, 34
ignored. `just validate` and `just decisions-index --check` pass.

### Cost self-report

- **Tokens (total):** null; the orchestrator re-sums it from the transcript.
- **Estimated USD:** null
- **Duration (minutes):** 260, wall clock including CI waits
- **Source of the number:** none available in the session

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Semver was run with `--release-type minor`; the command as written is vacuous at 0.2.0.
  - The README case expects line 121, not 102: the v0.2 Features text moved the install line. I did
    not re-run the cases after the docs commit, so CI caught it.
  - `README.md`'s numeric contract got the same derived-table changes as the crate docs.
  - The Derived tables bullet says `resample` returns a copy at the table's own size; "each entry
    equals evaluation at its node" does not hold there (DEC-006).
  - CHANGELOG: besides the per-cycle read files entry, the agents-check `Fixed` entry and two other
    contributor-process sentences (the package self-test, the CI toolchain uninstall) are removed; a
    one-line Quality note from the Release Notes seed is added.
  - `docs/fuzzing.md`: the intro sentence and the chunk-time sentence are updated too.
  - The timeline's `fuzz-long` line is marked done.
  - Commit trailers say Claude Sonnet 5.5 as the prompt says; the session's model is
    `claude-sonnet-5-6`.
- **Follow-up work identified:**
  - `package-readme-version` hardcodes a README line number, so an edit above the install lines
    breaks it. Matching `README\.md:[0-9]+` would catch the same fault.
  - A release template should say `--release-type minor` for a 0.x minor bump.
  - The `apply` target is now slow: 23,649 runs in 10 minutes in CI, and 3.5M in the v0.2 24-hour run
    against 1.2B in v0.1. Cause not investigated.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The semver command was verified at design while the crate still said 0.1.0; at 0.2.0 it skips
   every check.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Re-run the new self-test cases on the final tree before dispatching CI.

4. **Which kind of context problem was the worst one above?**
   — fidelity
