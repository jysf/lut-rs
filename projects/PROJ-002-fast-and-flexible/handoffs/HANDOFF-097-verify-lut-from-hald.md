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
  id: HANDOFF-097
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-23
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

# HANDOFF-097: `lut_from_hald` (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-033` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. A Sonnet 5.5 builder did the build (HANDOFF-096). You
did neither the design nor the build. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald.md`. Its rule,
  probe findings, Outputs, Acceptance Criteria, Failing Tests (T1–T6 and T1b), oracle self-test
  cases, fuzz target and checklist walk are the contract.
- **Build:** HANDOFF-096 and its handback, including the deviations. Treat its claims as claims,
  not evidence. Deviations to judge: the fuzz decoder's fall-through for an exact or off-by-one
  count outside levels 2 to 7 (and the flag as its own byte); `oracle_hald identity` allowing
  1e-9 above one code; `hald.sh` not asserting the interpolation in ffmpeg's printed graph;
  `docs/fuzzing.md`'s target count changed to eight; FINDINGS quoting aarch64 figures only.
- **The change:** `git diff f8893be..b09faf1` (f8893be is main with the design merged;
  `6aca51f`, `6c7662d` and `95b1521` are cycle, handback and cost bookkeeping). The PR is #165.
- **Code:** `src/hald.rs`, `src/error.rs`, `src/lib.rs`, `tests/hald.rs`,
  `fuzz/fuzz_targets/lut_from_hald.rs`, `fuzz/Cargo.toml`, `oracle/hald.sh`,
  `oracle/hald_looks.tsv`, `oracle/oracle.py` (`hald-make`, `hald-apply`),
  `examples/oracle_hald.rs`, `.github/workflows/ci.yml` (`fuzz-derived`), `oracle.yml`,
  `fuzz-long.yml`, `ci/gates.sh`, `ci/package-files.txt`.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively: `sh oracle/native.sh` (not
executable) and `eval "$(sh oracle/native.sh paths)"` give `FFMPEG` (9.0.2, pinned) and
`ORACLE_PYTHON` (no numpy). Always pass `-y` to a hand-run ffmpeg. The shell is zsh: run
word-list loops under `sh`. A pipe into `tail` hides the exit code. Write long output to your
scratch directory.

### Decisions and constraints

- `DEC-006` (the new Hald bullet), `DEC-009` (oracles shown red), `DEC-010`, `DEC-014` (fuzz
  crate, the malloc limit).
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each acceptance line** checked from the tree and your own runs, not the handback.
2. **Adversarial.** Rebuild at least five wrong behaviours in a scratch copy and show which check
   catches each, including at least one in the fuzz target's own assertions (for example, a
   target that accepts the wrong error variant or skips the bit-for-bit check) and one in the
   oracle (for example, a look list with a repeated or dropped row, a repeated level, or a
   comparison that skips the floor check). Say plainly any wrong behaviour nothing catches.
3. **Rule and numerics.** Check the order of the three checks (level before length before
   non-finite, the first two before any allocation), the bounds 2 and 16, `expected` as
   `level^6` without overflow at `u16::MAX`, the pixel-then-channel scan (T4 (c) `{500,1}`,
   (d) `{499,2}`), the bit-for-bit copy (`-0.0`, out-of-range values, no clamp or scale), the
   size `level^2`, `Domain::UNIT`, red fastest, and the 2D formula `x = r + N*(g % L)`,
   `y = g/L + L*b`. Is the T6 digest computed the way the spec says, and is it plausibly
   platform-independent (CI runs it on x86_64 and wasm32)?
4. **Oracle.** Run `./oracle/hald.sh` and `./oracle/hald.sh --selftest` natively. Judge whether
   11 looks at 6 levels and both interpolations prove what the spec claims; whether the 16-bit
   identity image, the 1-code check and the floor bound [-0.05, 1.05] are each needed; whether
   the counts (11, 6, 132, 6) are pinned against independent sources; and whether the [0, 1]
   limit of a 16-bit Hald image is stated where it matters.
5. **Fuzz and CI.** Run the target for 60 s (`FUZZ_TARGETS=lut_from_hald FUZZ_SECONDS=60 sh
   ci/gates.sh fuzz`) and rebuild the allocate-first fault to confirm it crashes. `fuzz-derived`
   runs `resample compose lut_from_hald` and fits its time limit (about 32 of 60 minutes); the
   24-hour workflow's five matrices and its summary cover the target; `gate_wasm_test` runs
   `--test hald`; `oracle.yml` runs the new steps and its `paths` cover the new files; the
   package list has `src/hald.rs`. Run `actionlint` on the changed workflows if it is installed.
6. **No regressions.** `just gates`; `REQUIRE_ALL=1 just gates-selftest` (86 expected), once,
   logged to your scratch directory, no tree edits while it runs; `just validate`;
   `just decisions-index --check`.
7. **Text against code.** DEC-006, `docs/api-contract.md`, `oracle/FINDINGS.md`,
   `docs/fuzzing.md`, CHANGELOG, the technical brief line (`HaldError`), STAGE-006's scope line
   and the rustdoc match the code and the measured figures (grep every figure: 2, 16, 132, 11,
   -0.015084, 1.020335, 548, 65535, the three messages).
8. **Your own cold read:** what you read, and whether it was enough.
9. **Verdict:** exactly one of ✅ APPROVED (at commit SHA), ⚠ PUNCH LIST (numbered, each with its
   input, and whether it is in code, tests or text), ❌ REJECTED. Weaknesses that need no change
   before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- Writing Hald images (an exporter), reading image files, or levels above 16.
- The open signals from SPEC-031 and SPEC-032, except as they bear on this change.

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
