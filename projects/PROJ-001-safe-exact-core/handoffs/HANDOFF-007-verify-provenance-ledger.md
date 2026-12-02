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
  agent: claude-opus-5-5           # message.model in the verify transcript
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 3709797            # floor, see notes
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 5
  branch: verify/spec-002
  pr: 15
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "Floor: verify subagent transcript (agent-a3315b16c603f8609), deduped by message.id with max output per message, summed just before the final commit. estimated_usd null: list rates for claude-opus-5-5 are not in docs/cost-tracking.md or available to the agent."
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

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/15 at head `7e034dd`; records committed on local `verify/spec-002` (not pushed)
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** Mostly. Every test and gate passes and every checker rule is shown red for the right reason. Three small fidelity items remain (punch list below). P-01 being `unverified` is allowed by the spec's own fallback and is reported honestly.
- **For `verify`:** ⚠ PUNCH LIST

**Punch list**

1. `docs/provenance.md`, P-03 and P-04 Terms cells: the SMPTE ST 2136-1:2026 notice is shown in quotation marks as "Copyright 2026 SMPTE, All Rights Reserved", but the document doesn't print that text. The page footer reads "© SMPTE 2026 – All Rights Reserved" and the title-page line reads "Copyright © 2026 by THE SOCIETY OF MOTION PICTURE AND TELEVISION ENGINEERS". The spec requires the document's own notice and no paraphrase, so quote one of these verbatim and keep "(facts only)" outside the quotation marks.
2. `guidance/questions.yaml`, entry `provenance-adobe-cube-spec-unread`: the question says the CC BY-NC-SA 3.0 claim is in "the brief and DEC-005/DEC-009". Neither decision states any terms for the Adobe document. DEC-005 says only "facts only", and DEC-009 names CLF terms, not Adobe terms. Only the brief makes the claim. Remove "DEC-005/DEC-009" so the architect isn't sent to amend decisions that are correct.
3. Build cost record, which must be the same in two places: the `cycle: build` entry in the spec's `cost.sessions` and the HANDOFF-006 `handback:` block. The re-sum of the build transcript (`subagents/agent-a049e3ac55da9fcef.jsonl`, model `claude-sonnet-5-5`, 34 unique messages) gives tokens_total 4,196,879 (input 69, cache creation 154,232, cache read 4,015,662, output 26,916). It ran 22:21:04 to 22:26:33 UTC, so about 6 minutes, not 40. Replace 3,750,000 and 40 with 4,196,879 and 6, drop "floor" from the notes, and change both places in one commit. `handback-sync` treats an entry as a duplicate only when cycle and tokens_total match, so changing one place but not the other makes it append a second build entry.

**Checks run** (toolchain bin first in PATH; rustc 1.100.1 stable, 1.90.0 for MSRV): `cargo test --locked` passes, including 13 provenance_ledger tests. `just gates` passes all gates, and the ledger tests run under `msrv` (1.90.0) and under `wasm-test` (wasmtime 51). `REQUIRE_ALL=1 just gates-selftest` gives 21 passed, 0 skipped. `just validate`, `just cost-audit` and `just decisions-audit --changed 8831da5` pass; the audit flags DEC-009 for `docs/provenance.md` (advisory), and the ledger is consistent with it.

**Red for the right reason.** I applied 19 mutations to the checker, one rule at a time. For each mutation, exactly the intended test failed:

| Mutation | Test that failed |
|---|---|
| missing-row disabled | `red_missing_required_row` |
| empty-cell disabled | `red_empty_cell` |
| status disabled | `red_unknown_status` |
| verified-needs-date disabled | `red_verified_without_date` |
| looks_like_date always true | `red_verified_without_date` |
| planned-needs-dash disabled | `red_planned_with_date` |
| resolve-not-verified disabled | `red_resolve_row_verified` |
| cc-by-claim disabled | `red_cc_by_claim_unverified` |
| cc-by-claim narrowed to `unverified` only | `red_cc_by_claim_unverified` |
| cc-by-claim widened to any status | `real_ledger_passes` and the in-test control |
| luxen disabled | `red_luxen_without_real_title` |
| luxen checks the title only | `red_luxen_without_real_title` |
| luxen checks the id only | `red_luxen_without_real_title` |
| vandenberg disabled | `red_vandenberg_without_journal` |
| copyleft disabled | `red_copyleft_marker` |
| copyleft narrowed to " GPL" | `red_copyleft_marker` (the LGPL and AGPL cases) |
| columns disabled | `malformed_input_reports_instead_of_panicking` |
| duplicate disabled | `malformed_input_reports_instead_of_panicking` |
| header disabled | `malformed_input_reports_instead_of_panicking` |

`assert_fires` requires the message to start with the rule name, so another rule's message can't satisfy a case.

**Sources spot-checked (live, 2026-12-02)**

- P-03 and P-04, CLF page: v3.0, dated September 10, 2025. Appendix A, Interpolation, has Trilinear and Tetrahedral subsections. The footer reads "Distributed under CC BY 4.0". The page says the SMPTE standard will supersede the specification.
- P-03 and P-04, ST 2136-1:2026 PDF (pub.smpte.org, read pages 1 to 4): Annex A (informative) Interpolation, A.4 Trilinear and A.5 Tetrahedral, approved February 26, 2026. The notice wording differs from the ledger's (item 1).
- P-05, arXiv 2610.00203: title, author and v1 date of 20 Sep 2026 all match. The licence link goes to the arXiv non-exclusive distribution licence.
- P-06, journal page: 129(2), 2020-03, title matches, DOI 10.5594/JMI.2020.2965022, notice "© SMPTE, all rights reserved". The conference page title matches; its DOI is 10.5594/M001821, which the ledger doesn't record (optional).
- P-07, quelsolaar clut page: describes Hald CLUTs and has no terms notice, as the ledger says. The page has no byline, but its navigation names Eskil Steenberg.

Nothing marked `verified` rests only on a search summary. The `unverified` rows (P-01, P-02, P-08, P-09) each say what was tried.

**Clean room and public content.** The PR copies no text, illustrations or sample code beyond titles and notices, cites no copyleft source, and contains nothing that conflicts with DEC-011. The brief edit is limited to the Provenance table titles plus a one-line pointer. All three new `guidance/questions.yaml` entries have the same keys as the existing ones and parse.

**Non-blocking notes for the architect**

- The spec still says the minimal ledger is "three-row" while also requiring "all twelve required ids". The test uses twelve compact rows, so the spec wording should change, not the test.
- The checker checks that a `verified` row's Checked cell starts with a date, but not that it "says how". The real ledger complies, so this is not a defect against the listed failing tests.
- P-02 is `unverified`, while DEC-009 says the Resolve rows "stay marked secondary". It's honest (the only named copy returned 403), but DEC-009's wording may need a touch.
- `just handback-sync SPEC-002` (not run; read from `scripts/handback-sync.sh`): HANDOFF-006 has cycle build and tokens 3750000, which match the spec's existing build entry, so the script treats it as a duplicate. It stamps `synced_at` and appends nothing. HANDOFF-007 matches my verify entry the same way, so it is also only stamped. `write_cost_totals` runs only when something is appended, so `cost.totals` stays at 0 until ship. If item 3 changes the tokens in only one of the two places, a second build entry is appended.

### Cost self-report

- **Tokens (total):** 3,709,797 (a floor, summed just before the final commit)
- **Estimated USD:** null (no list rates for claude-opus-5-5 available)
- **Duration (minutes):** about 5
- **Source of the number:** transcript (`subagents/agent-a3315b16c603f8609.jsonl`), each message.id counted once with max output

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by the verifier. The builder's deviations (P-01, P-02, P-08 and P-09 left `unverified`, the twelve-row control, the extra `vandenberg-journal` rule) are justified and reported.
- **Follow-up work identified:** the architect reads the Adobe PDF, the Resolve docs and IEEE 754-2019 (the three open questions); spec wording "three-row".

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff names `just decisions-audit --changed`, but on a clean tree that reports only uncommitted files; the PR needs `--changed 8831da5`. The verify prompt asks for a "Sonnet" commit trailer while the transcript model is claude-opus-5-5.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Script the mutation runs first (done here), then read the sources.

4. **Which kind of context problem was the worst one above?**
   — fidelity
