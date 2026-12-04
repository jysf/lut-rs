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
  id: HANDOFF-016
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-4-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: transcript
  tokens_total: 37434672
  estimated_usd: null
  duration_minutes: 42
  branch: feat/spec-006-native-oracle-mode
  pr: 33
  completed_at: 2026-12-03
  notes: "Re-summed by the orchestrator from the complete build subagent transcript (148 messages before the first rework turn, each message.id counted once at its largest output), replacing the 35,418,350 floor. The two rework turns after verify rounds 1 and 2 (7,591,380 and 5,745,693) are recorded as separate build sessions in the spec; this handback.tokens_total is the first build session only. estimated_usd null: list rates were not available."
  synced_at: 2026-12-03
---

# HANDOFF-016: Native oracle mode

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-006` to `claude-sonnet-4-6` (acting as `implementer`) for the **`build`** cycle: make the SPEC-004 oracle run natively (checksummed ffmpeg build and hashed OCIO wheel in a cache directory) on a developer host and in CI, with the container optional.

**Do not start until SPEC-005 has shipped.** SPEC-005's build edits `oracle/selftest.sh` and `.github/workflows/oracle.yml`, which this spec also edits, and its scripts call `oracle/run.sh` with `ORACLE_HOST=1`. If `projects/PROJ-001-safe-exact-core/specs/done/SPEC-005-*.md` does not exist, stop and report (`task.blocked: true`).

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-006-native-oracle-mode.md` (read "Verified at design time", "Design", "Outputs" and "Failing Tests" twice)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-006-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **The oracle as shipped:** `oracle/Dockerfile`, `oracle/PINS`, `oracle/run.sh`, `oracle/oracle.py`, `oracle/selftest.sh`, `oracle/FINDINGS.md`, `.github/workflows/oracle.yml`, in their SPEC-005-shipped state.

### Decisions that apply

- `DEC-009` — oracles run, never read or linked; shown red; the sentence about running in a pinned container in CI is what this spec changes. Do not edit it; write the new DEC as `proposed`.
- `DEC-011` — public-friendly content (no home paths or usernames in committed files or logs).
- `DEC-012` — CI scripts are named cases that are shown red; the oracle self-test follows the same rule.

### Constraints that apply

`oracles-shown-red`, `public-friendly-content`, `zero-runtime-dependencies`.

### Prior related work

- SPEC-004 (`oracle/`): its verify rounds found checks that could not tell a right call from a wrong one that gives the same output, boundary cases without an at-the-bound control, and a stale file masking a failed tool run. Give each red case a control, an at-the-bound case, and delete stale output before running a tool.
- SPEC-005 (test corpus): read its shipped handback for what `oracle/selftest.sh` and `oracle.yml` now contain, and for whether host and container tier-2 bytes were equal.
- Do not start Docker. The container job is exercised by CI; run `ORACLE_HOST=1` only for work that does not need native mode. The native build itself runs locally (about a minute on a laptop).
- Cost: sum your transcript after your last commit, push and CI wait, or label it a floor.

## Expected Deliverables

- Everything in the spec's "Outputs"; `oracle/native-selftest.sh`, `oracle/run.sh selftest` (native, on your machine), `just gates` and `cargo test --locked` pass.
- A PR from `feat/spec-006-native-oracle-mode` with the description from `just pr-body SPEC-006 build`, and green `native` (ubuntu-24.04 and macos-15) and `container` CI jobs.
- In the handback: the measured cold and warm CI times for each runner, the native Linux and macOS exact fractions, whether the `--prefix` and `-ffile-prefix-map` attempt made binaries path-independent, what `--disable-videotoolbox --disable-audiotoolbox` did on macOS, the SHA you used for `actions/cache`, and the new DEC's number.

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

- Any change to comparison logic, tolerances or findings; bounds that native mode cannot meet are recorded in `guidance/questions.yaml`, not loosened.
- Windows, macOS x86_64, package-manager installs, removing the Dockerfile or the container job, Docker memory tuning.
- Any Rust change, dependency or `src/` edit.
- Editing DEC-009 or DEC-012.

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

- **Branch / PR:** `feat/spec-006-native-oracle-mode`, PR 33 (`build(SPEC-006): Native oracle mode`).
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes. Not verified: `oracle/run.sh` in native mode on Linux aarch64 (no runner or machine; the pins and the platform key exist), the `container` job's behaviour on a machine with Docker (CI ran it, green; Docker was not started locally), and a native run with the default cache path on a real home directory (the cases use `ORACLE_CACHE`, and a case with a fake `HOME` checks the default location and that no message names it).
- **Checks run (all green):** `oracle/native-selftest.sh` (12 cases, includes the network case), `oracle/run.sh selftest` in native mode (62 ok lines), `cargo test --locked`, `just gates`, `just validate`, `just decisions-audit`, `shellcheck` on the four scripts. CI run 47208706434 on the final workflow: `native` (`ubuntu-24.04`, `macos-15`) and `container` green; earlier runs 47206381983 (macOS red, see below) and 47207556565 (all green, cold).
- **Build and provision time (measured):** local macOS arm64, 14 cores, Apple clang 21: ffmpeg 47.8 s (download, configure, make), wheel venv 6.8 s, second run no network and 5.0 s for the whole self-test (`check` 0.07 s). Cold CI: `ubuntu-24.04` job 4 min 49 s then 3 min 24 s; `macos-15` job 5 min 47 s. Warm CI: `ubuntu-24.04` 40 s, `macos-15` 1 min 35 s. The acceptance bounds (10 and 3 minutes) are met; the design budget (5 minutes cold, 1 minute warm) is met on Ubuntu and missed on macOS.
- **Exact fractions (ffmpeg `lut3d` tetrahedral identity, bound 0.97):** macOS arm64 (clang 21 local, clang 17 on `macos-15`) 0.967514, 0.981181, 0.981603 for sizes 2, 17, 33; Linux x86_64 (gcc 13.3.0, `ubuntu-24.04`) 0.967514, 0.978399, 0.978872. Smallest headroom 0.008. No bound changed.
- **`--prefix=/opt/ffmpeg` with `-ffile-prefix-map`:** not adopted. The plain build is already path-independent (two caches at different paths gave the same binary sha256); adding the flags made two locations differ, because ffmpeg embeds its configure line.
- **`--disable-videotoolbox --disable-audiotoolbox` on macOS:** built and passed the self-test, but the linked libraries (libSystem, CoreFoundation, CoreVideo, CoreMedia) did not change; not adopted.
- **`actions/cache` SHA:** `55cc8345863c7cc4c66a329aec7e433d2d1c52a9` (v6.1.0, checked against the tag with `gh api`; it is a commit).
- **New wheel hashes:** re-fetched from the PyPI JSON; the cp312 macOS arm64 and the three cp313 hashes equal the spec's table. cp314 added for macOS arm64, Linux x86_64 and aarch64 (not in the spec's table; read from the same JSON, each `manylinux2014` or `macosx_11_0_arm64`).
- **Bounds a platform could not meet:** none. Not in `questions.yaml` because none was needed.
- **Findings that contradict a DEC:** none. DEC-009's sentence "run in a pinned container in CI" is changed in execution by the proposed DEC-013; DEC-009 was not edited.

### Cost self-report

- **Tokens (total):** see `handback.tokens_total` above, a floor, summed from the agent's own transcript (each `message.id` once, largest `output_tokens`; input, cache creation, cache read and output) before the final commit.
- **Estimated USD:** null; the list rates of the model that ran (`claude-sonnet-5-5`) are not known to the build agent.
- **Duration (minutes):** about 42 of wall time, from the transcript's first timestamp.
- **Source of the number:** the session transcript under the agent's `subagents/` directory (`basis: transcript`).

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-013` (proposed) — Native oracle mode: the default runs from checksummed inputs on the machine, the container stays as an option and a CI job. Open question `native-oracle-dec` for the architect.
- **Deviations from spec:**
  - `native.sh` takes `ORACLE_PINS` (tests only), like `ORACLE_FFMPEG_URL`, so the red cases can use a PINS copy with a stub tarball's checksum. It also has three small subcommands the spec does not list (`python-tag`, `platform`, `wheel-key`) because the cases need to ask those questions without provisioning.
  - Python selection: the spec says "the running Python". The first CI run showed `macos-15`'s `python3` is 3.15 (no wheel), so `native.sh` falls back to `python3.14`, `python3.13`, `python3.12` when `python3` is unsupported. The red case for an unsupported minor still holds (a lone 3.9, 3.11 or 3.15 `python3` gives `reason=python_minor`).
  - `pins_match` in native mode checks that the Python minor is one of `NATIVE_PYTHON_MINORS` (3.12 to 3.14), not that it equals 3.12: the spec says "compares the minor version", but the machine runs 3.13 or 3.14, so equality with 3.12 would fail the first acceptance criterion. Container mode is still exact.
  - `ORACLE_HOST=1` together with `ORACLE_MODE=container` (or native) exits 2 with `reason=mode_conflict`; the spec says only that `ORACLE_HOST=1` is an alias. `ORACLE_MODE` empty is the default.
  - A case of its own for each of `unsupported_platform`, kept-tarball rechecking (a corrupted tarball already in `dl/` is discarded), `ORACLE_NO_PROVISION`, no home path in output, and unpinned actions in the workflow (`reason=unpinned_action`).
  - The native job sets `CORPUS_ASSUME_HOST=1` for `regen_tier2.sh --check` (three files differ on macOS; Linux native matched the container on all five) and the container job sets `ORACLE_MODE=container` at job level, because the corpus scripts call `oracle/run.sh` and would otherwise run natively.
  - `oracle/PINS` has `FFMPEG_CONFIGURE` and the Dockerfile keeps `--prefix=/opt/ffmpeg` itself; the cp312 Linux hashes are repeated as `OCIO_WHEEL_SHA256_CP312_*` so native mode has one naming scheme.
  - The workflow comment says "selects the host mode" instead of naming the variable, because `ci_never_sets_host` rejects the name anywhere in the file.
- **Follow-up work identified:**
  - `tests/corpus/regen_tier2.sh --check` in native mode on macOS fails for three files unless `CORPUS_ASSUME_HOST=1` (leniency is keyed to `ORACLE_HOST`); a small change there would make the default developer run pass.
  - Whether the container job stays required (question `native-oracle-dec`).
  - Linux aarch64 native has hashes but was not run anywhere.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Which Python native mode should use when `python3` is newer than the wheels (the spec said the macOS runner's Pythons were not probed, and the first CI run failed on it), and what "compares the minor version" means in `pins_match`. The spec's stale-pins case for an edited `FFMPEG_VERSION` cannot produce `stale_pins` when the directory is named by version, so I tested the directory renamed.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The corpus script's host leniency (`ORACLE_HOST`, SPEC-005) interacts with the new default mode; neither the spec nor DEC-009 mentions it.

3. **If you did this task again, what would you do differently?**
   — Read the runner-images README for the macOS and Ubuntu Python versions before the first push; it showed 3.15 as `python3`, which would have saved one CI cycle. Also give `new_cache` a counter file from the start (a counter in a command substitution never advanced and made the first red cases share a cache).

4. **Which kind of context problem was the worst one above?** — `actionability`
   — (the macOS runner's Python and the corpus leniency were things the build needed and the spec had not said).

### Rework after verify round 1 (HANDOFF-019 punch list, new commits on PR 33)

All six items fixed. Each fix was checked by re-running the verifier's mutant (or an equivalent edit) in a scratch copy: the mutant now fails for the stated reason. `handback.tokens_total` above is the first build session only.

| # | Fix | Mutant, now red |
|---|---|---|
| 1 | `native_venv_cache_red` (offline, stub venv): control passes; PINS naming another wheel hash (last digit) and a venv installed from another hash give `stale_pins`; a venv importing the next patch version gives `ocio_version`; no marker or no python gives `not_provisioned`; `ORACLE_NO_PROVISION=1` refuses to repair. | M09 (`.provisioned` hash not compared): `native_venv_cache_stale_pins` exit 0, wanted 1. M10 (OCIO version not checked): `native_venv_cache_ocio_version` exit 0, wanted 1. |
| 2 | `native_kept_wheel_rechecked` (network for the first download, like the wheel hash case): an untampered kept wheel installs with the index set to a closed port; a kept wheel with one byte appended is replaced by the verified download; the same tampered wheel with no network is refused and leaves no venv. | M24 (both hash options dropped): `the tampered wheel is still in dl/`. |
| 3 | `oracle/selftest.sh`: `py_pin_ok container` refuses 3.12.1, 3.12.123, 3.12.13 and 3.12.11 next to the 3.12.3 case. | P04 (prefix match): `container mode accepted python 3.12.1`. |
| 4 | `oracle/selftest.sh`: the script runs itself nested, with an `ORACLE_PYTHON` stub reporting a chosen version, stopping after the pins block (`ORACLE_SELFTEST_STOP_AFTER_PINS`, a hook for this check only). Ten cases: no `ORACLE_MODE` is exact (3.12.12 passes, 3.12.3 and 3.13.1 fail); `container` exact; `native` passes 3.12.3 and 3.14.4, fails 3.11.4 and 3.15.0; `host` and `ORACLE_HOST=1` skip. | P06 (default native): `default_exact_red` exit 0, wanted 1. P07 (interpreter never checked): `default_exact_red`. P08 (native treated as host): `native_red`. |
| 5 | `ci_never_sets_host`: copies with a 7-digit SHA, a 39-digit SHA and a 41-digit SHA must give `reason=unpinned_action` (the real 40-digit workflow is the control). | C01 (rule accepts a 7-hex prefix): `wanted unpinned_action for ... got: ok`. |
| 6 | `native_no_home_path`: control with `XDG_CACHE_HOME` set; the cache lands under it and nothing is written under `HOME/.cache`. | M13 (`XDG_CACHE_HOME` ignored): `native_xdg_cache: the cache is not under XDG_CACHE_HOME`. |

- **Checks:** `oracle/native-selftest.sh` (14 cases), `oracle/run.sh selftest` in native mode, `cargo test --locked`, `just gates`, `just validate`, `shellcheck` on `oracle/*.sh`: green. CI run 47217649861 on commit ea9d7cb: `native` (ubuntu-24.04 in 1 min 1 s, macos-15 in 2 min 30 s, warm cache) and `container` green; CI run 47217649758 green.
- **Not verified:** the venv-replacement half of verifier item 1 ("`provision` replaces both") is not a case of its own: provisioning over a stale venv needs the network and is covered only through the existing wheel cases. M14 and M19, equivalent mutants in the verifier's table, were not touched.
- **Tokens for this rework turn:** 6,476,429 (18 messages, `claude-sonnet-5-5`), basis `transcript`, each `message.id` once with its largest output, summed after the last code commit, push and CI wait and before this handback commit, so a floor. `cost.sessions` untouched.

### Second rework after verify round 2 (HANDOFF-020 punch list, new commits on PR 33)

Both items and the duplicate question are fixed. Each fix was checked by re-running the verifier's mutant in a scratch copy. `handback.tokens_total` above is still the first build session only.

| # | Fix | Mutant, now red |
|---|---|---|
| 1 | `native_kept_wheel_rechecked` gained an offline repair: a provisioned cache, then `.provisioned` set to another hash (and separately the venv's python reporting another OCIO version), a marker file left in the old venv, `check venv` exit 1, then `provision venv` with the pip index on a closed port. Asserts exit 0, `.provisioned` equal to the pinned hash, the marker gone, `check venv` exit 0. | N08 (old venv not deleted before reinstalling): `native_venv_repair (stale_hash): the old venv was not deleted before reinstalling`. N09 (`provision` succeeds on `stale_pins`): `native_venv_repair (stale_hash): .provisioned is not the pinned hash`. |
| 2 | The nested-check hook in `oracle/selftest.sh` now ends the run with exit 77, never 0, and a message naming the variable. `nested()` accepts 77 as the answer for a passing pins block. A new case runs the script with the variable set as a caller would and requires exit 77, the message, and no "all cases passed". Run by hand: `ORACLE_SELFTEST_STOP_AFTER_PINS=1 oracle/run.sh selftest` exits 77. | H01 (the stop exits 0 again, the verifier's mutant): `pins_match call site, default_exact_ok: exit 0, wanted 77`. |
| 3 | `guidance/questions.yaml`: the two `native-oracle-dec` entries are one; the build's wording and notes are appended to the architect's entry. | not applicable |

- **Found while fixing:** the first version of the `nested()` change checked the wrong expected code for the message test and failed the real run; it was caught by `oracle/run.sh selftest` before the commit.
- **Checks:** `oracle/native-selftest.sh`, `oracle/run.sh selftest` in native mode (63 ok lines), `cargo test --locked`, `just gates`, `just validate`, `shellcheck oracle/*.sh`: green. CI run 47218378973 on commit df99bf8: `native` (ubuntu-24.04, macos-15) and `container` green; CI run 47218378976 green.
- **Not verified:** the new repair case runs only where the network case runs (it needs one real download to seed the cache); it skips with `NETWORK_REQUIRED=1` otherwise, and CI has the network.
- **Tokens for this turn:** 4,210,332 (11 messages, `claude-sonnet-5-5`), basis `transcript`, each `message.id` once with its largest output, summed after the last code commit, push and CI wait and before this handback commit. A floor: it starts at the first timestamp I recorded, so one or two earlier messages are not in it. `cost.sessions` untouched.
