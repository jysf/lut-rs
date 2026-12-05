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
  id: HANDOFF-035
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-010

project:
  id: PROJ-001
  stage: STAGE-002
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
  tokens_total: 6845637            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-010
  pr: https://github.com/jysf/lut-rs/pull/52
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "tokens_total is a floor, counted before the final commit. estimated_usd is null because docs/cost-tracking.md has no Opus 5.5 rates. Approved at 4e26f2e."
  synced_at: 2026-12-04
---

# HANDOFF-035: Verify SPEC-010 (error taxonomy, security fixtures, `parse` fuzz target), round 2

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-010` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 2.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-010-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md`
- **Round 1:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-034-verify-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md` (the punch list, the mutant families, the accepted residue and the agreed deviations)
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-033-build-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md` (its "Rework 1" section)
- **Decision:** `./decisions/DEC-014-fuzz-crate-and-toolchain.md` (the flag line and Validation were changed in rework 1, with the user's approval)
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

As in HANDOFF-034: DEC-003, DEC-009, DEC-010, DEC-012, DEC-014; `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### What changed since round 1

Rework 1 is one commit, `4e26f2e`, on top of `f60edce`:
- **Item 1:**
  - The fuzz flag is now `-malloc_limit_mb=2`, and the `alloc` fault plants 4 MiB.
  - `memory_bound` tracks the largest single allocation and asserts it is at most 2 MiB on four 65,536-byte worst cases (unknown keywords, comments, 3D rows, 1D rows), in both modes.
  - There is a new self-test red case, `fuzz-single-alloc` (`LUT_RS_SINGLE_ALLOC_LIMIT`).
  - DEC-014, the spec, `docs/api-contract.md` and `guidance/toolchain-brief.md` are updated.
- **Item 2:**
  - `fuzz/src/check.rs` is split into `check_results` (pure), `check_all` and `check`. A `cfg(test)` `set_test_parse` stand-in lets `#[should_panic]` tests drive `check`.
  - New tests in `tests/properties.rs`: `check_results_*`, `check_panics_on_a_p1_violation`, `check_panics_on_a_p6_violation`, `check_does_not_panic_without_a_violation`, `bitwise_comparison_covers_3d_and_shaped_bodies` and `bitwise_comparison_tells_a_prefix_table_from_the_longer_one`.
- **The builder's mutant results:** 28 new mutants. The survivors it calls equivalent are each size check or the table-length check dropped alone (each guards the other), plus round 1's three agreed equivalents.

### How to run this round

- Confirm `git diff f60edce 4e26f2e -- src` is empty, or that any change there is behaviour-free. The rework was meant to touch no library code.
- **Item 1.** Reproduce it yourself:
  - Round 1's input (`A\n` x 16385) runs clean through the fuzz target with the new flags.
  - The `fuzz-alloc` and `fuzz-single-alloc` self-test cases go red for the right reason.
  - Check the measured peaks against the arithmetic: the worst case within `-max_len=65536` is 1,572,864 bytes.
  - Mutate the new single-allocation check (ceiling raised, one worst case dropped, tracking the total instead of the largest) and confirm something fails, or record it as residue under the stop rule.
- **Item 2.** Rebuild YOUR OWN versions of round 1's seven survivors:
  - `check` never panics;
  - P1 skipped on the Err path;
  - P6 not called;
  - `same_cube_bits` dropping the D3 table, the domain, the shaper, or the shaped lut.
  Confirm each now fails a test. Judge the builder's new equivalents. Check that `set_test_parse` cannot reach the fuzz build or the library, and that the new tests pass for the right reason (not, for example, because the stand-in always returns a violation).
- Do not reopen round 1's accepted residue or start new mutant families outside the reworked code. Only a survivor in the reworked code, or a new test that passes for the wrong reason, may go on a punch list, under the same stop rule.
- **Docs consistency:**
  - DEC-014's Validation still says the self-test shows the fuzz gate red "three ways". Say whether that now needs to read four (a punch item only if it misstates what the self-test checks).
  - The spec's corrected nightly quote and the 4.1 MB worst case.
- **CI:** confirm the `gate fuzz` and `gates self-test` jobs on head `4e26f2e` finished green (`gh pr checks 52`). If they are still running, wait for them. If either is red, read its log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`.
- **Local checks:** run `cargo test --locked` on host and MSRV 1.90, `just gates`, `REQUIRE_ALL=1 ./ci/gates-selftest.sh` (or the fuzz cases of it, if the full run is too slow, and say which), `just validate` and `just decisions-audit --changed main`.
- **Cost:** the builder's rework cost (17.08M) is a floor; do not re-sum it.

## Expected Deliverables

Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code; new mutant families outside the reworked code; reopening accepted residue.
- Per-sample OCIO agreement (STAGE-003), the writer (SPEC-011).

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

- **Branch / PR:** https://github.com/jysf/lut-rs/pull/52 at head `4e26f2e`. The verify records are on local branch `verify/spec-010` and have not been pushed.
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** Yes. Both round 1 punch items are fixed, and every mutant I rebuilt in the reworked code is killed or is accepted residue under the stop rule.
- **For `verify`:** ✅ APPROVED at `4e26f2e`

**Library untouched.** The diff from `f60edce` to `4e26f2e` under `src/` is empty.

**Item 1, the malloc limit (reproduced)**

- The `parse` fuzz binary (`nightly-2026-07-11`, cargo-fuzz 0.13.2) on `A\n` x 16,385 and on `A\n` x 32,768 (65,536 bytes, the `-max_len` worst case):
  - with `-malloc_limit_mb=1`, both give `out-of-memory (malloc(1572864))`;
  - with `-malloc_limit_mb=2`, both run clean (9 ms and 17 ms).
- The `memory_bound` largest single allocations match the arithmetic exactly:
  - unknown keywords: 32,768 x 48 = 1,572,864;
  - comments: 32,768 x 24 = 786,432;
  - 3D rows: (65,535 - 15) / 6 + 1 = 10,921 rows x 12 = 131,052;
  - 1D rows: (65,532 - 18) / 6 + 1 = 10,920 rows x 12 = 131,040.
- I found no larger case. The next `extra` doubling needs 32,769 entries, which is at least 65,537 bytes. Warnings are kept once per kind (`Sink::warn`). The row reserve is capped by the input that remains.
- `fuzz-alloc` and `fuzz-single-alloc` both went red for the stated reason, matching `out-of-memory \(malloc\(4194304\)` and `single allocation of 1572864 bytes reaches the ceiling 1000000 bytes`.

**Mutants of the single-allocation check** (`fuzz/src/bin/memory_bound.rs`; each mutant was run through the bin as the gate's control and with `LUT_RS_SINGLE_ALLOC_LIMIT=1000000` as the `fuzz-single-alloc` case, then restored)

| Mutant | Result | Killed by / why it is residue |
|---|---|---|
| Unknown-keyword worst case dropped | killed | `fuzz-single-alloc`: the largest remaining case, 786,432, is under 1,000,000, so the gate stays green |
| Lenient mode dropped (`[true]` only) | killed | `fuzz-single-alloc`, for the same reason |
| `realloc` not tracked | killed | `fuzz-single-alloc`: Vec growth goes through `realloc` |
| Total instead of largest (`fetch_add`) | killed | the control: the total reaches 3,178,352, so the gate is red on clean code |
| Ceiling raised to 64 MiB | survived | residue. No current input comes near 2 MiB, and the control pins the `-malloc_limit_mb=2` flag text. If a parser change pushed an allocation past 2 MiB, libFuzzer would report it as an OOM, so the gate would go red rather than stay silent. |
| Comment case dropped; 3D-rows case dropped | survived | residue. These cases are below the unknown-keyword case and under half the ceiling. |
| Peak heap instead of largest single allocation | survived | residue. Peak is always at least the largest single allocation (here 1,605,680), so this can only over-report, never miss a breach. |
| `>` instead of `>=` | survived | residue. It differs only at exactly 2 MiB, and `>=` is the conservative side of libFuzzer's `>` test. |

**Item 2: my versions of round 1's seven survivors** (`fuzz/src/check.rs`, run against `--test properties --test security`, then restored)

| Mutant | Killed by |
|---|---|
| `check` never panics (`check_all(src).or_else(\|_\| Ok(()))`) | `check_panics_on_a_p1_violation`, `check_panics_on_a_p6_violation` |
| P1 skipped on the `Err` path (`Err(_) => {}`) | `check_panics_on_a_p1_violation`, `check_results_applies_p1_to_an_error_in_either_mode` |
| P6 not called (both `check_same` calls removed) | `check_panics_on_a_p6_violation`, `check_results_applies_p6_to_each_mode` |
| D3 table comparison dropped | `bitwise_comparison_covers_3d_and_shaped_bodies` |
| D3 domain comparison dropped | `bitwise_comparison_covers_3d_and_shaped_bodies` |
| Shaper comparison dropped | `bitwise_comparison_covers_3d_and_shaped_bodies`, `bitwise_comparison_tells_a_prefix_table_from_the_longer_one` |
| Shaped lut table dropped; shaped lut domain dropped (two mutants) | `bitwise_comparison_covers_3d_and_shaped_bodies` |

**More mutants in the reworked code, all killed:**

| Mutant | Killed by |
|---|---|
| P1 on errors for lenient only | `check_results_applies_p1_to_an_error_in_either_mode` |
| P6 for lenient only | `check_results_applies_p6_to_each_mode` |
| `check_all` reuses the first results instead of parsing again | `check_panics_on_a_p6_violation` |
| The repeat strict parse made lenient | five corpus and property tests |
| Strict never parsed | the same five tests |
| `check_modes` not called | `check_results_applies_p2_and_p3` |
| P1, P4 and P5 skipped on the `Ok` path | `check_results_applies_p1_p4_and_p5_to_an_accepted_result` |
| The stand-in ignored by `run` | both `check_panics_*` tests |

**The builder's new equivalents.** I agree that each one is equivalent:
- The table-length check dropped alone survives, and so do the 3D size check and the 1D size check dropped alone. Each guards the other: the constructors tie the table length to the size, so different sizes always give different lengths.
- With both dropped (the length check and the 3D size check), the mutant is killed by `bitwise_comparison_tells_a_prefix_table_from_the_longer_one`.

**The new tests pass for the right reason:**
- `violating_parse` returns line 99, which the P1 message names.
- `nondeterministic_parse` returns valid columns (1 to 3 on `ab\n`), so P1 and P2 pass and only P6 can fire, and the expected text is P6's.
- `check_does_not_panic_without_a_violation` runs the real parser.
- The stand-in is thread-local. The suite also passes with `--test-threads=1`.
- `set_test_parse`, `TEST_PARSE` and the hook in `run` are all `#[cfg(test)]`. They appear nowhere in `src/`, and `cargo fuzz build` does not set `cfg(test)`.

**Docs consistency:**
- DEC-014's Validation still says "red three ways", and so do the comment at `ci/gates-selftest.sh:300` ("then three red cases"), `guidance/toolchain-brief.md` and the spec's acceptance line.
- None of these misstates what the self-test checks: the three named reds are still shown. Each sentence beside them mentions the single-allocation check, but not that it has its own red case (`fuzz-single-alloc`).
- Not a punch item. It is worth a "four ways" wording pass at ship or later.
- The spec's nightly quote matches `rustc +nightly-2026-07-11 -vV` (`375b1431b 2026-07-10`). 340,161 x 12 = 4,081,932 bytes, which is about 4.1 MB, and the 3D table alone is 3,295,500 bytes, about 3.3 MB.

**Local checks**

| Check | Result |
|---|---|
| `cargo test --locked`, host | pass |
| `cargo +1.90.0 test --locked` | pass |
| `just gates` | exit 0 |
| `REQUIRE_ALL=1 ./ci/gates-selftest.sh` (full run) | 28 passed, 0 failed, 0 skipped, including `fuzz-control`, `fuzz-panic`, `fuzz-alloc`, `fuzz-memory`, `fuzz-single-alloc`, `fuzz-lock` and `fuzz-corpus-order` |
| `just validate` | pass |
| `just decisions-audit --changed main` | advisory only |

**CI on PR #52 at `4e26f2e`:** every check passes, including `gate fuzz` (21m33s) and `gates self-test` (7m4s).

### Cost self-report

- **Tokens (total):** 6,845,637. This is a floor, measured before the final commit.
- **Estimated USD:** null: `docs/cost-tracking.md` has no Opus 5.5 rates.
- **Duration (minutes):** about 75
- **Source of the number:** the session transcript (`subagents/agent-aa35d7890cb35d0db.jsonl`), counting each `message.id` once with its largest output. `basis: transcript`.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier.
- **Follow-up work identified:**
  - Wording: "three ways" should read "four ways" in DEC-014's Validation, `guidance/toolchain-brief.md`, the self-test comment and the spec. This is optional and has no effect on behaviour.
  - Optional: tie `SINGLE_ALLOC_CEILING` to the `-malloc_limit_mb` in `ci/gates.sh`, so that raising one without the other fails.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. The handoff named each mutant to rebuild, and the stop rule settled the survivors.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start the full self-test and the CI wait first. They were the longest steps, and the mutants could run alongside them.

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
