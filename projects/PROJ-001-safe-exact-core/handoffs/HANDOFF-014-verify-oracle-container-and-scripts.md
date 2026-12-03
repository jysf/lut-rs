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
  id: HANDOFF-014
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-4-7           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5                    # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 2882494          # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 10
  branch: verify/spec-004-r2
  pr: 24
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Floor: summed from this verify subagent transcript (message.id deduplicated, largest output_tokens per id; input 53, output 17202, cache creation 132421, cache read 2732818) before the handback commit. estimated_usd null: rates not applied. Approved PR 24 at d4fad3f; container self-test 56 ok on linux/aarch64; CI oracle and CI workflows green at d4fad3f."  # double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-014: <Task Title — same as the spec's title>

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-004`
to `<to_agent>` (acting as `<to_role>`) for the **`<cycle>`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-004-oracle-container-and-scripts.md`
- **Build handoff and handback (with the rework notes):** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-012-build-oracle-container-and-scripts.md`
- **Round 1 verify handoff and punch list:** on the local branch `verify/spec-004`, read with `git show verify/spec-004:projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-013-verify-oracle-container-and-scripts.md`. Its mutation script is `/private/tmp/claude-501/-Users-jyashinsky-PSeven-experiments-crustimg-redo-plus-lut-rs--claude-worktrees-lut-rs-kickoff-licence-e03a50/3ba21c0b-8c5a-4bb7-9042-3bdbedad907f/scratchpad/mutate.py` (M1 to M18).
- **Decisions and constraints:** DEC-009, DEC-011, DEC-012; `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`.

### What to check in round 2

- **Each punch-list item is closed, by running it.** Re-run all 18 mutants; each except the equivalent M2 must go red in the case the builder names, with the stated reason. Then add your own new mutants against the new cases (for example: make `ocio_interp_selected` read the wrong attribute, drop `interp=` for only one lut1d name, let the output-file deletion happen after the tool runs, loosen `compare_max_abs_just_over`), and report which survive.
- **No wrong-reason red.** For the new boundary, tool-failure and interpolation cases, confirm they fail on their stated `reason` or message and not on something incidental (a missing file, a usage error).
- **Nothing was loosened.** Compare `oracle/selftest.sh` bounds and `oracle/FINDINGS.md` against the round-1 head dc9335e; any changed bound or removed case is a punch-list item.
- **Container and CI.** Run `oracle/run.sh selftest` in the container (Docker Desktop: `open -a Docker` if the daemon is off) and confirm the `oracle` workflow is green at the head you approve. `cargo test --locked` and `just gates` still pass; nothing under `src/` or `tests/` changed.
- The builder's rework cost (3,948,171) is re-summed; the handback notes still show an earlier floor. Do not re-sum it; the orchestrator will.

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

Explicit list of what this handoff does NOT include. If the receiving agent
thinks any of these need to happen, they should create a new spec in
the stage's backlog, not expand this handoff.

- ...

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

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/24 at head d4fad3f; verify edits on `verify/spec-004-r2` (not pushed)
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes. All five round-1 punch-list items are closed and shown by mutation. Nothing under `src/`, `tests/`, `Cargo.*` or `oracle/FINDINGS.md` changed since dc9335e; `oracle/selftest.sh` only gained cases (no bound changed, no case removed). The 1D identity finding and `identity-baseline` stay with the architect, as in round 1.
- **For `verify`:** ✅ APPROVED at d4fad3f

**Checks run.** `oracle/run.sh selftest` in the container (linux/aarch64), final run with the real code after the mutant runs: 56 `ok` lines, exit 0. `ORACLE_HOST=1` host run (Homebrew ffmpeg 9.0.2, OCIO 2.6.0 wheel): 56 `ok`, exit 0. `selftest.sh baselines` in the container: every number in `oracle/FINDINGS.md` reproduced. GitHub runs at d4fad3f: `oracle` 47132579055 success, `CI` 47132579200 success; all 12 PR checks green. `cargo test --locked` (toolchain bin first in PATH) and `just gates` pass. `just decisions-audit --changed`: no decision matches; the rework touches only `oracle/oracle.py`, `oracle/selftest.sh` and the build handoff.

**Right reason.** The tool-failure cases fail on the tool itself: OCIO reports "Malformed color triples specified" at line 2 of `bad.cube` (the points file exists and is valid), ffmpeg exits 183 with "Error initializing filters". The stale outputs (36 bytes, 393216 bytes = 256x256x6) are the exact expected sizes, so only the exit-code and message checks can catch M18. The boundary cases print `max=0.5` and `exact=0.995` with `reason=ok`; `0.5` and `199/200` compare exactly. The interpolation cases check stdout lines, not output values.

**Mutants** (scratch copies of `oracle/`, host tools; M12, M15, M18, N7, N13 also run in the container with the same result):

| # | Mutant | Result |
|---|---|---|
| M1 | p99 index off by one | caught: `p99_definition` (p99=0.198) |
| M2 | p99 as float `ceil(0.99*n) - 1` | survives; equivalent (as in round 1) |
| M3 | drop the non-finite check | caught: `compare_nan_in_b` |
| M4 | `max_err > max_abs` to `>=` | caught: `compare_max_abs_at_bound` (reason=max_abs, wanted ok) |
| M5 | `max_err > max_codes` to `>=` | caught: `ffmpeg_identity_u16 (3d 17 trilinear)` |
| M6 | `exact < min_exact` to `<=` | caught: `compare_min_exact_at_bound` (reason=min_exact, wanted ok) |
| M7 | never calls `setInterpolation` | caught: `ocio_interp_distinguished` |
| M8 | unknown OCIO name falls back to `default` | caught: `ocio_unknown_interp` |
| M9 | 1D tetrahedral refusal removed | caught: `ocio_1d_tetrahedral_refused` |
| M10 | unknown ffmpeg name silently omitted | caught: `ffmpeg_unknown_interp_3d` |
| M11 | `interp` never passed | caught: `ffmpeg_1d_cubic_identity_finding` |
| M12 | `interp` omitted only for `tetrahedral` | caught: `ffmpeg_interp_in_graph (lut3d tetrahedral)` |
| M13 | max taken as second largest | caught: `p99_definition` (max=0.198) |
| M14 | exact counts errors <= 1 | caught: `compare_min_exact_red` |
| M15 | OCIO `linear` mapped to `INTERP_DEFAULT` | caught: `ocio_interp_selected (linear)` (INTERP_DEFAULT) |
| M16 | OCIO `tetrahedral` mapped to `INTERP_BEST` | caught: `ocio_interp_selected (tetrahedral)` (INTERP_BEST) |
| M17 | non-finite check on file a only | caught: `compare_nan_in_b` |
| M18 | ffmpeg non-zero exit ignored | caught: `ffmpeg_tool_failure` ("ffmpeg wrote no output", not "ffmpeg failed") |
| N1 | `ocio-interp=` line reads the direction attribute | caught: `ocio_interp_selected (linear)` (TRANSFORM_DIR_FORWARD) |
| N2 | line echoes the requested selector and `setInterpolation` dropped | caught: `ocio_interp_distinguished` |
| N3 | line echoes the selector, and `linear` then set to `INTERP_DEFAULT` | survives (the printed line no longer reads the transform; output-equivalent on 2.6.0) |
| N4 | `interp` dropped only for lut1d `linear` | caught: `ffmpeg_interp_in_graph (lut1d linear)` |
| N5 | `interp` dropped only for lut1d `spline` | caught: `ffmpeg_interp_in_graph (lut1d spline)` |
| N6 | `interp` dropped only for lut3d `prism` | caught: `ffmpeg_interp_in_graph (lut3d prism)` |
| N7 | graph printed in full but passed to ffmpeg without `:interp=tetrahedral` | survives (the check reads the printed variable, not ffmpeg's argv) |
| N8 | ffmpeg stale-output deletion removed | caught: `ffmpeg_tool_failure` (stale output left) |
| N9 | N8 plus non-zero exit ignored | caught: `ffmpeg_tool_failure` (exit 0, wanted 2) |
| N10 | OCIO stale-output deletion removed | caught: `ocio_tool_failure` (stale output left) |
| N11 | ffmpeg deletion moved to after a failed run | survives; equivalent (a failed run exits 2 either way) |
| N12 | `max_abs` compare with +1e-4 slack | caught: `compare_max_abs_just_over` |
| N13 | `max_abs` compare with +1e-5 slack | **survives** (just-over margin is 1e-4) |
| N14 | `min_exact` compare with -1e-4 slack | caught: `compare_min_exact_just_over` |
| N15 | `min_exact` compare with -1e-5 slack | **survives** (just-over margin is 1e-4) |
| N16 | OCIO exception swallowed (empty output, exit 0) | caught: `ocio_tool_failure` |
| N17 | `ocio-interp=` hard-coded for `linear`, then set to `INTERP_DEFAULT` | survives (same class as N3) |

**Judgement on survivors.** None blocks. N3, N7 and N17 need a mutant that makes the observability line disagree with what is passed to the tool; any print-based check has that limit, and the code passes the same `graph` variable it prints and reads the interpolation back from the transform. N11 is equivalent. N13 and N15 are below the resolution of the new just-over cases (1e-4 at 0.5); a slack of 1e-5 would matter at the OCIO bound of 1e-6, so tightening those margins is a cheap follow-up (in the ship prompt), not a round-1 item left open.

### Cost self-report

- **Tokens (total):** 2882494, a floor (summed from this subagent's transcript before the handback commit)
- **Estimated USD:** null (rates not applied)
- **Duration (minutes):** 10 (transcript timestamps; the container image was cached)
- **Source of the number:** transcript (message.id deduplicated)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier; mutants ran on scratch copies, so `oracle/` in the repository was never edited.
- **Follow-up work identified:** tighten `compare_max_abs_just_over` and `compare_min_exact_just_over` (N13, N15); optionally observe ffmpeg's own parse of `interp` rather than the printed graph (N7). Both suit SPEC-005, which reuses `oracle.py`.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. "Loosen `compare_max_abs_just_over`" could mean editing the test or loosening the code it guards; I mutated the code with an additive slack, since a test edit is covered by the "nothing was loosened" diff.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — The same: round 1's mutation script, extended with new mutants, ran all 35 in under two minutes on host tools.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — clarity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
