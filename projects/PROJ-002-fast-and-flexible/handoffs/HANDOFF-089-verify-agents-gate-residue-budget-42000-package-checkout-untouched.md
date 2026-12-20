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
  id: HANDOFF-089
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-089: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-003` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. A Sonnet 5.5 builder did the patch pass
(HANDOFF-088). You did neither the design nor the build. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It tells you to run
   `just agents-section 6 9 11 12 13 16` and read the file that command writes, with your file
   tool, not `cat`.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch:** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-003-agents-gate-residue-budget-42000-package-checkout-untouched.md`. Its Problem, Decision, Fix, Failing Tests and Verification sections are the contract.
- **Build:** HANDOFF-088 and its handback, including "Deviations". Treat its claims as claims, not evidence. Two deviations to judge:
  - the decoy fixture is an *indented* line;
  - the name check runs after the section and pointer checks.
- **The change:** `git diff a2beae1..403231b`. The design is `a2beae1`. `6ccca68` is cost only.
- **Code:**
  - `ci/gates.sh`: the `agents` header comment, `AGENTS_READ_BUDGET`, `agents_cycle`, `gate_agents`;
  - `ci/gates-selftest.sh`: the `agents-*` cases and `run_package_checkout_untouched`;
  - `ci/agents-section.sh`;
  - `guidance/cycles/build.md` and `guidance/cycles/verify.md`, as the gate's input.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.

### Decisions and constraints

- `DEC-012`; `test-before-implementation`, `public-friendly-content`. The budget of 42,000 bytes is the user's decision (2026-12-20). Do not re-open it.

## Expected Deliverables — the verify contract

1. **Each gap closed.** For each of the five `agents` gaps and the `package` checkout case in the patch's Problem section, show from the tree that it is closed. Do not rely on the handback.
2. **Adversarial.** Rebuild at least four wrong behaviours in a copy and show the named case catches each one. Include the `-ge` budget and a `package` gate that edits the checkout. Judge the two deviations: is the indented decoy the right fixture, and does the check order leave a hole?
3. **Find another way through.** Look for a cycle file the session would misread that still passes the gate. Examples:
   - a sections line inside a fenced block other than the one the header names;
   - a rules body padded with 20 blank-looking or irrelevant lines.

   Say whether each way through is worth fixing now or is residue.
4. **No regressions.**
   - `just gates` passes.
   - `REQUIRE_ALL=1 just gates-selftest` passes 85 of 85, logged to your scratch directory. Run it once; do not edit the tree while it runs.
   - `just validate` passes.
   - The pass line is unchanged.
   - Run `actionlint` if the workflows changed.
5. **Text against code.**
   - The gate's header comment and messages match the code.
   - No live `38000` or `38,000` remains in code or in current docs. Records in `specs/done/`, `handoffs/`, `CHANGELOG.md`, `guidance/signals.yaml`, the closed STAGE-005 file and the SPEC-030 build prompt are history and stay.
6. **Your own cold read:** what you read, and whether it was enough.
7. **Verdict:** exactly one of:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST (numbered, each with its input, and whether it is in code, tests or text);
   - ❌ REJECTED.

   Weaknesses that need no change before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- The 42,000 budget decision. `AGENTS.md` and the moved rules.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict. Commit only this handoff; do not push or open a PR.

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
