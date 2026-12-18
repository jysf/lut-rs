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
  id: HANDOFF-080
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-029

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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4717093               # REAL combined count — what cost-audit reads
  estimated_usd: 1.02              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 37
  branch: feat/spec-029-deny-dev-dependencies
  pr: https://github.com/jysf/lut-rs/pull/150
  completed_at: 2026-12-17         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the builder transcript per docs/cost-tracking.md (42 messages deduped by message.id, max output each: input 86, cache creation 134,602 (all 5m), cache read 4,559,748, output 22,657), priced at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $0.10 cache-read per MTok); subagent_tokens (134,682) not used; duration from the Agent result (2,247,262 ms). PR opened by the orchestrator. Orchestrator reran the deny and package gates on rustc 1.100.1 and cargo-deny 0.19.9: both pass, deny logs (0 tables)."
  synced_at: 2026-12-17
---

# HANDOFF-080: Deny gate checks dev-dependency licences

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-029` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. Verify is a separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences.md`. Read "What the design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-005-carry-over-and-groundwork.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **Code:**
  - `ci/gates.sh`: the `deny)` line, and `package_files_no_readme` (SPEC-028's tar copy).
  - `ci/gates-selftest.sh`: `add_tiny_crate`, `refresh_lock`, `v_licence`, `run_case`, and `run_control` with its setup argument.
  - `deny.toml`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1, cargo-deny 0.19.9). Homebrew rustc 1.99.1 otherwise comes first and gives false failures.

### Decisions that apply

- `DEC-001`: zero runtime dependencies and the licence policy. This spec amends its Neutral consequence: the dev-dependency carve-out ends.
- `DEC-012`: one gate script, and a self-test that shows each gate red after a passing control.
- `DEC-011`: public-friendly content.

### Constraints that apply

- `license-policy`, which this spec updates, `test-before-implementation`, `no-new-top-level-deps-without-decision` (add no dependency) and `public-friendly-content`.

### Prior related work

- SPEC-001: the probe that found the gap, recorded in `deny.toml`.
- SPEC-028: the most recent change to `ci/gates.sh` and the self-test. Its tar-copy pattern is reusable here.

## Expected Deliverables

- `gate_deny` in `ci/gates.sh`, the seven self-test cases and the helper, and the text updates in `deny.toml`, DEC-001, `constraints.yaml`, `toolchain-brief.md` and `questions.yaml`, as the spec's Outputs say.
- Red evidence for each new case before the fix, in a commit message or the handback.
- Gates green:
  - `just gates`;
  - `just gates-selftest`, with all 66 cases passing;
  - `just validate`;
  - `just decisions-index --check`.
- Commits on `feat/spec-029-deny-dev-dependencies`, pushed. Do not open the PR.
- In the handback notes: every existing test or self-test case you edited, and why.

## Out of Scope

- Adding any dependency, dev-dependencies included.
- The `fuzz/` and `bench/` crates, `cargo deny check advisories`, the CI job name, and the cargo-deny version.
- STAGE-005's other spec (SPEC-030) and DEC-013.
- Stop, add a question to `guidance/questions.yaml` and hand back `blocked` if either of these happens:
  - the promoted copy cannot be checked without changing the published manifest;
  - cargo-deny's output in the copy no longer names the licence.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch. Do not open the PR; the orchestrator opens it after reconciling.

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

- **Branch / PR:** `feat/spec-029-deny-dev-dependencies` (pushed; no PR opened)
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** yes
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null (the orchestrator re-sums from the transcript)
- **Estimated USD:** null
- **Duration (minutes):** about 60, most of it the 30-minute self-test
- **Source of the number:** none available to the build session; basis `transcript`

### Drift and new artifacts

- **New decisions emitted:**
  - none (DEC-001's Neutral consequence amended, as the spec says)
- **Deviations from spec:**
  - None from the spec. Two notes:
    - The rewrite uses `sed -E` rather than awk: `awk -v` processes the backslashes in the header regex, which broke the match (first attempt, caught by the new cases).
    - The "already has build-dependencies" refusal fires whenever the manifest has such a header, even with no dev-dependency, as the spec words it. The spec that first adds a build dependency will have to merge or relax it.
  - Gates: `just gates` exit 0 (deny logs `(0 tables)`), `just gates-selftest` 66 passed, 0 failed, 0 skipped, `just validate` and `just decisions-index --check` clean.
  - Existing tests or self-test cases edited: none. `package_files_no_readme` now calls a shared `copy_tree`, with the same tar excludes and messages.
  - Red evidence (new cases run alone against the unchanged gate, commit af07e89): `licence-dev`, `licence-dev-target`, `licence-dev-dotted`, `deny-dev-with-build-deps`, `deny-dev-unhandled-form` each "gate 'deny' passed on the violation"; `deny-dev-control` and `deny-dev-permissive` "the log does not match" their patterns.
  - Nearest wrong behaviour (each built in a scratch copy, its case run alone, then discarded):
    - header rewrite for exact `[dev-dependencies]` only: `licence-dev-target` FAIL (the unpromoted-form refusal fires instead of the dev note);
    - rewrite with no `.<name>` suffix: `licence-dev-dotted` FAIL (same);
    - no build-dependencies refusal: `deny-dev-with-build-deps` FAIL (cargo: duplicate key `[build-dependencies]`);
    - no leftover-form check: `deny-dev-unhandled-form` FAIL (gate passed);
    - fail on any dev-dependency: `deny-dev-permissive` FAIL (gate did not pass).
- **Follow-up work identified:**
  - Record a signal at ship if `fuzz/` and `bench/` should get the deny check (spec Non-Goals).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The spec's probes reproduced exactly.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Test the sed/awk regex quoting on a header before wiring it in; awk -v ate the backslashes.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — none
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
