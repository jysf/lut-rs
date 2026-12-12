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
  id: HANDOFF-068
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-11
  status: completed

task:
  spec_id: SPEC-025

project:
  id: PROJ-001
  stage: STAGE-004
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
  status: completed
  agent: claude-sonnet-5-5
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript
  tokens_total: 19689333
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-025-fuzz-long
  pr: 129
  completed_at: 2026-12-12
  notes: "tokens_total re-summed by the orchestrator from the builder transcript (108 messages, all claude-sonnet-5-5), replacing the builder's 450000 estimate; no cost.sessions entry written."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-068: 24-hour fuzz workflow: five chained jobs per target, the corpus carried, a summary line per target, shown red

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-025` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-025-24-hour-fuzz-workflow-manually-triggered-each-target-in-four.md`. Read "Context" (why five jobs), "Verified at design time", "Outputs", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Code:** `ci/gates.sh` (`gate_fuzz`, `check_one_malloc_limit`, the usage text), `ci/gates-selftest.sh` (the `fuzz-*` cases and helpers), `.github/workflows/ci.yml` (the `fuzz` job), `fuzz/` (read only).
- **Toolchain brief:** `./guidance/toolchain-brief.md` (fuzzing, the pinned nightly and cargo-fuzz, the BSD and GNU differences).

### Decisions that apply

- DEC-010: the 24-hour clean run before release. Read-only.
- DEC-014: the fuzz crate, the pinned nightly `nightly-2026-07-11`, cargo-fuzz 0.13.2 and the flags. The long run uses exactly the gate's flags. Read-only.
- DEC-012: one gate script that the workflows and the self-test call; every gate shown red.
- DEC-011: public-friendly content.

### Constraints that apply

- `test-before-implementation`, `no-new-top-level-deps-without-decision`, `public-friendly-content`, `no-secrets-in-code`.
- **Signals** (`guidance/signals.yaml`):
  - `harness-red-end-to-end`: each red case runs real short fuzz chunks, not hand-made stats files;
  - `grep-tab-bsd-vs-gnu`: the stats parsing runs on the macOS host and the Linux runner;
  - `disclose-test-edits`;
  - `sandbox-rejects-eval-word`.

### Prior related work

- SPEC-016 and SPEC-020 added the `eval` and `apply` targets; SPEC-023 added a gate with self-test cases in the same pattern.
- The CI `fuzz` job in `.github/workflows/ci.yml` is the model for the toolchain steps and the crash artifact upload.

## Expected Deliverables

- The changes in SPEC-025's "Outputs", tests first.
- Two GitHub trials before the PR is ready: a push to `fuzz-long/trial-green` (60-second chunks, every target clean, the chain shown), and a push to `fuzz-long/trial-crash` with a planted panic in one target (red, that target's crash named, the others clean). Never merge the crash branch.
- A PR from `feat/spec-025-fuzz-long`, with its description from `just pr-body SPEC-025 build`.

## Out of Scope

- Any change to the fuzz targets, the flags, the pins or the 10-minute gate.
- The full 24-hour dispatch on main: the orchestrator runs it after the merge.
- Fixing any crash found: STOP and report.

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

### Execution notes

- **Branch / PR:** `feat/spec-025-fuzz-long` (the PR is opened as a draft until verify; its number is in the report and in `handback.pr` once known)
- **Completed at:** 2026-12-12
- **All acceptance criteria met?** yes, except the full 24-hour run on main (the orchestrator dispatches it after the merge).
- **Red evidence (commit 7c179a6, tests first):** against the old script all four cases were red: `FAIL fuzz-long-<case>: chunk 1 passed, but FUZZ_STATS wrote no record` for crash, chain-broken, missing-chunk and short, `0 passed, 4 failed`. After the implementation all four pass, and the 14 existing `fuzz-*` cases pass unchanged (18 passed).
- **Mutants (each run against its case from a scratch copy, then discarded):** summary reads requested seconds (short: red, 20 s vs 22 s); record writes the request as fuzzed seconds (short: red, record 10 vs libFuzzer log 11); corpus_start taken from the tier-1 INFO line (chain-broken control red, 70 vs 965); chain check removed (chain-broken: violation passes, so red); missing chunk skipped (missing-chunk: violation passes, so red); crash branch disabled, and crash looked for only in the last chunk (crash: reports MISSING, not CRASH, so red); crash record not written; crash recorded as clean (crash: record is not result=crash). Items by reading: another target's total (every array is keyed by target), a crashed chunk's seconds counted (a crash is printed alone), a duplicate record overwriting a crash (a duplicate fails as DUPLICATE), FUZZ_STATS unset changing output (one `fuzz_target` function with the same text; the existing cases pass), a stats write failure ignored (checked by hand: an unwritable FUZZ_STATS fails the gate), flags differing in a chunk (one definition; the chunk log shows the same flags), and the workflow items (fail-fast false, `!cancelled()`, timeout 330, summary `always()`; shown by the trials).
- **GitHub trials (60-second chunks, 13.5 minutes each):** green `fuzz-long/trial-green`, run 48951327412: every target `clean, 305 s in 5 chunks`; parse corpus_start/corpus_end per chunk 0/831, 831/2302, 2302/3314, 3314/4132, 4132/4561, each start equal to the previous end. Crash `fuzz-long/trial-crash`, run 48951345130 (parse_structured panics on every input, planted in its own commit): summary `parse_structured CRASH in chunk 1 (crash-da39a3ee5e6b4b0d3255bfef95601890afd80709)`, the other four `clean, 305 s in 5 chunks`, run red; artifact `crash-parse_structured-1` uploaded. Both branches deleted from the remote.
- **Checks:** `just gates`, `just validate` and `just decisions-index --check` pass locally.

### Cost self-report

- **Tokens (total):** 19,689,333 (transcript, re-summed by the orchestrator; the builder's own figure was a 450,000 estimate)
- **Estimated USD:** null
- **Duration (minutes):** about 150
- **Source of the number:** estimate; the subagent cannot read its own transcript

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The record writes `result=crash` plus a separate `crash_file=<name>` line (`none` when the failed run left no artifact) instead of one `result` value holding both.
  - Test edit after tests-first: `fuzz-long-short` takes the "reported" seconds from libFuzzer's `Done` line in the chunk log and checks that the record agrees (the first version summed the record's own field, so a writer that stored the request survived; found by a mutant).
  - The workflow file is generated from one template (five identical jobs); the generator is not committed.
  - The summary job also fails when any chunk job failed (a memory bound or lock failure leaves a clean record).
  - `docs/fuzzing.md` and `guidance/toolchain-brief.md` added; README untouched (it names no fuzzing evidence).
- **Follow-up work identified:** none.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The shape of the `result` field (one value holding a file name).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Take the short case's seconds from the log from the start.

4. **Which kind of context problem was the worst one above?**
   — none
