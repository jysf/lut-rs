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
  id: HANDOFF-075
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: PATCH-002

project:
  id: PROJ-002
  stage: null                  # a patch attaches to the project, not a stage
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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-075: Bench gate: parse_65 speed report-only, bench-bit-moved self-test without an exact count

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-002` to `claude-opus-5-5` (acting as
verifier) for the **verify** cycle. You did not build this. A different agent did (HANDOFF-074).
Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Patch:** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-002-bench-gate-parse-65-speed-report-only-bench-bit-moved-self-t.md`. Read its Decision, Fix, Failing Tests and `## Verification (independent — KEPT)`. That section is your checklist.
- **Build handoff:** `./projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-074-build-bench-gate-parse-65-speed-report-only-bench-bit-moved-self-t.md`. Treat its claims as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/144. Branch `patch/patch-002-bench-gate-parse-65` is already checked out in this worktree. The diff to review is `git diff origin/main...HEAD`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`, especially "Benchmarks (SPEC-023, DEC-010)".
- **Code:** `bench/src/compare.rs`, `ci/gates-selftest.sh`, `docs/benchmarks.md`, `decisions/DEC-010-fuzzing-benchmarks-portability-evidence.md`.

### Toolchain: read this before running anything

On this Mac, Homebrew `rustc` 1.99.1 (`/opt/homebrew/bin`) comes before rustup on PATH. It has no wasm32 or thumbv7m targets, and its clippy fails on `tests/*.rs`. The builder's red clippy, nostd, wasm and lint-* self-test results came from that. Run **every** cargo, `just` and `sh ci/...` command with:

    export PATH=$HOME/.cargo/bin:$PATH   # rustup's rustc 1.100.1, all targets

Check with `rustc --version` first. A failure seen without this PATH is not a finding.

### Decisions that apply

- `DEC-010`: the bench gate method (same-job A/B against the base commit, 0.90 threshold). Amended in this patch: `parse_65`'s **speed** is report-only (user decision 2026-12-17). Its output change, nondeterminism and missing-path checks stay gated.
- `DEC-003`: lint and safety policy. The bench crate keeps `unsafe_code = "forbid"`.
- `DEC-001`: no new dependencies, dev ones included.

### Constraints that apply

- `test-before-implementation`, `no-new-top-level-deps-without-decision`, `public-friendly-content`.

### Prior related work

- SPEC-023 (the gate and its self-test), SPEC-024, SPEC-027 (`parse_65` false alarms), PATCH-001 (PR #123, closed unmerged), SPEC-026 (the self-test's empty failure reason).

## Expected Deliverables — the verify contract

You are **not** the agent that implemented this. Review it cold.

1. **Gates on the rustup toolchain:** `just gates`, then `cargo test` and `cargo clippy --all-targets` in `bench/`, then `just gates-selftest` (every case, `bench-slowdown`, `bench-bit-moved` and `bench-check-fails` included). Report pass, fail and skip counts. `gates-selftest` is slow (tens of minutes). Run it in the background and wait for it; do not cut it short.
2. **The patch's adversarial checks:**
   - Remove `parse_65` from `REPORT_ONLY`. Confirm `parse_65_slower_is_reported_not_failed` fails. Restore it.
   - Make `parse_65`'s output differ on the head side, through a unit test or a hand-built report pair. Confirm the gate fails. Do the same for nondeterminism and for a missing `parse_65`.
   - Confirm a gated path, for example a u8 or u16 apply path, below 0.90 still fails.
3. **Two items the builder left unexercised:**
   - **The new failure branch of `run_bench_case`** (prints the comparison table and `tail -n 5`). Break a check on purpose in a scratch copy of `ci/gates-selftest.sh` or in a throwaway edit you revert, for example by making `check_bench_bit_moved` expect a row that is not there. Confirm the failure output shows the table and a reason, not an empty reason (the SPEC-026 defect). Revert it, and show `git status` clean afterwards.
   - **A third path also slower in the bit-moved case.** Show that `check_bench_bit_moved` still passes when a path other than the two u16 rows also reports `FAIL` (that was the exact-count bug), and still fails when a u16 row does not show `FAIL output changed`. A small hand-made report fed to the check function is enough.
4. **The extra report line.** The builder added `report-only (speed): parse_65` before the `bench:` line without being asked. Check that nothing parses the report and breaks on it: the workflow in `.github/workflows/`, `ci/`, and `just` recipes. Say whether it should stay.
5. **Docs against code:** DEC-010 and `docs/benchmarks.md` say report-only covers speed only, and they match the code. The rejected alternatives are kept.
6. **Decision drift:** `just decisions-audit --changed`, plus `just validate`.
7. **Runtime surface (AGENTS.md section 12):** the gate's behaviour in CI is the bench workflow running `compare`. Confirm, by reading the workflow, that the code path you tested is the one CI runs, and that its exit code still comes from `failures()`.
8. **Verdict:** exactly one of ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED, with each punch-list item concrete.

## Out of Scope

- Fixing anything. If you find a defect, report it in the punch list. Don't fix it, except for reverting your own experiments.
- Any change to `src/`, the workloads, the threshold or the A/B method.
- Ship steps: CHANGELOG, signals, `advance-cycle ... ship`, `archive-patch`.
- STAGE-005's other items.
- Merging, editing the PR, or opening another PR.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Commit your handoff and any evidence to the branch and push it; return your verdict. Do not merge, and do not change the PR.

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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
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
