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
  id: HANDOFF-113
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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

# HANDOFF-113: compare sees every table node

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `PATCH-006` to `claude-sonnet-5-6` (acting as
implementer) for the **patch pass**: design and build fused, test first. Verify is a
separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/build.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec for this pass):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-006-compare-sees-every-table-node.md`. Read it whole. Problem, Fix, Failing Tests, the mutant table and Out of Scope are there, and it ends with the prototype diffs for `src/compare.rs` and `tests/compare.rs`.
- **The diffs are a tested prototype, not a finished change.** Apply them, read every line, and say in the handback if you changed any. The rustdoc and the other documents are yours to write.
- **Code and text:**
  - `src/compare.rs`: `compare`, its rustdoc (rules, "Why 68 samples", "Cost");
  - `tests/compare.rs`;
  - `docs/api-contract.md`, the `compare` section;
  - `README.md`, the Compare and "Domain mapping" bullets; `src/lib.rs`, "Domain mapping";
  - `src/model.rs` (`axis`, `Domain`) and `src/eval.rs`, read only;
  - `fuzz/fuzz_targets/compose.rs` (C1 to C5), read only.
- **Background, read only:** SPEC-038 in `projects/PROJ-002-fast-and-flexible/specs/done/`, PATCH-005 in `patches/done/`.

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh: run word-list loops under `sh`. wasm32 tests by hand need `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime`. The fuzz toolchain is `nightly-2026-07-11` (DEC-014). Log long commands under `/private/tmp/claude-501/s/948065006017/scratchpad/patch006-build/`. Do not pipe a command you need the exit code of into `tail`. Never run or source `ci/gates-selftest.sh` whole. Never use `git stash`.

**Keep the waiting short.** Run checks that do not depend on each other at the same time, at most four heavy ones at once, each with its own `CARGO_TARGET_DIR`. Skip no check to save time. Do not time anything while other jobs run.

### Decisions and constraints

- `DEC-006` (evaluation rules and output bits: nothing in it may change).
- `test-before-implementation`, `public-friendly-content` (write "downstream user"; name no other product).

## Expected Deliverables

1. **Test first.** Apply the test diff alone and show the five named tests red on today's `src/compare.rs`. Record each test's first failing assertion.
2. **The fix,** items 1 to 5 of the patch's Fix section, with the limits stated in the rustdoc and in `docs/api-contract.md`: where the maximum is the true one, where it is still sampled, and that `canonical_bytes` is the identity check.
3. **Every figure in the new text measured or taken from the patch.** Re-measure the corrected 17-against-33 figures on the new code. They were measured on 0.2.0, and with the nodes included the maximum no longer depends on the sample count in the same way, so say what is true of the new code. The same goes for the reason given for the default of 68. Re-measure or remove the "33-point corpus table with its own 17-point resample" sentence.
4. **Mutants:** run all 15 in the patch's table, in scratch copies under the scratch directory above, never in the working tree. Record which tests catch each, and any row that differs from the table.
5. **Checks:**
   - `just gates`;
   - `cargo test --all-features` in debug and release, and `tests/compare.rs` on wasm32, recording the `COMPARE` lines (`nodes`, `signed_zero`, `symmetric`, `oracle`, digest);
   - the `compose` fuzz target for 60 s;
   - `just validate`.
6. **Wrap up:**
   - Fill PATCH-006's `## Patch Completion`.
   - Run `just advance-cycle PATCH-006 verify`.
   - Fill this handoff's handback, listing every existing test or helper you edited and why (signal `disclose-test-edits`).
   - Commit on branch `patch/patch-006`, which already exists and is checked out; do not create another. Push it. Do **not** open the PR.

## Out of Scope

- Everything in the patch's Out of Scope section, in particular new options, fields or figures, and the released 0.2.0 section of the CHANGELOG.
- New gates, recipes, flags, errors or public API. If the fix seems to need one, stop: add a question to `guidance/questions.yaml` and hand back `blocked`.
- `AGENTS.md`, the CHANGELOG, signal updates and `just archive-patch`: those are ship.
- Dispatching any workflow, publishing, tagging.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch and report; ship opens the PR.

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
