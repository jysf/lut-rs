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
  id: HANDOFF-020
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8259083            # a floor (see notes)
  estimated_usd: null              # rates of the model that ran are not known to the verifier
  duration_minutes: 15
  branch: verify/spec-006-r2
  pr: 33
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (57 messages, each message.id counted once at its largest output), replacing the 6,449,733 floor. Reviewed PR 33 at df99bf8; verdict punch list. estimated_usd null: rates not applied."
  synced_at: 2026-12-03
---

# HANDOFF-020: Native oracle mode (verify, round 2)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-006` to `claude-opus-5-5` (acting as `verifier`) for **verify round 2** of PR 33 at head df99bf8 (rework ea9d7cb plus a docs commit; not yet merged), on branch `verify/spec-006-r2`.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Check beyond the acceptance criteria

- Round 1 verdict and mutant table: `HANDOFF-019` `## Handback`. Rework report: the rework section in `HANDOFF-016` `## Handback`. Same decisions and constraints as HANDOFF-019.
- **Re-run every round-1 survivor** and confirm each now goes red for the stated reason: M09, M10 (venv `stale_pins`, `ocio_version`), M24 (kept wheel in `dl/` with hash options dropped), P04 (container pin prefix 3.12.1), P06, P07, P08 (default mode, interpreter check, native-as-host in the `selftest.sh` call site), C01 (7-hex SHA), M13 (`XDG_CACHE_HOME`). A survivor is a punch-list item.
- **New mutants against the new code:** the `ORACLE_SELFTEST_STOP_AFTER_PINS` hook (reachable outside tests? does it let a real self-test stop early and pass?), the nested-run stub `ORACLE_PYTHON` cases (does a stub that lies about the version make a case pass for the wrong reason?), the stub venv (does it test the real `check` code path or a copy?), the 39- and 41-digit SHA cases, the offline/online split of the kept-wheel case (what stops it from being skipped silently?), the XDG control (is HOME-cache untouched asserted?). For each, ask whether it can tell the right behaviour from the nearest wrong one with the same output.
- **Not covered by the builder:** the "provision replaces both" half of item 1. Judge whether that is acceptable or a punch item.
- **Scope:** rework touched only oracle scripts, self-tests, workflow and handback; nothing under `src/`, no dependency, no DEC edit, SPEC-005's margins and mutants untouched, no home path or username anywhere (tree and CI log).
- Re-run natively here (scratch `ORACLE_CACHE`, no Docker): `oracle/native-selftest.sh` (14 cases), `oracle/run.sh selftest`, `cargo test --locked`, `just gates`, `just validate`. Check PR 33's CI at df99bf8 is green, native on both OSes and container.
- The builder's rework cost (6,476,429, a floor) is in the HANDOFF-016 handback; do not re-sum it.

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

- Editing code or decisions (report; do not fix). DEC-013 stays `proposed`; `native-oracle-dec` is the architect's.
- Starting Docker; PR 33's `container` CI job is the container evidence.
- The `regen_tier2.sh` leniency keyed to `ORACLE_HOST` (reported follow-up).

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

- **Branch / PR:** PR 33 at head df99bf8, reviewed on local branch `verify/spec-006-r2` (not pushed).
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes as behaviour. Round-1 items 2 to 6 and the venv `check` half of item 1 are now shown red. Not met: the "provision replaces both" half of item 1 (two survivors below), and the new call-site hook has a hole of its own.
- **For `verify`:** ⚠ PUNCH LIST (2 items).

#### Checks run here (macOS 26 arm64, Apple clang 21, Python 3.14.4; no Docker)

- `sh oracle/native-selftest.sh`: 14 of 14 `ok`, network cases included, 55 s.
- `oracle/run.sh selftest`, native, fresh scratch `ORACLE_CACHE`: cold 106 s (provision + 63 `ok` lines, including the new `pins_match call site`), warm 11 s. The built binary's sha256 is `61eddf5b...`, the FINDINGS value.
- With no network (proxy at a closed port), `native-selftest.sh native_kept_wheel_rechecked` prints `SKIP ... no network`, `NETWORK_REQUIRED=1` and exits 3: the kept-wheel case cannot be skipped silently.
- `cargo test --locked` green (45 tests), `just gates` exit 0, `just validate` green, `shellcheck oracle/*.sh` clean, `just decisions-audit --changed` advisory only (DEC-002, DEC-009, DEC-013).
- CI at df99bf8 is green: run 47218378973 (oracle: native on `ubuntu-24.04` and `macos-15`, plus container) and run 47218378976 (CI gates). The native jobs print 14 of 14 cases `ok` and `native selftest: all cases passed` (no SKIP). The container job prints the new `pins_match call site` line.
- Scope: the rework (b55c5b3..df99bf8) touches only `oracle/native-selftest.sh`, `oracle/selftest.sh` and the HANDOFF-016 handback. Nothing under `src/`, no Cargo or dependency change, no DEC edit. Against 5e2cf04, `oracle/selftest.sh` changes only the header and the pins block, so SPEC-005's margins and mutants are untouched.
- Hygiene: no home path or local account name in the tree at df99bf8 (the only hits are the corpus markers in `tests/corpus.rs`). The CI log has only the runners' `/Users/runner` and `/home/runner` and the repository name.

#### Round-1 survivors re-run (scratch copies of `oracle/` and the workflow; the worktree was never edited)

| # | Mutant | Result: first FAIL line |
|---|---|---|
| M09 | venv `.provisioned` hash not compared | killed: `native_venv_cache_stale_pins: exit 0, wanted 1` |
| M10 | venv OCIO version not checked | killed: `native_venv_cache_ocio_version: exit 0, wanted 1` |
| M24 | `--require-hashes` and `--hash` both dropped | killed: `native_kept_wheel_rechecked: the tampered wheel is still in dl/` |
| P04 | container pin by prefix | killed: `container mode accepted python 3.12.1 (red case)` |
| P06 | default mode native | killed: `pins_match call site, default_exact_red: exit 0, wanted 1` |
| P07 | running interpreter never checked | killed: `default_exact_red: exit 0, wanted 1` |
| P08 | native treated as host | killed: `pins_match call site, native_red: exit 0, wanted 1` |
| C01 | pin rule: 7-hex prefix | killed: `ci_never_sets_host: wanted unpinned_action for ...{7}..., got: ok` |
| M13 | `XDG_CACHE_HOME` ignored | killed: `native_xdg_cache: the cache is not under XDG_CACHE_HOME` |

All nine go red for the stated reason.

#### New mutants against the new code

| # | Mutant | Result |
|---|---|---|
| N01 | the stop hook moved before the interpreter check | killed: `default_exact_red: exit 0, wanted 1` |
| N02 | nested runs keep the caller's `ORACLE_MODE` (the "default" cases would run native) | killed: `default_exact_red: exit 0, wanted 1` |
| N03 | `ORACLE_HOST=1` ignored by `selftest.sh` | killed: `host_alias_skips_ok: exit 1, wanted 0` |
| N04 | native rule accepts any minor from 3.12 up | killed: `native mode accepted python 3.15 (red case)` |
| N05 | venv `stale_pins` compares all but the last hex digit | killed: `native_venv_cache_stale_pins` (at the bound) |
| N06 | venv OCIO version compared on major.minor only | killed: `native_venv_cache_ocio_version` (next patch) |
| N07 | venv python need only exist (`-f`, not `-x`) | survived, but the outcome is the same: a non-executable python still fails `check` with exit 1 (`reason=ocio_version` instead of `not_provisioned`) |
| N08 | `provision` keeps the old venv directory (no `rm -rf` before reinstalling) | **SURVIVED** |
| N09 | `provision` returns success on a venv that is only `stale_pins` | **SURVIVED**: on a stale venv, `provision venv` exits 0 and `check venv` then reports `reason=stale_pins`; `run.sh` would use that venv |
| N10 | a failed venv left under its final name | killed: `native_kept_wheel_offline_red: a venv exists under the final name` |
| C02 | pin rule without the trailing anchor | killed by the 41-digit copy |
| C03 | pin rule accepts 39 or 40 digits | killed by the 39-digit copy |
| X01 | an XDG run also creates `HOME/.cache` | killed: `native_xdg_cache: something was written under HOME/.cache` |

Answers to the handoff's questions:

- **Stub venv:** it goes through the real `check` code. `nat ... check venv` runs `native.sh`, and the stub sits where `native.sh paths` puts the venv. M09, M10, N05 and N06 show that it tells the right rule from the nearest wrong one.
- **Nested `ORACLE_PYTHON` stub:** the stub fakes only the answer to `platform.python_version` and passes every other call to the real python, so `pins_ok` still checks the real tools. Each red case also greps for `pins_match: python <stub version>`, so a nested run that fails for another reason does not count as red. N01 to N04 are killed.
- **39- and 41-digit SHAs:** each kills its own mutant (C03, C02); the 7-digit copy kills C01.
- **Kept-wheel offline/online split:** the online half kills M24 and the offline half kills N10. Without network the script exits 3 (probe above), so the case cannot be skipped silently.
- **XDG control:** the case asserts that nothing is written under `HOME/.cache` (X01 killed).
- **Stop hook outside tests:** reachable. With `ORACLE_SELFTEST_STOP_AFTER_PINS=1` in the caller's environment, `ORACLE_CACHE=... oracle/run.sh selftest` in native mode exits **0** after one `ok` line (`pins_match`) and runs none of the comparison cases. The only sign is that the `oracle selftest: all cases passed` line is missing. The container is immune (`docker run` does not pass the variable), and CI does not set it today, but nothing checks that it stays unset.
- **"Provision replaces both" (not covered by the builder):** not acceptable as it stands. N08 and N09 survive, and the builder's reason ("needs the network") does not hold: the wheel kept in `dl/` installs offline. In a copy of a provisioned cache with `.provisioned` set to another hash, the unmutated `provision venv` repaired the venv with no network (`stale_pins; installing the hashed cp314 wheel`, then `check` ok); under N09 it stayed stale and `provision` still exited 0. The network case already holds such a cache (`c1` in `native_kept_wheel_rechecked`).

#### Punch list

1. **No case shows `provision` repairing a failing venv (N08, N09; the open half of round-1 item 1).** Add a case to `native_kept_wheel_rechecked` (which already has a provisioned cache `c1` and the network rule), or an offline case from a cache whose `dl/` holds the pinned wheel. Set `.provisioned` to another hash, run `provision venv`, and assert exit 0, `.provisioned` equal to the pinned hash, and `check venv` exit 0. Also cover a venv whose python reports another OCIO version (`ocio_version`): `provision` must replace it. N09 (return success on `stale_pins`) and N08 (no `rm -rf "$v"` before reinstalling) must both go red.
2. **`ORACLE_SELFTEST_STOP_AFTER_PINS` lets a real self-test stop early and exit 0.** Make the hook unusable outside the nested call. Either the outer run fails (`fail "... is for the nested call-site check only"`) when the variable is set and the run is not the nested one (for example, key it to a value only the parent knows, such as its `$T`), or the nested run stops with a distinct exit code that only `nested()` accepts. Show it red with a case that runs `selftest.sh` with the variable set and requires a non-zero exit.

### Cost self-report

- **Tokens (total):** 8,259,083 (orchestrator re-sum; the agent reported the floor 6,449,733).
- **Estimated USD:** null; the verifier does not know the rates of the model that ran.
- **Duration (minutes):** about 15 (mostly the cold provision and the mutation runs).
- **Source of the number:** this sub-agent's session transcript (`basis: transcript`), counting each `message.id` once with its largest `output_tokens`.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none beyond those judged in HANDOFF-019.
- **Follow-up work identified (non-blocking):**
  - `guidance/questions.yaml` now has two entries with `id: native-oracle-dec` (one from design, one added by the build), and `just validate` does not flag the duplicate. Merge them or rename one.
  - N07 (`-f` instead of `-x` for the venv python) ends in the same exit code; no action needed.
  - The `regen_tier2.sh` leniency keyed to `ORACLE_HOST` (from round 1, out of scope).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the handoff: each of its questions about the new code became one mutant. The session scratchpad already held a provisioned `cache/` from an earlier session, so the first "cold" run was in fact warm. I re-ran it in a fresh subdirectory.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `oracles-shown-red` covers both items.

3. **If you did this task again, what would you do differently?**
   — Probe the "not covered" item first, with a copy of a provisioned cache. One command showed the gap could be closed offline, which is what made it a punch item rather than a note.

4. **Which kind of context problem was the worst one above?** — `fidelity`
   — (the builder's handback says the venv repair needs the network; it does not).
