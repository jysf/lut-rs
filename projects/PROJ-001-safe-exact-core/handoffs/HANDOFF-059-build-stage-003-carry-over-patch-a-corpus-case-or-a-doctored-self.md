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
  id: HANDOFF-059
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-09
  status: completed                # pending | accepted | completed | rejected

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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 14907227               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 150
  branch: feat/spec-021-harness-pins
  pr: https://github.com/jysf/lut-rs/pull/108
  completed_at: 2026-12-09               # YYYY-MM-DD
  notes: "Floor: summed from the build transcript (subagent file agent-af1743dcb0706e436, 85 messages, each message.id once with its largest output_tokens) before the final handback commit, the push of it and the PR creation, so the orchestrator re-sums after the session ends. estimated_usd is null because the per-model rates were not looked up. Duration is an estimate. Tests-first commit 6306d6d; the implementation commits are 0d8b2d1 and 53c9d7e; the FINDINGS note is aeb3058."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-059: Build SPEC-021 (STAGE-003 carry-over patch: harness thresholds and negative-shaper slack)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-021` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-021-stage-003-carry-over-patch-a-corpus-case-or-a-doctored-self.md`. Read "Behaviour", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Prior handbacks:**
  - HANDOFF-058 (SPEC-020 verify): residue H7, H8, H15 and H16;
  - HANDOFF-052 (SPEC-017 verify): `ex_step_sign`, `ex_step_neg_rebuild`, and its crafted-file measurement.
- **Code:** `oracle/per_image.sh`, `oracle/oracle.py`, `examples/oracle_image.rs`, `oracle/per_sample.sh`, `examples/oracle_samples.rs`, `oracle/FINDINGS.md`, `.github/workflows/oracle.yml`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-009 (the ffmpeg and OCIO rows; read-only), DEC-011 (public-friendly), DEC-012 (CI).

### Constraints that apply

- `test-before-implementation`, `public-friendly-content`, `zero-runtime-dependencies`.
- **Signals** (`guidance/signals.yaml`):
  - `red-case-both-sides`: every threshold gets a case on each side;
  - `equivalence-needs-two-faults`;
  - `grep-tab-bsd-vs-gnu`;
  - `sandbox-rejects-eval-word`.
- **ffmpeg is a black box.** Measure it; never read its source.

### Prior related work

- PR https://github.com/jysf/lut-rs/pull/101 (SPEC-020), in particular `perimage_skip_threshold_below`/`_above` for constant tables through `PERIMAGE_EXTRA_DIR`, and `perimage_exclusion_moved` for a doctored exclusions file.
- PR #85 (SPEC-017), in particular `persample_run_golden`.

## Expected Deliverables

- The changes in SPEC-021's "Outputs", tests first.
- A PR from `feat/spec-021-harness-pins`, with its description from `just pr-body SPEC-021 build`.

## Out of Scope

- Any change under `src/`, `tests/corpus/` or `fuzz/`.
- Changing any bound, exclusion or DEC-009 wording.
- `SKIP_AT` (H1).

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

- **Branch / PR:** `feat/spec-021-harness-pins`, https://github.com/jysf/lut-rs/pull/108
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** yes. One deviation from the spec's Behaviour text, listed below (the crafted table is offset by 1000 as well as scaled by 1000).
- **For `verify`:** not applicable (build).
- **Commits:** tests first `6306d6d`; faults and the crafted checksums `0d8b2d1`; the table offset `53c9d7e`; FINDINGS note and the log lines `aeb3058`; this handback after it.

**Tests-first failures against the stub faults** (`floor_up:<d>` and `floor_out:<n>` parsed, nothing changed; crafted checksums 0). Run on the host with `fail()` made non-fatal in a scratch copy of each script, so every case reports:

| case | against the stubs |
|---|---|
| `perimage_floor_high_inside` | red: `min_d`/`max_d` 0.099677/0.099678 outside [1.049, 1.05] |
| `perimage_floor_high_outside` | red: exit 0 wanted 1, no `reason=floor_high`, `max_d` outside [1.050001, 1.051] |
| `perimage_floor_low_inside` | red: `min_d`/`max_d` outside [-0.05, -0.049] |
| `perimage_floor_low_outside` | red: exit 0 wanted 1, no `reason=floor_low`, `max_d` outside [-0.051, -0.050001] |
| `perimage_differs_at_threshold` | red: `outside=0`, not `outside=1000` |
| `perimage_differs_above_threshold` | red: exit 1 wanted 0, `reason=exclusion_moved`, `outside=0` |
| `persample_run_golden` crafted lines | red: placeholder 0 against 3427371591, 2729609035, 3083413016 and 2529456555 (and the file's own checksum 2355419974, a case the spec did not list) |

Two controls I added pass against the stubs, as controls should: `perimage_floor_control` (`floor_up:0`, `x - b` 0.099677) and `perimage_differs_none` (`floor_out:0`, `outside=0`).

**Tests edited after the tests-first commit** (no assertion was loosened):
- `oracle/per_sample.sh`: the placeholder 0 checksums were replaced by the measured ones (planned).
- `oracle/per_sample.sh`: the crafted table became `1000 + 1000 * (...)` (it was `1000 * (...)`), and the file and four run checksums changed to 1409842056, 3924650486, 1321941849, 3544694894 and 1480592579. Reason: with the table only scaled by 1000, the mutants "drop the -1 step" and "drop the +1 step" survived (the 2 ULP step was always the largest). The offset makes the 1 ULP step the largest at 7 and 5 components (trilinear) and 3 and 8 (tetrahedral). The first checksums, used for CI run 48487603673 (head `0d8b2d1`, all four jobs green), were 2355419974, 3427371591, 2729609035, 3083413016 and 2529456555.
- `oracle/per_sample.sh`: a comment reworded to say the table is offset.
- `oracle/per_image.sh`: `floor_pin` prints `min_d`, `max_d` and `outside`, and `show_excl` prints the exclusion line for the three `differs` cases, so each job's figures are in its log. These lines assert nothing.

### Measured values (`c`, `k`, `x - b`)

Constant table `0.00001678` per channel (`c` read as the `f32` 1.6780000806e-5; lut-rs output times 65535 is `x` = 1.0996773528). On the host (macOS arm64, Homebrew ffmpeg) ffmpeg's code is `k = 1` under both interpolations: `x - b` is 0.099677 to 0.099678 on every sample. On every oracle job the control case prints `min_d=0.099677 max_d=0.099678`, which with the same `x` means `k = 1` on all four:

| oracle job | job id | `k` | control `x - b` | high inside / outside `max_d` | low inside / outside `min_d` |
|---|---|---|---|---|---|
| container (`ubuntu-24.04`) | 148957994721 | 1 | 0.099677 to 0.099678 | 1.049501 / 1.050501 | -0.049500 / -0.050500 |
| `ubuntu-24.04` | 148957995131 | 1 | same | same | same |
| `macos-15` | 148957995305 | 1 | same | same | same |
| `ubuntu-24.04-arm` | 148957995363 | 1 | same | same | same |

Larger constants (`c` = 0.0003 and 0.3) do not give one code on every sample on the host (`min_d`/`max_d` 0.660497/0.660507 and 0.494922/0.506641), so `c` is small on purpose. The cases use trilinear; tetrahedral gave the same `x - b` to 1e-6 on the host. The fault amounts: `floor_up:0.949823` gives `x - b` of 1.0495, `0.950823` gives 1.0505, `-0.149177` gives -0.0495, `-0.150177` gives -0.0505, each with 0.0005 of margin. The `differs` cases print `outside=1000` (row moved) and `outside=1001` (row holds) on all four jobs.

### Crafted file and the independent slack check

The file is written by `oracle/per_sample.sh --selftest` into its temporary directory (`crafted_negative_shaper.cube`): a 17-entry 1D shaper over [-1, 1] on all channels, and a 5 by 5 by 5 table over [-1, 1] equal to 1000 plus 1000 times a quadratic. 446 of the 512 sample points have a negative, non-zero shaper output.

| what | checksum (`cksum`) |
|---|---|
| the file | 1409842056 |
| trilinear `out.f32` | 3924650486 |
| trilinear `slack.f32` | 1321941849 |
| tetrahedral `out.f32` | 3544694894 |
| tetrahedral `slack.f32` | 1480592579 |

Independent slack: a throwaway Rust program (not committed; it depends on lut-rs by path) takes the same points, evaluates the shaper, moves each shaper output by `next_down` twice, `next_down`, `next_up` and `next_up` twice on each axis, evaluates the table at each, and keeps the largest `|moved - base|`. Its slack is bit for bit the one `oracle_samples run` writes, for both interpolations (512 points, 1536 components each; max slack 6.1e-4 trilinear, 4.9e-4 tetrahedral). The same checksums pass on all four oracle jobs (`ok persample_run_golden`, job ids above).

### Mutants (all run on the host, each shown red, then restored with the tree clean after each)

| mutant | result |
|---|---|
| `DIFFERS_MIN_OUTSIDE` 0 | killed by `perimage_differs_at_threshold` (`outside=1000`, row held) |
| `DIFFERS_MIN_OUTSIDE` 999 | killed by `perimage_differs_at_threshold` |
| `DIFFERS_MIN_OUTSIDE` 1001 | killed by `perimage_differs_above_threshold` (row moved at `outside=1001`) |
| `-gt` to `-ge` | killed by `perimage_differs_at_threshold` |
| `FLOOR_HIGH` 1.051 | killed by `perimage_floor_high_outside` |
| `FLOOR_HIGH` 1.049 | killed by `perimage_floor_high_inside` |
| `FLOOR_LOW` -0.051 | killed by `perimage_floor_low_outside` |
| `FLOOR_LOW` -0.049 | killed by `perimage_floor_low_inside` |
| `floor_out` moves `n - 1` | killed by `perimage_differs_at_threshold` (`outside=999`) |
| `floor_out` moves `n + 1` | killed by `perimage_differs_none` (`outside=1`) |
| `ex_step_sign` | killed by the crafted `slack.f32` line (3955077300, wanted 1321941849) |
| `ex_step_neg_rebuild` | killed by the same line (3955077300) |
| drop the -2 step, drop the +2 step | killed by the corpus shaper's `slack.f32` line (they already were) |
| drop the -1 step | killed by the crafted `slack.f32` line (639548732) |
| drop the +1 step | killed by the crafted `slack.f32` line (317219363) |
| crafted shaper with no negative output (mutant 7) | by design not seen: with the shaper over [0, 1], the slack checksums are the same with and without `ex_step_sign` and `ex_step_neg_rebuild` (2843093129 trilinear, 8327949 tetrahedral), and differ on the real file (1321941849 against 3955077300; 1480592579 against 2568782926) |

No survivors and no mutant was called equivalent. On the first crafted file (table scaled by 1000 only) "drop the -1 step" and "drop the +1 step" survived; I did not call them equivalent but changed the file (the offset), after which both are red. Residue: none new. `SKIP_AT` (H1) stays accepted.

### Other checks

`oracle/per_image.sh --selftest`, `oracle/per_sample.sh --selftest`, `cargo test --locked`, `just gates` (rc 0), `just validate` and `just decisions-index --check` pass on the host. Oracle workflow run 48489907807 (head `aeb3058`, by `workflow_dispatch`): all four jobs green: 148957994721 (container), 148957995131 (`ubuntu-24.04`), 148957995305 (`macos-15`), 148957995363 (`ubuntu-24.04-arm`). I read each log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. The real corpus's PERIMAGE lines are unchanged: trilinear `worst_low=-0.023212 worst_high=1.026481 skipped=65535` and tetrahedral `-0.047389 1.024241 skipped=21882` on the container, `ubuntu-24.04` and `ubuntu-24.04-arm`; `-0.021232 1.017063` and `-0.036797 1.024241` on `macos-15`, as in `oracle/FINDINGS.md`. No change under `src/`, `tests/corpus/` or `fuzz/`; no job renamed.

### Cost self-report

- **Tokens (total):** 14,907,227 (a floor)
- **Estimated USD:** null (rates not looked up)
- **Duration (minutes):** about 150
- **Source of the number:** transcript: `agent-af1743dcb0706e436.jsonl`, 85 messages, each `message.id` once with its largest `output_tokens`; input 170, cache creation 232,579, cache read 14,604,646, output 69,832. Taken before the last commit, the push and the PR, so the orchestrator should re-sum it.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - The crafted table is offset by 1000 as well as scaled by 1000; without it the spec's own requirement (each dropped 1 ULP step red) was not met.
  - The constant `c` is 0.00001678, so `x` is 1.0997 and the fraction is 0.0997, not "just above" an integer: a larger fraction keeps ffmpeg's floor away from the float rounding of `c * 65535`. `x - b` is the same on every sample and every job.
  - Two controls were added (`perimage_floor_control`, `perimage_differs_none`) beyond the six cases.
  - `floor_up:<codes>` refuses a non-finite amount (exit 2).
- **Follow-up work identified:** none.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec asks for "a ×1000 table" and for each dropped ±1 ULP step to go red, which cannot both hold: on a table only scaled by 1000 the 2 ULP step is always the largest, so dropping a 1 ULP step is invisible. I found it by running the mutants and fixed it with an offset. The wording "just above an integer k" also reads as a small fraction; a mid-size one is safer.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The signal `equivalence-needs-two-faults` applied: the two survivors looked equivalent and were not (a different file made them red).

3. **If you did this task again, what would you do differently?**
   — Run the per-step mutants on the first crafted file before pinning any checksum, so the table is right the first time and the first CI run is the final one.

4. **Which kind of context problem was the worst one above?**
   — fidelity
