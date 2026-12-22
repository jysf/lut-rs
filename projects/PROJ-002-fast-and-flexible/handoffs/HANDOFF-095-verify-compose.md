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
  id: HANDOFF-095
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-22
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-032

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

# HANDOFF-095: `compose` (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-032` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. A Sonnet 5.5 builder did the build (HANDOFF-094). You
did neither the design nor the build. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-032-compose.md`. Its probe
  findings, Outputs, Acceptance Criteria, Failing Tests (T1–T5, 36 pinned T4 figures), oracle
  self-test cases and checklist walk are the contract.
- **Build:** HANDOFF-094 and its handback, including the deviations. Treat its claims as claims,
  not evidence. Deviations to judge: `oracle/compose.sh` checks `comparison_count` before
  `size_count`; `ci/package-files.txt` lists `src/compose.rs` (not in the spec's Outputs);
  FINDINGS gives the oracle's worst for aarch64 only.
- **The change:** `git diff 295f015..ef17eef` (295f015 is main with the design merged;
  `b9e8e5e`, `cdccc66` and the commits after `ef17eef` are cycle, handback and cost bookkeeping).
  The PR is #163.
- **Code:** `src/compose.rs`, `src/lib.rs`, `tests/compose.rs`, `fuzz/fuzz_targets/compose.rs`,
  `fuzz/Cargo.toml`, `oracle/compose.sh`, `oracle/compose_pairs.tsv`,
  `examples/oracle_compose.rs`, `.github/workflows/ci.yml` (`fuzz-derived`), `oracle.yml`,
  `fuzz-long.yml`, `ci/gates.sh`.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively; `ociobakelut` is in its venv.
The shell is zsh: run word-list loops under `sh`. A pipe into `tail` hides the exit code.

### Decisions and constraints

- `DEC-006` (the new Compose bullet), `DEC-009` (OCIO bound 1e-6, oracles shown red),
  `DEC-010`, `DEC-014`.
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each acceptance line** checked from the tree and your own runs, not the handback.
2. **Adversarial.** Rebuild at least five wrong behaviours in a scratch copy and show which check
   catches each, including at least one in the fuzz target's own assertions (for example, a
   target that accepts the wrong error or skips its node check) and one in the oracle (for
   example, a pair list with a repeated or dropped row, a repeated size, or a domain check that
   lets a non-unit `first` through). Say plainly any wrong behaviour nothing catches.
3. **Numerics.** Check the rule against DEC-006's existing bullets (node formula via `bake`,
   exactness at nodes), the size check's order, the domain choice per body (`D1`, `D3`,
   `Shaped`), `interp` passed to both evals, and the non-finite reporting (T3: index 13,
   channel 0). Are the stated loss figures (0.07 to 0.32 on real looks, under 4e-7 affine, the
   shaped-first loss) honest against T4's pins and the sampling?
4. **Oracle.** Run `./oracle/compose.sh` and its self-test natively. Judge whether the 11 pairs
   cover the body combinations the spec claims, whether the two pairs recorded but not checked
   are documented with their figures, and whether the pair, size and comparison counts are
   pinned against independent sources.
5. **CI.** `fuzz-derived` runs `resample compose` and fits its time limit (about 22 minutes of
   fuzzing); the 24-hour workflow and its summary cover `compose`; `gate_wasm_test` runs
   `--test compose`; `oracle.yml` runs the new steps and its `paths` cover the new files. Run
   `actionlint` on the changed workflows if it is installed.
6. **No regressions.** `just gates`; `REQUIRE_ALL=1 just gates-selftest` (86 expected), once,
   logged to your scratch directory, no tree edits while it runs; `just validate`;
   `just decisions-index --check`. Also a short `FUZZ_TARGETS=compose FUZZ_SECONDS=60 sh
   ci/gates.sh fuzz`.
7. **Text against code.** DEC-006, `docs/api-contract.md`, `oracle/FINDINGS.md`,
   `docs/fuzzing.md`, CHANGELOG, the technical brief line (`TableError`, no `ComposeError`),
   STAGE-006's scope line and the rustdoc match the code and the measured figures (grep every
   figure: 7.15e-7, 1e-6, 0.07, 0.32, 4e-7, 11, 44, index 13).
8. **Your own cold read:** what you read, and whether it was enough.
9. **Verdict:** exactly one of ✅ APPROVED (at commit SHA), ⚠ PUNCH LIST (numbered, each with its
   input, and whether it is in code, tests or text), ❌ REJECTED. Weaknesses that need no change
   before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- The `eval` overflow near `f32::MAX` (signal `tetra-eval-overflow-near-max`), except as it bears
  on `compose`'s error type.
- The open question `compose-chosen-domain` (a caller-chosen domain); `lut_from_hald`.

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
