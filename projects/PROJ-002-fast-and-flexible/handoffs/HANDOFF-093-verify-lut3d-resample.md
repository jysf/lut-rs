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
  id: HANDOFF-093
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-031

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 7935806            # REAL combined count — what cost-audit reads
  estimated_usd: 3.16               # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 14
  branch: feat/spec-031-resample
  pr: 161
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "Punch list of 2, both text: (1) DEC-006 Resample bullet cites SPEL instead of SPEC-031 (typo from b98ffdc); (2) the 5.07e-7 x86_64 worst in docs/api-contract.md and oracle/FINDINGS.md is not a property of x86_64: the round-2 CI x86_64 native run gives 6.56e-7 (green_to_white at 65) with the same OCIO 2.6.0 and cache key, round 1 gave 5.07e-7. Round-1 items 1 to 3 closed; item 4 count check works (156 comparisons, 14 self-test cases, 10 harness mutants built, all caught except -lt and a duplicated size). tokens_total left null: the orchestrator re-sums it from the transcript."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-20
---

# HANDOFF-093: `Lut3d::resample` (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-031` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-091) returned a three-item punch list, all
text; the round-2 build (HANDOFF-092, Sonnet 5.5) fixed it and added an oracle comparison count
(architect item 4). You did none of the design, the builds or round 1. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-031-lut3d-resample.md`, its "Round
  2" section first, then the rest as the contract.
- **Round 1 verdict and its inputs:** HANDOFF-091's `## Handback`.
- **Round 2 build:** HANDOFF-092 and its handback. Its claims are claims, not evidence.
  Deviation to judge: `RESAMPLE_SIZES` accepts commas or spaces.
- **The change since round 1:** `git diff 6cd18ac..b98ffdc` (`323f7c1` and `a7d5c66` are records;
  the code head of round 1 was `1b5007b`, reviewed at `6cd18ac`). The PR is #161.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively. The shell is zsh: run word-list
loops under `sh`.

### Decisions and constraints

- `DEC-006`, `DEC-009`. `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each round-1 item closed,** shown from the tree: the bound's wording agrees in DEC-006, the
   rustdoc, the CHANGELOG and `docs/api-contract.md` and matches what T3 tests;
   `docs/fuzzing.md`'s two statements; HANDOFF-090's reflection.
2. **Item 4.** `oracle/resample.sh` fails with `reason=comparison_count` when a size is dropped,
   passes on the full run (156 comparisons), and `--selftest` shows the new case red with its
   control (14 cases). Rebuild at least two wrong versions of the count check in a scratch copy
   (for example, one that counts files only, or compares with a literal 156 so a dropped file and
   an extra size cancel) and say what catches each.
3. **No regressions.** `just gates`; `just validate`; `just decisions-index --check`;
   `cargo test --release --test resample`. Round 2 changed nothing under `ci/` or `tests/`, so the
   gate self-test is not required; say whether you agree.
4. **Text against code:** grep the round-2 figures (`k (N - 1) + 1`, `about 180`, `6.56e-7`,
   `5.07e-7`, `156`) and confirm each statement.
5. **CI on #161:** read the latest run's results with `gh`; name any failing or pending job.
6. **Your own cold read:** what you read, and whether it was enough.
7. **Verdict:** exactly one of ✅ APPROVED (at commit SHA), ⚠ PUNCH LIST (numbered, each with its
   input and location), ❌ REJECTED. Weaknesses that need no change before ship go under
   "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- Re-opening round 1's approved areas (code, tests, fuzz target, CI) unless round 2 changed them.
- The round-1 follow-ups not taken into round 2 (the fuzz target list in two places; a bound that
  grows with N; signal `tetra-eval-overflow-near-max`).

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict in your final message. Do not commit or push; the orchestrator commits your handback.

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

- **Branch / PR:** `feat/spec-031-resample` at `ef9b88d` (code head `b98ffdc`), PR #161. Nothing committed or pushed by verify.
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** Round-1 items 1 to 3 and item 4: yes. Two new text defects in the round-2 change (below).
- **For `verify`:** ⚠ PUNCH LIST (2 items, both text; no code change needed).

**Punch list**

1. **Text, `decisions/DEC-006-numeric-contract-and-determinism.md` line 48 (the Resample bullet).** The citation reads "3.53 on the corpus; SPEL)" where it read "SPEC-031)" before `b98ffdc`. Input: `grep -n SPEL decisions/` (one hit; `git log -S'SPEL)'` names `b98ffdc`). Fix: `SPEC-031`.
2. **Text, `docs/api-contract.md` line 741 and `oracle/FINDINGS.md` line 462: "5.07e-7 on x86_64" is not a property of x86_64.** The round-2 CI run on `ef9b88d` (oracle run 50717017515, job 156502114071, `uname=Linux x86_64`, OCIO 2.6.0, cache key `oracle-native-Linux-X64-97344ac4…`) prints `RESAMPLE files=39 pass=39 worst=6.55651e-07 worst_file=tier3/green_to_white.cube worst_size=65`. Round 1's x86_64 job (156475237352, same OCIO version and cache key) gave 5.07e-7 (`saturation_half_17` at 9). lut-rs is bit-identical across platforms (T6 digest), so the difference is in OCIO's output on different x86_64 runner CPUs. Fix: state the worst as at most 6.56e-7 on every platform run, and that x86_64 runs gave 5.07e-7 or 6.56e-7 depending on the runner.

**Round-1 items, closed from the tree**

- Item 1: the bound reads the same in DEC-006, the rustdoc (`src/model/lut3d.rs:100`), `CHANGELOG.md:9` and `docs/api-contract.md:715` (`size = k (N - 1) + 1`, `k` 2 to 4, `size <= 129`, plus "Larger refinements were measured above the bound (C up to about 180 at size 256) and are not bounded"). It matches T3's `worst_c` (`k in 2..=4`, `m > 129` skipped, `c <= 128.0`). No other "multiple of `N - 1`" statement remains outside the spec's dated probe text.
- Item 2: `docs/fuzzing.md:18` gives "0, 1, 257 or 2 to 17" (the target's `match` at `fuzz/fuzz_targets/resample.rs:93-97` agrees); line 35 says the derived job is "to be added to the required checks".
- Item 3: HANDOFF-090's four reflection answers are written (by the round-2 builder, from the round-1 build) and are substantive.

**Item 4 (comparison count)**

- `./oracle/resample.sh` (native, aarch64 macOS, unmodified scratch worktree at `ef9b88d`): `RESAMPLE files=39 pass=39 worst=6.55651e-07 worst_file=tier3/green_to_white.cube worst_size=65`, rc 0, 156 `ORACLE` lines.
- `--selftest`: 14 cases, all ok, including `resample_size_count_control` and `resample_size_count`.
- The deviation (`RESAMPLE_SIZES` takes commas or spaces) is sound: `case_run` splits its environment words on spaces, and `RESAMPLE_ONLY` already does the same.
- I agree the gate self-test is not needed: `git diff 6cd18ac..b98ffdc` touches nothing under `ci/` or `tests/`.

**Wrong versions of `oracle/resample.sh` built (scratch `git worktree`, removed afterwards) and what caught each**

| # | Wrong version | Self-test | Main run |
|---|---|---|---|
| M0 | count check removed (the pre-round-2 script plus `RESAMPLE_SIZES`) | `FAIL resample_size_count: exit 0, wanted 1` | n/a |
| M1 | counts distinct files only (`wanted=$files`) | `FAIL resample_size_count` | with R1: passes (nothing in the main run) |
| M2 | `wanted=156` literal | `FAIL resample_control: exit 1` (every narrowed case) | passes (39 x 4 = 156) |
| M3 | `wanted` from the actual list's word count (tautology) | `FAIL resample_size_count` | n/a |
| M4 | `-lt` instead of `-ne` | **survives** | passes; an extra size (`RESAMPLE_SIZES=2,9,33,65,65`) passes, which the real script fails (`got 5 wanted 4`). Accepted residue: more comparisons lose no coverage |
| M5 | default list `2 9 33 64` | `FAIL resample_control` (size 64: e = 1.07e-6) | rc 1, 35 of 39 pass. Caught by luck: 64 is not a refinement |
| M6 | `RESAMPLE_SIZES` ignored | `FAIL resample_size_count: exit 0` | n/a |
| R1 | real fault: default list `2 9 33` | `FAIL resample_control` | `reason=comparison_count got 117 wanted 156`, rc 1 |
| M1+R1 | harness mutant paired with R1 | `FAIL resample_size_count` | passes: only the self-test case catches the pair |
| M7 | default list `2 9 33 33` (65 replaced by a duplicate) | **survives** | **passes** (worst moves to size 9) |

M7 is the one gap: the check counts sizes, as the spec asked, so a substituted size that still agrees with OCIO keeps the count and drops the largest size. It needs an edit to the script, not an input, so it is a follow-up, not a punch item.

**What I ran (aarch64 macOS unless CI is named)**

- `just gates` (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs, agents): rc 0.
- `just validate`: pass (35 artifacts). `just decisions-index --check`: up to date (15). `just decisions-audit --changed main`: advisory list only; round 2 touched DEC-006 (text) and the oracle (DEC-009), both consistent.
- `cargo test --release --test resample -- --nocapture`: 6 passed; T3 worst C 3.53 (corpus), 61.67 (random).
- Text against code: `k (N - 1) + 1` and `about 180` in the four places; `6.56e-7` and `5.07e-7` in api-contract and FINDINGS (item 2 above); `156` in `resample.sh`'s header and FINDINGS, matching the run.
- Bound measured independently (scratch crate, T3's generator and seeds): outside the range C reaches 150 (86 to 256, 65 to 193, 128 to 255 on the mixed domain, 101-point grid), so "measured above the bound" holds. I did not reach 180 with my sampling; round 1 and the orchestrator report 162 to 182. Inside the range, every N from 2 to 64 with k 2 to 4, three domains, both interpolations (822 cases), on the 37-point grid, a 101-point grid and 300,000 random points: worst C = 120.0 (N = 37 to 73, trilinear, [0, 100], 37-point grid). The bound holds, but the margin is 1.07x, not the 2x the 61.67 figure suggests (follow-up).
- CI on #161 at `ef9b88d`, read through `gh api .../jobs/<id>/logs`: CI run 50717017535: every completed job green, `fuzz-derived` "Done 666034 runs in 601 second(s)"; `gate fuzz (parse targets)` and `gates self-test` still running when I finished. Oracle run 50717017515: native ubuntu-24.04-arm and ubuntu-24.04 (x86_64) green with `resample_size_count` ok and `files=39 pass=39`; container and macos-15 still running.

### Cost self-report

- **Tokens (total):** null. The orchestrator sums it from this session's transcript (basis `transcript`); the agent cannot read its own count.
- **Estimated USD:** null
- **Duration (minutes):** about 75
- **Source of the number:** none available to the agent; transcript to be summed by the orchestrator

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none by verify. The build's `RESAMPLE_SIZES` comma deviation is sound (above).
- **Follow-up work identified:**
  - `oracle/resample.sh`: pin the size list itself (or count distinct sizes and require 65), so a substituted or duplicated size (M7) fails.
  - The "measured at most 61.67 on random tables" figure covers T3's sizes (2 to 33) only; random tables of N 34 to 64 in the stated range reach C = 120. Either add a size near 37 to 43 to T3's random tables or quote the wider figure; the bound itself held in all 822 cases.
  - "Larger refinements" in the four bound texts reads as k > 4 or size > 129, but C above 128 was measured only at size > 129; small-N, large-k refinements (for example 18 to 256: C 33) stay low. Wording could say "Larger sizes".
  - SPEC-031's `cost.sessions` has no design entry (check 7, not blocking). HANDOFF-092's `notes` and its cost session still say "tokens_total is left null" next to a filled number.
  - Carried from round 1, untouched: the fuzz target list in two places; a bound that grows with N; the ruleset action for `fuzz-derived`; signal `tetra-eval-overflow-near-max`.
  - Read the remaining CI jobs (`gate fuzz (parse targets)`, `gates self-test`, oracle container and macos-15) before ship.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff asked to confirm the 5.07e-7 x86_64 figure as stated; only reading this run's x86_64 log next to round 1's showed it moves between runs.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The toolchain brief's note that runner CPUs vary (bench section) applies to the oracle's OCIO output too, and is worth a line there.

3. **If you did this task again, what would you do differently?**
   — Read the CI job logs per platform first, before running anything locally; the platform figure was the round-2 claim most likely to be stale.

4. **Which kind of context problem was the worst one above?**
   — fidelity
