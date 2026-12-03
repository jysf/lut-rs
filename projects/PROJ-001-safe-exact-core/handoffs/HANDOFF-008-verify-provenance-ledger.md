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
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 2241946            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 3
  branch: verify/spec-002-r2
  pr: 15
  completed_at: 2026-12-02
  notes: "Floor: 22 messages of subagents/agent-ae6b1537217d29cb2.jsonl (22:54:26 to 22:55:59 UTC) summed before the final edits and commit; estimated_usd null as list rates were not available to the agent"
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

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/15 at head `32b4305`; records committed on local `verify/spec-002-r2` (not pushed)
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** All except the rework cost figure (item 3). Items 1, 2, 4 and 5 pass.
- **For `verify`:** ⚠ PUNCH LIST

**Punch list**

1. The rework cost is too low. The spec's second `cycle: build` entry and the HANDOFF-006 `notes` and `### Cost self-report` give 636,437 tokens. The rework turn in `subagents/agent-a049e3ac55da9fcef.jsonl` runs from the coordinator message at 22:35:45 to the `SubagentHandback` at 22:36:28 UTC. It has 5 unique messages (ids ending `MJduuf`, `13CvkK`, `Q8PJhb`, `1Tk2Sz`, `sD7Ujg`). Summed per message.id with max output, they give **798,728**: input 12, cache creation 161,048, cache read 633,408, output 4,260. That makes the transcript total after the rework turn 4,995,607 (39 messages), not 4,833,316 (38 messages). The recorded figure leaves out the turn's last message, `sD7Ujg` (162,291 tokens, at 22:36:21, the handback call). The notes' own range "22:35:51 to 22:36:21" includes that message while the count of 38 excludes it. Replace 636,437 with 798,728 and 4,833,316 / 38 with 4,995,607 / 39 in the spec entry. In HANDOFF-006, change the notes and the `### Cost self-report` line to match, and change the timeline's "rework 0.64M" to "rework 0.80M". Keep HANDOFF-006 `handback.tokens_total` at 4196879 so `handback-sync` still sees it as a duplicate. The duration of 1 minute is correct. The exclusion of the correction turn is correct and stated (that turn, 22:53:08 to 22:53:59, is 8 messages and 1,331,012 tokens; it is recorded nowhere, which is the orchestrator's call).

**Checks per HANDOFF-008 item**

1. Pass. I fetched the live PDF (pub.smpte.org, 61 pages) and extracted it with `pdftotext`. Every page footer reads `© SMPTE 2026 – All Rights Reserved`, 60 occurrences, with U+00A9 and an en dash U+2013. The bytes match the P-03 and P-04 Terms cells and the `provenance-clf-terms-note` notes in `guidance/questions.yaml` exactly. "(facts only)" is outside the quotation marks. The wrong wording ("Copyright 2026 SMPTE") no longer appears anywhere in the repo. Annex A, A.4 Trilinear and A.5 Tetrahedral match the Source cells.
2. Pass. `provenance-adobe-cube-spec-unread` now attributes the claim to "the brief" only, and names no DEC.
3. Fail, item 1 above. The first build entry is 4,196,879 tokens and 6 minutes in both the spec and the HANDOFF-006 `handback:` block. My re-sum agrees: messages 1 to 34, cumulative 4,196,879.
4. Pass. The spec says "an inline ledger of twelve compact rows, one per required id", which matches `minimal_valid_ledger_passes`.
5. Pass. `git diff 7e034dd 32b4305 --stat` touches only `docs/provenance.md`, `guidance/questions.yaml`, the spec, HANDOFF-006 and the timeline, and `tests/provenance_ledger.rs` is unchanged. With stable `bin` first in PATH: `cargo test --locked` passes (13 provenance_ledger tests), `just gates` exits 0 (msrv, deny and zero-deps included), `just validate` passes and `just cost-audit` passes.

**`just handback-sync SPEC-002` (read, not run).** Handoffs for SPEC-002 on this branch are HANDOFF-006 and HANDOFF-008. HANDOFF-007 exists only on `verify/spec-002`. HANDOFF-006 has `cycle` build and `tokens_total` 4196879, with the trailing comment stripped by `_get_fm_block_scalar`. That matches the spec's first build entry, so the script reports `duplicate`, stamps `synced_at` and appends nothing. HANDOFF-008 has verify with my `tokens_total`, which equals my spec entry, so it is also stamped only. Nothing is appended, `write_cost_totals` does not run, and `cost.totals` stays 0 until ship. The 636,437 (or corrected 798,728) entry exists only in the spec, so no handoff can duplicate it. If item 1 is fixed by changing HANDOFF-006 `tokens_total` instead of its notes, a second build entry would be appended.

### Cost self-report

- **Tokens (total):** 2,241,946 (a floor, summed before the final edits and commit)
- **Estimated USD:** null (no list rates for claude-opus-5-5 available to the agent)
- **Duration (minutes):** about 3
- **Source of the number:** transcript (`subagents/agent-ae6b1537217d29cb2.jsonl`), each message.id counted once with max output

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** none new. Still open from round 1: the open questions in `guidance/questions.yaml` (Adobe, Resolve, IEEE) and the DEC-009 wording on P-02 "secondary".

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff names the expected rework figure, which anchors toward it. Defining the turn by its message boundaries (coordinator message to handback) would have made the check mechanical.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the transcript re-sum first, since it was the only item that could fail.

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
