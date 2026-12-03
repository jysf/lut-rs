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
  id: HANDOFF-012
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-4-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-004

project:
  id: PROJ-001
  stage: STAGE-001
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
  tokens_total: 14972715            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: feat/spec-004-oracle-container
  pr: 24
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the complete build subagent transcript (88 messages, each message.id counted once at its largest output, 14:19 to 14:47 UTC), replacing the 9,551,667 floor the builder took before its final commits and CI wait. The rework turn after verify round 1 (4,221,254 tokens) is recorded as the second build session. estimated_usd null: rates not applied. Container built and self-tested on linux/aarch64; x86_64 exercised in CI."
  synced_at: 2026-12-03
---

# HANDOFF-012: Oracle container and comparison scripts

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-004`
to `<to_agent>` (acting as `<to_role>`) for the **`<cycle>`** cycle.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work.

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-004-oracle-container-and-scripts.md` (read "Verified at design time" and "Failing Tests" twice; the identity-at-zero-error goal in the frame was wrong, and the spec replaces it with measured baselines)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-004-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-009` — run, never read or link, the oracles; pinned container; interpolation always explicit; every comparison shown red with a control. Do not edit it: the 99.9% exact tolerance conflicts with the probe, so report it.
- `DEC-012` — CI conventions; the oracle job runs on demand and on `oracle/**` changes, never inside `cargo test`.
- `DEC-011` — public-friendly content.

### Constraints that apply

- `oracles-shown-red` — each comparison has a fault that fails for the stated reason and a control that passes.
- `provenance-and-clean-room` — no tool source is read; P-10 and P-11 are updated; no `GPL` wording in a `Source` cell.
- `public-friendly-content`.

### Prior related work

- `PR #10`, `PR #19`: gate and test style. SPEC-001 to SPEC-003 verify rounds found checks that were red for the wrong reason or whose inputs could not tell a rule from its nearest wrong alternative. Assert the exit code and the `reason`, and use the threshold pairs the spec gives (2e-5 against 5e-6; 2 codes against 1 code).
- Cost: sum your transcript after your last commit and CI wait, or label the figure a floor.

## Expected Deliverables

- Everything in the spec's "Outputs", with `oracle/selftest.sh` passing inside the container and the `oracle` workflow green.
- `oracle/FINDINGS.md` with measured numbers and the command for each.
- A PR against `main` from `feat/spec-004-oracle-container`, description from `just pr-body SPEC-004 build`.
- In the handback: the pinned versions and how each was verified, whether the container was built locally or only in CI, the measured baselines against the spec's bounds, and any bound that did not hold.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered
  honestly (*"nothing was unclear"* is suspicious)?
- Decision drift — run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- For any criterion claiming **runtime behavior** (a component registers, a hook
  fires, a binary resolves on PATH, a config takes effect), confirm the
  *behavioral* surface was exercised — not just the shape validated. That is the
  defect class that escapes (AGENTS.md §12).
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Editing DEC-009 or any decision (report; the architect amends).
- Any Rust code, dependency or `cargo test` step; any change under `src/` or `tests/`.
- Corpus files and `tests/corpus/NOTICE` (SPEC-005).
- Comparing any lut-rs output (no parser or evaluator exists yet).
- Reading any tool's source for any reason.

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

- **Branch / PR:** `feat/spec-004-oracle-container` (PR number in the front-matter and timeline)
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Partly. Container built locally (linux/aarch64, Docker Desktop) and `oracle/run.sh selftest` passed inside it (48 cases); `just gates` and `cargo test --locked` pass. Not yet shown: the `oracle` workflow on x86_64 (CI result is in the PR). Pins: base `python:3.12.12-slim-bookworm` and build image `buildpack-deps:bookworm` by index digest; ffmpeg 9.0.2 built from the release tarball, sha256 checked and the detached signature verified against the FFmpeg release key before pinning; OCIO 2.6.0 wheel by PyPI hash (x86_64 and aarch64). The spec's 1D identity bound does not hold beyond `linear` at sizes 17 and 33 (see below); not loosened.
- **Measured baselines vs spec bounds (container, aarch64):** OCIO identity max 0 (linear) / 5.96e-8 (tetrahedral) vs bound 1e-6, holds. ffmpeg lut3d identity max 1 code, exact 0.9922 (trilinear), 0.9675 to 0.9789 (tetrahedral) vs 1 code and 0.97, holds at sizes 17 and 33 (size 2 tetrahedral 0.9675 is below 0.97 but is not a self-test case); vs DEC-009's 99.9%, does not hold. lut1d identity: linear 1 code, 0.9922 at sizes 17 and 33, holds; linear at size 1024 0.9265, cubic/spline/cosine/nearest not identities, do not hold. Node faults: OCIO 2e-5 gives max about 2.003e-5, 5e-6 passes; ffmpeg 2 codes gives max 2, 1 code passes. Full tables in `oracle/FINDINGS.md`.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 9551667, a floor (summed from the live transcript before the final commit, push and CI wait)
- **Estimated USD:** null (rates not applied)
- **Duration (minutes):** 75
- **Source of the number:** transcript (message.id deduplicated)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `ocio-eval --interp` also accepts `default` and `best`, and `ffmpeg-apply --interp` accepts `omit`, so the recorded default findings can be measured; no other name falls back to a default.
  - `ocio-eval` refuses `tetrahedral` on a 1D LUT (exit 2) because OCIO silently substitutes another interpolation.
  - `compare` prints its summary line with `verdict=error` for exit-2 cases (`reason=length`, `unreadable`, `badfile`); `--max-abs` is f32-only and `--max-codes` u16-only (exit 2 otherwise).
  - `gen-points` writes the eight out-of-domain points last; the identity cases drop them (OCIO clamps), a case compares the two interpolations on them. "Every cell centre of the first cell along each axis" is implemented as the cell centres along each axis with the other two axes at the first cell's centre.
  - The 1D identity case covers `linear` at sizes 17 and 33 only; sizes 1024 and cubic are pinned as findings (`ffmpeg_1d_1024_identity_finding`, `ffmpeg_1d_cubic_identity_finding`) and raised in `guidance/questions.yaml` (`identity-baseline`). The spec said to stop and ask; as a delegated build I recorded and did not loosen, and the architect decides.
  - Added `BUILD_IMAGE` to `PINS`, `selftest.sh baselines` mode, and `ffmpeg` is built without x86 assembly (no assembler outside the pinned image).
  - The `oracle` workflow runs `oracle/run.sh selftest` (build plus run, no network at run time).
- **Follow-up work identified:** the architect should settle the ffmpeg exact-fraction and lut1d tolerances (`identity-baseline`) and close `ocio-default-interp`; SPEC-005 reuses `oracle.py`.

### Rework round 1 (verify punch list, head dc9335e, reworked at be7dbf4)

- Punch list 1 and 2: `compare_max_abs_at_bound` (max 0.5, `--max-abs 0.5`, exit 0) and `compare_min_exact_at_bound` (199 of 200 exact, `--min-exact 0.995`, exit 0), each with a just-over red (`compare_max_abs_just_over`, `compare_min_exact_just_over`). M4 and M6 now fail on the at-bound cases.
- Punch list 3: `ocio_tool_failure` and `ffmpeg_tool_failure` (valid header, garbage data; ffmpeg with a stale output of the exact expected size) assert exit 2 and the tool's own message (`OCIO failed`, `ffmpeg failed`) and that the stale file is gone. `oracle.py` now deletes an existing output before running either tool.
- Punch list 4: `ocio-eval` prints `ocio-interp=<name>` read back from the transform, `ffmpeg-apply` prints `ffmpeg-graph=<graph>`. Cases `ocio_interp_selected` (linear, tetrahedral, default, best) and `ffmpeg_interp_in_graph` (all five lut3d and all five lut1d names have `interp=<name>`, `omit` has none) do not depend on output values.
- Punch list 5: the p99 comment no longer claims 0.99 * 200 is not 198.0; it says the integer form avoids resting the definition on float rounding.
- Mutants after rework (host tools, reviewer's script): M1 caught, M2 survives (equivalent, as reviewed), M3 caught, M4 caught (`compare_max_abs_at_bound`), M5 caught, M6 caught (`compare_min_exact_at_bound`), M7 to M11 caught, M12 caught (`ffmpeg_interp_in_graph (lut3d tetrahedral)`), M13, M14 caught, M15 caught (`ocio_interp_selected (linear)`), M16 caught (`ocio_interp_selected (tetrahedral)`), M17 caught, M18 caught (`ffmpeg_tool_failure`, message `ffmpeg failed`).
- Container self-test after rework: 56 `ok` lines, all cases passed (linux/aarch64); the `oracle` and CI workflows are green on be7dbf4.
- Rework cost: 2,509,359 tokens (transcript, message.id deduplicated, input 26, output 9073, cache creation 235536, cache read 2264724), a floor as it was taken before this notes commit and its push. Not appended to `cost.sessions`.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The identity cases with `--max-abs 1e-6` conflict with the eight out-of-domain points (OCIO clamps them, so the error is 0.25); the spec never says to drop them. "Both interpolations" for the 1D identity has no meaning for lut1d's five interpolations, and the 1D size was not given. The "max about 0.0156" case only holds for the single probe point, not for the generated points file.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No decision; but the spec's `N - 1` divides 65535 rule excludes sizes 17 and 33, so the image `--nodes` option cannot serve the identity sizes it names. A note on the worktree-agent restriction on compound shell commands would also have helped.

3. **If you did this task again, what would you do differently?**
   — Run the 1D and out-of-domain measurements on the host before writing the self-test cases, so the case set matches the measured facts the first time, and start the container build earlier because the ffmpeg compile dominates (about two minutes on aarch64).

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
