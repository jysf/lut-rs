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
  id: HANDOFF-007
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-4-7           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-02
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-002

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

# HANDOFF-007: Provenance ledger (verify)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-002` to a fresh reviewer (acting as `verifier`) for the **`verify`** cycle, reviewing PR 15 at head `7e034dd`.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-002-provenance-ledger.md`
- **Build handoff and its handback:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-006-build-provenance-ledger.md`
- **Stage and brief:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`, `./projects/PROJ-001-safe-exact-core/brief.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **PR:** https://github.com/jysf/lut-rs/pull/15 (`gh pr diff 15`)

### Decisions and constraints

`DEC-003`, `DEC-009`, `DEC-011`, `DEC-012`; constraints `provenance-and-clean-room`, `public-friendly-content`, `oracles-shown-red`, `zero-runtime-dependencies`.

### What to look at hard (this repo's earlier verify rounds found these)

1. **Red for the right reason.** For every red case in `tests/provenance_ledger.rs`, apply the opposite mutation (break the checker rule it targets) and confirm that exact test fails, and that no other rule's message makes it pass by accident. SPEC-001 needed four rounds for this.
2. **Claims versus sources.** The ledger says which rows were read and how. Spot-check at least P-03, P-04, P-05 and P-06 against the live pages yourself (title, version, section, terms notice), and confirm nothing is marked `verified` that the builder only saw in a search summary. Confirm the `unverified` rows say what was tried.
3. **Clean-room and public content.** No copied text, illustrations or sample code; no copyleft source; nothing that breaks DEC-011.
4. **The brief edit** is limited to the Provenance table titles and a pointer; nothing else changed. `guidance/questions.yaml` entries are well formed.
5. **Cost bookkeeping.** The build cost session in the spec (3,750,000 tokens, 40 minutes, called a floor) versus the build transcript; the harness reported about 156,000 tokens and about 5.5 minutes for the run, a different basis. Re-sum the builder transcript per `docs/cost-tracking.md` if you can find it, and report the figure. The builder appended its own cost session as the prompt said, and `just handback-sync` may add it a second time: check what `just handback-sync SPEC-002` would do, and tell the architect; do not run it.
6. **Spec wording.** The spec says "three-row" and "twelve required ids" for the minimal ledger; note whether the test and spec now agree.
7. Run `cargo test --locked`, `just gates`, `just gates-selftest`, `just validate`, `just cost-audit` yourself.

## Expected Deliverables

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered honestly?
- Decision drift: run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST (numbered, specific, do not rewrite code) / REJECTED (reason).
- Edits only on the local branch `verify/spec-002` (checked out). Do not push, do not merge, do not modify the PR branch.

## Out of Scope

- Fixing anything (punch list only), editing DEC-009, pushing or merging.
- Reading the unread sources (Adobe PDF, Resolve docs, IEEE text): they are open questions for the architect, not defects.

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
