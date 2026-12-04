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
  id: HANDOFF-030
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-008

project:
  id: PROJ-001
  stage: STAGE-002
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
  agent: claude-opus-5-5          # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 2278670            # input 46 + cache creation 84350 + cache read 2173544 + output 20730 over 23 messages, a floor (before the commit)
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 20
  branch: verify/spec-008
  pr: 44
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "Round 2 APPROVED at f598611; O4, D12, K8, S3 and X3 rebuilt and killed; X3c and X4 (test-side only) accepted residue." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-030: Verify SPEC-008 (Adobe parser), round 2

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-008` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 2.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-008-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md`
- **Round 1:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-029-verify-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md` (the punch list, the mutant families and the accepted residue)
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-028-build-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md` (its "Rework 1 note")
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

As in HANDOFF-029: DEC-003, DEC-004, DEC-005, DEC-009, DEC-010, DEC-011, DEC-012; `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### What changed since round 1

Rework 1 (commits `89781a9`, `f598611`) adds tests only; no file under `src/` changed. Tests: `repeat_title_before_value`, `domain_checked_at_first_data_row`, `keyword_after_data_value_ignored`, `scanner_and_reader_rules_run_line_by_line` (tests/parse.rs), and `pinned_classes_match_manifest_red` (tests/corpus.rs, an architect addition for `oracles-shown-red`: round 1's X3/X4 residue).

### How to run this round

- Confirm `git diff 2dc83ec f598611 -- src` is empty.
- Rebuild YOUR OWN versions of round 1's punch-listed mutants O4, D12, K8, S3 (the builder rebuilt them from descriptions) and confirm each now fails at least one test. Also run X3/X4 against the new red case.
- Check each new test asserts exact values in both modes where the spec says both.
- Do not reopen round 1's accepted residue or start new mutant families: the code is unchanged, and round 1 covered every family. Only a new survivor that comes from the new tests themselves (for example a test that passes for the wrong reason) may go on a punch list, under the same stop rule: only if it changes output on input a real `.cube` file could contain.
- Run `cargo test --locked` on host and MSRV 1.90, `just gates` (wasm included), `just validate`.
- The builder's rework cost (2.39M) is a floor; do not re-sum it.

## Expected Deliverables

Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code; new mutant families; reopening accepted residue.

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

- **Branch / PR:** PR #44 reviewed at head `f598611` (remote head confirmed unchanged) on local branch `verify/spec-008` (not pushed).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes. Round 1's four punch items now each have a test that fails under the mutant it names.
- **For `verify`:** ✅ APPROVED — merge at commit `f598611`

**Rework is tests only.** `git diff 2dc83ec f598611 -- src` is empty. The diff is the four tests in `tests/parse.rs`, the red case in `tests/corpus.rs` and the rework note in HANDOFF-028.

**Mutants rebuilt from my own descriptions (not the builder's code). Each was applied, `cargo test --locked --test <parse|corpus>` was run, and the file was restored with `git checkout`. `git status` is clean afterwards.**

| Mutant | What it does | Result | Killed by |
|---|---|---|---|
| O4a | The whole `TITLE` value is handled before the repeat check | killed | `repeat_title_before_value` |
| O4b | Only the `TITLE` quoting rule runs before the repeat check | killed | `repeat_title_before_value` |
| D12a | Domain checked only at end of input; the first row only checks the size | killed | `domain_checked_at_first_data_row` |
| D12b | Header-end checks run after the first row's values are converted | killed | `domain_checked_at_first_data_row`, `nan_row_in_header_and_after_data` |
| K8a | Value of an ignored `LUT_3D_SIZE` after data converted before `KeywordAfterData` | killed | `keyword_after_data_value_ignored` |
| K8b | Same conversion, after the `KeywordAfterData` decision (lenient only) | killed | `keyword_after_data_value_ignored` |
| K8c | Ignored `DOMAIN_MIN`/`DOMAIN_MAX` after data has its value count checked | killed | `keyword_after_data_skips_case_rule` (existing test) |
| S3 | `parse` scans line N+1 (and returns its error) before the reader handles line N | killed | `scanner_and_reader_rules_run_line_by_line` |
| X3 | Pinned-versus-manifest class check turned off | killed | `pinned_classes_match_manifest_red` (0 errors, 1 expected) |
| X3b | Only the strict class column compared | killed | `pinned_classes_match_manifest_red` (the doctored `bom.cube` cell is the lenient column) |
| X3c | Only the lenient class column compared | survived | — |
| X4 | Missing-pin report (`no pinned outcome`) turned off | survived | — |

**Survivors (not punch-listed):** X3c and X4 are in the test harness only and change no parser output. Under the stop rule they stay accepted residue, as X3/X4 were in round 1. The red case doctors one lenient cell, so a strict-column red cell and a manifest row with no pin would close them, if wanted later. Optional, not a punch item.

**Do the new tests assert exact values in both modes where the spec says both?**
- `repeat_title_before_value`: both modes, exact error and position (`both_err`).
- `domain_checked_at_first_data_row`: both modes, `BadDomain Inverted { channel: 1 }` at (3, 14).
- `keyword_after_data_value_ignored`: lenient gets exactly `[KeywordAfterData (10, 1)]` and size 2; strict gets `Strict(KeywordAfterData)` at (10, 1).
- `scanner_and_reader_rules_run_line_by_line`: the warning-order part is lenient only, which is the only mode with warnings to order. The error-order part runs both modes. No test passes for the wrong reason: each one fails under its mutant with the message the punch list predicted.
- `pinned_classes_match_manifest_red`: the control (committed manifest, no class failure) and the red case (exactly one failure, naming `bom.cube`) both hold.

**Gates (all at `f598611` + verify records):**
- `cargo test --locked` passes on the host and on MSRV (cargo 1.90.0). The counts are: lib 76, corpus 16, crate_metadata 2, parse 79, parse_core 8, platform_canary 2, provenance_ledger 13, table_types 18.
- `REQUIRE_ALL=1 just gates` exits 0. It runs fmt, clippy, test, msrv, nostd, wasm-build and wasm-test (wasmtime 51.0.0: parse 79, parse_core 8, corpus 0 host-only), plus deny and zero-deps.
- `just validate` passes.
- PR #44 CI is green at `f598611`.

### Cost self-report

- **Tokens (total):** 2278670 (input 46 + cache creation 84350 + cache read 2173544 + output 20730 over 23 messages). This is a floor, measured before the final commit.
- **Estimated USD:** null (no list rates for the model in the repo)
- **Duration (minutes):** about 20
- **Source of the number:** harness transcript, measured per docs/cost-tracking.md (each message.id counted once, at its largest usage)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:** optional only. A strict-column red cell and a missing-pin red case in `tests/corpus.rs` would close X3c and X4.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. HANDOFF-030 scoped the round tightly, and round 1's punch items named the exact inputs.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would rebuild both halves of each two-sided check (X3b and X3c) from the start, since a red case that doctors one column only covers one of them.

4. **Which kind of context problem was the worst one above?**
   — none
