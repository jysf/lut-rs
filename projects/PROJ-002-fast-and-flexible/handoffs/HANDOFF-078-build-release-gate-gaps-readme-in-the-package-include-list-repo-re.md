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
  id: HANDOFF-078
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-028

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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 3778923               # REAL combined count — what cost-audit reads
  estimated_usd: 0.73              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 34
  branch: feat/spec-028-release-gate-gaps
  pr: https://github.com/jysf/lut-rs/pull/147
  completed_at: 2026-12-17               # YYYY-MM-DD
  notes: "Round-2 rework for the verify round-1 punch list. Re-summed by the orchestrator from the builder transcript per docs/cost-tracking.md (38 messages deduped by message.id, max output each: input 78, cache creation 85,884 (all 5m), cache read 3,678,025, output 14,936), priced at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $0.10 cache-read per MTok); subagent_tokens (116,366) not used; duration from the Agent result (2,044,418 ms). docs-second-link-same-line was green against the round-1 gate (it already checked every link on a line); it guards against a first-link-only regression. gates-selftest 59 passed, 0 failed, 0 skipped."
  synced_at: 2026-12-17
---

# HANDOFF-078: Release-gate gaps: README in the package include list, repo-relative links in crate docs (rework, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-028` to `claude-sonnet-5-5` (acting as
implementer) for a **build rework** round: the four items of verify round 1's punch list
(HANDOFF-077). The user decided on 2026-12-17 to fix item 3 in code, not by narrowing the wording.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re.md`. It was amended for round 2. Find "punch item" and "Round-1 punch list" for the changes: the `license-file` override, the readable-file and `awk` status checks, the zero-blank reference definition, and four new self-test cases.
- **Verify round 1:** `./projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-077-verify-release-gate-gaps-readme-in-the-package-include-list-repo-re.md`. Its `## Handback` has the punch list, with an input for each item.
- **Your round-1 build:** HANDOFF-076, and the code on this branch (`ci/gates.sh`, `ci/gates-selftest.sh`).
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1). Homebrew rustc 1.99.1 otherwise comes first and gives false failures.

### Decisions and constraints

- `DEC-012`, `DEC-011`, `DEC-001`. `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

- **Tests first:** add the four new self-test cases and see each fail against the round-1 `ci/gates.sh`. Record why each fails in the commit message.
- **Fixes in `ci/gates.sh`:**
  - the `license-file` override;
  - the readable-file check and the `awk` status check;
  - the zero-blank reference rule.
  - Update the comments to match, and the `Cargo.toml` comment (it names `readme`; add `license-file`).
- **Gates:** `just gates`, `just gates-selftest` (59 cases, every one passing), `just validate`.
- Commits on `feat/spec-028-release-gate-gaps`, pushed.

## Out of Scope

- The verifier's accepted residue: `////` and `v[0](1)` false positives, the tar exclude depth difference, and the exotic wrong versions it listed.
- Any change outside `ci/gates.sh`, `ci/gates-selftest.sh`, the `Cargo.toml` comment, the timeline and this handoff.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch. Do not open a PR: #147 already exists and updates when you push.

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

- **Branch / PR:** feat/spec-028-release-gate-gaps, PR #147 (not opened here)
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** yes
- **Commits:** 1285a6e (tests first), then the fix commit
- **Red evidence:** `package-license-file-not-included`: gate passed on the violation. `docs-reference-no-blank`: gate passed on the violation. `docs-listed-file-missing`: failed for the wrong reason (awk could not open the file, empty count `docs:  links in 22`, no "not readable" line). `docs-second-link-same-line`: green on arrival; round 1 already scanned every link on a line, so it is a regression guard.
- **Gates:** `just gates` green (package: 29 paths, every published path named by include; docs: 14 links in 22 files). `just gates-selftest`: 59 passed, 0 failed, 0 skipped. `just validate` green.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null (orchestrator re-sums from the transcript)
- **Estimated USD:** null
- **Duration (minutes):** about 75
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - `docs-second-link-same-line` could not be seen red (see above). Cargo accepted a manifest with `license-file` and no `license`, so no STOP.
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Make the case list filterable, to run single cases quickly.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — none
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
