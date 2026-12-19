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
  id: HANDOFF-081
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 5791322               # REAL combined count — what cost-audit reads
  estimated_usd: 2.59              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 34
  branch: feat/spec-029-deny-dev-dependencies
  pr: https://github.com/jysf/lut-rs/pull/150
  completed_at: 2026-12-18         # YYYY-MM-DD
  notes: "Verify round 1 at bb41240: PUNCH LIST, 3 items (1 code+tests, 2 tests). tokens_total is null here: the verify session cannot read its own transcript totals, and the orchestrator re-sums it from the transcript per docs/cost-tracking.md. just gates exit 0; just gates-selftest 66 passed, 0 failed, 0 skipped; just validate, decisions-index --check and decisions-audit --changed main exit 0; CI deny job logs (0 tables). Orchestrator re-sum from the verifier transcript (49 messages deduped by message.id, max output each: input 98, cache creation 150,702 (all 5m), cache read 5,604,908, output 35,614), priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok); subagent_tokens (152,586) not used; duration from the Agent result (2,047,850 ms). Orchestrator reproduced punch item 1 (an all-MIT manifest with `[build-dependencies] # for build.rs` and `[dev-dependencies]`: duplicate key, gate blames a dev-dependency)."
  synced_at: 2026-12-18
---

# HANDOFF-081: Deny gate checks dev-dependency licences (verify, round 1)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-029` to `claude-opus-5-5` (acting as
verifier) for **verify round 1**. A different agent built it (HANDOFF-080). Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences.md`. Its probe findings, Outputs, Acceptance Criteria and Failing Tests are the contract.
- **Build handoff:** HANDOFF-080. Its handback has the red evidence and five nearest-wrong runs. Treat these as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/150, against `main`. The diff is `git diff origin/main...HEAD`. Branch `feat/spec-029-deny-dev-dependencies` is checked out.
- **Code and text:**
  - `ci/gates.sh`: `copy_tree`, `package_files_no_readme`, `gate_deny`, `gate_deny_dev`.
  - `ci/gates-selftest.sh`: the seven new cases and the helper.
  - `deny.toml`.
  - DEC-001's amendment.
  - `guidance/constraints.yaml` (`license-policy`), `guidance/toolchain-brief.md`, `guidance/questions.yaml`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1, cargo-deny 0.19.9). Homebrew rustc 1.99.1 otherwise comes first and gives false failures.

### Decisions and constraints

- `DEC-001` (amended here), `DEC-012`, `DEC-011`. `license-policy`, `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Gates:**
   - Run `just gates`.
   - Run `just gates-selftest`, which must pass 66 of 66. It takes about 30 minutes, so log it to the scratchpad and wait for it.
   - Run `just validate` and `just decisions-index --check`.
   - Read CI on #150 if it has reported.
2. **Re-run the red evidence yourself.**
   - The five red cases pass on `origin/main`'s `ci/gates.sh` and fail on the new one, for their named reasons.
   - The two controls miss their pattern on the old gate and match on the new.
3. **Nearest wrong behaviour.**
   - Rebuild at least three of the builder's five wrong versions, and confirm the named case catches each.
   - Then try wrong versions of your own:
     - a `sed` that renames only the first header when there are several dev-dependency tables (two tables, the bad crate in the second);
     - a copy that leaves `deny.toml` behind;
     - a rename applied to the checkout instead of the copy (check `git status` after a run);
     - a version that returns 0 when the second cargo-deny run fails.
4. **Edges to judge.** For each, say whether it is a defect, residue or fine.
   - **A copyleft transitive dependency of a permissive dev-dependency:** a path crate `a` (MIT) that depends on `copyleft` (GPL). Is it flagged?
   - **A build-dependency refusal that fires with no dev-dependency present:** the builder notes this. Does it block a realistic future manifest? Is it worded honestly?
   - **False positives in the leftover-form check:** a non-comment line that only mentions `dev-dependencies`, such as `description = "... dev-dependencies ..."` or a trailing `# dev-dependencies` comment after a value. They fail closed. Say whether the spec's wording allows this.
   - **Cleanup:** the copy and `mktemp` directory are removed on pass and on every failure path.
5. **The `package` gate is unchanged by the `copy_tree` refactor:** its six cases still pass for the same reasons.
6. **Docs against code:**
   - Every claim that "dev-dependencies are not checked" has been updated. Grep `dev-dependenc` outside `projects/` and `feedback/`.
   - DEC-001's amendment is dated and keeps the reasoning.
   - `license-policy` reads correctly.
7. **Decision drift:** run `just decisions-audit --changed main`.
8. **Verdict:** exactly one of these:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST, numbered, each item with its input and whether it is code, tests or text;
   - ❌ REJECTED.

## Out of Scope

- Fixing anything, merging, or changing the PR.
- `fuzz/` and `bench/`, advisories, and SPEC-030 and DEC-013.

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
- **All acceptance criteria met?** yes, as the spec words them. Three gaps sit next to them (punch list below): one in code and two in tests.
- **For `verify`:** ⚠ PUNCH LIST, at `bb41240`.

All runs used `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1, cargo-deny 0.19.9). Mutants and probes ran in scratch copies of the tree, each with its own `TMPDIR`. The checkout was never edited, and `git status` showed only the timeline afterwards.

#### 1. Gates

- `just gates`: exit 0. The deny gate ran `cargo deny check licenses bans sources` twice and logged `deny: dev-dependencies checked as build-dependencies in a copy (0 tables)`. The package gate logged `29 paths` and `every published path is named by include`.
- `just gates-selftest`: **66 passed, 0 failed, 0 skipped**, exit 0, in 32 minutes (23:30 to 00:02). The seven new cases pass, `licence` passes, and the seven package cases pass.
- `just validate`: exit 0 (31 artifacts). `just decisions-index --check`: exit 0 (15 decisions).
- CI on #150 at `bb41240`: 16 checks succeeded and 2 were in progress (fuzz, gates self-test). I read the deny job's log through `gh api .../actions/jobs/154978416882/logs`. It shows both cargo-deny runs and the `(0 tables)` line.

#### 2. Red evidence, re-run

Each case was a fresh copy with the case's setup, then `sh ci/gates.sh deny`, once with `origin/main`'s `ci/gates.sh` and once with the new one.

| case | old gate | new gate |
|---|---|---|
| licence-dev | exit 0 | exit 1, GPL-3.0-only rejected, plus the dev-dependency note |
| licence-dev-target | exit 0 | exit 1, same |
| licence-dev-dotted | exit 0 | exit 1, same |
| deny-dev-with-build-deps | exit 0 | exit 1, `...already has build-dependencies` |
| deny-dev-unhandled-form | exit 0 | exit 1, `...a form the check does not promote: dev-dependencies.copyleft = ...` |
| deny-dev-control | exit 0, no `deny:` line, so no match | exit 0, `(0 tables)` |
| deny-dev-permissive | exit 0, no match | exit 0, `(1 tables)` |

#### 3. Nearest wrong behaviour

I ran each mutant against the seven cases, plus two inputs of my own: copyleft in the second of two tables, and permissive deps in two tables, which should log `(2 tables)`.

- The builder's five wrong versions, all rebuilt. Each is killed by its named case.
  - Exact `[dev-dependencies]` only: `licence-dev-target` and `licence-dev-dotted` fail for the wrong reason (the unpromoted-form refusal).
  - No `.<name>` suffix: `licence-dev-dotted` fails for the wrong reason.
  - No build-dependencies refusal: `deny-dev-with-build-deps` fails for the wrong reason (cargo reports a duplicate key, followed by the dev note).
  - No leftover check: `deny-dev-unhandled-form` passes the gate.
  - Fail on any dev-dependency: `deny-dev-permissive` fails as a control, and the three licence-dev cases fail for the wrong reason.
- My own wrong versions:
  - **A rewrite of only the first header** (awk, first match only): **survives all seven cases.** It is killed only by my two-table inputs. With copyleft in the second table it fails for the wrong reason. With an all-permissive manifest it fails, printing `a form the check does not promote: [target.'cfg(unix)'.dev-dependencies]`. Punch item 2.
  - **A copy that leaves `deny.toml` behind** (`rm` after `copy_tree`): killed by `deny-dev-control` and `deny-dev-permissive`. Without a config, cargo-deny rejects even lut-rs's own licence.
  - **A rename applied to the checkout as well as the copy:** **survives all seven cases.** Every case runs the gate in a throwaway copy, so nothing checks the checkout. I confirmed the real gate leaves the checkout clean: a git-initialised copy with `v_licence_dev` committed, then the gate (exit 1), then `git status --short` showed 0 lines. Punch item 3.
  - **Return 0 when the second cargo-deny run fails:** killed. The three licence-dev cases pass the gate on the violation.

#### 4. Edges

- **A copyleft transitive dependency of a permissive dev-dependency** (path crate `a`, MIT, depending on `copyleft`, GPL): **flagged.** Exit 1. The tree reads `copyleft v0.0.0 └── a v0.0.0 └── (build) lut-rs`, followed by the dev note. Fine.
- **The build-dependency refusal with no dev-dependency present:** a manifest with only `[build-dependencies]` (permissive) fails with `deny: cannot check dev-dependencies: the manifest already has build-dependencies`. The spec asks for this unconditionally, and the gate comment, `deny.toml` and `toolchain-brief.md` all document it. The wording is honest: the gate cannot run the check. A realistic future manifest (a `build.rs` with `cc`) would be blocked until a spec merges the tables, which the spec defers on purpose. **Residue,** for the spec that first adds a build dependency.
- **The build-dependency refusal misses other header forms (a defect).** These forms all get past the refusal:
  - `[build-dependencies] # for build.rs`;
  - an indented `  [build-dependencies]`;
  - a root dotted key, `build-dependencies.x = {...}`.

  In each case, a manifest that also has a `[dev-dependencies]` table is renamed into a second build-dependencies table. Cargo-deny then fails on `error: duplicate key`, and the gate prints `deny: the failure above is in a dev-dependency`. This happens even when every crate is MIT (input `v_build_comment_permissive`: exit 1, duplicate key at the renamed header). It fails closed, but it blames a licence failure in a dev-dependency for a parse error the gate caused. That is the nearest wrong behaviour the spec names for `deny-dev-with-build-deps`. The dev side has a leftover-form backstop; the build side matches only the exact header. Punch item 1.
- **False positives in the leftover-form check** (`description = "no dev-dependencies here"`, `std = [] # dev-dependencies note`): both fail closed, naming the line. The spec's rule says "any line ... that is not a comment (first non-blank character `#`) still contains `dev-dependencies`", which covers both. **Fine.** A `[dev-dependencies] # tests` header and the inline `dev-dependencies = { ... }` under `[target.'cfg(unix)']` also fail closed with the named message.
- **Cleanup:** I ran 21 gate runs on the new gate, each with a private `TMPDIR`. The `TMPDIR` was empty afterwards on the pass path and on all three failure paths: the build refusal, the leftover refusal, and the licence failure. There is no trap for an interrupt, the same as the `package` gate. **Fine.**

#### 5. The `package` gate after the `copy_tree` refactor

The tar flags and excludes are identical, and the intermediate is still `$1/tree.tar`. The seven package self-test cases (six red plus the control) pass on their unchanged patterns, and `just gates` prints the same two package lines. **Unchanged.**

#### 6. Docs against code

I grepped `dev-dependenc` outside `projects/` and `feedback/`.

- Updated and correct: `deny.toml`, DEC-001's Neutral consequence, `constraints.yaml` `license-policy` (rule and rationale), `toolchain-brief.md` (lines 42 and 138) and `questions.yaml` (dated note).
- DEC-001's amendment is dated 2026-12-17 (SPEC-029) and keeps the SPEC-001 probe reasoning.
- `license-policy` reads correctly. Its "checks every dev-dependency" holds, because any form the gate cannot promote fails the gate.
- Still open: the signal `deny-gate-dev-dependencies` in `guidance/signals.yaml` keeps status `watch` and the summary "the deny gate cannot see lut-cube or ocio". Its disposition is at project close, so this is not a punch item. Flag it at ship or stage close.
- `docs/provenance.md` P-12 and DEC-009 still say a dev-dependency needs "a licence audit and DEC". That remains true: the DEC is still required, and the gate is the audit. Fine.

#### 7. Decision drift

`just decisions-audit --changed main` exit 0. It flags DEC-001 (`deny.toml`), DEC-012 and DEC-014 (`ci/gates.sh`, `ci/gates-selftest.sh`).

- DEC-012 holds: one gate script, and its self-test shows the gate red.
- DEC-014 is untouched: `fuzz/` is out of scope.
- DEC-001 is amended as the spec says.
- No new DEC is needed.

#### 8. Verdict: ⚠ PUNCH LIST at `bb41240`

1. **Code and tests.** The build-dependency refusal (`build_header`, anchored `^\[...\]$`) misses `[build-dependencies] # comment`, an indented header and a root `build-dependencies.<name> = ...` key. With a dev-dependency table present, the copy then fails to parse (duplicate key) and the gate blames a dev-dependency.
   - Input: append `\n[build-dependencies] # for build.rs\npermissive = { path = "permissive", version = "0.0.0" }\n\n[dev-dependencies]\nother = { path = "other", version = "0.0.0" }\n`, with both crates MIT. Expected: `...already has build-dependencies`. Actual: `error: duplicate key` and `deny: the failure above is in a dev-dependency`.
   - Suggested fix: detect build-dependencies the way the leftover check detects dev-dependencies, as any non-comment line of the original that contains `build-dependencies`. Add a self-test case with the trailing-comment header.
2. **Tests.** No case has more than one dev-dependency table, so a rewrite of only the first header survives all seven cases.
   - Input: `[dev-dependencies]` with an MIT crate, plus `[target.'cfg(unix)'.dev-dependencies]` with the GPL crate.
   - Add it as a red case (copyleft in the second table, pattern `deny: the failure above is in a dev-dependency`), or as a control logging `(2 tables)`.
3. **Tests.** Nothing checks that the gate leaves the checkout's `Cargo.toml` alone, so a mutant that also writes the promoted manifest into the checkout survives all seven cases.
   - Input: any dev-dependency case. Then check that the copy's `Cargo.toml` still has `[dev-dependencies]` after the gate runs (`run_case` would need a post-run check, or a dedicated case).
   - The `package` gate has had the same exposure since SPEC-028. If that is too much harness for this spec, record it as a signal instead.

Accepted residue (inputs tried): the unconditional build-dependency refusal with no dev-dependency (`v_build_only`), the fail-closed false positives (`v_desc_mention`, `v_trailing_comment`), and no interrupt trap.

### Cost self-report

- **Tokens (total):** null. The verify session cannot read its own transcript totals, and the orchestrator re-sums them from the transcript (basis `transcript`).
- **Estimated USD:** null, re-summed with the tokens.
- **Duration (minutes):** about 80. The self-test took 32 of them, run alongside the mutant runs.
- **Source of the number:** none available in-session; the orchestrator re-sums from the transcript.

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - None in what the spec specifies. Punch item 1 is the build-side mirror of the leftover check that the spec gave only to the dev side.
- **Follow-up work identified:**
  - Disposition the `deny-gate-dev-dependencies` signal at ship or stage close.
  - The spec that first adds a build dependency must merge the tables, or relax the refusal.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. The handoff's edge list pointed straight at the build-dependency refusal. Its mirror-image forms (a comment, an indent, a dotted key) were not listed, but the dev side's fail-closed rule made the gap easy to see.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Build the "every form of the header" family for both regexes at the start, not just the dev one. The build regex is the half the spec left without a backstop.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   — none
