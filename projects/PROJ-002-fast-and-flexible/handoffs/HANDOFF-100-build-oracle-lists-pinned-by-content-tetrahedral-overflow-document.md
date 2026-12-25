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
  id: HANDOFF-100
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-4-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-24
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-004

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

# HANDOFF-100: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-004` to `claude-sonnet-5-5` (acting as
implementer) for the **patch pass**: design and build fused, test first. Verify is a
separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/build.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec for this pass):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-004-oracle-lists-pinned-by-content-tetrahedral-overflow-document.md`. Problem, Decision, Fix, Failing Tests and Out of Scope are all there; follow it.
- **Code:**
  - `oracle/resample.sh`, `oracle/compose.sh`, `oracle/hald.sh`: the drivers' count checks and `run_selftest` with its `case_run` helper; `oracle/run.sh` (`run_local`); `oracle/native.sh` (`sha256_of`), read only; `oracle/FINDINGS.md`;
  - `src/hald.rs` (`lut_from_hald`), `src/error.rs` (`TableError`), read only;
  - `tests/compose.rs` (T2), `fuzz/fuzz_targets/compose.rs`, `fuzz/fuzz_targets/eval.rs`;
  - the `eval` implementations under `src/` and their rustdoc; `docs/api-contract.md`;
  - `.github/workflows/ci.yml`; `.github/workflows/oracle.yml` (the uninstall step to copy), read only.
- **Background, read only:** SPEC-031, SPEC-032 and SPEC-033 in `projects/PROJ-002-fast-and-flexible/specs/done/`; the five signals the patch names, in `guidance/signals.yaml`.

### Toolchain

Run **every** cargo, `just` and `sh oracle/...` command with `export PATH=$HOME/.cargo/bin:$PATH`. Oracle runs on this Mac are native mode (`ORACLE_MODE` unset); the first run may provision tools into a cache, so run long commands in the background and log them to the scratch directory. Do not pipe a command you need the exit code of into `tail`.

### Decisions and constraints

- `DEC-006` (output bits and evaluation rules: nothing here may change them), `DEC-009` (the oracle).
- `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

1. **Tests first.** Write the seven oracle self-test cases, the two eval tests and the compose-256 test. Record each one's result before the fix as the patch's Failing Tests section says. Do mutants in scratch copies under `/private/tmp/claude-501/s/948065006017/scratchpad/patch004/`, never in the working tree. Then run every margin mutant in the patch's table and record which case catches each.
2. **The fix,** items 1 to 6 of the patch's Fix section, in any order. Compute the `oracle/LIST_PINS` hashes from the current lists.
3. **Checks:**
   - `just gates`;
   - `cargo test --all-features`;
   - each oracle's `--selftest`, natively, with its pass count, logged;
   - the three full native oracle runs, logged, with the summary lines unchanged;
   - `actionlint`;
   - `just validate`.
4. **Wrap up:**
   - Fill PATCH-004's `## Patch Completion`.
   - Run `just advance-cycle PATCH-004 verify`.
   - Fill this handoff's handback, listing every existing test or self-test case you edited and why (signal `disclose-test-edits`), and every finiteness claim you narrowed (from a grep).
   - Commit on branch `patch/patch-004`, which already exists and is checked out; do not create another. Push it. Do **not** open the PR.

## Out of Scope

- Everything in the patch's Out of Scope section, in particular the new OCIO pairs and any evaluation change.
- New gates, recipes, flags or environment variables. If a fix seems to need one, stop: add a question to `guidance/questions.yaml` and hand back `blocked`.
- `AGENTS.md`, the CHANGELOG, signal updates and `just archive-patch`: those are ship.
- Repository settings, including required checks.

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
