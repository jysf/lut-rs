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
  id: HANDOFF-008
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

# HANDOFF-008: Provenance ledger (verify, round 2)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-002` to a fresh reviewer (acting as `verifier`) for a narrow second **`verify`** round, reviewing PR 15 at head `32b4305`.

## Context the Receiving Agent Needs

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-002-provenance-ledger.md`
- **Build handoff and handback:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-006-build-provenance-ledger.md`
- **Round 1 punch list:** on the local branch `verify/spec-002`, file `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-007-verify-provenance-ledger.md` (`git show verify/spec-002:<path>`). Do not merge that branch.
- **PR:** https://github.com/jysf/lut-rs/pull/15
- Decisions `DEC-003`, `DEC-009`, `DEC-011`; guidance `./guidance/toolchain-brief.md`.

### What to check (narrow)

Round 1 returned three items; the builder made two commits since (`140fd01` the rework, `32b4305` a cost correction). Check each:

1. P-03 and P-04 Terms quote the SMPTE notice verbatim from the document, with "(facts only)" outside the quotation marks; the same text in `guidance/questions.yaml` (`provenance-clf-terms-note`). Compare against the live PDF (https://pub.smpte.org/doc/st2136-1/20260226-pub/st2136-1-2026.pdf) if you can reach it.
2. `provenance-adobe-cube-spec-unread` names no DEC that does not make the claim.
3. Build cost: the first build entry equals 4,196,879 tokens and 6 minutes in BOTH the spec and HANDOFF-006; the second `cycle: build` entry (the rework) is 636,437 tokens and 1 minute. Re-sum the builder transcript yourself (`subagents/agent-a049e3ac55da9fcef.jsonl`, one count per message.id, per `docs/cost-tracking.md`) and say whether 636,437 is right for the rework turn; it excludes the correction turn itself, which the notes must say. Check what `just handback-sync SPEC-002` would do (read `scripts/handback-sync.sh`; do not run it): it must not append a duplicate.
4. The spec's minimal-ledger wording agrees with the test (twelve compact rows).
5. Regression: `git diff 7e034dd 32b4305 --stat` touches only docs, `guidance/questions.yaml`, the spec, HANDOFF-006 and the timeline; `tests/provenance_ledger.rs` unchanged. Run `cargo test --locked`, `just gates`, `just validate`, `just cost-audit` yourself.

## Expected Deliverables

You are **not** the agent that implemented this. Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST (numbered, specific, do not rewrite code) / REJECTED (reason). Edits only on the local branch `verify/spec-002-r2`; do not push, merge or touch the PR branch.

## Out of Scope

- Fixing anything, editing DEC-009, pushing or merging; reading the unread sources (open questions for the architect).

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
