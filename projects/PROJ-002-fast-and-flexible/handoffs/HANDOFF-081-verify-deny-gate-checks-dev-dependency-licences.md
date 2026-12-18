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
  id: HANDOFF-081
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-029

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

# HANDOFF-081: Deny gate checks dev-dependency licences (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-029` to `claude-opus-5-5` (acting as
verifier) for **verify round 1**. A different agent built it (HANDOFF-080). Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences.md`. Its probe findings, Outputs, Acceptance Criteria and Failing Tests are the contract.
- **Build handoff:** HANDOFF-080. Its handback has the red evidence and five nearest-wrong runs. Treat these as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/150, against `main`. The diff is `git diff origin/main...HEAD`. Branch `feat/spec-029-deny-dev-dependencies` is checked out.
- **Code and text:**
  - `ci/gates.sh`: `copy_tree`, `package_files_no_readme`, `gate_deny`, `gate_deny_dev`.
  - `ci/gates-selftest.sh`: the seven new cases and the helper.
  - `deny.toml`.
  - DEC-001's amendment.
  - `guidance/constraints.yaml` (`license-policy`), `guidance/toolchain-brief.md`, `guidance/questions.yaml`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1, cargo-deny 0.19.9). Homebrew rustc 1.99.1 otherwise comes first and gives false failures.

### Decisions and constraints

- `DEC-001` (amended here), `DEC-012`, `DEC-011`. `license-policy`, `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Gates:**
   - Run `just gates`.
   - Run `just gates-selftest`, which must pass 66 of 66. It takes about 30 minutes, so log it to the scratchpad and wait for it.
   - Run `just validate` and `just decisions-index --check`.
   - Read CI on #150 if it has reported.
2. **Re-run the red evidence yourself.**
   - The five red cases pass on `origin/main`'s `ci/gates.sh` and fail on the new one, for their named reasons.
   - The two controls miss their pattern on the old gate and match on the new.
3. **Nearest wrong behaviour.**
   - Rebuild at least three of the builder's five wrong versions, and confirm the named case catches each.
   - Then try wrong versions of your own:
     - a `sed` that renames only the first header when there are several dev-dependency tables (two tables, the bad crate in the second);
     - a copy that leaves `deny.toml` behind;
     - a rename applied to the checkout instead of the copy (check `git status` after a run);
     - a version that returns 0 when the second cargo-deny run fails.
4. **Edges to judge.** For each, say whether it is a defect, residue or fine.
   - **A copyleft transitive dependency of a permissive dev-dependency:** a path crate `a` (MIT) that depends on `copyleft` (GPL). Is it flagged?
   - **A build-dependency refusal that fires with no dev-dependency present:** the builder notes this. Does it block a realistic future manifest? Is it worded honestly?
   - **False positives in the leftover-form check:** a non-comment line that only mentions `dev-dependencies`, such as `description = "... dev-dependencies ..."` or a trailing `# dev-dependencies` comment after a value. They fail closed. Say whether the spec's wording allows this.
   - **Cleanup:** the copy and `mktemp` directory are removed on pass and on every failure path.
5. **The `package` gate is unchanged by the `copy_tree` refactor:** its six cases still pass for the same reasons.
6. **Docs against code:**
   - Every claim that "dev-dependencies are not checked" has been updated. Grep `dev-dependenc` outside `projects/` and `feedback/`.
   - DEC-001's amendment is dated and keeps the reasoning.
   - `license-policy` reads correctly.
7. **Decision drift:** run `just decisions-audit --changed main`.
8. **Verdict:** exactly one of these:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST, numbered, each item with its input and whether it is code, tests or text;
   - ❌ REJECTED.

## Out of Scope

- Fixing anything, merging, or changing the PR.
- `fuzz/` and `bench/`, advisories, and SPEC-030 and DEC-013.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Commit only this handoff and the timeline, push, and return your verdict. Do not merge or change the PR.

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
