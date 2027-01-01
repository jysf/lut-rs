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
  id: HANDOFF-114
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-31
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-006

project:
  id: PROJ-002
  # No stage: a patch attaches to the project.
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

# HANDOFF-114: compare sees every table node

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `PATCH-006` to `claude-opus-5-6` (acting as
verifier) for the **independent verify**. You did not write this patch; the patch pass was
HANDOFF-113 (claude-sonnet-5-6), from a prototype written at design. Judge the code at the
pushed commit against the patch, not against the builder's report or the prototype's results.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-006-compare-sees-every-table-node.md`. Its `## Verification` section is your checklist.
- **The patch pass's report:** HANDOFF-113's `## Handback` and PATCH-006's `## Patch Completion`. Treat their claims as claims to check.
- **The diff:** `git diff d2805fc..HEAD` on branch `patch/patch-006` (code at `71b587d`; `d2805fc` has the code released as 0.2.0).

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh: run word-list loops under `sh`. wasm32 tests by hand need `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime`. The fuzz toolchain is `nightly-2026-07-11` (DEC-014). Put scripts, logs, mutants and scratch crates only under `/private/tmp/claude-501/s/948065006017/scratchpad/patch006-verify/`. Do not pipe a command you need the exit code of into `tail`. Never run or source `ci/gates-selftest.sh` whole. Never use `git stash`.

**Keep the waiting short.** Run checks that do not depend on each other at the same time, at most four heavy ones at once, each with its own `CARGO_TARGET_DIR`. Skip no check to save time. Take timings last, when none of your own jobs is running, and record the load average.

### Decisions and constraints

- `DEC-006` (evaluation rules and output bits: nothing in it may change).
- `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

1. **Every check in the patch's `## Verification` section,** each with its result.
2. **Mutants:** all 15, then your own. For "one point short in a 1D table", run both readings: an axis of `N - 1` points, and the last node dropped. Say whether the second needs a better test than the oracle.
3. **The guarantees,** with tests of your own: random `D1` pairs of different sizes and domains, and `D3` pairs of one size and domain, both interpolations, against dense random points, with and without an explicit box. Judge whether "up to rounding" is a fair description of any excess you find. Check the condition the builder added (evaluation must not overflow; a parsed table's never does).
4. **Order independence of `worst`,** as the patch lists it.
5. **Text against code:** rules 1 to 7 and the guarantee list in the `compare` rustdoc, `docs/api-contract.md` and the oracle; the README and `src/lib.rs` bullets; the NaN wording against `src/eval.rs`; the README link to the contract section.
6. **Figures:** reproduce the 17-against-33 maxima and p99s. Re-measure the contract's 38-sample (1.5 to 1.6 ms) and 129-sample (38 to 39 ms) timings, which were taken at a load average of about 3, and the default-options row.
7. **CI:** the PR is not open yet; you do not need CI results. Say which claims only CI can show.
8. **Wrap up:**
   - Fill this handoff's handback with `verdict:` approved, punch-list or rejected, and a `## Handback` that lists every finding with file, line, severity and a reproduction.
   - Commit the handoff (and nothing else) on `patch/patch-006` and push. Do not fix findings yourself; do not open the PR.

## Out of Scope

- Fixing anything. A finding goes in the punch list.
- The patch's Out of Scope items.
- Dispatching any workflow, publishing, tagging.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the handoff commit and return your verdict.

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
