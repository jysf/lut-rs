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
  id: HANDOFF-019
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-006

project:
  id: PROJ-001
  stage: STAGE-001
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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 13413400               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 60
  branch: verify/spec-006
  pr: 33
  completed_at: 2026-12-03               # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (81 messages, each message.id counted once at its largest output), replacing the 11,530,113 floor. Reviewed PR 33 at b55c5b3; verdict punch list. estimated_usd null: rates not applied."
  synced_at: 2026-12-03
---

# HANDOFF-019: Native oracle mode (verify)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-006` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle of PR 33 at head b55c5b3 (not yet merged), on branch `verify/spec-006`.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Check beyond the acceptance criteria

- Build handoff and handback: `HANDOFF-016`. Spec: `specs/SPEC-006-native-oracle-mode.md`. Decisions DEC-009, DEC-011, DEC-012 (and proposed DEC-013); constraints `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`, `zero-runtime-dependencies`.
- **Mutate, do not just run.** For `oracle/native.sh`, `oracle/run.sh` and `oracle/native-selftest.sh`: for each rule ask whether the check can tell the right behaviour from the nearest wrong one that gives the same output. Candidates: checksum comparison skipped or inverted, a kept tarball reused after a bad checksum, `stale_pins` on each pinned field (`FFMPEG_SHA256`, `FFMPEG_CONFIGURE`, wheel hashes, version), the cache-path rule, `mode_conflict`, silent fallback from native to container or host, the Python-minor rule (`NATIVE_PYTHON_MINORS` membership vs equality), `--require-hashes` dropped, a wheel hash for the wrong platform, a version guard that compares a prefix, `ORACLE_PINS` hook reachable outside tests. Run each mutant through `native-selftest.sh`; a survivor is a punch-list item. The builder reports two mutants that showed a tar error rather than a FAIL line: judge whether the case went red for the stated `reason=`.
- **Supply chain:** re-fetch the wheel hashes from the PyPI JSON and compare to PINS; confirm the ffmpeg tarball checksum; the `actions/cache` SHA is a full commit; no floating tags; `--require-hashes`.
- **Fractions and bounds:** re-run the native self-test on this machine (provisioning builds ffmpeg, about a minute; allowed, no Docker) and compare exact fractions with FINDINGS; confirm no bound was loosened (`git diff` of `oracle/selftest.sh` against main, margins and mutants untouched except the Python-minor rule).
- **Deviations to judge:** Python fallback order, `pins_match` minor membership, `mode_conflict`, `ORACLE_PINS`, workflow `ORACLE_MODE=container` at job level, `CORPUS_ASSUME_HOST=1` in the native job.
- **Scope and hygiene:** nothing under `src/`, no Rust dependency, no home path or username anywhere (`git grep` the tree and the CI logs via `gh run view --log` if reachable), DEC-009/DEC-012 untouched, `just gates`, `just validate`, `cargo test --locked`.
- The builder's cost (35,418,350) is a floor; do not re-sum it.

### Primary


- **Project brief:** `./projects/PROJ-001-<slug>/brief.md`
- **Stage:** `./projects/PROJ-001-<slug>/stages/STAGE-001-<slug>.md`
- **Spec:** `./projects/PROJ-001-<slug>/specs/SPEC-006-<slug>.md`
- **Reviewer brief (OPTIONAL, verify handoffs):** `./guidance/agents/<lens>.md` —
  pick a lens if this review should look at one thing hard. Omit for a
  general review; see `./guidance/agents/README.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md` — this repo's test
  framework, lint quirks, runtime globals and gotchas. Read it; it exists so a
  cold agent doesn't rediscover them (DEC-004 rule 5).

### Decisions that apply

- `DEC-NNN` — <one-line summary of why this matters here>
- `DEC-MMM` — <one-line summary>

### Constraints that apply

Check `./guidance/constraints.yaml` for full text. These constraints
apply to the paths touched by this task:

- `constraint-id-1` — <one-line summary>
- `constraint-id-2` — <one-line summary>

### Prior related work

- `HANDOFF-YYY` — <one-line summary, if relevant>
- `PR #NNN` — <link, if relevant>

## Expected Deliverables

*(For a `verify` handoff, replace this block with the verify contract below.)*

- Code changes implementing SPEC-006's Acceptance Criteria.
- All failing tests in SPEC-006 now passing.
- Any new tests required to cover edge cases.
- A PR against `main` from branch `feat/spec-XXX-<slug>`.
- PR description from `just pr-body SPEC-006 build`: it fills this
  handoff ID, the spec, stage and project IDs, the referenced and new
  `DEC-*`, and the constraints the diff touches (tick the ones you checked).

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered
  honestly (*"nothing was unclear"* is suspicious)?
- Decision drift — run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- For any criterion claiming **runtime behavior** (a component registers, a hook
  fires, a binary resolves on PATH, a config takes effect), confirm the
  *behavioral* surface was exercised — not just the shape validated. That is the
  defect class that escapes (AGENTS.md §12).
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

Explicit list of what this handoff does NOT include. If the receiving agent
thinks any of these need to happen, they should create a new spec in
the stage's backlog, not expand this handoff.

- Editing code or decisions (report; do not fix). DEC-013 stays `proposed`; the container-job-required question (`native-oracle-dec`) is the architect's.
- Starting Docker (stop and report if a step needs it; PR 33's `container` CI job is the container evidence).
- The `regen_tier2.sh` leniency keyed to `ORACLE_HOST` (reported follow-up, not in this spec).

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

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** PR 33 at head b55c5b3, reviewed on local branch `verify/spec-006` (not pushed).
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes as behaviour; no as "every red case fails for its stated reason": six rules in the change are not shown red by any case (punch list below).
- **For `verify`:** ⚠ PUNCH LIST.

#### Checks run here (macOS 26 arm64, Apple clang 21, Python 3.14; no Docker)

- `sh oracle/native-selftest.sh`: 12 cases green, including the network case (25 s).
- `oracle/run.sh selftest` in native mode, scratch `ORACLE_CACHE`: cold 81 s (provision + 62 ok lines), warm 6 s; a warm run with the proxy pointed at a closed port and `ORACLE_FFMPEG_URL=file:///nonexistent` also passed in 5.8 s (no network touched).
- Exact fractions, ffmpeg tetrahedral identity: 0.967514, 0.981181, 0.981603 (sizes 2, 17, 33), equal to FINDINGS. CI run 47209854428 (head b55c5b3, all three oracle jobs green) prints the same macOS values and 0.967514, 0.978399, 0.978872 on `ubuntu-24.04`, equal to FINDINGS.
- The built binary's sha256 is `61eddf5b...`, the value in FINDINGS, from a cache at a different path: the builder's path-independence claim holds.
- `MANIFEST` lists the tarball sha, the PINS configure flags, the compiler, `uname` and the four macOS system libraries, as FINDINGS says.
- Supply chain: the downloaded tarball's sha256 equals `FFMPEG_SHA256`. All nine OCIO wheel hashes in PINS (cp312 to cp314, manylinux2014 x86_64 and aarch64, macosx_11_0_arm64) equal the PyPI JSON for opencolorio 2.6.0. `actions/cache@55cc8345...` is the commit that tag v6.1.0 points to; `actions/checkout@3d3c42e5...` is the commit for v7.0.1. No floating tags. `--require-hashes` is on every pip call.
- `oracle/selftest.sh` against the shipped main (5e2cf04; the local `main` ref is stale at b3dc9e4): only the Python-rule block and the header comment changed. Margins and SPEC-005 mutants are untouched.
- `cargo test --locked` green, `just gates` exit 0, `just validate` green, `shellcheck` clean on the four scripts, `just decisions-audit --changed` advisory only (DEC-002, DEC-009, DEC-013).
- Hygiene: no home path or username in the tree at b55c5b3 (the only `/Users/` hits are the corpus markers and earlier handoffs). The CI log of run 47209854428 names no local user; it contains only the runners' own `/Users/runner` and `/home/runner`. Nothing under `src/`, no Cargo change, DEC-009 and DEC-012 untouched.

#### Mutation results (each mutant in a scratch copy of `oracle/` and the workflow; the tree was never edited)

Run through `native-selftest.sh` (native.sh, run.sh, and the test's own `ci_check`) or through `oracle/run.sh selftest` (selftest.sh mutants P*).

| # | Mutant | Result: first FAIL line |
|---|---|---|
| M01 | download checksum comparison skipped | killed: `native_tarball_checksum_red` (no `reason=tarball_sha256`; tar error on the flipped byte). With the flipped-byte subcase removed, `native_tarball_checksum_last_digit` kills it on exit 0. Red for the stated reason. |
| M02 | checksum comparison inverted | killed: `native_tarball_checksum_control` |
| M03 | kept tarball trusted without a checksum | killed: `native_kept_tarball_rechecked` |
| M04 | kept bad tarball used, not re-downloaded | killed: `native_kept_tarball_rechecked` |
| M05 | `stale_pins` ignores `ffmpeg_version` | killed: `native_stale_pins_version` |
| M06 | `stale_pins` ignores tarball sha | killed: `native_stale_pins_sha` |
| M07 | `stale_pins` ignores configure flags | killed: `native_stale_pins_configure` |
| M08 | binary sha256 not checked | killed: `native_cache_tamper_red` |
| M09 | venv `.provisioned` wheel hash not compared with PINS | **SURVIVED** |
| M10 | venv OCIO version not checked | **SURVIVED** |
| M11 | `FFMPEG_CONFIGURE` not passed to configure | killed: `native_tarball_checksum_control` |
| M12 | default cache path wrong | killed: `native_no_home_path` |
| M13 | `XDG_CACHE_HOME` ignored | **SURVIVED** |
| M14 | `die` without `tilde` | survived, equivalent: no `die` message carries a path today |
| M15 | failed entry not removed before rebuild | killed: `native_cache_tamper_rebuilt_check` |
| M16 | `ORACLE_NO_PROVISION` ignored | killed: `native_no_provision_red` |
| M17 | `cc` not checked | killed: `native_no_silent_fallback` (reason) |
| M18 | python minor: equality with 3.12 | killed: `native_wheel_hash_red` here (host is 3.14); the cp313/cp314 controls of `native_unsupported_python_red` catch it without network |
| M19 | python minor: substring, not word | survived, equivalent for real Pythons (differs only for "3.1") |
| M20 | no python fallback | killed: `native_python_fallback` |
| M21 | fallback oldest first | killed: `native_python_prefers_python3` |
| M22 | wheel hash for the wrong platform | killed: `native_wheel_hash_control` (network case only) |
| M23 | `--require-hashes` dropped | survived, equivalent: pip enters hash mode from the `--hash` in the requirement |
| M24 | `--require-hashes` and `--hash` both dropped | **SURVIVED**: the download path is still saved by the script's own sha loop, but a tampered wheel kept in `dl/` would install offline unchecked and no case covers the kept wheel |
| M25 | macOS x86_64 accepted | killed: `native_unsupported_platform_red` |
| M26 | `mode_conflict` removed | killed: `mode_selection host_conflicts_with_container` |
| M27 | silent fallback to container | killed: `native_no_silent_fallback` |
| M28 | silent fallback to host | killed: `native_no_silent_fallback` |
| M29 | quiet fallback to container | killed: `native_no_silent_fallback` |
| M30 | `ORACLE_HOST` alias ignored | killed: `mode_selection host_alias` |
| M31 | default mode container | killed: `native_no_silent_fallback` |
| M32 | mode case-insensitive | killed: `mode_selection near_miss` |
| M33 | `--mode` touches the cache | killed: `mode_selection` |
| C01 | `ci_check` pin rule: unanchored 7-hex prefix | **SURVIVED** |
| C02 | `ci_check` floating rule: `ubuntu-latest` only | killed: `ci_never_sets_host` (macos-latest) |
| P01 | selftest native rule: equality with 3.12 | killed: `pins_match: native mode rejected python 3.13.1` |
| P02 | native rule: substring | survived, equivalent (as M19) |
| P03 | native rule: major only | killed: `native mode accepted python 3.11` |
| P04 | container rule: prefix (`3.12.1` accepted as 3.12.12) | **SURVIVED** |
| P05 | container rule: minor only | killed: `container mode accepted python 3.12.3` |
| P06 | default mode (no `ORACLE_MODE`, as in the image) native, not container | **SURVIVED** |
| P07 | running interpreter never checked | **SURVIVED** |
| P08 | native mode treated as host (no interpreter check) | **SURVIVED** |

#### Punch list

1. **Venv cache rules are not shown red (M09, M10).** Add a case like `native_cache_tamper_red` for the venv (a stub venv works offline: `bin/python` printing a version, a `.provisioned` file): a PINS copy whose host wheel hash differs gives `check` exit 1 `reason=stale_pins`; a venv importing another OCIO version gives `reason=ocio_version`; `provision` replaces both; untouched control passes.
2. **A wheel kept in `dl/` is not shown rechecked (M24).** Add the wheel counterpart of `native_kept_tarball_rechecked`: a kept wheel with one byte changed is not installed (re-downloaded or `reason=wheel_hash`), with the network rule of the existing wheel case.
3. **Container Python pin has no at-the-bound red (P04).** In `oracle/selftest.sh` add `py_pin_ok container 3.12.1` as a red case (a prefix of 3.12.12), next to the 3.12.3 case.
4. **The mode-to-rule wiring in `selftest.sh` is not shown red (P06, P07, P08).** The rule function is tested, the call site is not: show that `selftest.sh` with no `ORACLE_MODE` applies the exact (container) rule and that in native mode the running interpreter is checked (for example, factor the mode resolution into a function with cases for unset, `native`, `host`, `ORACLE_HOST=1`, and run the interpreter check against a stub `ORACLE_PYTHON` reporting 3.11 in native mode). Otherwise the container's exact 3.12.12 check can silently become a minor check.
5. **`unpinned_action` has no at-the-bound red (C01).** Add a copy of the workflow with a short SHA (`actions/cache@55cc834`) that must give `reason=unpinned_action`.
6. **`XDG_CACHE_HOME` branch of the cache path is never exercised (M13).** Add a control to `native_no_home_path` with `XDG_CACHE_HOME` set: the cache lands under it, and not under `HOME/.cache`.

### Cost self-report

- **Tokens (total):** 13,413,400 (orchestrator re-sum; the agent reported the floor 11,530,113).
- **Estimated USD:** null; the rates of the model that ran are not known to the verifier.
- **Duration (minutes):** about 60 (most of it the mutation runs).
- **Source of the number:** the session transcript under `subagents/` (`basis: transcript`), each `message.id` once with its largest `output_tokens`.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec (judged):**
  - Python fallback order (`python3`, then 3.14, 3.13, 3.12): accepted; needed on `macos-15` and covered by three cases (M20, M21 killed). Minor: `pytag` requires `python3` on PATH before trying the versioned names, so a host with only `python3.13` gets `missing_tool`; not a punch item.
  - `pins_match` minor membership in `NATIVE_PYTHON_MINORS`: accepted; equality with 3.12 would fail the first acceptance criterion on this machine (P01 killed).
  - `mode_conflict`: accepted; stricter than the spec and shown red (M26).
  - `ORACLE_PINS`: accepted, as `ORACLE_FFMPEG_URL` (which the spec itself makes an unguarded "tests only" variable). It is reachable outside tests; the self-test's `pins_match` still reads `oracle/PINS` for the versions, but the cache MANIFEST does not record which PINS file built it. Note only.
  - Workflow `ORACLE_MODE=container` at job level: accepted; the corpus scripts call `run.sh` and must use the image in that job.
  - `CORPUS_ASSUME_HOST=1` in the native job: accepted; matches the spec ("the native job reports the difference without failing; the container job is the one that fails").
  - Two kills by the network case only (M22, and M18 here): CI has network and the case exits 3 without it, so acceptable.
- **Follow-up work identified:** the builder's `regen_tier2.sh` leniency keyed to `ORACLE_HOST` (out of scope here).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff says "compare against main", but the local `main` ref was stale (b3dc9e4), so the first three-dot diff included SPEC-005's ship commit; the true base is 5e2cf04.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `oracles-shown-red` covered every item on the list.

3. **If you did this task again, what would you do differently?**
   — Run the mutants with the network case excluded except where a mutant targets the wheel: each run re-downloads the wheel, and the run.sh fallback mutants without a compiler download the real tarball, which made the batch take about 25 minutes.

4. **Which kind of context problem was the worst one above?** — `fidelity`
   — (the stale `main` reference).
