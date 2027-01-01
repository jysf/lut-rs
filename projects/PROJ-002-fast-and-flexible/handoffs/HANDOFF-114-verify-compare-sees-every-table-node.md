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
  id: HANDOFF-114
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-31
  status: completed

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
  status: completed
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 25
  branch: patch/patch-006
  pr: null
  completed_at: 2026-12-31
  notes: "tokens_total and estimated_usd are null: the verifier cannot read its own token count; the orchestrator sums them from the transcript. duration_minutes is approximate."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-114: compare sees every table node

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `PATCH-006` to `claude-opus-5-6` (acting as
verifier) for the **independent verify**. You did not write this patch; the patch pass was
HANDOFF-113 (claude-sonnet-5-6), from a prototype written at design. Judge the code at the
pushed commit against the patch, not against the builder's report or the prototype's results.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-006-compare-sees-every-table-node.md`. Its `## Verification` section is your checklist.
- **The patch pass's report:** HANDOFF-113's `## Handback` and PATCH-006's `## Patch Completion`. Treat their claims as claims to check.
- **The diff:** `git diff d2805fc..HEAD` on branch `patch/patch-006` (code at `71b587d`; `d2805fc` has the code released as 0.2.0).

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh: run word-list loops under `sh`. wasm32 tests by hand need `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime`. The fuzz toolchain is `nightly-2026-07-11` (DEC-014). Put scripts, logs, mutants and scratch crates only under `/private/tmp/claude-501/s/948065006017/scratchpad/patch006-verify/`. Do not pipe a command you need the exit code of into `tail`. Never run or source `ci/gates-selftest.sh` whole. Never use `git stash`.

**Keep the waiting short.** Run checks that do not depend on each other at the same time, at most four heavy ones at once, each with its own `CARGO_TARGET_DIR`. Skip no check to save time. Take timings last, when none of your own jobs is running, and record the load average.

### Decisions and constraints

- `DEC-006` (evaluation rules and output bits: nothing in it may change).
- `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

1. **Every check in the patch's `## Verification` section,** each with its result.
2. **Mutants:** all 15, then your own. For "one point short in a 1D table", run both readings: an axis of `N - 1` points, and the last node dropped. Say whether the second needs a better test than the oracle.
3. **The guarantees,** with tests of your own: random `D1` pairs of different sizes and domains, and `D3` pairs of one size and domain, both interpolations, against dense random points, with and without an explicit box. Judge whether "up to rounding" is a fair description of any excess you find. Check the condition the builder added (evaluation must not overflow; a parsed table's never does).
4. **Order independence of `worst`,** as the patch lists it.
5. **Text against code:** rules 1 to 7 and the guarantee list in the `compare` rustdoc, `docs/api-contract.md` and the oracle; the README and `src/lib.rs` bullets; the NaN wording against `src/eval.rs`; the README link to the contract section.
6. **Figures:** reproduce the 17-against-33 maxima and p99s. Re-measure the contract's 38-sample (1.5 to 1.6 ms) and 129-sample (38 to 39 ms) timings, which were taken at a load average of about 3, and the default-options row.
7. **CI:** the PR is not open yet; you do not need CI results. Say which claims only CI can show.
8. **Wrap up:**
   - Fill this handoff's handback with `verdict:` approved, punch-list or rejected, and a `## Handback` that lists every finding with file, line, severity and a reproduction.
   - Commit the handoff (and nothing else) on `patch/patch-006` and push. Do not fix findings yourself; do not open the PR.

## Out of Scope

- Fixing anything. A finding goes in the punch list.
- The patch's Out of Scope items.
- Dispatching any workflow, publishing, tagging.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the handoff commit and return your verdict.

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
- **Verdict:** ⚠ PUNCH LIST, for the code at `71b587d`. No defect was found in `src/compare.rs`. The list is missing tests (F1 to F4) and one sentence (F5).
- **All acceptance criteria met?** Every check passes; "look for a mutant the tests miss" found four, and the "up to rounding" guarantee needs a qualifier.

### Findings

Each test gap is a mutant that passes all 9 tests in `tests/compare.rs` and changes the result for tables a caller can have. The unmutated code gives the right answer in every case.

- **F1, medium, `tests/compare.rs`, T9 "1D domains" (code: `src/compare.rs`, `same_nodes`).** If `same_nodes` compares only the upper bounds, nothing fails: T9's pair shares its lower bound, not its upper one. Reproduction: `LUT_1D_SIZE 1024` of zeros over [-9, 1], against the same size over [0, 1] with entry 701 set to 0.75, default options. The code gives a maximum of 0.75; the mutant gives 0, the bug this patch fixes. Add a pair with equal upper and different lower bounds.
- **F2, low, `tests/compare.rs` (code: `is_before`).** Dropping the red comparison survives, so nothing pins the last tie-break of rule 5 between nodes. Reproduction: zeros in a 3-point 3D table with entry 2 at 0.5, against zeros in a 5-point one with entry 1 at 0.5, default options. `worst` is `[0.25, 0, 0]`; the mutant gives `[1, 0, 0]`.
- **F3, low, `tests/compare.rs` (code: `clamp_to`, lower bound).** `*x < lo` in place of `total_cmp` survives. Reproduction: two 2-point 3D tables of zeros, one with `DOMAIN_MIN 0 -0 0`, compared with `domain: Some(Domain::UNIT)`. `worst` is `[0, 0, 0]`, the lower corner; the mutant gives `[0, -0, 0]`.
- **F4, low, `tests/compare.rs`.** No test has a wrong entry in a 3D table over 65 points. A mutant that skips the node pass there survives. Reproduction: a 129-point table of zeros against one with entry `51 + 101 * 129 + 77 * 129^2` at 0.5, default options: 0.5, and 0 from the mutant.
- **F5, low, `src/compare.rs` rustdoc and `docs/api-contract.md`, the `D1` guarantee ("the true maximum over the sampled box, up to rounding").** The rounding is that of the node's coordinate, and a steep table over a narrow domain far from 0 magnifies it. Reproduction: two `LUT_1D_SIZE 4096` tables over [1000, 1001], one all zeros, the other zeros except entries 2184 to 2186 at -0.9, 1 and 0.95; 9 samples. The maximum is 0.9517, and the input 1000.5336 shows 0.9892. With random neighbours the gap reached 22% of the difference (offset 100, 65,536 entries). Over [0, 1] the same search found no gap at 4,096 or 65,536 entries. Suggested: say that the nodes are visited at their `f32` coordinates, so the maximum can fall short where the domain is narrow, far from 0 and finely divided.

### Checks

| Check | Result |
|---|---|
| `just gates` | pass, all 12 gates, including msrv and wasm-test |
| `tests/compare.rs`, debug, release, wasm32 | 9 of 9 each; `nodes=10`, `signed_zero=16`, `symmetric=316`, `oracle=400`, digest `0x28E6E9505218C3CD` |
| `cargo test --all-features` | debug 552 passed, release 558 passed, 0 failed |
| New tests on `d2805fc` | the five named tests fail, 4 pass |
| p99 and `samples` against the 0.2.0 code | same bits on 560 comparisons of parsed corpus files (neighbour steps 1, 7, 29; 20 and 68 samples; both interpolations); `max` never fell |
| `compose` fuzz, 60 s | clean, 49,313 runs in 61 s |
| `LUT_RS_FUZZ_FAULT=compare` | fails C2 |
| `just validate` | pass |
| `just decisions-audit --changed main` | DEC-003 only (`src/lib.rs`, doc text); consistent |

- **Guarantees** (200,000 random points a pair; entries in [0, 1)):
  - `D1`, 480 pairs of different sizes and domains, with and without a box: domains near 0, worst excess 3.0e-6 up to 300 entries and 1.1e-3 at 2,000 to 65,536; domains near 1,000, 1.2e-2. This is F5.
  - `D3`, one size and domain, 80 pairs per case: no excess without a box or with a box containing the domain, both interpolations. With a box that cuts cells, 0.148 (tetrahedral), which the text calls sampled.
  - The overflow condition is right and needed: T6's `f32::MAX` table gives `inf` between finite nodes. Parsed 3D tables with entries and bounds at ±1e37 stay finite.
- **Order of `worst`:** 60,000 random pairs (`D1`, `D3`, shaped; bounds from -1, -0, 0, 1; repeated entries; half with an explicit box; 13,847 with infinite differences) are the same both ways round and equal a separate scan written from rule 5.
- **Text against code:** rules 1 to 7 and the guarantee list agree in the rustdoc, the contract and the oracle; no sampled case is called exact; the README and `src/lib.rs` bullets and the NaN wording match the code; the README anchor matches the contract heading.
- **17 against 33:** maximum 0.0466 at 2, 17, 33, 38, 65, 68, 97 and 129 samples; p99 0 at 17, then 0.0466, 0.0403, 0.0466, 0.0445, 0.0466, 0.0349. All as written.

### Mutants

- **The patch's 15:** all caught by at least the tests the table names. "One point short" as `N - 1` points: T9 and the oracle. With the last node dropped: the oracle alone, on corpus pairs; that is enough, no better test is needed.
- **Added, caught (26):** first node dropped (1D; 3D on each axis); last node dropped (3D, each axis); 3D axis one short; clamp on one side only (two); only `b`'s nodes; `same_nodes` by `==`, by lower bound only, or true for mixed kinds; only red's node in 1D; node pass fixed to either interpolation (two); channel maxima not updated by nodes, or only when the combined one rises; green first; green left out; `<` on tuples; `worst` starting at 0; nodes counted in `samples`; only the larger table's nodes; nodes clamped to `a`'s domain.
- **Added, survived (6):** F1 to F4, and two accepted as residue:
  - `*x > hi` in `clamp_to`: needs a caller's box with an upper bound of `-0.0`; no file gives one.
  - ties between infinite differences not broken: needs a built table near `f32::MAX`. The 60,000-pair check covers the real code.

### Timings

Apple M4 Pro, release, 7 runs, none of my jobs running, load average 3.8 to 4.0.

| Case | Measured (ms) | Contract (ms) |
|---|---|---|
| 33 points, 38 samples | 1.54 to 1.66 | 1.5 to 1.6 |
| 33 points, 129 samples | 39.6 to 41.1 | 38 to 39 |
| 17 points, default | 6.6 to 10.8 (first case run, noisy) | 5.8 to 5.9 |
| 33 points, default | 6.3 to 6.6 | 6.2 to 6.6 |
| 65 points, default | 10.0 | 10.1 to 10.4 |
| 129 points, default | 38.6 to 39.1 | 39 to 41 |
| 256 points, default | 269 to 271 | 276 to 282 |
| 65,536-entry `D1`, default | 5.2 to 5.4 | 4.7 to 5.0 |

The 129-sample and `D1` rows came out 4 to 8% above the text on a loaded machine; not a finding.

### Not checked

- The digest and tests on x86_64, and every CI job: only CI can show them.

### Cost self-report

- **Tokens (total):** null; the verifier cannot read its own count.
- **Estimated USD:** null
- **Duration (minutes):** 25 (approximate)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** F1 to F5. Older than this patch: "only of tables of 68, 135 or 202 points" holds for 3D sizes; a 1D table of 269 points also shares nodes with the default grid.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — "Up to rounding" gives no scale, so whether an excess breaks the guarantee was a judgement.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.
3. **If you did this task again, what would you do differently?**
   — Write the reproduction for each surviving mutant at once; my first `same_nodes` pair did not separate the two.
4. **Which kind of context problem was the worst one above?**
   — clarity
