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
  id: HANDOFF-099
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-24
  status: pending                  # pending | accepted | completed | rejected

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

# HANDOFF-099: `lut_from_hald` (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-033` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-097) returned a three-item punch list, all in
the oracle. The user chose to drop `number_1e37` from the Hald look list rather than widen the
floor. The round-2 build (HANDOFF-098, Sonnet 5.5) made the fixes. The orchestrator then fixed a
runner rustup conflict in `oracle.yml`. You did none of the design, the builds or round 1. Review
cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald.md`. Read the
  "Round 2" note under probe 2 first, then the look list, AC and oracle self-test cases as the
  contract.
- **Round 1 verdict and its inputs:** HANDOFF-097's `## Handback`.
- **Round 2 build:** HANDOFF-098 and its handback. Its claims are claims, not evidence. It
  handed back blocked: the `ubuntu-24.04-arm` oracle job failed in `Install Rust`, before any
  Hald step.
- **The change since round 1:** `git diff 6be7f9f..HEAD -- . ':!projects'`. The pieces:
  - `9ce2703`: self-test cases, red first.
  - `e812e87`: the fixes.
  - `0e617dd`: the orchestrator's `oracle.yml` change, `rustup toolchain uninstall stable ||
    true` before the install.
  - The FINDINGS per-platform sentence, from the orchestrator.

  The PR is #165.
- **CI evidence:** oracle run 51674815517 at 0e617dd. All four oracle jobs (ubuntu-24.04,
  ubuntu-24.04-arm, macos-15, container) print the same line:
  `HALD looks=10 levels=6 comparisons=120 pass=120 identity=6 ... worst_low=-0.015084
  worst_high=1.020335`. Read it yourself with `gh`.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively:
- `sh oracle/native.sh` (the script is not executable).
- `eval "$(sh oracle/native.sh paths)"` gives `FFMPEG` (9.0.2) and `ORACLE_PYTHON` (no numpy).

Always pass `-y` to a hand-run ffmpeg. The shell is zsh: run word-list loops under `sh`. A pipe
into `tail` hides the exit code. Write long output to your scratch directory.

### Decisions and constraints

- Decisions: `DEC-006`, `DEC-009` (oracles shown red).
- Constraints: `oracles-shown-red`, `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each round-1 item closed,** shown from the tree and your own runs:
   - **Item 1.** The look list has 10 rows and no `number_1e37`. Every count and row number
     follows the change: `EXPECTED_LOOKS=10`, `HALD_ONLY=1,7` with row 7 the ACEScg look, `got 9
     wanted 10`, the repeat case's row, and 120 comparisons. FINDINGS gives the reason and the
     per-platform result.
   - **Item 2.** `hald_ffmpeg_interp` is driven from `hald.sh` (`--interp trilinear`), so it goes
     red in container mode too. Check this from the code and from the CI container job's
     self-test log.
   - **Item 3.** `hald_codes_up` reaches only the code check. Rebuild the driver mutant that
     ignores the `compare --kind u16` exit status, and show the self-test fail on it.
2. **Adversarial, round 2 only.** In a scratch copy, rebuild at least three wrong versions of
   the round-2 changes and say what catches each:
   - a look list with `number_1e37` put back, or with a different row 7;
   - a `HALD_FFMPEG_FAULT` read in `oracle.py` again;
   - a `hald-codes-up` that also moves the floor.

   Say plainly if nothing catches one.
3. **The `oracle.yml` change.** Is uninstalling stable first safe? Look at what the later steps
   need (rustfmt, clippy, wasm32), and at whether `rust-toolchain.toml` still pins the same
   toolchain. Is the comment accurate? Run `actionlint` if it is installed. Should ci.yml get the
   same change, or is that a follow-up?
4. **No regressions.**
   - Run `./oracle/hald.sh` and `./oracle/hald.sh --selftest` natively (21 lines: 15 cases, 6
     controls).
   - Run `just gates`, `just validate` and `just decisions-index --check`.
   - Round 2 changed nothing under `ci/`, `src/`, `tests/` or `fuzz/`, so the gate self-test is
     not required. Say whether you agree.
5. **Text against code.** Grep the round-2 figures (`10`, `120`, `21`, `15`, `-0.015084`,
   `1.020335`, `row 7`, `number_1e37`). Check each statement in the spec, FINDINGS,
   `docs/api-contract.md`, the CHANGELOG and the `oracle.yml` comments.
6. **CI on #165:** read the latest runs with `gh`, and name any failing or pending job.
7. **Your own cold read:** what you read, and whether it was enough.
8. **Verdict:** exactly one of these:
   - ✅ APPROVED, at a commit SHA.
   - ⚠ PUNCH LIST, numbered, each item with its input and where it is.
   - ❌ REJECTED.

   Weaknesses that need no change before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- Re-opening round 1's approved areas (library, tests, fuzz target, CI fuzz lists), unless round
  2 changed them.
- Round 1's follow-ups, which are already recorded for ship:
  - look rows checked against the rows read, not by content;
  - levels pinned by count;
  - the unreachable `_ =>` arm;
  - `--input` against `--in`;
  - the fuzz-derived required check;
  - a look dropped after the count check.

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
