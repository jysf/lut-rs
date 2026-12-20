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
  id: HANDOFF-089
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: completed                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-003

project:
  id: PROJ-002
  stage: STAGE-XXX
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
  tokens_total: 7295927           # REAL combined count — what cost-audit reads
  estimated_usd: 3.00               # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 38
  branch: patch/patch-003-gates
  pr: null
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "Verify at 0238242 (code at 403231b): PUNCH LIST, one item in tests. tokens_total re-summed by the orchestrator from the full transcript (57 message ids, largest output_tokens each; input 114, cache creation 160,890, cache read 7,096,163, output 38,760) at Opus 5.5 rates; the verifier estimated 3,000,000. Duration from the harness (2,260,882 ms)."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-089: Agents gate residue, budget 42000, package checkout untouched

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-003` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. A Sonnet 5.5 builder did the patch pass
(HANDOFF-088). You did neither the design nor the build. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It tells you to run
   `just agents-section 6 9 11 12 13 16` and read the file that command writes, with your file
   tool, not `cat`.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch:** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-003-agents-gate-residue-budget-42000-package-checkout-untouched.md`. Its Problem, Decision, Fix, Failing Tests and Verification sections are the contract.
- **Build:** HANDOFF-088 and its handback, including "Deviations". Treat its claims as claims, not evidence. Two deviations to judge:
  - the decoy fixture is an *indented* line;
  - the name check runs after the section and pointer checks.
- **The change:** `git diff a2beae1..403231b`. The design is `a2beae1`. `6ccca68` is cost only.
- **Code:**
  - `ci/gates.sh`: the `agents` header comment, `AGENTS_READ_BUDGET`, `agents_cycle`, `gate_agents`;
  - `ci/gates-selftest.sh`: the `agents-*` cases and `run_package_checkout_untouched`;
  - `ci/agents-section.sh`;
  - `guidance/cycles/build.md` and `guidance/cycles/verify.md`, as the gate's input.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.

### Decisions and constraints

- `DEC-012`; `test-before-implementation`, `public-friendly-content`. The budget of 42,000 bytes is the user's decision (2026-12-20). Do not re-open it.

## Expected Deliverables — the verify contract

1. **Each gap closed.** For each of the five `agents` gaps and the `package` checkout case in the patch's Problem section, show from the tree that it is closed. Do not rely on the handback.
2. **Adversarial.** Rebuild at least four wrong behaviours in a copy and show the named case catches each one. Include the `-ge` budget and a `package` gate that edits the checkout. Judge the two deviations: is the indented decoy the right fixture, and does the check order leave a hole?
3. **Find another way through.** Look for a cycle file the session would misread that still passes the gate. Examples:
   - a sections line inside a fenced block other than the one the header names;
   - a rules body padded with 20 blank-looking or irrelevant lines.

   Say whether each way through is worth fixing now or is residue.
4. **No regressions.**
   - `just gates` passes.
   - `REQUIRE_ALL=1 just gates-selftest` passes 85 of 85, logged to your scratch directory. Run it once; do not edit the tree while it runs.
   - `just validate` passes.
   - The pass line is unchanged.
   - Run `actionlint` if the workflows changed.
5. **Text against code.**
   - The gate's header comment and messages match the code.
   - No live `38000` or `38,000` remains in code or in current docs. Records in `specs/done/`, `handoffs/`, `CHANGELOG.md`, `guidance/signals.yaml`, the closed STAGE-005 file and the SPEC-030 build prompt are history and stay.
6. **Your own cold read:** what you read, and whether it was enough.
7. **Verdict:** exactly one of:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST (numbered, each with its input, and whether it is in code, tests or text);
   - ❌ REJECTED.

   Weaknesses that need no change before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- The 42,000 budget decision. `AGENTS.md` and the moved rules.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict. Commit only this handoff; do not push or open a PR.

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

- **Branch / PR:** `patch/patch-003-gates`, no PR yet (the orchestrator opens it). Reviewed at `0238242`; the code is `403231b`.
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** No, one gap in the tests. The code does what the patch asks. But no self-test case tells the patch's "every mention must equal it" rule apart from a check that only asks "is the real name present?". See punch list item 1.
- **For `verify`:** ⚠ PUNCH LIST, one item, in the tests.

**Punch list**

1. **Tests (`ci/gates-selftest.sh`): pin "every mention must equal it".**
   - **The survivor.** A rewritten name check passes all 85 cases. It looks for other mentions only when the real name is missing (`/private/tmp/.../verify-p3/presentonly2.pl`). `agents-stale-file-name` still passes against it, because that fixture removes the real name, so the survivor reports the same message.
   - **The input it lets through.** Keep `verify.md`'s real name and add the line ``If it is missing, read `target/agents-section-6-12-13.md` from the last run.``. The gate at `403231b` fails with `names target/agents-section-6-12-13.md but its sections line writes target/agents-section-6-9-11-12-13-16.md`. The survivor passes with a 36,771-byte verify read.
   - **Why it is on the list.** A real cycle file can contain this input: two mentions with only one updated, or a fallback note. The design's margin claimed `agents-stale-file-name` catches a present-only check. It does so only by the wording of the message, and a variant that keeps the wording survives.
   - **The fix.** Add one case, for example `agents-stale-file-name-extra`. It keeps the real name and adds a second mention of `target/agents-section-6-12-13.md`, and must fail with `names target/agents-section-6-12-13\.md but its sections line writes`. Show it red against the present-only variant. That makes 86 cases. No code change.

**Evidence by contract item.** The logs are in the scratch directory `verify-p3/`. Nothing there is committed.

1. **Each gap is closed. Checked at the tree, not from the handback.**
   - **Empty rules body.** `agents_cycle` counts the non-blank lines under the exact `## Build|Verify rules (moved from AGENTS.md §15, SPEC-030)` heading up to the next `## ` line, with a floor of 20. Today build has 29 and verify has 45, as the comment says.
   - **Decoy line.** Any line matching `^[[:space:]]*just agents-section` is counted, and the count must be 1.
   - **Stale file name.** `written` comes from `ci/agents-section.sh --write`, as the patch asked. Every `target/agents-section-[0-9-]*\.md` mention must equal it, and `none` is reported when it is missing.
   - **Verify twin.** `agents-pointer-removed-verify` exists.
   - **Budget pinned on both sides.** `agents-at-budget` passes at exactly 42,000 bytes, and `agents-over-budget` fails at 42,001.
   - **Package.** `run_package_checkout_untouched` compares the copy's `Cargo.toml` byte for byte after `sh ci/gates.sh package`.
2. **Adversarial.** 11 mutants, each built in a `git archive HEAD` copy and run through the self-test trimmed to the named cases.
   - `-ge` in place of `-gt`: killed by `agents-at-budget`.
   - Budget of 42,001: killed by `agents-over-budget` ("passed on the violation").
   - Rules floor of 19: killed by `agents-rules-body-short`.
   - Rules check removed: killed by `agents-rules-body-short`.
   - Count only the strict form: killed by `agents-decoy-line`.
   - Count check removed: killed by `agents-decoy-line`. My first version of this mutant hit an unrelated `$lines` check at line 85 and survived. Retargeted to the agents check, it was killed.
   - Name check removed: killed by `agents-stale-file-name`.
   - Present-only, as the patch wrote it: killed, but only by the message (it reports `names none`).
   - Present-only, keeping the message: **survives** (punch list item 1).
   - Pointer check made for build only: `agents-pointer-removed` passes, and `agents-pointer-removed-verify` kills it.
   - `package` gate that also appends a line to the checkout's `Cargo.toml`: killed by `package-checkout-untouched` ("the gate changed the checkout's Cargo.toml").
3. **The two deviations.**
   - **The indented decoy is the right fixture.**
     - The fixture as the table gave it (`just agents-section 6` at column 0) cannot tell a gate that counts only the strict form from the real one: both see two lines.
     - The indented fixture kills a count of the strict form only, a count missing `[[:space:]]*`, and a missing count.
     - A decoy at column 0 is still caught: it raises any count to 2. So nothing is lost.
   - **The check order leaves no hole.**
     - The name check needs `written`, so it has to follow `--write`, and that needs the sections to exist.
     - Each check returns on failure, so the order only decides which message is reported. I paired faults to confirm it:
       - stale name alone gives the names message;
       - stale name plus a removed verify pointer gives the pointer message;
       - stale name plus 5 rule lines gives the names message;
       - 5 rule lines alone give `has 5 rule lines`.
     - Every fault is reported when it is alone.
4. **Other ways through.** Each was a probe in a copy of HEAD; "the gate passes" means it passes at `403231b`.
   - **An inline decoy in prose.** ``First run `just agents-section 6` and read only that.`` The gate passes.
   - **Other decoy forms.** A `$ just agents-section 6` prompt in its own fence, a `- just agents-section 6` list item, and a bare `sh ci/agents-section.sh --write 6` line. The gate passes all three.
   - **The real line in a different fence.** It moves into a ```` ```text ```` fence labelled "old example; do not run it". The gate passes.
   - **A padded rules body.** 20 `.` lines, 20 non-breaking-space lines (blank to the eye), or the whole body inside an HTML comment. The gate passes all three.
   - **A name with a suffix or another directory.** `…16.md.old`, or `out/…16.md` with the real name kept in an aside. The gate passes both.
   - **A trailing space on the real line.** The gate fails with "no line". It fails closed, which is correct.
   - **Judgment:** all of these are residue, and none needs a fix before ship.
     - Each decoy is outside the line form the patch defined, and the session is told to run the fenced command.
     - The padding takes a deliberate adversary.
     - The suffix and directory cases are exotic.
     - The inline decoy is the most plausible. It goes under follow-ups.
5. **No regressions.**
   - `just gates` exits 0.
   - `REQUIRE_ALL=1 just gates-selftest` gives `85 passed, 0 failed, 0 skipped`, exit 0. It ran once, logged to `verify-p3/selftest.log`, and the tree was unchanged while it ran.
   - `just validate` exits 0: 32 artifacts.
   - The pass line is unchanged: `agents: build cold read 36165 bytes in 4 files; verify cold read 36693 bytes in 4 files`.
   - `actionlint` exits 0. No workflow changed.
   - `just decisions-audit --changed main` flags DEC-012 and DEC-014, as advisories. The change is consistent with DEC-012: one gate script and a self-test that shows each case red. It touches no fuzz code.
6. **Text against code.**
   - The header comment lists the three new causes in code order. The prose "more than one line starting `just agents-section` in any form" matches `^[[:space:]]*just agents-section`, leading space included.
   - "build has 29, verify 45" is true.
   - The budget arithmetic is right: 42,000 / 2.2 ≈ 19,100 tokens, and 42,000 − 36,693 = 5,307 bytes.
   - The messages match the patch's wording.
   - No live `38000` or `38,000` remains. The ones left are history: `guidance/signals.yaml` (the signal summary), the closed STAGE-005 file, the SPEC-030 build prompt, and PATCH-003's own Problem section. The rest are `tests/corpus` numbers.

### Cost self-report

- **Tokens (total):** 7,295,927, re-summed by the orchestrator from the transcript (the verifier estimated 3,000,000).
- **Estimated USD:** 3.00, at Opus 5.5 rates (orchestrator).
- **Duration (minutes):** 38, from the harness (the verifier estimated 60).
- **Source of the number:** estimate. The harness exposes no count to the session.

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none in the verify. My mutant harness trims `ci/gates-selftest.sh` in scratch copies. The tree ends at HEAD plus this handoff.
- **Follow-up work identified:**
  - **Inline decoy (residue).** The count could match `just agents-section [0-9]` anywhere on a line, not only at its start. Today's prose never names the recipe, so that would count 1 today. Signal `agents-gate-residue` could carry it.
  - **Padded rules body (residue).** A floor counts lines, not rules. The real fix would compare the moved rules with a recorded digest. Probably not worth it.
  - **A harness wording nit.** `run_control` with a setup function reports "did not pass on the unmodified copy", though the setup has modified the copy. This predates the patch; one word to fix whenever the file is next touched.
  - **The builder's reflection is inconsistent.** Q1 says "none" while Q4 says "fidelity". The fidelity point (the table's decoy fixture could not catch its own margin mutant) is real, and the patch's Reflection line states it.
  - **The handoff title.** This handoff's `# HANDOFF-089:` title still has the template's placeholder.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The patch's margin list said `agents-stale-file-name` catches a present-only check; it does so only through the message wording, which cost a second mutant to settle. Otherwise nothing. My own first `nocount` mutant hit the first matching `$lines` check in the file, which belongs to another gate. A mutant needs its diff checked against the function it means to change.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Trim the self-test per mutant from the start, and run the mutants after the full self-test, not beside it: CPU contention made each mutant take about 3 minutes.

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
