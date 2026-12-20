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
  id: HANDOFF-087
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-030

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4476109               # REAL combined count — what cost-audit reads
  estimated_usd: 2.63              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 27
  branch: feat/spec-030-cold-read-cut
  pr: 153
  completed_at: 2026-12-19               # YYYY-MM-DD
  notes: "Verify round 2 at 9e6ab42: APPROVED. Orchestrator re-summed the full subagent transcript (40 message ids, largest output_tokens each; the verifier reported a 3,924,192 floor taken before its handback commit) at Opus 5.5 rates. Duration is the harness figure (1,607,657 ms)."
  synced_at: 2026-12-19
---

# HANDOFF-087: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-030` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-085) returned a five-item punch list. A
Sonnet 5.5 builder did the rework (HANDOFF-086), and the orchestrator fixed one leftover
comment in `app.just` afterwards (commit `bf19b32`). You did none of this. Review cold.

This verify again uses the change under review as its own first read. Report how it went.

## Context the Receiving Agent Needs

### Your first read (the change under review)

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole.
2. It tells you to run `just agents-section 6 9 11 12 13 16` and read the file it writes.
   Read that file with your file tool, not `cat`.
3. Then read `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-030-cold-read-context-cut-for-build-and-verify-sessions.md`. Read its "## Round 2 (verify round-1 punch list, HANDOFF-085)" section: it lists the five items and what done means for each.
- **Round 1 verdict:** HANDOFF-085's Handback (the punch list and its inputs).
- **Rework:** HANDOFF-086, including "Deviations from spec". Treat its claims as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/153, against `main`. The round-2 change is `git diff 7c6e808..HEAD` (round 1 ended at `ca5ceca`); the whole spec is `git diff origin/main...HEAD`.
- **Code and text:** the new `agents` job in `.github/workflows/ci.yml`; `gate_agents` and `agents_cycle` in `ci/gates.sh`; the `agents-*` cases in `ci/gates-selftest.sh`; `guidance/cycles/build.md` and `verify.md`; the `agents-section` recipe in `app.just`; `guidance/toolchain-brief.md`'s header; `docs/decisions/DEC-004-subagent-execution-mode.md`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.

### Decisions and constraints

- `DEC-004` (the delegation DEC in `docs/decisions/`), `DEC-012`. `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each punch item closed.** For each of the five round-1 items, show from the tree (not the handback) that it is fixed, or say what is left:
   1. the `agents` gate runs in CI on every change, including a docs-only one; check the job with `actionlint` and read its result on #153 if it has reported;
   2. the build read reaches §9's timeline markers and the verify read reaches §9 and §16's confidence rule;
   3. the verify read reaches §11;
   4. the three tightened self-test cases and the new `agents-pointer-removed` case: rebuild the wrong behaviour each one targets (at least the raised limit, the larger-read margin and the missing pointer path) and show the case catches it;
   5. the stale text in the spec, DEC-004 and the toolchain brief.
2. **No rule lost, again.** With the new section sets, name any rule a build or verify session needs that its cycle file still does not reach. Name any section now read that the session does not need, if it costs more than it is worth.
3. **Budget margin.** Both reads are near the 38,000-byte limit. Report the gate's pass line and say whether the margin is a risk for the next edit to `AGENTS.md`.
4. **No regressions:**
   - `just gates` passes.
   - `REQUIRE_ALL=1 just gates-selftest` passes 79 of 79. It is slow: log it to your scratch directory and wait for it. Do not edit the tree while it runs.
   - `just validate` and `just decisions-index --check` pass.
5. **Decision drift:** run `just decisions-audit --changed main`.
6. **Your own cold read:** what you read, whether it was enough to do this verify, and anything you had to look up in `AGENTS.md` beyond it.
7. **Verdict:** exactly one of:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST (numbered, each with its input, and whether it is in code, tests or text);
   - ❌ REJECTED.

   Weaknesses that round 1 did not ask to fix and that need no change before ship go under "Follow-up work identified", not the punch list.

## Out of Scope

- Fixing anything, merging, or changing the PR.
- Rewording the moved rules, design and ship rules, the template's own files, and the token measurement.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict. Commit only this handoff and, if your verdict is ✅, the spec's verify timeline line; do not push or change the PR.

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

- **Branch / PR:** `feat/spec-030-cold-read-cut`, https://github.com/jysf/lut-rs/pull/153, reviewed at `9e6ab42`.
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** yes. All five round-1 items are fixed in the tree, and every round-2 check passes.
- **For `verify`:** ✅ APPROVED at `9e6ab42`.

**Contract evidence** (logs under `/private/tmp/claude-501/s/948065006017/scratchpad/verify030r2/`):

1. **Punch items.**
   1. **CI job: fixed.** `.github/workflows/ci.yml` has the job `agents`, named `gate agents (build and verify cold reads)`. It uses a pinned checkout and one step, `./ci/gates.sh agents`, with no `if:` and no `needs:`. The workflow has no `paths` filter, so the job runs on docs-only PRs too. `actionlint` exits 0. On #153 at `9e6ab42`, job 156005003967 succeeded. I read its log through `gh api .../actions/jobs/<id>/logs` (`ci-agents-job.log`). It ran `./ci/gates.sh agents` and printed the same pass line as on the host: `agents: build cold read 36165 bytes in 4 files; verify cold read 36693 bytes in 4 files`. So CI's awk agrees with BSD awk. Round 1's inputs now fail the real gate (scratch copies `r-*`): two rule lines under "During build" fail with `holds rules again`, and 4,096 bytes added to the brief fail with `the build cold read is 40261 bytes, over its 38000-byte budget`.
   2. **§9 and §16: fixed.** build.md's line is `just agents-section 5 6 9 11 12 13`, and verify.md's is `just agents-section 6 9 11 12 13 16`. The prose file names match. My own verify read contained §9's `[~]`/`[x]`/`[?]` discipline and §16's rule that confidence below 0.6 is a yellow flag.
   3. **§11 for verify: fixed** (the same line as item 2).
   4. **Self-test cases: fixed.** I rebuilt each fault in a copy of `git archive HEAD` and ran the ten `agents` cases with the real harness functions (`mutate.sh`, `run-<mutant>.log`). The unmutated tree passes 9 of 9. Each fault is caught as follows:
      - limit 5 (`[0-5]`): `agents-rules-regrown` fails with "passed on the violation";
      - limit 7: caught the same way;
      - no path check (`[01]`): `agents-pointer-removed` fails;
      - a path check for verify only: `agents-pointer-removed` fails;
      - budget compared against `AGENTS_READ_BUDGET + 1`, with the message unchanged: `agents-over-budget` fails;
      - budget compared against 70,000: caught the same way.

      Accepted residue:
      - `-gt` changed to `-ge` survives. It differs only at exactly 38,000 bytes, as in round 1.
      - A path check for build only survives, because the pointer case edits only the build pointer. The real gate fails when the verify pointer is reworded without its path. Making the mutant needs a cycle-specific branch in code that is shared by both cycles, so I counted it as exotic and listed it under follow-ups.
   5. **Stale text: fixed.** The spec's "Not self-test cases" now describe the written file and the `no section 99` error. "Where they run" now says "all the cases". The Outputs list now has the two causes added at build. DEC-004's amendment now says only "During build" held the rule 5 text; `git show origin/main:AGENTS.md` has no "toolchain" in the verify body. The brief's header now points at `guidance/cycles/build.md`. The comment in `app.just` shows the new line, and `git grep` finds no stale section line outside the handoffs and the spec.
2. **No rule lost.** Both reads now reach §9, and verify reaches §11 and §16. The cost method is in the handoff template's `handback:` comments, and §15's moved bodies are in the cycle files. One gap is left: §11 says "LUT/colour terms as in the glossary", but neither read includes §14 (1,105 bytes). Adding it would leave verify about 200 bytes under budget. I put it under follow-ups, since it is not a rule. Some text is read but probably not needed: §13's "Delegated execution" (about 3 KB of the 5,088-byte §13) is mostly for the coordinator. It is worth less than it costs, but it is not harmful.
3. **Budget margin.** The pass line is `agents: build cold read 36165 bytes in 4 files; verify cold read 36693 bytes in 4 files`. That leaves 1,835 bytes for build and 1,307 for verify. Any edit to §6, §9, §11, §12 or §13, the brief or the constraints that adds more than about 1.3 KB will fail the gate. The failure is loud, not silent, but it is a real risk for the next edit: a new constraint entry runs about 600 to 900 bytes, and a new toolchain-brief section is often more than 1.3 KB.
4. **No regressions.**
   - `just gates` exits 0 (`gates.log`).
   - `REQUIRE_ALL=1 just gates-selftest` reports `79 passed, 0 failed, 0 skipped`, exit 0 (`selftest.log`).
   - `just validate` and `just decisions-index --check` pass.
   - On #153 at `9e6ab42`, every finished check passed. `fuzz` and `gates self-test` were still in progress when I read them.
5. **Decision drift.** `just decisions-audit --changed main` gives the same result as against `origin/main`, because local `main` is behind. It flags DEC-002 (0.85), DEC-012 (0.9) and DEC-014 (0.8). DEC-002 now matches through `.github/workflows/**`: the new job installs no toolchain and changes no MSRV or target, so it is consistent with DEC-002. DEC-012's "one definition, run the same way locally and in CI" now holds for `agents`. For DEC-014, nothing in the fuzz job changed. The spec references DEC-004 (`decisions/` 0.8, delegation DEC 0.7) and DEC-012. None is below 0.6.
6. **Cold read: see the reflection.**

### Cost self-report

- **Tokens (total):** 4,476,109, re-summed by the orchestrator from the full transcript (input 84, cache creation 271,010, cache read 4,182,863, output 22,152). The verifier's own figure was a 3,924,192 floor taken before the handback commit.
- **Estimated USD:** 2.63, at Opus 5.5 rates (orchestrator)
- **Duration (minutes):** 27, from the harness (the verifier estimated about 40)
- **Source of the number:** the subagent transcript (`agent-a62dd78b7d3eb2e97.jsonl`). Each `message.id` is counted once, with its largest `output_tokens`.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none.
- **Follow-up work identified:**
  - Round 1's three follow-ups still stand (an empty `build.md` rules body, a decoy `just agents-section` line, a stale prose file name).
  - `agents-pointer-removed` covers only the build pointer. A verify twin would pin the remaining case.
  - Consider adding §14 (glossary) to the reads, or cutting §13's coordinator-only text, to win back margin. The current margin is 1.3 KB on verify.
  - The spec's Acceptance Criteria still name `just agents-section 5 6 11 12 13` in the token-cut probe and "78 cases" in No regressions. These are round-1 text. The orchestrator's token probe should be re-run with the new lines, because the reads grew from 34,710 to 36,165 bytes for build and from 31,837 to 36,693 bytes for verify.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. The handoff named every file, and the round-2 section gave each item's input and what done means. I had to work out a fast way to run only the agents cases. Splicing lines 1-170 and 580-658 of `ci/gates-selftest.sh` worked.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-002, which `decisions-audit` now flags through `.github/workflows/**`. It is consistent with the change.

3. **If you did this task again, what would you do differently?**
   — Start the full self-test and `just gates` first, and do the reading and mutation work while they run. That is roughly what I did, and it saved most of the wait.

4. **Which kind of context problem was the worst one above?** — none

**Cold read.** My first read was `guidance/cycles/verify.md`, then the file `just agents-section 6 9 11 12 13 16` writes (14,599 bytes, read with the file tool), then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`. That was enough for this verify. I did not read `AGENTS.md` whole. I grepped it only for the two §15 pointers, which are evidence for item 4, and for its section headings and sizes, to judge item 2. The cycle file's mutation-pass rules and the `gh api .../logs` rule were the parts I used most. §16's 0.6 rule made me check confidences.
