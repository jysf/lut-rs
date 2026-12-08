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
  id: HANDOFF-046
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-014

project:
  id: PROJ-001
  stage: STAGE-003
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
  agent: claude-opus-5-5                # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 5240597              # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 30
  branch: verify/spec-014
  pr: 71
  completed_at: 2026-12-07           # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the same verify subagent transcript, messages from the round 2 instruction on (21 messages, each message.id once at its largest output_tokens). Rounds 1 and 2 sum to the whole transcript, 19542037."                # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-046: Verify SPEC-014 (STAGE-002 carry-over patch), round 2

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-014` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 2.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-014-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac.md`, item 2.
- **Round 1:** `HANDOFF-045`, its punch list of three items in `brief_cells_match_outcomes`.
- **Rework:** `HANDOFF-044`, "Rework (verify round 1 punch list)". The rework head is `08b524f` on PR https://github.com/jysf/lut-rs/pull/71; it changes only `tests/corpus.rs` and HANDOFF-044.

### How to run this round

1. Confirm the rework diff (`git diff 2e8a5a9 08b524f`) touches only `tests/corpus.rs` and HANDOFF-044.
2. Rebuild each round 1 punch-list mutant with your own patch, and confirm each is now killed, alone and with its real fault.
3. Build the whole `check_brief_cells` comparison family again (each side of each comparison, each filter prefix, each direction). Apply the stop rule from round 1.
4. `cargo test --locked`, `just gates`, `just validate`, and `gh pr checks 71` at `08b524f`.
5. Cost: the builder's figure (29.34M, build plus rework) is a floor; do not re-sum it.

## Expected Deliverables

Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

Items 1, 3 and 4, which round 1 cleared, unless the rework touched them.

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

- **Branch / PR:** PR https://github.com/jysf/lut-rs/pull/71 at rework head `08b524f`, reviewed on the local branch `verify/spec-014`.
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** Yes.
- **For `verify`:** ✅ APPROVED — merge at commit `08b524f`.

### Scope check

`git diff --name-only 2e8a5a9 08b524f` lists only `tests/corpus.rs` and HANDOFF-044. Merged into `verify/spec-014`, `tests/corpus.rs` is byte-identical to `08b524f`'s, and nothing else under `tests/`, `src/`, `ci/`, `oracle/`, `.github/` or `docs/` differs from `08b524f`. Items 1, 3 and 4 are untouched, so round 1's clearance stands.

### Round 1 punch-list mutants, rebuilt with my own patches

All were run on a scratch copy with `cargo test --locked --test corpus brief_cells`. Each was restored, and the copy was diffed back to identical.

| Mutant | Alone | With its real fault (generator and manifest changed together) |
|---|---|---|
| 1. The DEC filter drops `DEC-015 / ` | killed by the new DEC-015 in-test mutant | killed (`encoding_malformed` lenient `accept`) |
| 2. The DEC check compares lenient only | killed by the new strict-side in-test mutant | killed (`number_trailing_dot` strict `accept+warn`) |
| 3. The primary check compares strict only | killed by the new lenient-side in-test mutant | killed (`keyword_case` lenient `accept`) |

The combined runs fail first on the `edited` anchor assertion. The real fault already changed the row the in-test mutant anchors on, so the anchor fails. That is fail-closed: the fault cannot pass. Each real fault alone still fails with its own outcome message.

### The `check_brief_cells` comparison family, rebuilt (15 mutants)

- **Killed:**
  - filter drops `DEC-015 / ` (the new DEC-015 case)
  - filter drops `DEC-005 / ` (R4c)
  - DEC check lenient only (the new strict case)
  - DEC check strict only (R4c)
  - primary check strict only (the new lenient case)
  - primary check lenient only (R4b)
  - the `DEC_ROWS` to manifest direction removed (the `nothing` case)
  - the manifest to `DEC_ROWS` direction removed (`DEC_ROWS[1..]`)
  - the brief's lenient text never compared (the spacing case)
  - the brief's strict text never compared (the case-change case)
  - a duplicate primary not reported (the variant case)
  - the primary loop skipping the last brief row (the new `keyword_case` case; round 1 residue, now killed)
  - primaries matched by prefix (the control)
- **Survived, accepted residue (each is redundant):**
  - The "brief row without a `BRIEF_CELLS` entry" direction removed. With a real fault (a 22nd brief row), the control's `brief_table_cells(&brief).len() == 21` and `brief_table_matches_row_list` both fail.
  - The "`BRIEF_CELLS` row missing from the brief" direction removed. With a real fault (a brief row renamed), the other direction (``brief row `Repeated keywords` has no BRIEF_CELLS entry``) and `brief_table_matches_row_list` both fail.

No survivor lets a test pass on a real fault, so the punch list is empty.

### Checks

- **Tests:** `cargo test --locked` passes, `brief_cells_match_outcomes ... ok`.
- **`just gates`:** fmt, clippy, test, msrv (1.90.0), nostd, wasm-build, wasm-test, deny and zero-deps, all green.
- **Repository checks:** `just validate` and `just decisions-index --check` are green.
- **CI:** `gh pr checks 71` at `08b524f` shows 16 of 16 pass, including the three oracle native legs and the container job.

### Cost self-report

- **Tokens (total):** 5409223 (round 2 only; a floor, taken just before the last commit)
- **Estimated USD:** null (not computed)
- **Duration (minutes):** about 30
- **Source of the number:** this verify subagent's own transcript (`subagents/agent-af574b7b6921b2069.jsonl`), each `message.id` counted once with its largest `output_tokens`; input, cache creation, cache read and output summed. The round 2 figure is the transcript total at that point minus round 1's recorded floor (13,604,003). Round 1 ran in the same transcript.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:**
  - For the user: the Adobe licence citation, and the still-unreadable provenance sources (see the ship prompt).
  - Optional: a ledger rule against `verified` from an archived copy.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in round 2. The handoff named the family to rebuild.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.
3. **If you did this task again, what would you do differently?**
   — Nothing material. Keeping the round 1 scratch copy and scripts made round 2 a re-run.
4. **Which kind of context problem was the worst one above?**
   — none
