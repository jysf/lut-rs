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
  status: pending                  # pending | accepted | completed | rejected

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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — <one word>
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
