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
  id: HANDOFF-021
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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8024224            # a floor (see notes)
  estimated_usd: null              # rates of the model that ran are not known to the verifier
  duration_minutes: 11
  branch: verify/spec-006-r3
  pr: 33
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the complete verify round 3 subagent transcript (57 messages, each message.id counted once at its largest output), replacing the 7,089,240 floor. Reviewed PR 33 at f1b671d; verdict approved. estimated_usd null: rates not applied."
  synced_at: 2026-12-03
---

# HANDOFF-021: Native oracle mode (verify, round 3)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-006` to `claude-opus-5-5` (acting as `verifier`) for **verify round 3** of PR 33 at head f1b671d (second rework 3c26fca plus a docs commit; not yet merged), on branch `verify/spec-006-r3`.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Check beyond the acceptance criteria

- Round 2 verdict and mutant table: `HANDOFF-020` `## Handback`; round 1: `HANDOFF-019`. Rework reports: the first and second rework sections in `HANDOFF-016` `## Handback`.
- **Round 2 punch items:** (1) `provision` repairing a failing venv: re-run N08 (old venv not deleted) and N09 (success returned on a stale venv), plus new variants (repair of the OCIO-version fault only; `.provisioned` written before the install succeeds; a marker file surviving; the case passing with the wrong `check` exit); the builder says the case needs one real download to seed its cache and skips with `NETWORK_REQUIRED=1` offline: confirm CI did not skip it and that a skip is loud, not green. (2) The stop hook now exits 77: re-run the round-2 mutant (stop exits 0), and try: nested() accepting any non-zero, the hook honoured in container mode, a caller-set value in each mode, 77 produced by something else (a real failure that exits 77) and mistaken for pins-passed.
- **Duplicate question:** exactly one `native-oracle-dec` in `guidance/questions.yaml`, nothing lost from either entry (compare with `git show main:guidance/questions.yaml` and PR 33's earlier head).
- Re-run natively here (scratch `ORACLE_CACHE`, no Docker): `oracle/native-selftest.sh`, `oracle/run.sh selftest`, `cargo test --locked`, `just gates`, `just validate`, shellcheck. Confirm PR 33's CI at f1b671d is green (native on both OSes, container; native logs show no SKIP of the repair case).
- Scope: the second rework touched only oracle self-tests, `questions.yaml` and the handback; nothing under `src/`, no dependency, no DEC edit, no home path or username (tree and CI log).
- The builder's rework costs (6,476,429 and 4,210,332, floors) are in the HANDOFF-016 handback; do not re-sum them.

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

- **Branch / PR:** PR 33 at head f1b671d, reviewed on local branch `verify/spec-006-r3` (not pushed).
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes. Both round-2 punch items are closed: every round-2 survivor now goes red for its stated reason, and no new mutant of the reworked code survives except equivalent ones.
- **For `verify`:** ✅ APPROVED at f1b671d.

#### Checks run here (macOS 26 arm64, Apple clang 21, Python 3.14.4; no Docker)

- `sh oracle/native-selftest.sh`: 14 of 14 `ok`, network cases included, 54 s.
- `oracle/run.sh selftest`, native, fresh scratch `ORACLE_CACHE`: cold 78 s (provision and 63 `ok` lines), warm 7.7 s (63 `ok` lines).
- Offline (HTTPS proxy on a closed port), `native-selftest.sh native_kept_wheel_rechecked` prints `SKIP ... no network`, `NETWORK_REQUIRED=1` and `native selftest: a case needing the network was skipped`, and exits 3. The repair case cannot pass silently without network.
- `cargo test --locked` green (45 tests), `just gates` exit 0, `just validate` green, `shellcheck oracle/*.sh` clean, `just decisions-audit --changed` advisory only.
- CI at f1b671d is green. Oracle run 47239420475 (`native` on `ubuntu-24.04` and `macos-15`, and `container`) and CI gates run 47239420537 both passed. Both native jobs' raw logs (`gh api .../jobs/<id>/logs`) show 14 of 14 native cases `ok` and `native selftest: all cases passed`, with no SKIP and no `NETWORK_REQUIRED` line. Both also show `pins_match call site ... ok` and `oracle selftest: all cases passed`. The native jobs hit a warm cache. Note: `gh run view --log` drops some step logs for these jobs, so use the per-job API.
- Scope: df99bf8..f1b671d touches only `oracle/native-selftest.sh`, `oracle/selftest.sh`, `guidance/questions.yaml` and the HANDOFF-016 handback. Nothing under `src/`, no Cargo or dependency change, no DEC edit (DEC-013 and `decisions/INDEX.md` are from the first build commit).
- Hygiene: the tree at f1b671d holds no home path and no local account name. The only `/Users/` hits are the corpus markers in `tests/corpus.rs`. The CI logs contain only the runners' `/Users/runner` and `/home/runner`.
- Duplicate question: `guidance/questions.yaml` at f1b671d has one `native-oracle-dec`. Compared with `main`, the architect's entry is unchanged, and the build's question, its notes and its author (`claude-sonnet-5-5`) are appended to the entry's notes. Nothing from either entry is lost.

#### Round-2 survivors re-run (scratch copies of `oracle/` and `.github/`; the worktree was never edited)

| # | Mutant | Result: first FAIL line |
|---|---|---|
| N08 | `provision` keeps the old venv (no `rm -rf "$v"`) | killed: `native_venv_repair (stale_hash): the old venv was not deleted before reinstalling` |
| N09 | `provision` returns success on a `stale_pins` venv | killed: `native_venv_repair (stale_hash): .provisioned is not the pinned hash` |
| H01 | the stop hook exits 0 again | killed: `pins_match call site, default_exact_ok: exit 0, wanted 77` |

#### New mutants

| # | Mutant | Result |
|---|---|---|
| N11 | `provision` returns success on an `ocio_version` venv (repairs only the hash fault) | killed: `native_venv_repair (wrong_ocio): the old venv was not deleted before reinstalling` |
| N13 | `provision` deletes only `bin/`, `lib/` and `.provisioned` (a marker file survives) | killed: `native_venv_repair (stale_hash): the old venv was not deleted before reinstalling` |
| N14 | `check venv` exits 2 instead of 1 on a failing venv | killed: `native_venv_repair_red (stale_hash): exit 2, wanted 1` |
| N15 | `check venv` exits 0 on a failing venv | killed: `native_venv_repair_red (stale_hash): exit 0, wanted 1` |
| N12 | `.provisioned` written right after `python -m venv`, before the install | survived, equivalent: every failed install ends in `die`, whose EXIT trap removes the whole venv. A killed install still fails `check`, because `venv_state` also imports OCIO. All 14 native cases pass with the mutant. |
| N16 | `.provisioned` written only when absent | survived, equivalent: `rm -rf "$v"` runs first, so the file is always absent at that point |
| F01 | host mode's interpreter checked like the other modes (a fault the outer native run does not reach) | killed: `pins_match call site, host_skips_ok: exit 1, wanted 77` |
| H02 | `nested()` accepts any non-zero exit for a passing case | survived alone: it changes only test code, so no real-code fault exercises it |
| H02+F01 | H02 and F01 together | **survived**: F01 alone is killed only because `nested()` requires exactly 77. The shipped check is exact, so this is not a defect. It shows that the exactness is load-bearing. |
| H05 | a real pins failure exits 77, so it looks like the hook | killed: `pins_match call site, default_exact_red: exit 77, wanted 1` |
| H06 | the hook moved above the interpreter check | killed: `default_exact_red: exit 77, wanted 1` |
| H07 | the hook exits 77 without its message | killed: `pins_match hook: no message` |
| H08 | an added early `exit 0` when the variable is exactly `2` | survived. This is contrived: it inserts a new exit path for one value, and no case can enumerate every value. Not a punch item. |

The caller-set hook was run in each mode on the unmutated scripts, through `oracle/run.sh selftest` with the scratch cache. With `ORACLE_SELFTEST_STOP_AFTER_PINS` set to `1`, `0` or `yes`, native mode and host mode (`ORACLE_HOST=1`, with the cached `FFMPEG` and `ORACLE_PYTHON`) each exit 77. Each prints one `ok` line and the "nested call-site check only" message, and none prints "all cases passed". In container mode, a stub `docker` first on `PATH` received `docker run --rm --network none lut-rs-oracle:9.0.2-2.6.0 sh selftest.sh`, with no `-e` and no mention of the variable. The container therefore runs the full self-test whatever the caller sets (Docker itself was not started). Nothing in `oracle/`, `.github/`, `app.just`, `justfile`, `ci/` or `tests/corpus/` gives exit code 77 a special meaning, and nothing else sets the variable.

### Cost self-report

- **Tokens (total):** 8,024,224 (orchestrator re-sum; the agent reported the floor 7,089,240).
- **Estimated USD:** null; the verifier does not know the rates of the model that ran.
- **Duration (minutes):** about 11 (transcript span; mostly the cold provision and the mutation runs).
- **Source of the number:** this sub-agent's session transcript (`basis: transcript`), counting each `message.id` once with its largest `output_tokens`.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none beyond those judged in HANDOFF-019.
- **Follow-up work identified (non-blocking):**
  - `nested()` accepts exit 77 for a passing case without checking the hook's message. Every red case requires exactly 1, so a real failure that exits 77 is caught (H05). Grepping the "stopped after pins_match" line in the passing cases would harden this.
  - The `regen_tier2.sh` leniency keyed to `ORACLE_HOST` (from round 1, out of scope).
  - Linux aarch64 native has pinned hashes but has never run anywhere.
  - DEC-013 is still `proposed`, and `native-oracle-dec` is still open for the architect.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. "Confirm CI did not skip it" needed the raw per-job logs, because `gh run view --log` returned the Ubuntu native job without its native-selftest step. The handoff's list of variants mapped one to one onto mutants.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `oracles-shown-red` covers both items.

3. **If you did this task again, what would you do differently?**
   — I would pair each test-harness mutant (H02) with a real-code fault from the start (F01). On its own, a harness mutant cannot fail, so the pair is what shows whether the harness's exactness matters.

4. **Which kind of context problem was the worst one above?** — `none`
