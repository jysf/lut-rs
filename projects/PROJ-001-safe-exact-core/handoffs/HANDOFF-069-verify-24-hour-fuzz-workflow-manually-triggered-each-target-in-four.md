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
  id: HANDOFF-069
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-13
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 12550541        # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-025
  pr: 129
  completed_at: 2026-12-13         # YYYY-MM-DD
  notes: "tokens_total re-summed by the orchestrator from the verifier transcript after its final report (91 messages, all claude-opus-5-5), replacing the verifier's floor of 11994219. Verdict APPROVED at 86ed709; docs evidence checked at 30e1c74." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-13
---

# HANDOFF-069: Verify SPEC-025, the 24-hour fuzz workflow

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-025` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-025-24-hour-fuzz-workflow-manually-triggered-each-target-in-four.md`. Your checklist: "Outputs", "Behaviour", "Acceptance Criteria", "Failing Tests" and "Nearest wrong behaviour" (families 1 to 6).
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-068-build-24-hour-fuzz-workflow-manually-triggered-each-target-in-four.md`. Read the handback for the red evidence, the mutants, the two trials and the deviations.
- **Decisions:** DEC-010 (24 hours clean before release), DEC-014 (the fuzz crate, pins and flags), DEC-012 (one gate script, every gate shown red).
- **Code:** `ci/gates.sh` (`gate_fuzz`, `FUZZ_STATS`, `gate_fuzz_summary` or however it is named, the usage text), `ci/gates-selftest.sh` (the four `fuzz-long-*` cases and any helper they added or changed), `.github/workflows/fuzz-long.yml`.
- **Docs:** `docs/fuzzing.md` (including "The run that serves as v0.1 evidence", filled in by the orchestrator on `verify/spec-025`), `guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-010, DEC-011, DEC-012, DEC-014, all read-only.

### Constraints that apply

- `test-before-implementation`, `no-new-top-level-deps-without-decision`, `public-friendly-content`, `no-secrets-in-code`.
- **Signals:** `harness-red-end-to-end`, `grep-tab-bsd-vs-gnu`, `disclose-test-edits`, `sandbox-rejects-eval-word`, `commutative-mutant-not-a-kill`.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/129, merged into main at `86ed709` (first parent `68502ff`). Review the change with `git diff 68502ff 86ed709` or `gh pr diff 129`. Its commits:
  - `7c179a6`: the four self-test cases, tests first, red against the old script;
  - `faa9472`: the implementation, the workflow and docs;
  - `6e21462`: `fuzz-long-short` tightened after the tests-first commit (a disclosed test edit), the handback;
  - `3531a7e` (orchestrator): the re-summed build cost and `handback.pr`.
- **CI:** runs 48953398869 (on `6e21462`) and 48958155936 (on `3531a7e`), both green; the gates self-test reported 43 passed, 0 failed, 0 skipped.
- **Trials:** 48951327412 (`fuzz-long/trial-green`, 60 s chunks, green) and 48951345130 (`fuzz-long/trial-crash`, planted panic in `parse_structured`, red as intended). The branches are deleted; the runs remain.
- **The full run:** 49021168841, dispatched on `main` at `5bf01be` (after `86ed709`; #128 in between added only spec documents) with `chunk_seconds=17280`, 2026-12-12 20:16 UTC to 2026-12-13 20:24 UTC. All 25 chunk jobs and the summary passed; every target `clean, 86405 s in 5 chunks`.

### How to run this round

**1. Judge the deviations first** (harmless, a fair reading, or a weakening):
- a crash record carries `result=crash` and a separate `crash_file=` line;
- `fuzz-long-short` edited after the tests-first commit to read seconds from libFuzzer's `Done` line;
- the workflow is five hand-copied jobs from an uncommitted generator: diff the five and confirm they differ only in the chunk number and the `needs`;
- the summary job also fails when any chunk job failed;
- `actions/download-artifact` pinned at `9000827ccba6bdab643e8b6fd33ac0654aef8333`: confirm that SHA is the tag it claims (`gh api repos/actions/download-artifact/git/ref/tags/<tag>`).

**2. Mutants, all in this round,** with your own patches, each restored after:
- families 1 to 5 of "Nearest wrong behaviour", run against the self-test cases (from a scratch copy of the self-test trimmed to the `fuzz-*` cases, kept outside the repository);
- re-run at least 4 of the builder's kills;
- family 6 by reading the workflow, and by the trial and full-run logs.
Stop rule: a survivor is on the punch list only if it lets a crash, a broken chain, a missing chunk or too few seconds pass the summary as clean; otherwise record it as accepted residue, one line each.

**3. Re-measure independently:**
- Check out `7c179a6` in a detached worktree and confirm each new case is red against the old script for its own reason.
- Run the four new cases and the existing `fuzz-*` cases on the host.
- Read the full run's logs yourself: the summary job's lines (they must match `docs/fuzzing.md` exactly), and for at least one target every chunk's corpus count at start against the previous chunk's count at end. Confirm each chunk ran `ci/gates.sh fuzz` with the gate's flags and the memory bound.
- Read the crash trial: the planted target's crash line, its uploaded artifact, and the other four clean.

**4. Also check:**
- `git diff 68502ff 86ed709 -- src/ tests/ fuzz/ decisions/ .github/workflows/ci.yml` is empty.
- `ci/gates.sh fuzz` without `FUZZ_STATS` prints and fails as before (compare a short run at `68502ff` and at `86ed709`).
- Actions pinned by SHA; `permissions: contents: read`; no secret used; no host name or user path committed.
- Run `just validate`, `just gates` (or say where it stops and why) and `just decisions-index --check`.
- **Cost:** the orchestrator re-summed the builder (19,689,333). Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, run `just decisions-audit --changed`, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing any decision or the brief.
- Re-running the 24-hour workflow, dispatching any workflow, or pushing a `fuzz-long/**` branch.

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

- **Branch / PR:** `verify/spec-025` (local, not pushed); reviewed PR https://github.com/jysf/lut-rs/pull/129, merged at `86ed709`
- **Completed at:** 2026-12-13
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at commit `86ed709`. The full run's evidence in `docs/fuzzing.md` was checked at `30e1c74`.

**Deviations judged:**
1. **`result=crash` plus a separate `crash_file=` line: a fair reading.** The summary prints the file in its CRASH line, as in trial 48951345130 (`crash-da39a3ee…`), and `crash_file=none` covers a failed run that left no artifact.
2. **`fuzz-long-short` edited after tests-first: a strengthening.** The diff `7c179a6..86ed709` changes only that case. It now takes the seconds from libFuzzer's `Done` line and requires the record to agree, so it kills a writer that stores the request. My M1c showed "record says 10 s fuzzed, libFuzzer's log says '11'". It loosens nothing.
3. **Five hand-copied jobs from an uncommitted generator: harmless.** I extracted chunks 2 to 5 and diffed them after normalising. They differ only in the chunk number (the job name, the step names, the warning texts, `FUZZ_CHUNK`, the artifact names) and in `needs`. Chunk 1 lacks only the download and carry steps.
4. **`summary` also fails when any chunk job failed: a strengthening.** It catches a memory-bound, lock or tier-1 failure that leaves a clean record. In the crash trial, the step "a chunk job failed" ran and was red.
5. **`actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333`:** `gh api repos/actions/download-artifact/git/ref/tags/v8.0.2` gives exactly that commit. The checkout SHA (v7.0.1) and the upload-artifact SHA (v7.0.2) also match their tags.

**Mutants.** I wrote my own patches with a perl script. Each ran against a copy of the tree, through a scratch self-test trimmed to the `fuzz-*` cases and kept outside the repository. No mutation touched the worktree.

| # | Family | Mutant | Case | Result |
|---|---|---|---|---|
| M1a | 1 | summary sums `requested_seconds` (builder's) | short | killed: control "TOO FEW SECONDS: 20 s fuzzed, 22 s required" |
| M1c | 1 | record writes the request as `fuzzed_seconds` (builder's) | short | killed: "record says 10 s, log says '11'" |
| M1e | 1 | off by one, `seconds + 1 < required` | short | killed: violation passed |
| M1b | 1 | seconds summed across all targets | short | **survived** (the case has one target) |
| M2a | 2 | `corpus_start` from the tier-1 `INFO:` line (builder's) | chain-broken | killed: control "starts from 70 files, chunk 1 ended with 951" |
| M2b | 2 | chain check removed (builder's) | chain-broken | killed: violation passed |
| M2c | 2 | chain compared with the previous `corpus_start` | chain-broken | killed: control failed |
| M3a | 3 | missing chunk skipped silently (builder's) | missing-chunk | killed: violation passed |
| M4a | 4 | crash looked for only in the last chunk (builder's) | crash | killed: wrong cause (MISSING, not CRASH) |
| M4b | 4 | crash recorded as `clean` (builder's) | crash | killed: record not `result=crash` |
| M4c | 4 | no record written on a crash (builder's) | crash | killed: record not `result=crash` |
| M4e | 4 | a later chunk's result overwrites every chunk's | crash | **survived** |
| M5a | 5 | a stats write failure ignored | crash | **survived** |
| M5d | 5 | the gate carries on after a crash in stats mode | crash | killed: "the planted panic did not fail the chunk" |

That is 15 mutants, 12 killed, and 7 of the builder's kills re-run (M1a, M1c, M2a, M2b, M3a, M4a, M4b/M4c).

**Accepted residue (stop rule: none lets a crash, broken chain, missing chunk or short total pass through the shipped code and workflow):**
- **M1b, cross-target seconds.** Killed by reading: every array in the summary is keyed by `(t, c)`. A two-target probe (`parse` at 100 s and `eval` at 99 s, 100 s required) fails `eval TOO FEW SECONDS` on the real code; the mutant passes both. The spec allows a kill by reading.
- **M4e, a crash overwritten by a later chunk.** Unreachable: the workflow does not fuzz a target after a chunk that did not end clean. Trial 48951345130 shows "parse_structured: chunk 1 did not end clean, so chunk 2 does not run". The real summary keys results by `(t, c)` and scans every chunk. A probe with a crash at chunk 2 of 3 prints `CRASH in chunk 2`.
- **M5a, write failure ignored.** A missing record makes the summary report MISSING, so the gap cannot pass as clean. On the real code, `FUZZ_STATS=/dev/null/x.stats` fails the gate with "cannot write FUZZ_STATS", and a non-numeric `FUZZ_CHUNK` is refused.
- **Family 5, flags in a chunk.** Killed by reading and by the logs. There is one `fuzz_target` function, and every chunk log of the full run shows `-max_total_time=17280 -max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048 -print_final_stats=1` followed by `memory_bound`.
- **Family 6, the workflow.** Killed by reading and by the trials:
  - `fail-fast: false` in all five jobs;
  - `if: ${{ !cancelled() }}` on chunks 2 to 5;
  - `timeout-minutes: 330`: the chunk jobs took 4 h 49 m to 4 h 50 m, so they fit with about 40 minutes to spare;
  - `summary` runs on `always()`;
  - in the crash trial, the other four targets finished all five chunks and the summary ran red.

**Re-measured independently:**
- **Red at `7c179a6`.** That tree's tests ran against the old script and gave `0 passed, 4 failed`. Each new case fails with "chunk 1 passed, but FUZZ_STATS wrote no record". That is the reason the spec gives: `FUZZ_STATS` and `fuzz-summary` do not exist yet.
- **On the host, at `86ed709`.** The 14 existing `fuzz-*` cases and the 4 new ones gave `18 passed, 0 failed, 0 skipped`, with REQUIRE_ALL=1.
- **Gate unchanged without `FUZZ_STATS`.** I ran `FUZZ_TARGETS=parse FUZZ_SECONDS=10` at `68502ff` and at `86ed709`. Both pass, and their command lines and memory_bound lines, normalised, are identical (17 lines each).
- `git diff 68502ff 86ed709 -- src/ tests/ fuzz/ decisions/ .github/workflows/ci.yml` is empty.
- Every action is pinned by SHA, the workflow has `permissions: contents: read`, it uses no secret, and no host name or user path is committed.
- `just validate`, `just decisions-index --check` and `just gates` pass. `just decisions-audit --changed 68502ff` flags DEC-002, DEC-012 and DEC-014. The change is consistent with all three: the gate stays the single definition, and the pins and flags are unchanged.

**Logs read:**
- **Full run 49021168841** (`workflow_dispatch`, `main`, `5bf01be`, 2026-12-12T20:15:58Z): 25 chunk jobs and the summary, all success.
  - Summary job 151224445939: its five lines match `docs/fuzzing.md` exactly (diffed).
  - The `parse` chain, from jobs 150782892320, 150873922890, 150953795006, 151035538154 and 151126090301:

    | Chunk | `INFO:` files at start | Files uploaded |
    |---|---|---|
    | 1 | 0 | 1608 |
    | 2 | 1608 | 12683 |
    | 3 | 12683 | 17399 |
    | 4 | 17399 | 19947 |
    | 5 | 19947 | 21501 |

  - Every chunk was `Done … in 17281 second(s)`, so 5 × 17281 = 86405.
  - The runs sum to 1,349,995,144 and the peak RSS was 714 MB, both as in the summary line.
  - Each chunk ran `ci/gates.sh fuzz` with the flags above, then `memory_bound` (all cases within the bound).
- **Crash trial 48951345130** (`fuzz-long/trial-crash`, failure):
  - Job 150559078180 shows a panic at `fuzz_targets/parse_structured.rs:20:20`, "deadly signal", and "fuzz: parse_structured failed (exit 1, crash-da39a3ee…)".
  - The artifacts include `crash-parse_structured-1` (242 bytes) and `stats-parse_structured-1`.
  - Chunk 2 job 150559826691 warned "chunk 1 did not end clean, so chunk 2 does not run".
  - Summary job 150562842126 printed `parse_structured CRASH in chunk 1 (crash-da39a3ee5e6b4b0d3255bfef95601890afd80709)`, and the other four targets `clean, 305 s in 5 chunks`.
- **Green trial 48951327412:** summary job 150562832627 shows all five targets clean at 305 s.
- **CI run 48958155936 on `3531a7e`:** gates self-test job 150580931893 passed all four `fuzz-long-*` cases, with `43 passed, 0 failed, 0 skipped`. Run 48953398869 on `6e21462` is green too.

**Text notes for ship (not blocking):**
- README line 44 still lists the 24-hour run as planned.
- STAGE-004 line 74 says "chained 6-hour jobs" and leaves `parse_structured` out of its target list.
- "About an hour of headroom" in `docs/fuzzing.md` is measured against the 6-hour cap. Against `timeout-minutes: 330` the measured margin is about 40 minutes.

### Cost self-report

- **Tokens (total):** 12,550,541 (transcript, re-summed by the orchestrator after the final report; the verifier's own figure was a floor of 11,994,219)
- **Estimated USD:** null
- **Duration (minutes):** about 75
- **Source of the number:** harness transcript (this subagent's JSONL, deduplicated by `message.id`, max `output_tokens`)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none in this verify cycle. I used `git archive 7c179a6` into the scratch directory instead of a detached worktree. It is the same tree, and it leaves no worktree to clean up.
- **Follow-up work identified:** none. The wording updates to README and STAGE-004 are listed for ship in `SPEC-025-ship.md`.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "Confirm each new case is red for its own reason" at `7c179a6`. Against the old script every case stops at the first missing record, so the cases' distinct causes cannot be reached there. The mutants show those causes instead.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would start the long self-test runs first and read the logs while they run, as I did here. I would also add the two-target probe to the mutant list from the start.

4. **Which kind of context problem was the worst one above?**
   — clarity
