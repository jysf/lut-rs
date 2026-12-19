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
  id: HANDOFF-085
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-19
  status: completed                # pending | accepted | completed | rejected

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: feat/spec-030-cold-read-cut
  pr: 153
  completed_at: 2026-12-19         # YYYY-MM-DD
  notes: "Verify round 1 at 0bd6b3d: PUNCH LIST, 5 items. tokens_total left null for the orchestrator to sum from this subagent's transcript (basis transcript). Main finding: the agents gate has no CI job and the self-test that holds its only CI run is skipped on docs-only PRs, which is every PR that touches AGENTS.md or guidance/ alone. Verify's read also misses AGENTS.md section 16 (confidence below 0.6) and section 9 (timeline markers)."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-085: Cold-read context cut for build and verify sessions (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-030` to `claude-opus-5-5` (acting as
verifier) for **verify round 1**. A Sonnet 5.5 builder did the build (HANDOFF-084), and the
orchestrator changed `just agents-section` afterwards. You did neither. Review cold.

This verify is also the first session to use the change under review. Start with the read it
prescribes, and report how it went.

## Context the Receiving Agent Needs

### Your first read (the change under review)

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole.
2. It tells you to run `just agents-section 6 12 13` and read the file it writes. Read that file
   with your file tool, not `cat`.
3. Then read `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-030-cold-read-context-cut-for-build-and-verify-sessions.md`. It was amended at build; search "Amended at build" and "added at build".
- **Build:** HANDOFF-084, including the orchestrator's deviation under "Deviations from spec". Treat its claims as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/153, against `main`. The whole build is `git diff origin/main...HEAD`. The orchestrator's change is commit `1a8ff41`.
- **Code and text:**
  - `ci/agents-section.sh`, the `agents-section` recipe in `app.just`;
  - `gate_agents` and `agents_cycle` in `ci/gates.sh`;
  - the eight `agents-*` cases in `ci/gates-selftest.sh`;
  - `guidance/cycles/build.md`, `guidance/cycles/verify.md`;
  - `AGENTS.md` §15 and §17;
  - `CLAUDE.md`, `FIRST_SESSION_PROMPTS.md` (Prompts 3, 3h and 4);
  - `docs/decisions/DEC-004-subagent-execution-mode.md`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.

### Decisions and constraints

- `DEC-004` (the delegation DEC in `docs/decisions/`), `DEC-012`. `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Verbatim move.** Show with `diff` that each moved body equals `git show origin/main:AGENTS.md`'s §15 "During **build**" and "During **verify**" bodies. Show that `git diff origin/main -- AGENTS.md` holds only the two pointers and the §17 line.
2. **No rule lost.** Every rule a build or verify session needed under the old read is reachable from its cycle file: the moved body, the named sections, or the two guidance files. Name any rule in an `AGENTS.md` section that the cycle files do not name but a session of that cycle needs. That is the main risk of this spec.
3. **`just agents-section`:** the written file equals the sections whole; no argument exits 2; an unknown section exits 1 and leaves no file; a non-numeric argument is refused. Say whether writing under `target/` is safe when a build and a verify session share a worktree.
4. **The `agents` gate:** each of the eight cases fails for its own named cause. Rebuild the nearest wrong behaviour of at least three of them and show the case catches it. Look for a way the gate passes while a session's read is wrong, for example a cycle file whose sections line is not the one a session follows.
5. **No regressions:**
   - `just gates` passes.
   - `REQUIRE_ALL=1 just gates-selftest` passes 78 of 78. It is slow: log it to the scratchpad and wait for it.
   - `just validate` and `just decisions-index --check` pass.
   - Read CI on #153 if it has reported.
6. **Docs against code:** the pointers in `CLAUDE.md`, `FIRST_SESSION_PROMPTS.md` and DEC-004 match the files and the recipe. The spec's amended Outputs and Failing Tests match the code.
7. **Decision drift:** run `just decisions-audit --changed main`.
8. **Your own cold read:** what you read, whether it was enough to do this verify, and anything you had to look up in `AGENTS.md` beyond it.
9. **Verdict:** exactly one of:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST (numbered, each with its input, and whether it is in code, tests or text);
   - ❌ REJECTED.

## Out of Scope

- Fixing anything, merging, or changing the PR.
- Rewording the moved rules, design and ship rules, the template's own files, and the token measurement (the orchestrator did that).

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict; do not open a PR or push.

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

- **Branch / PR:** `feat/spec-030-cold-read-cut`, https://github.com/jysf/lut-rs/pull/153, reviewed at `0bd6b3d`.
- **Completed at:** 2026-12-19
- **All acceptance criteria met?** All the spec's listed acceptance checks pass. The punch list
  below is about gaps they do not cover (the measured token cut is the orchestrator's).
- **For `verify`:** ⚠ PUNCH LIST (5 items).

**Contract evidence** (scratch logs are under `/private/tmp/claude-501/s/948065006017/scratchpad/verify030/`):

1. **Verbatim move: holds.** The body of each §15 subsection in `git show origin/main:AGENTS.md`
   runs from the heading to the next `##`/`###`, outer blank lines trimmed (31 lines for build,
   50 for verify). Each was diffed against the text under the `## <Cycle> rules (moved …)`
   heading in its cycle file, and both diffs are empty. `git diff origin/main -- AGENTS.md`
   removes 74 non-blank lines, all of them the two bodies, and adds only the two 3-line pointers
   and the §17 line.
2. **No rule lost: two gaps (items 2 and 3).** All the moved bullets are present. Under the old
   read, a session also saw rules from sections that its cycle file now leaves out:
   - **§16**, the verify-phase rule: a decision at confidence below 0.6 is a yellow flag.
   - **§9**, "Discipline for executors": mark the timeline `[~]`, then `[x]` or `[?]`.
   - **§11**, the coding conventions, for verify.

   Prompts 3 and 4 still carry the §9 and §16 rules, but the delegated Prompt 3h and the cycle
   files do not. The §4 cost method is still reachable: the handoff template's `handback:`
   comments carry it.
3. **`just agents-section`: holds.**
   - **The written files match an independent extraction:** `6 12 13`, `5 6 11 12 13`, and `17`
     (which runs to the end of the file) were each compared with `sed -n` line ranges, and `cmp`
     found them equal.
   - **Bad arguments:** no argument exits 2 with the usage line. `99` and `6 99` exit 1 and leave
     no file, and so do the non-numeric arguments `x`, `1.5` and `06`. `../x` exits 1 on a
     redirect error and leaves no file. `1` matches only §1, not §15 to §17.
   - **Sharing `target/`:** this is safe in a worktree that a build and a verify session share.
     They write different files (`-5-6-11-12-13` and `-6-12-13`). `target/` is ignored by git and
     left out of the self-test copies. The only overlap is the `agents` gate, which rewrites both
     files on every run with the same bytes. `cargo clean` deletes them, and running the recipe
     again brings them back.
4. **The `agents` gate: each case is red for its own cause, with three survivors (item 4).**
   - **The builder's five nearest-wrong gates, plus two more:** I rebuilt all seven in scratch
     copies and ran the eight agents cases with the real harness. Each was caught:
     - checking only the build file is caught by `missing-cycle-file` and `unknown-section`;
     - a regex that accepts no numbers is caught by `no-sections-line`, which reports a different
       reason;
     - checking only the first number is caught by `unknown-section`, which also reports a
       different reason;
     - checking the pointer only is caught by `rules-regrown`;
     - a budget that counts only the cycle file is caught by `over-budget`;
     - removing the recipe check is caught by `recipe-prints`;
     - removing the `cmp` is caught by `write-differs`.
   - **Survivors:** the self-test stays green under each of these:
     - a `rules-regrown` limit of 5 or 7 lines;
     - no pointer-path check at all;
     - a budget comparison against 70,000.

     On real inputs, the real gate goes red and each mutant stays green:
     - 2 rule lines under the pointer;
     - a pointer reworded without its path;
     - 1,200 `# pad` lines, which make the read 41,910 bytes.
   - **Residue:**
     - `-gt` to `-ge` differs only at exactly 38,000 bytes, which is unlikely in a real file.
     - Dropping the `found` term is equivalent. Paired with a deleted heading, `pointed=0` still
       fails with the same message.
   - **Ways the gate passes while a session's read is wrong:** these go under follow-ups, because
     the spec's contract does not ask the gate to catch them.
     - `build.md` with its whole `## Build rules` body deleted passes (32,769 bytes).
     - A decoy line `just agents-section 6` placed before the fenced line in `verify.md` passes.
       The gate measures 23,748 bytes, but a session follows `6 12 13`.
     - The build line changed to `6`, while the prose still names `target/agents-section-5-6-11-12-13.md`,
       passes.
5. **No regressions: all pass locally, but CI never runs the gate on a docs-only PR (item 1).**
   - `just gates` exits 0, with `agents: build cold read 34710 bytes in 4 files; verify cold read 31837 bytes in 4 files`.
   - `REQUIRE_ALL=1 just gates-selftest`: 78 passed, 0 failed, 0 skipped (`selftest.log`).
   - `just validate` and `just decisions-index --check` pass.
   - CI on #153 at `0bd6b3d`: every finished job passed. `fuzz` and `gates self-test` were still
     pending when I last read it.
   - **There is no `gate agents` job in CI** (item 1).
6. **Docs against code: they match, with stale spec text (item 5).** The pointers in `CLAUDE.md`,
   Prompts 3, 3h and 4, and DEC-004 name the right files and the right recipe.
7. **Decision drift.**
   - `just decisions-audit --changed main` flags DEC-002, DEC-012 and DEC-014, but local `main`
     is behind `origin/main` and carries #152's `ci.yml` change.
   - Against `origin/main` it flags only DEC-012 and DEC-014, and both fit the change, with one
     exception. DEC-012 says a gate's command, its CI job and its red case share one definition,
     and `agents` has no CI job (item 1).
   - No referenced decision is below confidence 0.6 (DEC-012 0.9, delegation DEC-004 0.7).
8. **Cold read: see the reflection.**

**Punch list:**

1. **Code (CI): the `agents` gate does not run in CI on the PRs that can break it.**
   - **What is wrong:**
     - `.github/workflows/ci.yml` has one job per `all` gate, but none for `agents`.
     - The gate's only CI run is the `agents-control` case inside `gates-selftest`.
     - `ci/slow-gates-needed.sh` classes `guidance/*` and top-level `*.md` (so `AGENTS.md`) as
       docs-only, and on docs-only PRs it skips the self-test.
   - **Input:** a PR that adds only 2 rule lines under §15 "During build", or 4 KB to
     `guidance/toolchain-brief.md`. CI gives it `slow=false`, the gate never runs, and the PR is
     green.
   - **Also stale:** the script's comment that the gates do not read those paths.
   - **Fix:** add a fast `gate agents` job (sh and awk only), or class `AGENTS.md`,
     `guidance/cycles/*`, `guidance/toolchain-brief.md` and `guidance/constraints.yaml` as slow.
     The spec lists workflows as a non-goal, so the job needs a spec amendment.
2. **Text (cycle files): two rules that the old whole-file read gave a delegated session.**
   - **The rules:**
     - §16's verify-phase yellow flag (a decision at confidence below 0.6) is missing from
       verify's read.
     - §9's executor discipline (timeline `[~]`/`[x]`/`[?]`) is missing from both reads.
   - **Input:** a session started from Prompt 3h, which names only the cycle file and the handoff.
   - **Fix:** add `9 16` to verify's sections line and `9` to build's, or name the two rules in
     the cycle files. Adding both sections keeps verify at about 34.1 KB and build at about
     36.2 KB, under 38,000. Update the prose file name in each cycle file as well.
3. **Text (`verify.md`, recommended): add §11.**
   - **Why:** a verifier reviewing a Rust change needs the coding conventions:
     - no wildcard imports, and `core`/`alloc` only;
     - no dead code;
     - "Ship the reader with the field", which AGENTS.md names as the template's most recurring
       defect.
   - **Cost and budget:** about 2.6 KB, and verify stays under budget even with items 2 and 3
     together (about 36.7 KB).
   - **Status:** the design excluded §11 on purpose, so this one is the orchestrator's call.
4. **Tests (`ci/gates-selftest.sh`): pin the margins.** Three gate faults leave the self-test
   green:
   - `agents-rules-regrown` inserts 5 lines (8 non-blank in all, against a limit of 4), so limits
     of 5 to 7 survive. It should insert 2 lines, the just-over count.
   - No case removes the pointer path, so dropping that check survives. It needs a case that
     rewords the pointer without the path.
   - `agents-over-budget` pads by 40,000 bytes (about 74.7 KB), so a comparison against 70,000
     survives. It should pad to just over 38,000.

   Each input is listed under evidence item 4.
5. **Text (spec and docs): stale after the build amendment.**
   - **The spec's "Not self-test cases":**
     - It says `agents-section 6 99` prints §6, but the recipe now writes nothing for `6 99`.
     - It says `15` prints §15, but the recipe writes a file and prints only its path.
   - **The spec's "Where they run"** says "all six cases"; there are eight.
   - **The spec's Outputs list of gate failure causes** leaves out the two causes added at build:
     the recipe not writing a file, and the file differing.
   - **DEC-004's amendment** says rule 5's text sat in "During build" and "During verify", but
     only the build body carried it.
   - **`guidance/toolchain-brief.md`'s header** still points at "AGENTS.md §15 'During build'".

### Cost self-report

- **Tokens (total):** null. The orchestrator sums it from this subagent's transcript (basis `transcript`).
- **Estimated USD:** null
- **Duration (minutes):** about 75, most of it waiting for the self-test.
- **Source of the number:** none available inside the session; transcript sum by the orchestrator.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. Local `main` was stale, so I also ran
  `decisions-audit --changed origin/main`.
- **Follow-up work identified:**
  - Make the `agents` gate guard the cycle files themselves. It should check:
    - that the moved body is present (the hash or line count of the `## <Cycle> rules` block);
    - that the sections line is the fenced one;
    - that the prose file name matches it.
  - The signal `template-per-cycle-read-files` at ship, as the spec says.
  - This is old text, not from this spec: Prompt 4 still tells verify to append to
    `cost.sessions` itself, against `verify.md`'s "not `cost.sessions`".

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Very little. The prescribed read covered the verify rules, mutation-pass method, commands, testing and git
   conventions. I found the §16 yellow-flag rule and the §9 timeline rule only by reading the rest
   of `AGENTS.md` for contract item 2. The cold read alone would not have told me to check
   decision confidence. Reading the written file with the Read tool worked: 152 lines, nothing cut.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-012's one-definition rule (gate, CI job, red case), together with DEC-010's docs-only
   skip of the slow jobs. Those two together decide whether the gate runs in CI at all.

3. **If you did this task again, what would you do differently?**
   — I would run the margin mutants (just-over limits) together with the builder's nearest-wrong
   set from the start. An agents-only harness made from the self-test's own functions runs all
   eight cases in seconds.

4. **Which kind of context problem was the worst one above?**
   — actionability
