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
  id: HANDOFF-060
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-09
  status: completed                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-021

project:
  id: PROJ-001
  stage: STAGE-004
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
  tokens_total: 11172197               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 110
  branch: verify/spec-021
  pr: https://github.com/jysf/lut-rs/pull/108
  completed_at: 2026-12-10               # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the full verify transcript (subagent file agent-a66a7ca92f4e3038a, 80 messages, each message.id once with its largest output_tokens): 11,172,197. The verifier reported a floor of 10,373,169. APPROVED at a85d9d3. estimated_usd is null because the per-model rates were not looked up."
  synced_at: 2026-12-10
---

# HANDOFF-060: Verify SPEC-021 (harness threshold pins and negative-shaper slack), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-021` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-021-stage-003-carry-over-patch-a-corpus-case-or-a-doctored-self.md`. Your checklist: "Behaviour", "Acceptance Criteria", "Failing Tests" and "Nearest wrong behaviour" (items 1 to 7).
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-059-build-stage-003-carry-over-patch-a-corpus-case-or-a-doctored-self.md`. Read the handback for:
  - the failing-first evidence;
  - the measured `c`, `k` and `x - b`;
  - the crafted file and its checksums;
  - the mutants;
  - the deviations: the table offset by 1000, the fraction of 0.0997, the two added controls, and `floor_up` refusing a non-finite amount;
  - the tests edited after tests-first.
- **Prior residue:** HANDOFF-058 (H7, H8, H15, H16) and HANDOFF-052 (`ex_step_sign`, `ex_step_neg_rebuild`).
- **Code:** `examples/oracle_image.rs`, `oracle/per_image.sh`, `oracle/per_sample.sh`, `examples/oracle_samples.rs`, `oracle/FINDINGS.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-009, DEC-011 and DEC-012, all read-only.

### Constraints that apply

- `test-before-implementation`, `public-friendly-content` and `zero-runtime-dependencies`.
- **Signals:** `red-case-both-sides`, `equivalence-needs-two-faults`, `grep-tab-bsd-vs-gnu` and `sandbox-rejects-eval-word`.
- **ffmpeg is a black box.** Measure it; never read its source.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/108, merged into main at `a85d9d3` (head `12a5cbe`). Its commits:
  - `6306d6d`: tests first, against stub faults;
  - `0d8b2d1`: the faults and the crafted checksums;
  - `53c9d7e`: the crafted table offset;
  - `aeb3058`: the FINDINGS note and the log lines;
  - `866af2d` and `12a5cbe`: the handback.
- **Oracle runs:**
  - 48489907807 on `aeb3058`: jobs 148957994721 (container), 148957995131 (`ubuntu-24.04`), 148957995305 (`macos-15`) and 148957995363 (`ubuntu-24.04-arm`);
  - an earlier run, 48487603673, on `0d8b2d1`.
- **CI and oracle on `12a5cbe`:** both succeeded.

### How to run this round

**1. Mutants, all in this round,** each applied in your worktree and restored after:
- every "Nearest wrong behaviour" item, with your own patches;
- the fault parsing: `floor_up:` with a bad, empty or non-finite amount, and `floor_out:` with a bad, negative or overflowing count;
- the new cases' own assertions: each `max_d`, `min_d` and `outside=` check removed or loosened;
- re-run at least 5 of the builder's kills.

**2. The stop rule.** A survivor goes on the punch list only if it lets a wrong result pass. Record the rest as accepted residue, one line each.

**3. Judge the deviations:**
- **The offset.** Confirm the "drop one ±1 ULP step" mutants really survived on the scaled-only table and die on the offset one.
- **The fraction.** Confirm `x - b` is exactly `frac + d` on every platform, which makes the 0.0005 margins independent of the platform.
- **Each test edited after tests-first:** none loosens an assertion.

**4. Re-measure independently:**
- Build the tests-first commit `6306d6d` on its own and confirm each new case is red against the stubs for its own reason.
- Recompute the crafted file's slack with your own independent construction, for both interpolations, and compare it bit for bit.
- On the host, rerun the constant-table measurement with your own constant: check that ffmpeg gives code `k` and that `x - b = frac + d`.

**5. CI.** Read each oracle job's log for the new cases' printed values, the golden lines and the real corpus's `PERIMAGE` lines, which must equal SPEC-020's.

**6. Also check:**
- `git diff 447d812..a85d9d3 -- src/ tests/corpus/ fuzz/ decisions/ docs/brief/ Cargo.toml Cargo.lock` is empty.
- Run `just validate`, `just gates`, `cargo test --locked`, the self-tests on the host, and `just decisions-index --check`.
- **Cost:** the orchestrator re-sums the builder's figure. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing any decision or the brief.
- `SKIP_AT` (H1).

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/108 (merged at `a85d9d3`, head `12a5cbe`); this handback is on the local branch `verify/spec-021`.
- **Completed at:** 2026-12-10
- **All acceptance criteria met?** yes.
- **For `verify`:** ✅ APPROVED at commit `a85d9d3`.

**Scope check.** `git diff 447d812..a85d9d3 -- src/ tests/corpus/ fuzz/ decisions/ docs/brief/ Cargo.toml Cargo.lock` is empty. The change touches only `examples/oracle_image.rs`, `oracle/per_image.sh`, `oracle/per_sample.sh`, `oracle/FINDINGS.md` and the spec's own files. No CI job is renamed.

**Test-before-implementation.** I built `6306d6d` on its own (a `git archive` copy in the scratch directory, its own target directory), with `fail()` made non-fatal in that copy so every case reports. Against the stub faults:

| case | red for |
|---|---|
| `perimage_floor_high_inside` | `min_d`/`max_d` 0.099677/0.099678 outside [1.049, 1.05] |
| `perimage_floor_high_outside` | exit 0 wanted 1; no `reason=floor_high`; `min_d`/`max_d` outside [1.050001, 1.051] |
| `perimage_floor_low_inside` | `min_d`/`max_d` outside [-0.05, -0.049] |
| `perimage_floor_low_outside` | exit 0 wanted 1; no `reason=floor_low`; `min_d`/`max_d` outside [-0.051, -0.050001] |
| `perimage_differs_at_threshold` | not `outside=1000` (it is 0) |
| `perimage_differs_above_threshold` | exit 1 wanted 0; no `reason=ok`; not `outside=1001` |
| `persample_crafted_file` and the four crafted `persample_run_golden` lines | checksum 2355419974 against the placeholder; 3427371591, 2729609035, 3083413016, 2529456555 against 0 |

The two controls (`perimage_floor_control`, `perimage_differs_none`) pass against the stubs, as controls should. Each case is red for its own reason.

**Tests edited after tests-first** (`git diff 6306d6d a85d9d3 -- oracle/per_image.sh oracle/per_sample.sh`): the placeholder checksums replaced by measured ones; the crafted table's `1000 +` offset with its comment; two log-only lines (`printf` in `floor_pin`, `show_excl`). No assertion is removed or loosened, and every range and expected string is unchanged.

### Independent measurements (host: macOS arm64, native oracle)

- **The crafted file, written by my own Python program** (exact fractions, not the script's `awk`): checksum 1409842056, the pinned value. The shipped `oracle_samples run` on it gives `out.f32` 3924650486 and `slack.f32` 1321941849 (trilinear), 3544694894 and 1480592579 (tetrahedral), the pinned values.
- **Independent slack.** A throwaway Rust program (scratch only, lut-rs by path) builds the 1 and 2 ULP neighbours with its own sign-magnitude function (`bits ± 1` by sign and direction, zero handled apart), checked against `f32::next_up`/`next_down` on every shaper output (0 mismatches), and takes the largest `|moved - base|` over the four steps on each axis. Its slack file is **byte-identical** to `oracle_samples`'s for both interpolations. 446 of 512 points have a negative shaper output (755 negative components); max slack 6.1035e-4 (trilinear), 4.8828e-4 (tetrahedral).
- **The offset deviation, confirmed.** The same program emulates each mutant on each table:

  | table | interp | drop -1 | drop +1 | drop -2 | drop +2 | `ex_step_sign` | `ex_step_neg_rebuild` |
  |---|---|---|---|---|---|---|---|
  | offset (shipped) | trilinear | 7 | 5 | 191 | 212 | 910 | 910 |
  | offset (shipped) | tetrahedral | 3 | 8 | 199 | 207 | 966 | 966 |
  | scaled only (first build) | trilinear | **0** | **0** | 268 | 237 | 935 | 935 |
  | scaled only (first build) | tetrahedral | **0** | **0** | 232 | 201 | 977 | 977 |
  | shaper over [0, 1] (item 7) | trilinear | 0 | 0 | 297 | 203 | **0** | **0** |
  | shaper over [0, 1] (item 7) | tetrahedral | 2 | 1 | 328 | 188 | **0** | **0** |

  (components of 1536 whose slack changes). On the scaled-only table the two "drop a 1 ULP step" mutants are invisible, as the builder said; on the offset table they change 7/5 and 3/8 components, the builder's figures. The scaled-only file's checksums (2355419974; 3427371591, 2729609035, 3083413016, 2529456555) are the ones the builder pinned first. Item 7: on a shaper over [0, 1] the sign mutants change nothing, and its slack checksums (2843093129 trilinear, 8327949 tetrahedral) are the builder's.
- **The constant table, with my own constant** `c = 0.0000213` (`f32` 2.1300000299e-5, `x` = 1.3958955), through `PERIMAGE_EXTRA_DIR`: ffmpeg's code is `k = 1` under both interpolations, `x - b` = 0.395895 to 0.395896 on all 196,608 samples, and with `floor_up:d` it is `frac + d` to 1e-6: d = 0.6 gives 0.995895/0.995896, d = -0.3 gives 0.095895/0.095896, d = 0.9407 gives 1.336595/1.336596 (`reason=floor_high`). The u16 check stays at `max=0`. So the fraction is platform-independent by construction, and the 0.0005 margins are 500 times the 1e-6 spread.
- **Fault parsing, measured on the shipped binary** (`PERIMAGE_ONLY=tier1/identity_2.cube`): `floor_up:x`, `floor_up:`, `floor_out:x`, `floor_out:`, `floor_out:-1`, `floor_out:4294967296` and `floor_out:1.5` exit 2 with `reason=harness` and a "bad ..." message; `floor_up:inf`, `-inf`, `NaN` and `1e39` exit 2 with "not finite". `floor_up:-0.5` and `floor_out:4294967295` (more than the buffer, moves every sample) run.
- **Locally:** `oracle/per_image.sh --selftest` and `oracle/per_sample.sh --selftest` pass (all eleven new lines print the CI figures below); `cargo test --locked` (467 passed, 0 failed), `just gates` (rc 0), `just validate` and `just decisions-index --check` pass.

### CI logs read

Oracle run 48489907807 on `aeb3058` (jobs 148957994721 container, 148957995131 `ubuntu-24.04`, 148957995305 `macos-15`, 148957995363 `ubuntu-24.04-arm`) and oracle run 48491364837 on the PR head `12a5cbe` (jobs 148965064019, 148965063511, 148965064092, 148965063891), all green; CI 48491364901 on `12a5cbe` green. Read with `gh api --allow-escape-sequences .../jobs/<id>/logs`. On all eight jobs:
- `perimage_floor_control` `min_d=0.099677 max_d=0.099678`; high inside/outside `1.049500/1.049501` and `1.050500/1.050501`; low inside/outside `-0.049500/-0.049499` and `-0.050500/-0.050499`;
- `perimage_differs_none` `outside=0`, `_at_threshold` `outside=1000` (moved), `_above_threshold` `outside=1001 reason=ok`;
- `ok persample_run_golden` (so the crafted checksums are identical on every job);
- real-corpus `PERIMAGE` lines equal SPEC-020's (`oracle/FINDINGS.md` at `447d812`): `-0.023212/1.026481 skipped=65535` and `-0.047389/1.024241 skipped=21882` on the container, `ubuntu-24.04` and `ubuntu-24.04-arm`; `-0.021232/1.017063` and `-0.036797/1.024241` on `macos-15`; 40 of 40 pass, 10 excluded.

### Mutants (my own patches, each in a scratch copy of the merged tree with its own target directory; every file restored after each; no copy left dirty; the worktree was never mutated)

**Nearest wrong behaviour, all killed:**

| # | mutant | killed by |
|---|---|---|
| 1 | `DIFFERS_MIN_OUTSIDE` 0 | `perimage_differs_at_threshold` (exit 0, row held at `outside=1000`) |
| 1 | `DIFFERS_MIN_OUTSIDE` 999 | same |
| 1 | `DIFFERS_MIN_OUTSIDE` 1001 | `perimage_differs_above_threshold` (row moved at `outside=1001`) |
| 2 | `-gt` to `-ge` | `perimage_differs_at_threshold` |
| 3 | `FLOOR_HIGH` 1.051 / 1.049 | `perimage_floor_high_outside` / `perimage_floor_high_inside` |
| 4 | `FLOOR_LOW` -0.051 / -0.049 | `perimage_floor_low_outside` / `perimage_floor_low_inside` |
| 5 | `floor_out` moves `n - 1` / `n + 1` | `perimage_differs_at_threshold` (`outside=999`) / `perimage_differs_none` (`outside=1`) |
| 6 | `ex_step_sign`, `ex_step_neg_rebuild` | crafted trilinear `slack.f32` (3955077300) |
| 6 | drop -1 / drop +1 | crafted trilinear `slack.f32` (639548732 / 317219363) |
| 6 | drop -2 / drop +2 | the Resolve shaper's `slack.f32` (4079206594 / 2985399392) |
| 7 | shaper with no negative output | shown above: the sign mutants change 0 components, so they would pass |

These include the builder's kills re-run (all of rows 1 to 6 are the builder's; same killing case and same checksums).

**Fault behaviour, killed:** `floor_up` ignoring its amount (control, `min_d` 0.199677); `floor_up` taking `|d|` (low inside, 0.248854); `floor_out` adding half a code (at-threshold, `outside` not 1000); `floor_up` applied to every other sample only (`R_half`: high inside, `min_d` 0.099677).

**Assertion mutants (removed or loosened):** each alone passes, as it must on correct code. Each paired with the fault it guards:
- `in_range` removed from `floor_pin`, or every range widened to [-9, 9]: with `R_half` both survive; with the ranges, `R_half` is killed. So the `min_d`/`max_d` assertions are what stop a case passing on some other sample.
- all three `outside=` checks removed: `floor_out` `n + 1` with `DIFFERS_MIN_OUTSIDE` 1001 survives, and `n - 1` with 999 survives; with the checks both are killed (`outside=1`). So the `outside=` assertions are what pin the threshold to the fault, rather than the two moving together.
- crafted `check_run` lines removed: `ex_step_sign`, `ex_step_neg_rebuild` and drop -1 all survive. Those lines are the only killers.

**Survivors and accepted residue (stop rule: none lets a wrong result pass):**
- V1. `FLOOR_HIGH` 1.0504 and 1.0496, `FLOOR_LOW` -0.0504 and -0.0496 survive: the cases pin each constant to 0.0005, inside the spec's 0.001. Accepted.
- V2. `floor_up` accepting a non-finite amount; a bad `floor_up` amount falling back to 0.1; a bad `floor_out` count falling back to 0; a `floor_out` count above `u32` wrapping: no self-test passes a malformed fault string, so each survives. The shipped parsing is right (measured above), the faults are self-test only, and every case that uses a fault asserts the effect it measured, so a parse slip cannot make a case pass wrongly. Accepted.
- V3. The `u16 max = 0` assertion in `floor_pin` removed: survives; no fault touches the `u16` output. It is a guard only. Accepted.
- H1 (`SKIP_AT`) stays accepted, unchanged.
- HANDOFF-058's H7, H8, H15, H16 and HANDOFF-052's `ex_step_sign`, `ex_step_neg_rebuild` and the dropped 1 ULP steps are closed.

### Deviations judged

- **The table offset by 1000:** needed and correct. Without it, dropping either 1 ULP step changes no slack component under either interpolation (table above), so the spec's own requirement could not be met; with it, both are red. The file stays exact and platform-independent (my Python writer gives the same bytes).
- **The fraction 0.0997, not "just above" an integer:** correct. `x - b` is `frac + d` to 1e-6 on every sample, on the host with two constants (the builder's and mine), and on all four CI platforms (identical printed values). The margins of 0.0005 do not depend on the platform.
- **The two added controls:** help. `perimage_differs_none` is the case that kills `floor_out` `n + 1`.
- **`floor_up` refusing a non-finite amount (exit 2):** consistent with the existing usage failure; measured above.
- **Tests edited after tests-first:** none loosens an assertion.

### Cost self-report

- **Tokens (total):** 10,373,169 (a floor: summed before the handback commit)
- **Estimated USD:** null (rates not looked up)
- **Duration (minutes):** about 110
- **Source of the number:** transcript `subagents/agent-a66a7ca92f4e3038a.jsonl`, each `message.id` once with its largest `output_tokens`: 76 messages; input 158, cache creation 377,023, cache read 9,942,420, output 53,568.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** the builder's four, all judged acceptable above. None by the verifier.
- **Follow-up work identified:** none. DEC-009 and `oracle/FINDINGS.md` need no wording change: DEC-009 does not state `DIFFERS_MIN_OUTSIDE` or the self-test faults, and the FINDINGS note matches every measurement here.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the spec. The sandbox refusing heredocs and some compound `git` lines cost a few retries; one refused setup line left a stale scratch directory in place, which I caught before using any result from it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `equivalence-needs-two-faults` applied again: every assertion-removal mutant is invisible alone and only shows its worth paired with the fault it guards.

3. **If you did this task again, what would you do differently?**
   — Write the mutant runner and lists as files from the start, and check the restore source against the worktree before launching any parallel run.

4. **Which kind of context problem was the worst one above?**
   — none
