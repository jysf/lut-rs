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
  id: HANDOFF-084
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-18
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-030

project:
  id: PROJ-002
  stage: STAGE-005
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4451329            # REAL combined count — what cost-audit reads
  estimated_usd: 1.01               # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 29
  branch: feat/spec-030-cold-read-cut
  pr: null
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "Build done; tokens_total re-summed by the orchestrator from the subagent transcript (dedupe by message id). Edited docs/decisions/DEC-004-subagent-execution-mode.md, the delegation DEC, because decisions/DEC-004 is the public data model. After the handback the orchestrator changed just agents-section to write its sections to a file (rtk cut its printed output) and added two self-test cases: 78 of 78 pass."
  synced_at: 2026-12-19
---

# HANDOFF-084: Cold-read context cut for build and verify sessions (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-030` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- move `AGENTS.md` §15's build and verify rules into `guidance/cycles/build.md` and `verify.md`;
- add `just agents-section`;
- add an `agents` gate with six self-test cases.

Branch: `feat/spec-030-cold-read-cut`, cut from `origin/main` and already checked out.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-030-cold-read-context-cut-for-build-and-verify-sessions.md`.
  Read "What the design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer"
  twice.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-005-carry-over-and-groundwork.md`.
- **Code to copy the shape of:**
  - `ci/gates.sh`: `GATES`, the `case` dispatch, `gate_docs` and `gate_deny`.
  - `ci/gates-selftest.sh`: `run_case`, `run_control` and the SPEC-029 cases.
  - `app.just`, for recipe style.
- **AGENTS.md sections this build touches:** §15 (its build and verify subsections move) and §17.
  Read them with `awk '/^## 15\./,/^## 16\./' AGENTS.md` and `awk '/^## 17\./,0' AGENTS.md`.
  You also need §11, §12 and §13 (coding, testing, git); read those the same way. You do not need
  the rest of `AGENTS.md`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc 1.99.1 otherwise comes first and gives false failures (`guidance/toolchain-brief.md`,
last section).

### Decisions and constraints

- `DEC-004` (delegation; rule 5 gets a dated amendment), `DEC-012` (every gate is a case with red
  self-test cases).
- `test-before-implementation`, `public-friendly-content` (`guidance/constraints.yaml`).

## Expected Deliverables

- **Tests first:** the six self-test cases, with the red evidence the spec's Failing Tests asks
  for in the commit message.
- **New files:** `ci/agents-section.sh`, the `agents-section` recipe in `app.just`, and the
  `agents` gate in `ci/gates.sh`.
- **The move:** `guidance/cycles/build.md` and `guidance/cycles/verify.md`, with §15's two bodies
  moved **verbatim**. §15 keeps the two pointers, and §17 gains its line.
- **Text updates:** `CLAUDE.md`, `FIRST_SESSION_PROMPTS.md` (Prompts 3, 3h, 4), and DEC-004's
  dated amendment. Run `just decisions-index` if DEC-004's summary changes.
- **Checks:**
  - `just gates`;
  - `just gates-selftest`, all 76 cases, logged to a file;
  - `just validate` and `just decisions-index --check`;
  - the three `just agents-section` runs from the spec;
  - `diff` evidence that both moved bodies are verbatim.
- **Push:** commits on `feat/spec-030-cold-read-cut`, pushed.

## Out of Scope

- Any edit to `projects/_templates/`, `justfile`, `scripts/` or `.github/workflows/`.
- Rewording a moved rule. Moving design or ship rules. Shortening any other section.
- The token measurement. The coordinator runs the probe after the build.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch. Do not open the PR: the coordinator opens it.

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

- **Branch / PR:** `feat/spec-030-cold-read-cut`, pushed; no PR opened (the coordinator opens it).
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes, except the measured token cut, which the coordinator runs
  after the build.
- **Commits:**
  - `1a431fe` test(SPEC-030): agents gate, agents-section script and six self-test cases
  - `b6a31a3` feat(SPEC-030): move §15 build and verify rules into guidance/cycles/
  - the handback commit that carries this section.
- **Red evidence:**
  - Before the gate existed: all six cases failed. The five violation cases reported "control did not
    pass on the unmodified copy" and `agents-control` reported "gate 'agents' did not pass". The log
    was the gate's usage line, because `agents` is an unknown gate (exit 2).
  - Gate added, before the move: all six still failed. Every control stopped at
    `agents: missing guidance/cycles/build.md`, so no violation was applied.
  - After the move: all six pass.
- **Nearest-wrong runs** (a wrong gate in a scratch copy; each caught by its case, then discarded):
  - build file only: `agents-missing-cycle-file` FAIL (gate passed on the violation); `agents-unknown-section` also FAIL
  - line regex accepting no numbers: `agents-no-sections-line` FAIL
  - only the first section number checked: `agents-unknown-section` FAIL
  - pointer path only, no line count: `agents-rules-regrown` FAIL
  - cycle file alone counted for the budget: `agents-over-budget` FAIL
  - in each run the other cases passed.
- **Verbatim `diff`:** the body of "During **build**" and of "During **verify**" at `origin/main`
  (heading to next `###`, outer blank lines trimmed) against the rules section of each cycle file:
  both identical, no output from `diff`. No moved line refers to "this section".
- **Fixed read (the gate's pass line):** `agents: build cold read 34555 bytes in 4 files; verify cold
  read 31687 bytes in 4 files` (budget 38000).
- **Checks:** `just gates` passed (12 gates including `agents`). `just gates-selftest` with
  `REQUIRE_ALL=1`: 76 passed, 0 failed, 0 skipped (log
  `/private/tmp/claude-501/s/948065006017/scratchpad/build030/selftest.log`). `just validate` and
  `just decisions-index --check` pass. `just agents-section` with no arguments exits 2; `6 99`
  prints §6 then exits 1 naming section 99; `15` prints §15 with both pointers.

### Cost self-report

- **Tokens (total):** null: left for the orchestrator to re-sum from the transcript.
- **Estimated USD:** null
- **Duration (minutes):** about 50, most of it the self-test run
- **Source of the number:** none available to the builder

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - *Orchestrator, after the handback (2026-12-19):* the token probe showed rtk on the user's
    machine cut `just agents-section` output to its first lines. The recipe now runs
    `ci/agents-section.sh --write`, which writes `target/agents-section-N-N.md` and prints its
    path, and both cycle files say to read that file with the file tool. The `agents` gate checks
    the recipe writes and the file equals the bytes it measures; `agents-recipe-prints` and
    `agents-write-differs` show each red. 78 of 78 self-test cases pass; build read 34,710 bytes,
    verify 31,837.
  - The prompt's file list names `decisions/DEC-004-*.md`, but that file is the public data model.
    The delegation decision with rule 5 is `docs/decisions/DEC-004-subagent-execution-mode.md`, so
    the dated amendment went there. `decisions/INDEX.md` needed no change.
  - Two commits for the build, with the handback in a third, so the red state is on record.
- **Follow-up work identified:** the signal `template-per-cycle-read-files` at ship, as the spec says.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Which DEC-004: two files carry that id, and only the one under `docs/decisions/` is about delegation.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Nothing material; the scratch harness for the six cases saved a full self-test run.

4. **Which kind of context problem was the worst one above?**
   — fidelity
