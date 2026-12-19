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
  id: HANDOFF-083
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-18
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 5680625               # REAL combined count — what cost-audit reads
  estimated_usd: 3.05              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 29
  branch: feat/spec-029-deny-dev-dependencies
  pr: https://github.com/jysf/lut-rs/pull/150
  completed_at: 2026-12-18               # YYYY-MM-DD
  notes: "Verify round 2 at 2d238b4 (ci/ identical to 1fd22ae): APPROVED. tokens_total is null here: the verify session cannot read its own transcript totals, and the orchestrator re-sums it from the transcript per docs/cost-tracking.md. just gates exit 0 (0 tables); just gates-selftest 70 passed, 0 failed, 0 skipped, exit 0 (27 min); just validate, decisions-index --check and decisions-audit --changed main exit 0. Round-1 items: item 1 input now refused by name (round-1 gate: duplicate key blamed on a dev-dependency); the 12 deny cases kill the round-1 gate (2 fail), a first-header-only rename (licence-dev-two-tables fails) and a checkout-rewriting gate (deny-dev-checkout-untouched fails). Residue: the build refusal also fires on build-dependencies in a description or trailing comment, and on a target-scoped inline build table that would not collide; all fail closed with the named message. Orchestrator re-sum from the verifier transcript (50 messages deduped by message.id, max output each: input 104, cache creation 280,312 (all 5m), cache read 5,371,499, output 28,710), priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok); subagent_tokens (147,259) not used; duration from the Agent result (1,743,189 ms)."
  synced_at: 2026-12-18
---

# HANDOFF-083: Deny gate checks dev-dependency licences (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-029` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-081) returned a three-item punch list, and a
rework build (HANDOFF-082) addressed it. You did not do either round. Review cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences.md`. It was amended for round 2; search "Round 2" and "Round-1 punch list".
- **Round-1 verify:** HANDOFF-081's `## Handback`, with the punch list, each item's input, and the accepted residue.
- **Builds:** HANDOFF-080 (round 1) and HANDOFF-082 (round 2). Treat their claims as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/150, against `main`. The round-2 code is `git diff 0d67502..1fd22ae -- ci/`; the whole build is `git diff origin/main...HEAD`.
- **Code:** `ci/gates.sh` (`copy_tree`, `gate_deny`, `gate_deny_dev`), `ci/gates-selftest.sh` (the eleven SPEC-029 cases, including the `deny-dev-checkout-untouched` function).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1, cargo-deny 0.19.9).

### Decisions and constraints

- `DEC-001` (amended), `DEC-012`, `DEC-011`. `license-policy`, `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each round-1 punch item, with its own input from HANDOFF-081:**
   - Show it is fixed.
   - Rebuild round 1's behaviour and show the new case catches it:
     - item 1: the exact-header build rule;
     - item 2: a first-header-only rename;
     - item 3: a gate that also rewrites the checkout.
2. **New edges from round 2:**
   - The wider refusal on `build-dependencies` in a `description`, or in a trailing comment after a value. It fails closed. Say whether that is acceptable residue.
   - An indented `[build-dependencies]` header.
   - An inline `build-dependencies = { ... }` under a `[target.'cfg(...)']` table.
   - Whether `deny-dev-checkout-untouched` counts in the passed/failed/skipped totals and skips without cargo-deny.
3. **No regressions:**
   - `just gates` passes.
   - `just gates-selftest` passes 70 of 70. It is slow: log it to the scratchpad and wait for it.
   - `just validate` and `just decisions-index --check` pass.
   - Read CI on #150 if it has reported.
4. **Docs against code:** the comment above `gate_deny` against the amended spec. Confirm that `deny.toml`, DEC-001, `license-policy`, the toolchain brief and `questions.yaml` are still accurate.
5. **Decision drift:** run `just decisions-audit --changed main`.
6. **Verdict:** exactly one of:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST (numbered, each with its input, and whether it is in code, tests or text);
   - ❌ REJECTED.

   Round-1 accepted residue stays accepted unless round 2 made it worse.

## Out of Scope

- Fixing anything, merging, or changing the PR.
- `fuzz/` and `bench/`, advisories, SPEC-030 and DEC-013.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Commit only this handoff and the timeline, push, and return your verdict. Do not merge or change the PR.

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

- **Branch / PR:** `feat/spec-029-deny-dev-dependencies`, https://github.com/jysf/lut-rs/pull/150
- **Completed at:** 2026-12-18
- **All acceptance criteria met?** yes. All three round-1 punch items are fixed, and each new case catches its round-1 behaviour.
- **For `verify`:** ✅ APPROVED, at `2d238b4`. Its `ci/` is identical to `1fd22ae`.

All runs used `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1, cargo-deny 0.19.9). Probes and mutants ran in scratch copies of the tree, each with its own `TMPDIR`. The checkout was never edited, and no `git stash` was used.

Scratch harness, under the scratchpad's `verify029r2/`:
- `run.sh <gate> <setup>` makes a fresh copy, applies a setup and runs `sh ci/gates.sh deny`. It records the exit code, the `deny:` lines, whether `Cargo.toml` changed, and what was left in `TMPDIR`.
- `trim.sh <gate>` runs the real self-test, cut to its 12 `deny` cases (`licence` plus the 11 from SPEC-029), against a gate variant.

The gate variants were:
- `new`: HEAD;
- `r1`: `ci/gates.sh` at `0d67502`, the same as round 1's `bb41240`;
- `m_first`: renames only the first dev header;
- `m_checkout`: also writes the promoted manifest into the checkout;
- `m_nocomment`: the build refusal also reads comment lines;
- `m_norefuse`: no build refusal.

#### 1. Round-1 punch items

| item | input | round-1 gate | new gate |
|---|---|---|---|
| 1 | HANDOFF-081's input: `[build-dependencies] # for build.rs`, plus `[dev-dependencies]`, both crates MIT | exit 1, `error: duplicate key`, then `deny: the failure above is in a dev-dependency` | exit 1, `deny: cannot check dev-dependencies: the manifest already has build-dependencies` |
| 1 | indented `  [build-dependencies]`, plus a dev table | duplicate key, blamed on a dev-dependency | exit 1, the named refusal |
| 1 | root `build-dependencies.permissive = ...` on line 1, plus a dev table | duplicate key, blamed on a dev-dependency | exit 1, the named refusal |
| 2 | MIT in `[dev-dependencies]`, GPL in `[target.'cfg(unix)'.dev-dependencies]` | exit 1, GPL rejected plus the dev note (this was a test gap) | exit 1, same |
| 2 | both tables MIT | exit 0, `(2 tables)` | exit 0, `(2 tables)` |

The cut self-test against each variant (12 cases):

| variant | result | the case that fails |
|---|---|---|
| `new` | 12 passed | none |
| `r1` | 10 passed, 2 failed | `deny-dev-build-header-comment` and `deny-dev-build-dotted-key`, each "not for the expected reason" |
| `m_first` | 11 passed, 1 failed | `licence-dev-two-tables` fails for the wrong reason: the leftover refusal names `[target.'cfg(unix)'.dev-dependencies]` (item 2) |
| `m_checkout` | 11 passed, 1 failed | `deny-dev-checkout-untouched: the gate changed the checkout's Cargo.toml` (item 3) |

Two notes on these results:
- The `m_checkout` kill also shows that the checkout-untouched harness has teeth. It is a harness check paired with a real-code fault.
- `licence-dev-two-tables` and `deny-dev-checkout-untouched` pass on the round-1 gate. That is expected, because the round-1 gate had neither fault. The spec's line "seen failing against the round-1 gate" holds only for the two build-refusal cases. The other two were shown red against mutants, as HANDOFF-082 says. This is a text imprecision only.

#### 2. New edges from round 2 (gate at HEAD)

- **`build-dependencies` in a `description`, or in a trailing comment after a value** (`std = [] # needs no build-dependencies`): exit 1 for both, with the named build refusal. They fail closed. This is **acceptable residue**: it mirrors the dev-side false positives that round 1 accepted (`v_desc_mention`, `v_trailing_comment`), and the message is the gate's own.
- **Full-line comments are skipped:** `# No build-dependencies: ...`, and an indented `    # [build-dependencies] ...`, both give exit 0 and `(0 tables)`.
- **An indented `[build-dependencies]` header:** refused by name (table above).
- **An inline `build-dependencies = { permissive = {...} }` under `[target.'cfg(unix)']`:**
  - With a root dev table, the gate refuses by name. Without one, it also refuses.
  - With the refusal removed (`m_norefuse`), the same input with a root dev table passes, logging `(1 tables)`. A target-scoped build table does not collide with a renamed root table.
  - So the refusal is stricter than a parse failure needs there, which the spec intends ("merging is left to the spec that first adds a build dependency").
  - The inline comment in `gate_deny_dev` ("...an inline table all make a second table or a duplicate key") overstates this case slightly. Text only, and no output changes. **Residue.**
- **Other forms probed:**
  - `["dev-dependencies"]` (quoted) and an indented `  [dev-dependencies]`: both are refused by the leftover check, naming the line.
  - `[dev_dependencies]` and `[build_dependencies]`: cargo rejects them on edition 2024 ("`dev_dependencies` is unsupported as of the 2024 edition"), so they cannot reach the gate.
- **`deny-dev-checkout-untouched` counts in the totals and skips without cargo-deny.** I ran the cut self-test with a stub `cargo` first on PATH that fails `cargo deny`:
  - all 12 cases print `SKIP ... (cargo-deny not installed)`, and the summary reads `0 passed, 0 failed, 12 skipped`;
  - with `REQUIRE_ALL=1`, all 12 are `FAIL ... (REQUIRE_ALL=1)`, and the summary reads `0 passed, 12 failed, 0 skipped`;
  - with cargo-deny present, it prints `PASS` and is counted among the 70.
- **Surviving mutant `m_nocomment`** (the build refusal reads comment lines too): it survives all 12 cases. It changes output only on a manifest with a comment that mentions build-dependencies, which then fails closed with the named message. Today's `Cargo.toml` has no such comment, and no case covers it on either the build or the dev side. **Accepted residue:** it can only fail closed, never pass a violation.
- **Cleanup:** every `run.sh` run left its `TMPDIR` empty (`tmpleft=0`) on the pass path and on every failure path, and left the copy's `Cargo.toml` byte-identical, except under `m_checkout`.

#### 3. No regressions

- `just gates`: exit 0. It logged `deny: dev-dependencies checked as build-dependencies in a copy (0 tables)`, `package: 29 paths, as in ci/package-files.txt`, `package: every published path is named by include`, and the docs links line.
- `just gates-selftest`: **70 passed, 0 failed, 0 skipped**, exit 0, from 17:10 to 17:37 (27 minutes). All 12 `licence`/`deny-dev` cases passed.
- `just validate`: exit 0 (31 artifacts). `just decisions-index --check`: exit 0 (15 decisions).
- CI on #150 at `2d238b4`: 16 checks succeeded, and the fuzz and gates self-test jobs were still in progress when I returned.
  - I read the deny job's log through `gh api repos/jysf/lut-rs/actions/jobs/155578754569/logs`.
  - It shows two `cargo deny check licenses bans sources` runs, each `bans ok, licenses ok, sources ok`, and then `deny: dev-dependencies checked as build-dependencies in a copy (0 tables)`.

#### 4. Docs against code

- **The comment above `gate_deny`** matches the amended spec. It covers:
  - any non-comment line that says build-dependencies, in any form;
  - the leftover dev-dependencies refusal;
  - that comment lines are not read;
  - that the checkout is never edited.
- **The other documents:** `deny.toml`, DEC-001's Neutral amendment, `constraints.yaml` `license-policy`, `toolchain-brief.md` (lines 42 and 138) and `questions.yaml` were not touched in round 2. They are still accurate.
  - Each says the gate fails when the manifest "already has build-dependencies", which covers the wider rule.
  - None of them describes the old exact-header match.

#### 5. Decision drift

`just decisions-audit --changed main`: exit 0. It flags DEC-001 (`deny.toml`), DEC-012 and DEC-014 (`ci/gates.sh`, `ci/gates-selftest.sh`).
- DEC-012 holds: one gate script, and every new case is shown red.
- DEC-014 is untouched, because `fuzz/` is out of scope.
- DEC-001 is amended as the spec says.
- No new DEC is needed.

#### 6. Verdict: ✅ APPROVED at `2d238b4`

There is no punch list. Accepted residue, with the inputs tried:
- Round 1's residue carries over unchanged: the unconditional build refusal, the dev-side fail-closed false positives, and no interrupt trap.
- Round 2 widens the build-side false positives. These are all fail-closed with the named message:
  - `desc_build`;
  - `trail_build`;
  - `build_inline_target` and `build_inline_target_nodev`.
- The `m_nocomment` survivor.
- Two text nits, neither of which changes output:
  - the inline comment in `gate_deny_dev` about inline tables;
  - the spec's "seen failing against the round-1 gate" for the two test-gap cases.

### Cost self-report

- **Tokens (total):** null. The verify session cannot read its own transcript totals, so the orchestrator re-sums them from the transcript (basis `transcript`).
- **Estimated USD:** null. It is re-summed with the tokens.
- **Duration (minutes):** about 45. The self-test took 27 of them, run alongside the probes.
- **Source of the number:** none was available in the session. The orchestrator re-sums it from the transcript.

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none in behaviour.
- **Follow-up work identified:**
  - From round 1, still open: disposition the `deny-gate-dev-dependencies` signal at ship or stage close.
  - From round 1, still open: the spec that first adds a build dependency must merge the tables or relax the refusal.
  - Optional: add a control case with a comment that mentions build-dependencies or dev-dependencies, to pin the "comment lines are not looked at" rule.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The spec says the four round-2 cases were "seen failing against the round-1 gate", but two of them can only fail against mutants. Running them against the round-1 gate showed that quickly.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write the mutant variants with `ENVIRON` from the start. My first awk mutant passed the regex through `-v`, which ate the backslashes, and its kills were fake until I noticed.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   — fidelity
