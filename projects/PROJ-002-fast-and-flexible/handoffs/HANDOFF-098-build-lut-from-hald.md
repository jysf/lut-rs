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
  id: HANDOFF-098
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-24
  status: rejected                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-033

project:
  id: PROJ-002
  stage: STAGE-006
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
  status: blocked                  # completed | blocked | rejected
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 7908226            # REAL combined count — what cost-audit reads
  estimated_usd: 1.41              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 57
  branch: feat/spec-033-lut-from-hald
  pr: null
  completed_at: 2026-12-24         # YYYY-MM-DD
  notes: "Cost re-summed by the orchestrator from the rework transcript (claude-sonnet-5-5, 63 messages: 130 input, 156,495 cache-write, 7,727,083 cache-read, 24,518 output); 57 min from the harness. Fixes done and pushed at e812e87; native and three CI jobs pass the Hald check; the ubuntu-24.04-arm job fails in Install Rust (runner rustup clippy conflict), so the per-platform FINDINGS figures and the arm figure wait for the orchestrator. tokens_total left for the orchestrator to sum from the transcript."
  synced_at: 2026-12-24
---

# HANDOFF-098: `lut_from_hald` (build, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-033` back to `claude-sonnet-5-5` (acting as
implementer) for **build round 2**: the three-item punch list of the independent verify
(HANDOFF-097), all in the ffmpeg oracle. The library, tests, fuzz target and docs passed verify and
change only where the counts below change.

## Context the Receiving Agent Needs

### Read

1. `guidance/cycles/build.md`, whole, first; then what it names.
2. The spec, `projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald.md`, especially
   every place marked "Round 2" (probe 2, the look list, the example's faults, the script's
   hooks, the ffmpeg-agreement line, the self-test cases).
3. HANDOFF-097's `## Handback`: the punch list and its inputs.
4. HANDOFF-096's handback, for what round 1 built.

### The punch list and the decision

1. **x86_64 oracle failure.** ffmpeg 9.0.2 on x86_64 makes different Hald images, and
   `tier1/number_1e37.cube` at level 8 falls below the floor (`x - b` -0.173768 tetrahedral,
   -0.160677 trilinear) in CI's `oracle native self-test (ubuntu-24.04)` and `oracle container
   self-test` jobs (run 51515811635). **Decision (user, 2026-12-24): drop `number_1e37` from
   `oracle/hald_looks.tsv`**, do not widen the floor. The list becomes 10 rows,
   `EXPECTED_LOOKS=10`, 120 comparisons; `iridas_acescg_to_srgb_17` moves from row 8 to row 7, so
   every self-test case and `ROW_*` constant that names it changes; the look-count and repeat
   cases change to `got 9 wanted 10` and row 10. The header comment of the look list says why
   `number_1e37` is out. (`oracle/FINDINGS.md` already records a different x86-only
   `number_1e37` effect in `per_image.sh`; cross-reference it.)
2. **`hald_ffmpeg_interp` cannot go red in the container.** Read `HALD_FFMPEG_FAULT` in
   `oracle/hald.sh` and pass `--interp trilinear` to `hald-apply` when it is set (as
   `per_image.sh` does with `PERIMAGE_FFMPEG_INTERP`); `oracle.py` must no longer read it.
3. **The code check's result is never shown red.** Add `hald-codes-up` to `examples/oracle_hald.rs`
   (2 codes added to every `apply_u16` output, saturating, `apply_f32` untouched, as
   `oracle_image.rs`'s `codes_up`) and the self-test case `hald_codes_up` on row 1 (exit 1,
   `reason=max_codes`, every floor line passing, asserted) with its control. Show it red against a
   scratch `hald.sh` that ignores the code check's exit status, and say so in the handback.

### Text that follows

`oracle/FINDINGS.md` (Hald section: 10 looks, 120 comparisons, why `number_1e37` is out, the
native figures, then the **per-platform maxima from CI**: `ubuntu-24.04`, `ubuntu-24.04-arm`,
`macos-15` and the container, read from the oracle workflow run on your pushed head with `gh run
view --log`), `docs/api-contract.md` (the Hald section's count), `CHANGELOG.md` if it gives a count,
and the HANDOFF-096 build prompt is not edited (it is a record).

### Toolchain

`export PATH=$HOME/.cargo/bin:$PATH` for every command. `sh oracle/native.sh` (not executable);
`eval "$(sh oracle/native.sh paths)"` gives `FFMPEG` and `ORACLE_PYTHON` (no numpy). `-y` on any
hand-run ffmpeg. zsh: word-list loops under `sh`. `| tail` hides the exit code.

## Expected Deliverables

- The three fixes above, self-test cases first (red evidence in the commit message).
- `./oracle/hald.sh` natively: `HALD looks=10 levels=6 comparisons=120 pass=120 identity=6`.
- `./oracle/hald.sh --selftest`: every case and control passes (21 lines: 15 cases, 6 controls).
- `just gates`; `just validate`; `just decisions-index --check`.
- `REQUIRE_ALL=1 just gates-selftest` is **not** needed again (no gate file changes); run it only
  if you touch `ci/`.
- Push, then wait for the oracle workflow on your head (`gh run watch`), confirm both oracle jobs
  pass, and put their per-platform figures in FINDINGS in a second commit.

## Out of Scope

- `src/`, `tests/`, the fuzz target and CI workflow files, unless a count in them changes.
- The verifier's follow-ups (look rows by content, levels by value, the unreachable `_` arm,
  `--input` vs `--in`): recorded at ship.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch; do not open the PR. Return a short report in your final message.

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

- **Branch / PR:** `feat/spec-033-lut-from-hald`, PR #165; commits `9ce2703` (self-test cases first) and `e812e87` (fixes, docs).
- **Completed at:** 2026-12-24 (blocked on CI arm job)
- **All acceptance criteria met?** no: `ubuntu-24.04-arm` oracle job fails in the `Install Rust` step (`failed to install component: 'clippy-preview-aarch64-unknown-linux-gnu', detected conflict: 'bin/cargo-clippy'`), before any Hald step, in run 51642972917 and its rerun. It passed in runs 51515811635 and 51526979115, so the runner image changed; fixing it needs a workflow file edit, outside the allowed set. FINDINGS per-platform figures not yet added.
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 7,908,226 (basis `transcript`, re-summed by the orchestrator)
- **Estimated USD:** 1.41
- **Duration (minutes):** 57 (harness), much of it waiting for CI
- **Source of the number:** none available to me

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - Also edited `.github/workflows/oracle.yml` (two comments, 11 -> 10 looks), `CHANGELOG.md`, `docs/api-contract.md` for the counts.
  - Self-test evidence: against round 1, `FAIL hald_codes_up: exit 2, wanted 1: ... unknown LUT_RS_ORACLE_FAULT=hald-codes-up`; a 9-row list gave `look_count got 10 wanted 11`. Round 2 native: `HALD looks=10 levels=6 comparisons=120 pass=120 identity=6 identity_worst=1.0000 worst_low=-0.015084 worst_high=1.020335 worst_look=tier1/out_of_range.cube worst_level=16 worst_interp=tetrahedral`; `--selftest` 21 ok lines, then `all cases passed`.
  - Red: with `|| rc_codes=0` on the code check in hald.sh, `FAIL hald_codes_up: exit 0, wanted 1 ... max=3 verdict=fail reason=max_codes ... pass=12`; restored (cmp identical).
  - Gates: `just gates` 12 of 12, `just validate` 35 artifacts, `decisions-index --check` 15 decisions.
  - CI run 51642972917 on e812e87 (rerun): ubuntu-24.04 (x86_64), macos-15 and the container each print the same line as native (worst_low -0.015084, worst_high 1.020335, out_of_range level 16 tetrahedral) and pass the self-test; ubuntu-24.04-arm blocked as above.
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — <one word>
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
