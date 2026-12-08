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
  id: HANDOFF-045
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
  verdict: punch-list                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 14301440              # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-014
  pr: 71
  completed_at: 2026-12-07           # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the verify subagent's transcript, messages before the round 2 instruction (84 messages, each message.id once at its largest output_tokens)."                # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-045: Verify SPEC-014 (STAGE-002 carry-over patch), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-014` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-014-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac.md`. The four items, "Nearest wrong behaviour" and "Verify plan" are your checklist.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-044-build-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac.md`. Read the per-item evidence, the mutants, the unreadable-source list and the deviations.
- **STAGE-002 close:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`, "Carried to STAGE-003's first patch".
- **SPEC-005 verify item 10:** `HANDOFF-017` punch item 10 and `HANDOFF-018`'s R4b and R4c rows.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-005, DEC-006, DEC-009, DEC-011, DEC-012, DEC-013, DEC-014, DEC-015. All read-only.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`.

### Prior related work

- PR https://github.com/jysf/lut-rs/pull/71 at head `2e8a5a9`. The builder reports all 16 checks green, including native `ubuntu-24.04`, `ubuntu-24.04-arm` and `macos-15`, and the container job.

### How to run this round

**1. Run the mutant families, all in this round:**
- **One family per item** (1 to 4), including every "Nearest wrong behaviour" item.
- **Item 2's own red cases:** R4b and R4c (generator and manifest changed together), a reworded brief cell, a DEC row missing on either side, a variant treated as primary, and a `BRIEF_CELLS` built by reading the brief.
- **The builder's mutants.** Re-run a sample of its kills (at least 8, across items), and write your own versions; do not reuse its patches.

**2. Inject at least two real faults** the new checks are meant to catch. For example:
- a primary row's outcome flipped in both the corpus generator and `MANIFEST.tsv`;
- the arm leg removed from `.github/workflows/oracle.yml`, or a second hard-coded `-malloc_limit_mb` in `ci/gates.sh`.

**3. Apply the stop rule.** A survivor goes on the punch list only if it lets a test, a self-test, a gate or the ledger check pass on a real fault it is meant to catch. Record the rest as accepted residue, one line each. `equivalence-needs-two-faults` applies to every equivalence claim, including the builder's two untested ones (the stub `printf` without its newline, and `-F '\\t'`).

**4. Provenance (item 3):**
- Read `docs/provenance.md`'s P-01, P-02, P-08 and P-09 rows. Check that each status follows the spec's rules: no `verified` from an archived copy, P-02 not `verified`, P-09 split.
- Open one source the handback says was read (the Wayback PDF) and one it says failed. Confirm each claim. Spot-check three of the brief's "Facts from the specification" against the PDF.
- Confirm nothing copied from a document goes beyond short facts (DEC-011).
- The Adobe licence wording against its link is a question for the user. Record it; do not judge it.

**5. Also check:**
- **The builder's deviations.** Judge each one: the three `ci_check` rules in `oracle/native-selftest.sh`, the `observe_ocio.sh` stale-marker guard, `fuzz-limit-literal-other`, and the reported mode under `CORPUS_ASSUME_HOST`.
- **The arm leg in CI.** Read its log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. Confirm it ran on aarch64, ran every step, and that `oracle/FINDINGS.md`'s new row matches the log.
- **`observe_ocio.sh --selftest`** output is byte-identical to `main`'s. Diff it yourself.
- **Run in native mode:** `regen_tier2.sh --selftest` and `--check`, `observe_ocio.sh --selftest`, `oracle/run.sh selftest`, `oracle/native-selftest.sh`.
- **Gates:** `REQUIRE_ALL=1 ./ci/gates-selftest.sh`, `cargo test --locked` on the host and MSRV 1.90 and the wasm strategy, `just gates`, `just validate`, `just decisions-index --check`, `gh pr checks 71`.
- **No library change:** `git diff origin/main...2e8a5a9 -- src/` is empty.
- **Cost:** the builder's figure (19.16M) is a floor; do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Any decision's wording, and the Adobe licence citation.
- Evaluation, which starts in SPEC-015.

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

- **Branch / PR:** PR https://github.com/jysf/lut-rs/pull/71 at head `2e8a5a9`, reviewed on the local branch `verify/spec-014`.
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** No. The spec's listed checks all pass, but the stop rule finds three survivors in item 2's self-test (punch list below).
- **For `verify`:** ⚠ PUNCH LIST

### Verdict: PUNCH LIST

1. **The DEC filter's `DEC-015 / ` half is not pinned by `brief_cells_match_outcomes`.** Mutant in `check_brief_cells` (`tests/corpus.rs`): `.filter(|r| r.row.starts_with("DEC-005 / ") || r.row.starts_with("DEC-015 / "))` becomes `.filter(|r| r.row.starts_with("DEC-005 / "))`. Every assertion in the test still passes. Add the real fault `encoding_malformed.cube`, with `DEC-015 / encoding comment: malformed` lenient changed from `accept+warn` to `accept` in both the generator (`case(...)` near line 978) and `MANIFEST.tsv`. `cargo test --locked --test corpus brief_cells` then passes. Without the mutant, the same fault fails with ``encoding_malformed.cube: row `DEC-015 / encoding comment: malformed` says lenient accept / strict accept+warn, DEC_ROWS says lenient accept+warn / strict accept+warn``. The in-test mutants touch only DEC-005 rows.
2. **The strict side of the DEC outcome check is not pinned.** Mutant: `if row.lenient != *lenient || row.strict != *strict {` becomes `if row.lenient != *lenient {`. The test passes. Real fault: `number_trailing_dot.cube` (`DEC-005 / number grammar: trailing dot`) strict changed from `error` to `accept+warn` in the generator and the manifest together. With the mutant, `brief_cells` passes. Without it, the test fails with ``...trailing dot` says lenient accept+warn / strict accept+warn, DEC_ROWS says lenient accept+warn / strict error``. R4c is the only DEC in-test mutant, and it changes only the lenient side.
3. **The lenient side of the primary-row outcome check is not pinned.** Mutant: `if row.lenient != cell.lenient || row.strict != cell.strict {` becomes `if row.strict != cell.strict {`. The test passes. Real fault: `keyword_case.cube` (`Keyword case`) lenient changed from `accept+warn` to `accept` in the generator and the manifest together. With the mutant, `brief_cells` passes. R4b is the only primary in-test mutant, and it changes only the strict side.

Each item asks for an in-test mutant on the side that has none. All three are small. Items 1, 3 and 4 of the spec pass with no punch-list finding.

### Mutant families (all in round 1, all run on a scratch copy of `2e8a5a9`, each restored and diffed back to identical)

**Item 1: aarch64 in CI** (case `ci_never_sets_host` of `oracle/native-selftest.sh` on an edited copy of `.github/workflows/oracle.yml`)
- Killed: arm leg swapped for `ubuntu-22.04-arm` (`reason=matrix_legs`); the tier-2 step given `if: ${{ !contains(matrix.os, 'arm') }}` (`leg_skips_step`); `if: always() && runner.arch != 'ARM64'` (`leg_skips_step`); cache key without `runner.arch` (`cache_key_no_arch`).
- Survived, accepted residue: the arm leg removed through a matrix `exclude:` entry; `continue-on-error` on the arm leg; a skip inside the step's shell (`[ "$(uname -m)" = aarch64 ] || ...`). These are deliberate ways around a literal check, and each would show in `gh pr checks` or in the log. The spec requires only that the leg runs every step, and the CI log shows that it does.
- Pin "fixed" by updating it: `git diff origin/main...2e8a5a9 -- oracle/PINS` is empty. The arm leg passed on the existing hashes.

**Item 2: outcome pins** (`cargo test --locked --test corpus brief_cells`, my own patches)
- Killed: a primary row (`keyword_case` strict) changed in the generator and the manifest together; a DEC row (`number_trailing_dot` strict) changed in both; a reworded brief cell (`round-trip` to `round trip`); a case-only cell change (`Warning` to `warning`); `DEC_ROWS` missing a DEC-015 row; `DEC_ROWS` holding a row the manifest lacks; a DEC row renamed in the generator and the manifest but not in `DEC_ROWS` (both directions fire); a variant (`title_quoted`) given its primary's name; the checker matching primaries by prefix; the cell texts never compared (the equivalent of `BRIEF_CELLS` read from the brief); the comparison after `trim()`; the comparison case-folded; the brief parser trimming cells; DEC check in one direction only (each direction separately); the primary check comparing lenient only (killed by R4b); the DEC check comparing strict only (killed by R4c).
- Survived, punch-listed: filter drops `DEC-015 / ` (item 1); the DEC check compares lenient only (item 2); the primary check compares strict only (item 3).
- Survived, accepted residue: the primary loop over `cells.iter().take(20)` (it skips the last brief row). An off-by-one in a plain `for cell in cells` loop is exotic.

**Item 4a: tabs and newlines in `observe_ocio.sh`** (`observe_ocio.sh --selftest`)
- Killed: stub `printf '\\t<MatrixOffsetOp>\n'` (unexpanded, exit 1); stale line `OFS=' '` (exit 2, guard); stale line `-F 'Z'` (exit 2, guard).
- Equivalent, shown with two faults: `awk -F '\\t'` on both check lines survives alone (output byte-identical). With a second fault (the manifest write replaced by `:`), it still fails the control, exactly as the second fault does alone. The stub `printf` without its final newline survives alone. With a second fault (the operator-line filter changed to `"^$tab>"`), it fails just as that fault does alone. Both builder claims of equivalence now hold under two faults.
- Accepted residue: the grep filter written `'^\t<'` survives on this Mac, because both `/usr/bin/grep` (BSD 2.6.0) and ugrep expand `\t`. GNU grep would not, so on Linux it would be a real regression; CI's Linux legs run this self-test. The PR's `$tab` form is portable.
- Deviation check: with the stale-marker guard removed and the stale line's separator broken (`-F 'Z'`), the self-test passes with byte-identical output. The guard is what kills this, so the deviation is justified.

**Item 4b: one `-malloc_limit_mb`** (the gate's own `check_one_malloc_limit`, run on the self-test's two edits and on the control)
- Killed: a check that flags only `=2` (`=64` passes the check, so `fuzz-limit-literal-other` is red); a check that looks at only the first flag on a line (both new cases go red, because the gate passes on the violation); an awk syntax error inside the check (`set -eu` makes the gate exit 2, so it fails closed).
- Accepted residue: a check that accepts any `$VAR` (hard-coded literals are still caught, and those are what the check is for); a check that skips every line containing `#` (needs a hard-coded literal on a commented line; exotic).

**Item 4c: labels from the run** (`regen_tier2.sh --selftest`)
- Killed: the checksum cases run in the wrong mode (`host` mapped to `assume=0`): `the run did not report mode host with host-differs lenient`. `CORPUS_ASSUME_HOST=1` reporting `mode container`: killed the same way.
- Equivalent under one fault: the leniency word taken from the mode name, not from `host_lenient`, survives alone. With the real fault (override 1 resolving strict), the host-mode control case catches it.

**Builder's kills re-run with my own patches (more than 8, across items):** matrix without arm, cache key without arch, a step skipped on arm (item 1); R4b-like, R4c-like, reworded cell, missing DEC row in both directions, variant as primary (item 2); `=2`-only check, unexpanded stub `\t` (item 4a and 4b); the wrong-mode checksum flip and a wrong reported mode (item 4c). All killed.

### Real faults injected, and what found each

1. **A DEC-015 row's outcome changed in the generator and the manifest together** (`encoding_malformed` lenient to `accept`): `brief_cells_match_outcomes` failed with the DEC_ROWS message.
2. **A primary row's outcome changed in both** (`keyword_case` strict to `accept+warn`): `brief_cells_match_outcomes` failed with ``row `Keyword case` says ... the brief's cells mean lenient accept+warn / strict error``.
3. **The arm leg removed from `oracle.yml`'s matrix:** `ci_never_sets_host` failed with `reason=matrix_legs`.
4. **A second hard-coded `-malloc_limit_mb=2048` appended to the fuzz command's last line:** `sh ci/gates.sh fuzz` exited 1 before fuzzing, with `fuzz: ci/gates.sh hard-codes -malloc_limit_mb= on line 143 instead of $FUZZ_MALLOC_LIMIT_MB`.
5. **Checksum cases run in the wrong mode:** `regen_tier2.sh --selftest` exited 1 from `reported`.

### Provenance checks

- **P-01** `secondary`, P-02 `secondary`, P-08 `unverified`, P-09 `unverified` with parts (a) DEC-006 and (b) IEEE split. That follows item 3's rules: no `verified` from an archived copy, P-02 not `verified`. `provenance_ledger`: 13 passed.
- **Read source re-opened:** I fetched the Wayback copy (`web.archive.org/web/20220220033515/` plus the Adobe URL): HTTP 200, 259945 bytes, sha256 `7be29255…4405`, which equals the ledger's hash. I read all 19 pages.
- **Spot checks against the PDF:**
  - Sizes [2, 65536] and [2, 256] (6.1, 7.1): agree.
  - Red-fastest order, index r + N·g + N·N·b (7.2): agrees.
  - 250-byte lines and LF only, with CR files not valid (5.3): agrees.
  - `DOMAIN_*` defaults 0 0 0 and 1 1 1, lower below upper (5.6): agrees.
- **Licence wording:** confirmed. The text names "Creative Commons Attribution Non-Commercial 3.0" and links `by-nc-sa/3.0`. Which to cite is for the user; I did not judge it.
- **Failed source re-checked:** the Adobe URL returns HTTP 404, and `forum.blackmagicdesign.com/viewtopic.php?p=232952` returns 403. The archived forum reply (2020-09-27 snapshot, HTTP 200) confirms both `*_INPUT_RANGE` keywords, the 1D shaper applied first, and red fastest. It contains no `VIDEO_RANGE`, which matches the row.
- **DEC-011:** the ledger and question notes hold short facts and the licence's name only. No document text beyond that, and no sample code. `git diff origin/main...2e8a5a9 -- docs/brief` is empty, so no brief fact was changed.

### Builder's deviations, judged

- **The three `ci_check` rules:** sound, and each kills its mutant. Residue as listed under item 1.
- **The `observe_ocio.sh` stale-marker guard:** justified. Without it, a broken separator passes silently.
- **`fuzz-limit-literal-other`:** justified. It is the only case that kills the `=2`-only check.
- **The reported mode under `CORPUS_ASSUME_HOST`:** acceptable. The mode name comes from the override, but the leniency word comes from the resolved `lenient_cache`, and a case that runs in the wrong mode is caught.

### Other checks run

- **CI:** `gh pr checks 71` shows 16 of 16 pass at `2e8a5a9`.
- **Arm leg logs:** dispatch run 47950916301 / job 147088464773 at `dcc00ab`, and PR run 47955692186 / job 147107538942 at `2e8a5a9`. Both ran on runner image `ubuntu-24.04-arm` and printed `uname=Linux aarch64` and gcc 13.3.0. Steps 1 to 11 and the post steps all succeeded, the same 14 steps as the x86_64 leg. The logs show tetrahedral exact fractions 0.967514, 0.978399 and 0.978872, trilinear 0.992157, `regen_tier2: mode native, host-differs lenient`, 2 files ok and 3 INFO. These all match the new rows in `oracle/FINDINGS.md`.
- **`observe_ocio.sh --selftest`:** output byte-identical to `main`'s (`d0d4e0f`), sha256 `b488fecc…c43075` for both. The script holds no literal tab.
- **Native mode on this Mac (`oracle/run.sh --mode` prints `native`):**
  - `regen_tier2.sh --check`: exit 0, 2 ok and 3 INFO.
  - `regen_tier2.sh --selftest`: exit 0, 36 ok.
  - `oracle/run.sh selftest`: exit 0.
  - `oracle/native-selftest.sh`: exit 0.
- **Gates:**
  - `REQUIRE_ALL=1 ./ci/gates-selftest.sh`: 32 passed, 0 failed, 0 skipped.
  - `cargo test --locked`: all pass.
  - `just gates`: fmt, clippy, test, msrv (rustc 1.90.0), nostd, wasm-build, wasm-test, deny and zero-deps, all green.
  - `just validate` and `just decisions-index --check`: green.
- **No library change, dependency or decision edit:** `git diff origin/main...2e8a5a9` shows no change under `src/`, `Cargo.toml`, `Cargo.lock`, `oracle/PINS` or `decisions/`.

### Cost self-report

- **Tokens (total):** 13604003 (floor: taken just before the last commit on `verify/spec-014`)
- **Estimated USD:** null (not computed)
- **Duration (minutes):** about 75
- **Source of the number:** this verify subagent's own transcript (`subagents/agent-af574b7b6921b2069.jsonl`), each `message.id` counted once with its largest `output_tokens`; input, cache creation, cache read and output summed.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - I ran the mutants on a scratch copy of the tree, not in the worktree, so the gate self-test could run on the clean tree at the same time.
- **Follow-up work identified:**
  - For the user: which wording of the Adobe licence to cite. Still unreadable: Adobe's own PDF (404), Resolve's shipped developer documentation (video-range flags), and the IEEE 754-2019 text (P-08, P-09 part b).
  - Optional: a `docs/provenance.md` rule that a row whose Source says "archived" or "snapshot" cannot be `verified`. Today only review stops it.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Whether a checker mutant that survives on its own, but lets a real fault through when combined with one, counts under the stop rule. I counted it when the mutant is ordinary (one operand of `||` dropped) and recorded the exotic ones as residue.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. One environment fact mattered: this Mac's `grep` (BSD and ugrep) expands `\t` in a pattern and GNU grep does not, so one tab mutant cannot be shown red here.
3. **If you did this task again, what would you do differently?**
   — Make the scratch copy first, before starting the long gate self-test.
4. **Which kind of context problem was the worst one above?**
   — clarity
