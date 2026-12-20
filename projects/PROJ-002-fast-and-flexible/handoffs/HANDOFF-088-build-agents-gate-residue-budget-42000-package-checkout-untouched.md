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
  id: HANDOFF-088
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-003

project:
  id: PROJ-002
  stage: STAGE-XXX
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                    # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 5078060              # REAL combined count — what cost-audit reads
  estimated_usd: 1.03              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 38
  branch: patch/patch-003-gates
  pr: null
  completed_at: 2026-12-20               # YYYY-MM-DD
  notes: "tokens_total re-summed by the orchestrator from the full subagent transcript (41 message ids, largest output_tokens each; input 84, cache creation 114,965, cache read 4,938,204, output 24,807) at Sonnet 5.5 rates; the builder estimated about 330,000. Duration from the harness (2,297,202 ms). Existing self-test case edited: agents-over-budget only (pad target 38,001 to 42,001 and its message to 42000-byte budget), as the patch says."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-088: Agents gate residue, budget 42000, package checkout untouched

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-003` to `claude-sonnet-5-5` (acting as
implementer) for the **patch pass**: design and build fused, test first. Verify is a
separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/build.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole. It tells you to run `just agents-section 5 6 9 11 12 13` and read the file
   that command writes, with your file tool, not `cat`.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

This patch changes the gate that checks that read. Do not edit the read files while the
self-test runs.

### Primary

- **Patch (the spec for this pass):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-003-agents-gate-residue-budget-42000-package-checkout-untouched.md`. Problem, Decision, Fix and Failing Tests are all there; follow it.
- **Code:**
  - in `ci/gates.sh`: the `agents` gate's header comment, `AGENTS_READ_BUDGET`, `agents_cycle` and `gate_agents`; also `copy_tree` and `package_files_no_readme`, read only;
  - in `ci/gates-selftest.sh`: the `agents-*` cases, `run_case`, `run_control`, `fresh_copy` and `run_deny_dev_checkout_untouched`, which is the model for the package case;
  - `ci/agents-section.sh`, read only: the `--write` file name rule.
- **Background:** SPEC-030, archived at `projects/PROJ-002-fast-and-flexible/specs/done/SPEC-030-cold-read-context-cut-for-build-and-verify-sessions.md`. Read it only for context; do not edit it.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.

### Decisions and constraints

- `DEC-012` (the CI gates); `DEC-004` (in `docs/decisions/`), if a live budget mention is there.
- `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

1. **Tests first.** Write the six self-test cases, and move `agents-over-budget` to 42,001 bytes. Record each new case's red result as the patch's Failing Tests section says:
   - the four `agents-*` failure cases pass the current gate, then fail for the named cause once it is fixed;
   - `agents-at-budget` is red against a `-ge` gate;
   - `package-checkout-untouched` is red against a `package` gate that also rewrites the checkout.

   Do this in scratch copies under `/private/tmp/claude-501/s/948065006017/scratchpad/patch003/`, never in the working tree. Then run the four margin mutants and record which case catches each.
2. **The gate fix** in `ci/gates.sh`, as the patch's Fix section says. Then update every live mention of 38,000 or 38000. Search with `git grep -n -e 38000 -e '38,000'`. Leave `specs/done/`, `handoffs/` and `CHANGELOG.md` alone.
3. **Checks:**
   - `just gates`;
   - `REQUIRE_ALL=1 just gates-selftest`: 85 of 85, run once at the end, logged to the scratch directory;
   - `just validate`;
   - the gate's pass line, still at 36,165 and 36,693 bytes.
4. **Wrap up:**
   - Fill PATCH-003's `## Patch Completion`.
   - Run `just advance-cycle PATCH-003 verify`.
   - Fill this handoff's handback, listing every existing self-test case you edited and why (signal `disclose-test-edits`).
   - Commit on branch `patch/patch-003-gates`, which already exists and is checked out; do not create another. Push it. Do **not** open the PR.

## Out of Scope

- `AGENTS.md`, the cycle files' rules, and the toolchain brief's content (the `agents-at-budget` pad edits only a copy).
- New gates, recipes or flags. If a fix seems to need one, stop: add a question to `guidance/questions.yaml` and hand back `blocked`.
- The CHANGELOG, the signal updates and `just archive-patch`: those are ship.
- Repository settings, including required checks.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch (build; the orchestrator opens the PR).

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

- **Branch / PR:** `patch/patch-003-gates`, no PR (orchestrator opens it)
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 5,078,060, re-summed by the orchestrator from the transcript (the builder estimated about 330,000)
- **Estimated USD:** 1.03, at Sonnet 5.5 rates (orchestrator)
- **Duration (minutes):** 38, from the harness (the builder estimated 25)
- **Source of the number:** estimate from context size; no harness count

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - `agents-decoy-line` inserts an indented `  just agents-section 6` (not the unindented line the patch table gives): with the strict form the mutant that counts only the strict regex still sees two lines and survives; indented, only the any-form count sees it.
  - The stale-name mutant (present-check only) is caught by the case's pattern (it reports `names none`), as the fixture leaves the real name nowhere.
  - The name check runs after `ci/agents-section.sh --write` (reusing its output), so it follows the section-exists and pointer checks.
  - Live 38,000 mentions left: `guidance/signals.yaml` (signal records) and STAGE-005 and SPEC-030 prompt (history), for ship.
- **Follow-up work identified:**
  - none

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — none

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — none

3. **If you did this task again, what would you do differently?**
   — check each fixture against its named mutant at design

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — fidelity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
