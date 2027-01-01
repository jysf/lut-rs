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
  id: HANDOFF-113
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-31
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-006

project:
  id: PROJ-002
  # No stage: a patch attaches to the project.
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
  agent: claude-sonnet-5-6
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 28
  branch: patch/patch-006
  pr: null
  completed_at: 2026-12-31
  notes: "The implementer cannot read its own token count, so tokens_total and estimated_usd are null; the orchestrator re-sums them from the transcript. Duration is approximate."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-113: compare sees every table node

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `PATCH-006` to `claude-sonnet-5-6` (acting as
implementer) for the **patch pass**: design and build fused, test first. Verify is a
separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/build.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec for this pass):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-006-compare-sees-every-table-node.md`. Read it whole. Problem, Fix, Failing Tests, the mutant table and Out of Scope are there, and it ends with the prototype diffs for `src/compare.rs` and `tests/compare.rs`.
- **The diffs are a tested prototype, not a finished change.** Apply them, read every line, and say in the handback if you changed any. The rustdoc and the other documents are yours to write.
- **Code and text:**
  - `src/compare.rs`: `compare`, its rustdoc (rules, "Why 68 samples", "Cost");
  - `tests/compare.rs`;
  - `docs/api-contract.md`, the `compare` section;
  - `README.md`, the Compare and "Domain mapping" bullets; `src/lib.rs`, "Domain mapping";
  - `src/model.rs` (`axis`, `Domain`) and `src/eval.rs`, read only;
  - `fuzz/fuzz_targets/compose.rs` (C1 to C5), read only.
- **Background, read only:** SPEC-038 in `projects/PROJ-002-fast-and-flexible/specs/done/`, PATCH-005 in `patches/done/`.

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh: run word-list loops under `sh`. wasm32 tests by hand need `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime`. The fuzz toolchain is `nightly-2026-07-11` (DEC-014). Log long commands under `/private/tmp/claude-501/s/948065006017/scratchpad/patch006-build/`. Do not pipe a command you need the exit code of into `tail`. Never run or source `ci/gates-selftest.sh` whole. Never use `git stash`.

**Keep the waiting short.** Run checks that do not depend on each other at the same time, at most four heavy ones at once, each with its own `CARGO_TARGET_DIR`. Skip no check to save time. Do not time anything while other jobs run.

### Decisions and constraints

- `DEC-006` (evaluation rules and output bits: nothing in it may change).
- `test-before-implementation`, `public-friendly-content` (write "downstream user"; name no other product).

## Expected Deliverables

1. **Test first.** Apply the test diff alone and show the five named tests red on today's `src/compare.rs`. Record each test's first failing assertion.
2. **The fix,** items 1 to 5 of the patch's Fix section, with the limits stated in the rustdoc and in `docs/api-contract.md`: where the maximum is the true one, where it is still sampled, and that `canonical_bytes` is the identity check.
3. **Every figure in the new text measured or taken from the patch.** Re-measure the corrected 17-against-33 figures on the new code. They were measured on 0.2.0, and with the nodes included the maximum no longer depends on the sample count in the same way, so say what is true of the new code. The same goes for the reason given for the default of 68. Re-measure or remove the "33-point corpus table with its own 17-point resample" sentence.
4. **Mutants:** run all 15 in the patch's table, in scratch copies under the scratch directory above, never in the working tree. Record which tests catch each, and any row that differs from the table.
5. **Checks:**
   - `just gates`;
   - `cargo test --all-features` in debug and release, and `tests/compare.rs` on wasm32, recording the `COMPARE` lines (`nodes`, `signed_zero`, `symmetric`, `oracle`, digest);
   - the `compose` fuzz target for 60 s;
   - `just validate`.
6. **Wrap up:**
   - Fill PATCH-006's `## Patch Completion`.
   - Run `just advance-cycle PATCH-006 verify`.
   - Fill this handoff's handback, listing every existing test or helper you edited and why (signal `disclose-test-edits`).
   - Commit on branch `patch/patch-006`, which already exists and is checked out; do not create another. Push it. Do **not** open the PR.

## Out of Scope

- Everything in the patch's Out of Scope section, in particular new options, fields or figures, and the released 0.2.0 section of the CHANGELOG.
- New gates, recipes, flags, errors or public API. If the fix seems to need one, stop: add a question to `guidance/questions.yaml` and hand back `blocked`.
- `AGENTS.md`, the CHANGELOG, signal updates and `just archive-patch`: those are ship.
- Dispatching any workflow, publishing, tagging.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch and report; ship opens the PR.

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

- **Branch / PR:** `patch/patch-006`; no PR.
- **Completed at:** 2026-12-31
- **All acceptance criteria met?** yes
- **For `verify`:** not a verify handoff.
- **Existing tests and helpers edited** (`disclose-test-edits`), all as the patch's test diff, unchanged:
  - `oracle`: rule 7 and the order-free rule 5 written out; the p99 figures are taken before the node points are added.
  - `compare_red_pairs` (T3): the 17-sample grid over the 17 and 33-point looks now asserts p99 0 and a maximum above 0.04, not a maximum of 0.
  - `compare_signed_zero_bounds` (T8): the third pair's `worst` is `[0.0, -0.0, 0.0]`; a pair of `D1` cubes added; count 12 to 16.
  - `compare_digest` (T7): literal `0x313D070725260EE3` to `0x28E6E9505218C3CD`.
  - New: `first_table_nodes`, `ramp`, `d1`, `compare_sees_every_table_node` (T9).
- **Red before the fix** (first failing assertion of each):
  - `compare_sees_every_table_node`: `1D 65536: 0 for 0.45778`.
  - `compare_matches_oracle`: `tier1/domain_and_shaper.cube` vs `tier1/domain_only.cube`, 2 samples, trilinear: maxima 0 against the oracle's 0.25.
  - `compare_red_pairs`: `on_nodes.max_combined > 0.04` with the value 0.
  - `compare_signed_zero_bounds`: `worst` bits `[0, 0, 0]` against `[0, -0.0, 0]`, trilinear.
  - `compare_digest`: `0x313D070725260EE3` against the new literal.
- **Mutants:** all 15 caught by the tests the patch's table names. "One point short" was read as an axis of `N - 1` points (T9, oracle). The other reading, dropping only the last node, is caught by the oracle alone, since the grid already samples the upper bound.

### Cost self-report

- **Tokens (total):** null; the implementer cannot read its own count.
- **Estimated USD:** null
- **Duration (minutes):** 28 (approximate)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The Compare bullet in `src/lib.rs` was also updated.
  - The guarantee list carries one more condition than the patch's: evaluation must not overflow.
  - The corpus resample sentence was removed rather than re-measured into the text.
  - The 38 and 129-sample timings in the contract are new measurements on two 33-point tables (Apple M4 Pro, load average about 3); the other timings are the patch's.
- **Follow-up work identified:** none

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only the mutant "nodes of an axis one point short", which reads two ways.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.
3. **If you did this task again, what would you do differently?**
   — Run the `docs` gate on the rustdoc before the full `just gates`.
4. **Which kind of context problem was the worst one above?**
   — clarity
