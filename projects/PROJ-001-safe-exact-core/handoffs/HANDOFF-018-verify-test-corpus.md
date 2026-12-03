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
  id: HANDOFF-018
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-005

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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 5683748         # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 8
  branch: verify/spec-005-r2
  pr: 30
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verify round 2 of rework PR 30 at head 241a252 (not merged), local branch verify/spec-005-r2, not pushed. APPROVED at 241a252. tokens_total is summed from this agent's own transcript (each message.id once, largest output_tokens) just before the commit that records it, so it is a small floor. estimated_usd is null because the list rates of claude-opus-5-5 are not in docs/cost-tracking.md."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-018: Test corpus (verify, round 2)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-005` to `claude-opus-5-5` (acting as `verifier`) for **verify round 2**, of the rework PR 30 at head 241a252 (not yet merged).

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Check beyond the acceptance criteria

- Round 1 verdict and mutant table: `HANDOFF-017` `## Handback`. Rework report: the rework section in `HANDOFF-015` `## Handback`. Same decisions and constraints as HANDOFF-017.
- **Re-run every round-1 survivor mutant** (S1 container-strict lenient, host leniency widened to any file, stale sidecar sha, output-name rule dropped, NOTICE fields removed, row listed twice, budget +1 and the literal, CRLF without lone-CR clause, private-marker removed, min_exact margin loosened back to 0.9951 alone and with slack) and confirm each now goes red for the stated reason. A survivor is a punch-list item.
- **New mutants against the new code:** `CORPUS_ASSUME_HOST` handling (unset, other values, host mode forced in a container), the three-file `HOST_DIFFERS` list (add a file, remove a file), sidecar sha comparison order, `--selftest` simulated-damage cases (does the INFO bound hold with real host differences?), the pinned marker list (value check vs type error), `MAX_ABS_JUST_OVER`/`MIN_EXACT_JUST_OVER` shared variables (does a mutant still use its own literal?). Ask for each whether it can tell the right behaviour from the nearest wrong one with the same output.
- Rework scope: only tests, scripts, README, NOTICE and `oracle/selftest.sh`; nothing under `src/`, no dependency, no DEC edited, public-friendly (no local account name anywhere: `git grep` the whole tree).
- The rework cost (9,475,626, a floor) is in the builder's report, not the handoff; do not re-sum.

### Primary


- **Project brief:** `./projects/PROJ-001-<slug>/brief.md`
- **Stage:** `./projects/PROJ-001-<slug>/stages/STAGE-001-<slug>.md`
- **Spec:** `./projects/PROJ-001-<slug>/specs/SPEC-005-<slug>.md`
- **Reviewer brief (OPTIONAL, verify handoffs):** `./guidance/agents/<lens>.md` —
  pick a lens if this review should look at one thing hard. Omit for a
  general review; see `./guidance/agents/README.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md` — this repo's test
  framework, lint quirks, runtime globals and gotchas. Read it; it exists so a
  cold agent doesn't rediscover them (DEC-004 rule 5).

### Decisions that apply

- `DEC-NNN` — <one-line summary of why this matters here>
- `DEC-MMM` — <one-line summary>

### Constraints that apply

Check `./guidance/constraints.yaml` for full text. These constraints
apply to the paths touched by this task:

- `constraint-id-1` — <one-line summary>
- `constraint-id-2` — <one-line summary>

### Prior related work

- `HANDOFF-YYY` — <one-line summary, if relevant>
- `PR #NNN` — <link, if relevant>

## Expected Deliverables

*(For a `verify` handoff, replace this block with the verify contract below.)*

- Code changes implementing SPEC-005's Acceptance Criteria.
- All failing tests in SPEC-005 now passing.
- Any new tests required to cover edge cases.
- A PR against `main` from branch `feat/spec-XXX-<slug>`.
- PR description from `just pr-body SPEC-005 build`: it fills this
  handoff ID, the spec, stage and project IDs, the referenced and new
  `DEC-*`, and the constraints the diff touches (tick the ones you checked).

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

- Editing code or decisions (report; do not fix).
- Starting Docker (use `ORACLE_HOST=1`; PR 30's oracle job is the container evidence).
- Punch item 10 (deferred by the architect: tie expected outcomes to brief and DEC-005); do not count it against the rework.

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

- **Branch / PR:** reviewed PR 30 at head 241a252 (open, not merged); notes on the local branch `verify/spec-005-r2`, not pushed.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes. Item 10 was deferred by the architect and is not counted. Every round-1 survivor now goes red for the stated reason. Some new mutants survive. Each one is equivalent in outcome, or is backed by another check at the system level. They are listed below as non-blocking follow-ups.
- **For `verify`:** ✅ APPROVED — at commit 241a252.

**Checks run (host, macOS arm64, `ORACLE_HOST=1`, no Docker):**

- `REQUIRE_ALL=1 just gates`: exit 0 (all gates, host and 1.90.0). `just validate`: green. `just decisions-audit --changed`: advisory DEC-009 only, for `regen_tier2.sh`. The change is consistent with it: tier 2 is still tool-generated and committed with a sidecar.
- Scope: the diff fea208f..241a252 touches only `oracle/selftest.sh`, `tests/corpus.rs`, `tests/corpus/README.md`, `tests/corpus/regen_tier2.sh` and HANDOFF-015. Nothing changed under `src/`, `Cargo.toml`, `Cargo.lock`, `deny.toml` or `decisions/`. The rework report lists NOTICE as touched, but it is not. `git grep` finds the local account name in no file PR 30 touches (the one in `tests/corpus.rs` is gone). It is still in `HANDOFF-014` line 77, which has been on main since 27b74c2 (SPEC-004), outside this PR. That goes to the follow-ups.
- Host `regen_tier2.sh --check`: exit 0. It prints `ok` for the two host-stable files and `INFO` for exactly the three `HOST_DIFFERS` files. Host `--selftest`: 18 of 18 `ok`. `fetch_selftest.sh` and `oracle/run.sh selftest` (with `ORACLE_PYTHON` set to the OCIO tool's Python): green.
- Simulated container mode: host tools behind a wrapper `CORPUS_RUN_SH`, with `ORACLE_HOST` unset, so the script's default is strict. `--selftest` is 18 of 18 `ok`. `--check` fails on the three files whose host bytes differ, which is the right strict behaviour.
- `CORPUS_ASSUME_HOST` probes on the host: `0`, `yes` and `2` are strict (exit 1). An empty value falls back to `ORACLE_HOST` (exit 0). `CORPUS_ASSUME_HOST=1` with `ORACLE_HOST` unset (host mode forced in a container) is lenient for the three listed files only, as designed. The CI workflow does not set it.
- PR 30's checks are all green at 241a252. In the oracle container job, `--check` gives 5 of 5 `ok` and the reworked `--selftest` gives 18 of 18 `ok`, so the container-mode cases ran where they have teeth.

**Round-1 survivors, re-run** (each applied, run and restored byte for byte; `git status` clean afterwards; driver at the scratchpad `mutate_r2.py`, log `r2v-mutants.log`):

| # | Mutant | Caught by |
|---|---|---|
| S1a | host leniency without the host condition | `--selftest` "container mode: a HOST_DIFFERS file with other bytes fails" (host and simulated container) |
| S1b | `host_lenient` always true | same case |
| R3w | host leniency widened to any file | "host mode: a host-stable file with other bytes fails" |
| R3d | host `--check`, one byte in listed `resolve_shaper_3d_17.cube` | exit 1, "sidecar sha256 does not match the committed cube" |
| R3e | host `--check`, one byte in host-stable `iridas_srgb_to_g22_17.cube` | exit 1, same message |
| R3s | sidecar sha256 check removed | "host mode: a changed cube whose sidecar sha256 is stale fails" |
| S4 | output-name rule dropped | "output name ../x.cube was not refused" |
| R5c | NOTICE: commit and licence removed from a tier-3 entry | `notice_matches_files` |
| R5d | NOTICE: source removed | `notice_matches_files` |
| R5e | tier-3 field check disabled | `notice_matches_files` |
| R6a | `BUDGET_BYTES` + 1 | `corpus_size_budget` |
| R6b | `BUDGET_BYTES` + 1 and its `assert_eq!` literal + 1 | `corpus_size_budget` (the literal 4,194,304 / 4,194,305 boundary) |
| R6c | budget comparison `>=` | `corpus_size_budget` |
| R7 | "appears once" weakened to `count == 0` | `tier1_manifest_complete` |
| R7b | weakened to `count == 0 \|\| count > 2` | `tier1_manifest_complete` |
| R8 | crlf without `cr == lf` | `tier1_property_checks` |
| R8b | crlf allows one extra CR | `tier1_property_checks` |
| R11 | `/Users/` removed (array length 6 to 5) | build failure: the `assert_eq!` against a 6-element literal is a type error. Red, but by compile error |
| R11b | `/Users/` changed to `/Userz/` (same length) | `public_friendly_text`: the pin is a real value check |
| O4 | `MIN_EXACT_JUST_OVER` loosened to 0.9951 alone | `mutant_min_exact_slack_1e-5` ("the mutant still exits 1") |
| O9 | the same, plus a real −1e-5 slack set before the comparison | `mutant_min_exact_slack_1e-5` |
| O4b | `MAX_ABS_JUST_OVER` loosened to 0.4999 alone | `mutant_max_abs_slack_1e-5` |
| O5b | the same, plus a real +1e-5 slack | `compare_max_abs_1e6_just_over` |
| O10 | −1e-5 min_exact slack, margins as committed | `compare_min_exact_just_over` |

**New mutants against the new code:**

| # | Mutant | Result |
|---|---|---|
| N1 | self-test `check()` passes no `CORPUS_ASSUME_HOST` | host: "container mode: a HOST_DIFFERS file … fails"; simulated container: "control, host mode (all files)" |
| N2 | `host_lenient`: any non-empty value means host | "container mode: a HOST_DIFFERS file … fails" (both) |
| N3 | `host_lenient` ignores `CORPUS_ASSUME_HOST` | host: container-mode case; simulated container: host-mode control |
| N4 | `ORACLE_HOST` takes precedence over `CORPUS_ASSUME_HOST` | host: caught. Simulated container: **survived**, which is equivalent there because `ORACLE_HOST` is unset, so the order cannot matter |
| N5 | `CORPUS_ASSUME_HOST=0` falls back to `ORACLE_HOST` | host: caught. Simulated container: **survived**, equivalent for the same reason |
| N6 | `HOST_DIFFERS` + host-stable `iridas_srgb_to_g22_17` | "host mode: a host-stable file with other bytes fails" |
| N7 | `HOST_DIFFERS` + host-stable `resolve_1d_srgb_to_g22_17` | **SURVIVED** (host and simulated `--selftest`, host `--check`). The self-test shows only one of the two host-stable files strict in host mode, and the list is not pinned. Effect: a tier-2 change to that file would be INFO on a host. CI stays strict and the sidecar checksum stays strict. Non-blocking follow-up |
| N8 | `HOST_DIFFERS` − `resolve_shaper_3d_17` | "control, container mode (host-stable files)": `stable_only` keeps the file, so the control sees its real host difference |
| N9 | `HOST_DIFFERS` − `iridas_acescg_to_srgb_17` | same control |
| N10 | sha check skipped for listed files in host mode | "host mode: a changed listed cube with a stale sidecar sha256 fails" |
| N11 | sha check only in host mode | **SURVIVED** (`--selftest` both modes, `cargo test`). Every stale-sidecar case runs in host mode, although the comment says "in both modes". `cargo test` (`notice_matches_files`, round-1 R10) still catches a stale sidecar in the files on every platform, so nothing escapes at the system level. Non-blocking: add one container-mode stale-sha case |
| N12 | sha compared against the fresh bake, after the bake | "container mode: a HOST_DIFFERS file … fails" (wrong message) |
| N13 | sha check moved after the byte comparison | survived. Equivalent: the stale-sha cases still exit 1 naming the file with the sha message, and only the order of the lines differs |
| N14 | listed file in host mode prints `ok` instead of `INFO` | survived. Same exit code; only the log text differs. The self-test does not grep for `INFO`. Cosmetic |
| N15 | listed file in host mode never baked | survived. Same pass/fail in host mode, where the result is informational anyway. The container path is unchanged |
| N16 | self-test: no damage in the container-mode HOST_DIFFERS case | survived on the host and in the simulated container, because the real host bytes differ, so the case is red with or without damage. In the real container the case has teeth: the oracle job's control passes 5 of 5, so only the damage can make it red. This is the expected limit of a host run and the answer to "does the INFO bound hold with real host differences": the host run cannot show it; the container job does |
| N17 | tier-3 field with an empty value counts as present | `notice_matches_files` (the `n-empty-*` cases) |
| N18 | `TIER3_FIELDS` with `licence` replaced (pin kept) | `notice_matches_files` (the `assert_eq!` pin) |
| N19 | `mutant_min_exact_slack_1e-5` back on its own literal, variable loosened to 0.9951 | survived. This edits the test back to the structure the fix removed, so it is not a weakness of the current code. Both lines now use the variable |
| N20 | the 1e-6 just-over case loosened to 1.0000001e-6, plus a +1e-14 slack | `compare_max_abs_just_over` (that case uses its own literal 1e-6, the OCIO bound itself, not a margin) |
| R4b | generator and manifest flipped together (item 10, deferred) | survived, as expected |

### Cost self-report

- **Tokens (total):** 5,683,748, of which 87 input, 170,668 cache creation, 5,471,378 cache read and 41,615 output tokens over 43 messages. A small floor, measured just before the commit that records it.
- **Estimated USD:** null (the list rates of `claude-opus-5-5` are not in `docs/cost-tracking.md`).
- **Duration (minutes):** 8, from the transcript's first and last timestamps.
- **Source of the number:** this agent's transcript under the session's `subagents/` directory, counting each `message.id` once at its largest `output_tokens` (`basis: transcript`). It does not re-sum the rework's 9,475,626.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The rework report says NOTICE was in its scope, but NOTICE is unchanged (not needed).
- **Follow-up work identified (non-blocking, in the ship prompt):**
  - Pin `HOST_DIFFERS`, or show both host-stable files strict in host mode (N7).
  - Add a container-mode stale-sidecar case (N11).
  - Item 10 (R4b).
  - The `observe_ocio.sh --update` version guard (round 1).
  - The account-name path in `HANDOFF-014` line 77 (on main, outside PR 30).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff listed the round-1 survivors by name, and the mutation driver from round 1 could be reused. One thing was never said: the container-mode cases cannot be told apart from their mutants on a macOS host, because the real host bytes differ. A wrapper `CORPUS_RUN_SH` with `ORACLE_HOST` unset covered the mode logic. The damage-specific cases needed the CI log.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The "Decisions that apply" and "Constraints that apply" sections still hold template placeholders. They pointed to HANDOFF-017, which was enough.

3. **If you did this task again, what would you do differently?**
   — Start the mutant run before reading the round-1 records, since most of the round-1 mutants could be reused as they were. Also fetch the oracle job log for the PR head first: it is the only container evidence.

4. **Which kind of context problem was the worst one above?** — one word from the fixed vocabulary:
   — actionability
