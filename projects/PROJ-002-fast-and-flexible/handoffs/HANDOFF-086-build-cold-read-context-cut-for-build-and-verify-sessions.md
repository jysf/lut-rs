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
  id: HANDOFF-086
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-19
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
  tokens_total: 5928769            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 70
  branch: feat/spec-030-cold-read-cut
  pr: null
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "Round 2 build. tokens_total is a floor taken before the final handback commit; the orchestrator re-sums it from the transcript. estimated_usd left null for the orchestrator. Self-test 79 of 79 at the end, log in the scratchpad rework030/selftest.log."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-086: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-030` to `claude-sonnet-5-5` (acting as
implementer) for the **round-2 rework build**. Verify round 1 (HANDOFF-085) returned a five-item
punch list, and the user chose to fix all five. The spec's new "Round 2" section lists each item,
its input and its fix. Fix exactly those.

## Context the Receiving Agent Needs

### Your first read (this spec's own change)

1. `guidance/cycles/build.md`: read it whole, first, and follow it.
2. Run `just agents-section 5 6 11 12 13` and read the file it writes with your file tool, not
   `cat`. (Round 2 changes that line; read the current one.)
3. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-030-cold-read-context-cut-for-build-and-verify-sessions.md`, the "Round 2" section above Non-Goals.
- **Punch list and its inputs:** HANDOFF-085's `## Handback`.
- **Round 1 build:** HANDOFF-084.
- **Branch:** `feat/spec-030-cold-read-cut`, already checked out; PR #153.
- **Files you may change:**
  - `.github/workflows/ci.yml` (the one new `agents` job only);
  - `ci/gates-selftest.sh` (`ci/gates.sh` only if a fix needs it);
  - `guidance/cycles/build.md`, `guidance/cycles/verify.md`, `guidance/toolchain-brief.md` (its header only);
  - `docs/decisions/DEC-004-subagent-execution-mode.md` (the one sentence);
  - the SPEC-030 spec (item 5's stale lines only), its timeline, and this handoff.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.

### Decisions and constraints

- `DEC-004` (in `docs/decisions/`), `DEC-012`. `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

1. **Tests first:** the three self-test changes of item 4. Show each against a rebuilt faulty
   gate (limit 7; no path check; limit 70,000) in a scratch copy: the old case passes the fault,
   the new case catches it. Record the runs.
2. Items 1, 2, 3 and 5 as the spec's Round 2 section says. Rule text is moved, never reworded.
3. **Checks:** `just gates`; `actionlint .github/workflows/ci.yml`; `REQUIRE_ALL=1 just gates-selftest`,
   79 of 79, once at the end, logged; `just validate`; `just decisions-index --check`; the gate's
   pass line with both cycle reads under 38,000 bytes.
4. **Push** the branch. Do not open or change the PR.

## Out of Scope

- The verifier's three follow-ups (decoy line, deleted rules body, stale file name): recorded at ship.
- Repository settings, including required checks.
- Rewording moved rules; design and ship rules.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch; do not open or change the PR.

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

- **Branch / PR:** `feat/spec-030-cold-read-cut`, pushed; PR #153 untouched.
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes. Round 2's five items are fixed; the checks below pass.
- **Commits:**
  - `fa1ef39` test(SPEC-030): pin three agents-gate margins, add agents-pointer-removed (79 cases)
  - `5f5c5bd` fix(SPEC-030): round 2 rework, agents CI job, section reads, stale text
  - the handback commit that carries this section.
- **Item 4, each case against a rebuilt faulty gate** (scratch copies under
  `/private/tmp/claude-501/s/948065006017/scratchpad/rework030/`, the old and new self-test run on
  only the `agents-*` cases; logs `run-<fault>-<old|new>.log`):
  - limit 7 (`"1 "[0-7]" 1"`): old `agents-rules-regrown` PASS (fault not caught); new FAIL
    "gate 'agents' passed on the violation" (caught).
  - no path check (`"1 "[0-4]" "[01]`): there was no old case; new `agents-pointer-removed` FAIL
    "gate 'agents' passed on the violation" (caught). On the good gate all cases pass.
  - budget compare against 70,000 with the message still printing 38000: old `agents-over-budget`
    PASS (fault not caught); new FAIL "passed on the violation" (caught).
  - With `AGENTS_READ_BUDGET=70000` (the message prints 70000) the old case already failed, by
    pattern mismatch, since its 40,200-byte pad reaches 76,600 bytes; the new case also fails
    ("passed on the violation"). So the spec's "a limit of 70,000 still passes" holds only for
    the comparison fault above.
  - On the unmodified tree all 10 `agents-*` cases and the control pass (79 cases in all).
- **The gate's pass line:** `agents: build cold read 36165 bytes in 4 files; verify cold read 36693
  bytes in 4 files` (budget 38000, both under).
- **Checks:** `just gates` passed (log `.../rework030/gates.log`, exit 0, includes `agents`);
  `actionlint .github/workflows/ci.yml` passes; `REQUIRE_ALL=1 just gates-selftest`:
  `gates-selftest: 79 passed, 0 failed, 0 skipped` (log
  `/private/tmp/claude-501/s/948065006017/scratchpad/rework030/selftest.log`); `just validate`
  and `just decisions-index --check` pass.
- **What changed:** item 1, the `agents` job `gate agents (build and verify cold reads)` in
  `ci.yml` (checkout pinned like the others, one step `./ci/gates.sh agents`, no toolchain, no
  `needs:`); items 2 and 3, build reads `5 6 9 11 12 13` and verify `6 9 11 12 13 16`, with the
  file names in the prose; item 5, the spec's three stale spots, DEC-004's amendment sentence and
  the brief's header.

### Cost self-report

- **Tokens (total):** 5,928,769, a floor taken before the final handback commit (basis transcript:
  each `message.id` once, largest `output_tokens`, input + cache creation + cache read + output).
- **Estimated USD:** null (left for the orchestrator)
- **Duration (minutes):** about 70, most of it the self-test run
- **Source of the number:** session transcript

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The spec's Non-Goals line on workflows was already narrowed; no edit needed.
  - Beyond item 5's three listed spots I updated the spec's case list for `agents-rules-regrown`
    and `agents-over-budget` and added `agents-pointer-removed`, so the list matches the tests.
  - `app.just`'s comment still shows `just agents-section 5 6 11 12 13` as an example; the file is
    outside this handoff's list, so I left it.
  - The spec's "70,000 still passes" claim is true only for the comparison-only fault (see above).
- **Follow-up work identified:** the verifier's three follow-ups (recorded at ship), and the
  stale example in `app.just`.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Whether the old over-budget case passed a 70,000 limit; it does not when the message prints
   the limit. Measuring both old and new in a mini self-test settled it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Build the old-versus-new mini self-test runner first; it took two tries to get the case
   filter right.

4. **Which kind of context problem was the worst one above?** — fidelity
