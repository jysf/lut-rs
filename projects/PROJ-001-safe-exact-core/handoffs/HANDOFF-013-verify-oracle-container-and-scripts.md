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
  id: HANDOFF-013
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 3462201       # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 6
  branch: verify/spec-004
  pr: 24
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Floor: summed from this verify subagent's transcript (message.id deduplicated, largest output_tokens per id; input 57, output 25752, cache creation 145167, cache read 3291225) before the handback commit. estimated_usd null: rates not applied. Reviewed PR 24 at dc9335e; container self-test run locally on linux/aarch64 (48 cases ok), CI oracle job green on x86_64."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-013: <Task Title — same as the spec's title>

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-004`
to `<to_agent>` (acting as `<to_role>`) for the **`<cycle>`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-004-oracle-container-and-scripts.md`
- **Build handoff and handback:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-012-build-oracle-container-and-scripts.md`
- **Stage and brief:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`, `./projects/PROJ-001-safe-exact-core/brief.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

`DEC-009`, `DEC-011`, `DEC-012`; constraints `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`.

### What to check beyond the acceptance criteria

- **Red for the right reason, by mutation.** Break `oracle/oracle.py` on purpose (p99 index off by one; drop the non-finite check; flip `<=` to `<` in a bound; let `ocio-eval` fall back to a default interpolation; let `ffmpeg-apply` omit `interp` without the `omit` name) and confirm exactly the intended `selftest.sh` case goes red with the stated `reason`. List each mutant and the case that caught it; a mutant that survives is a punch-list item.
- **The self-test bounds.** Are they set from measurement, or loose enough that a real fault would pass? Re-run the baselines and compare with `oracle/FINDINGS.md`.
- **Deviations the build reported** (extra `default`, `best`, `omit` names; `tetrahedral` refused on 1D; `verdict=error`; first-cell reading of "cell centres"): judge each; none may let a comparison silently use a default interpolation.
- **The 1D finding.** The builder did not loosen the bound and pinned the results as findings. Decide whether the self-test and `FINDINGS.md` state it faithfully; the architect decides the policy, not you.
- **Pins and supply chain.** Digests, checksums, signature claim, `--require-hashes`, no floating tags, no apt. Check the `oracle` workflow ran the container and was green; check `docs/provenance.md` P-10 and P-11 (the `verified` claim is supported by the stated check, and no `GPL` in a `Source` cell).
- **Scope.** Nothing under `src/` or `tests/` changed, no Rust dependency, nothing public-unfriendly, no committed tool output beyond what the spec allows.
- The builder's cost (9,551,667) is a floor; do not re-sum it, the orchestrator will.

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

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/24 at head dc9335e; verify edits on `verify/spec-004` (not pushed)
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes as written (container self-test exits 0 locally on linux/aarch64 and in CI on x86_64; pins by digest and hash, all re-checked against the registry and PyPI; `cargo test --locked`, `just gates` pass; nothing under `src/` or `tests/` changed). Not met: the handoff's mutation check. Five mutants of `oracle/oracle.py` survive the self-test (table below).
- **For `verify`:** ⚠ PUNCH LIST

**Checks run.** `oracle/run.sh selftest` in the container (built from `PINS`, linux/aarch64): 48 `ok` lines, exit 0. `ORACLE_HOST=1` host run (Homebrew ffmpeg 9.0.2, OCIO 2.6.0 wheel): exit 0. `selftest.sh baselines` in the container: every number in `oracle/FINDINGS.md` reproduced exactly. CI `oracle` job (run 47128085939): green, x86_64 wheel installed by hash, "all cases passed". Base and build image index digests equal the current `python:3.12.12-slim-bookworm` and `buildpack-deps:bookworm` digests; both OCIO wheel hashes equal PyPI's. No `latest`, no apt, `--require-hashes`, action pinned by SHA. P-10/P-11: `ffmpeg -h filter=lut3d`, `-L` (LGPL 2.1+) and the `FileTransform.setInterpolation` docstring all run in the container as `Checked` says; no `GPL` letters in `Source`. The FFmpeg signature claim was not re-verified (no separate download); the sha256 in `PINS` is enforced at build time.

**Mutants** (each on a scratch copy of `oracle/`, host tools; M4 also confirmed in the container):

| # | Mutant | Result |
|---|---|---|
| M1 | p99 index off by one (`ceil(0.99n)`) | caught: `p99_definition` (p99=0.198) |
| M2 | p99 as float `math.ceil(0.99*n) - 1` | survives; equivalent (agrees with the integer form for every n < 100000) |
| M3 | drop the non-finite check | caught: `compare_nan_in_b` (exit 0, wanted 1) |
| M4 | `max_err > max_abs` to `>=` | **survives** (no f32 case has max equal to the bound) |
| M5 | `max_err > max_codes` to `>=` | caught: `ffmpeg_identity_u16 (3d 17 trilinear)`, reason=max_codes |
| M6 | `exact < min_exact` to `<=` | **survives** (no case has exact equal to the bound) |
| M7 | `ocio-eval` never calls `setInterpolation` | caught: `ocio_interp_distinguished` (exit 0, wanted 1) |
| M8 | `ocio-eval` unknown name falls back to `default` | caught: `ocio_unknown_interp` (exit 0, wanted 2) |
| M9 | 1D tetrahedral refusal removed | caught: `ocio_1d_tetrahedral_refused` |
| M10 | `ffmpeg-apply` unknown name silently omitted | caught: `ffmpeg_unknown_interp_3d` (exit 0, wanted 2) |
| M11 | `ffmpeg-apply` never passes `interp` | caught: `ffmpeg_1d_cubic_identity_finding` (lut1d falls to its default) |
| M12 | `ffmpeg-apply` omits `interp` only for `tetrahedral` | **survives** (equals the default on 9.0.2) |
| M13 | max taken as second largest | caught: `p99_definition` (max=0.198) |
| M14 | exact counts errors <= 1 | caught: `compare_min_exact_red` |
| M15 | OCIO `linear` mapped to `INTERP_DEFAULT` | **survives** (default equals linear on 2.6.0) |
| M16 | OCIO `tetrahedral` mapped to `INTERP_BEST` | **survives** (best equals tetrahedral on 2.6.0) |
| M17 | non-finite check on file a only | caught: `compare_nan_in_b` |
| M18 | ffmpeg non-zero exit ignored | **survives**; with a stale output of the right size a failed ffmpeg run (malformed `.cube`, exit 183) is reported as exit 0 |

**Punch list.**
1. `--max-abs` boundary: add a control where an f32 `max` equals the bound exactly (for example errors whose largest is 0.5 with `--max-abs 0.5`: exit 0, `reason=ok`), so M4 goes red.
2. `--min-exact` boundary: add a control where `exact` equals the bound exactly (for example 200 values with one non-zero error and `--min-exact 0.995`: exit 0, `reason=ok`), so M6 goes red.
3. Tool failure is never exercised: add cases where `ffmpeg-apply` (malformed `.cube`, output file pre-created at the expected size) and `ocio-eval` (malformed `.cube`) must exit 2 with the tool's message, so M18 goes red. The spec requires "any tool error is exit 2".
4. Explicit interpolation is not observable: M12, M15 and M16 send the default-equivalent name to the tool default and pass, because on the pinned versions the outputs are identical. DEC-009 requires interpolation "always selected explicitly". Add a self-test check that does not depend on output values: for every documented ffmpeg name the filter graph actually passed contains `interp=<name>`, and for `linear` and `tetrahedral` the OCIO transform carries `INTERP_LINEAR` and `INTERP_TETRAHEDRAL`. Each of the three mutants must go red.
5. `oracle/oracle.py` line 340: the comment "0.99 * 200 is not 198.0" is false (it is exactly 198.0 in IEEE double). Keep the integer form, but correct the stated reason.

**Deviations judged.** `default`, `best` and `omit` are acceptable: they are only used to record findings, and M8/M10 show that unknown names do not fall back. Refusing `tetrahedral` on 1D is right (OCIO warns and substitutes; M9 caught). `verdict=error` on exit-2 lines is a harmless extension. The first-cell reading of "cell centres" is a reasonable reading. The 1D finding is stated faithfully in `FINDINGS.md` and `identity-baseline`, matches my re-run, and was not loosened; the policy is the architect's. The self-test bounds come from measurement: OCIO 1e-6 against a measured 6e-8, node faults at 2e-5 and 2 codes caught, controls pass. Tetrahedral exact 0.978 against the 0.97 bound leaves little headroom, which the build reported.

### Cost self-report

- **Tokens (total):** 3462201, a floor (summed from this subagent's transcript before the handback commit)
- **Estimated USD:** null (rates not applied)
- **Duration (minutes):** 6 (transcript timestamps; the container image was already cached)
- **Source of the number:** transcript (message.id deduplicated)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier; mutations were run on scratch copies, so `oracle/` in the repository was never edited.
- **Follow-up work identified:** punch-list items 1 to 5 above (a build round 2). The architect still owns `identity-baseline` and closing `ocio-default-interp`.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff names the mutant kinds, but "let ocio-eval fall back to a default interpolation" covers both an observable form (no `setInterpolation` call, caught) and an equivalent form (`linear` mapped to `INTERP_DEFAULT`, not caught). It does not say whether output-equivalent mutants count as survivors. I counted them because DEC-009 asks for explicit selection, not just matching output.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. DEC-002 also matched the workflow path in `decisions-audit`, and nothing in it applies to the oracle job.

3. **If you did this task again, what would you do differently?**
   — The same. A mutation script over scratch copies kept the repository untouched and made each run take seconds on host tools.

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
