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
  id: HANDOFF-094
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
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

# HANDOFF-094: `compose` (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-032` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `compose` in a new `src/compose.rs` (a few lines on `Lut3d::bake` and `Cube::eval`) and
  `tests/compose.rs` (five tests, 36 pinned figures in T4), tests first;
- the `compose` fuzz target, added to the `fuzz-derived` job and `fuzz-long.yml`;
- `oracle/compose.sh` with its self-test, `oracle/compose_pairs.tsv` and
  `examples/oracle_compose.rs`;
- the DEC-006 bullet, api-contract, FINDINGS, fuzzing.md, CHANGELOG and the technical brief line.

Branch: `feat/spec-032-compose`, cut from `origin/main` and already checked out.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-032-compose.md`. Read "What the
  design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer" twice. The rule,
  the DEC-006 wording, T3's pin (index 13, channel 0), T4's 36 pins and sample, the 11 oracle pairs
  and their counts are fixed there; do not change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-006-derived-tables.md`.
- **The previous spec, to copy the shape of:** `projects/PROJ-002-fast-and-flexible/specs/done/SPEC-031-lut3d-resample.md`
  and its code: `Lut3d::resample` in `src/model/lut3d.rs`, `tests/resample.rs`,
  `fuzz/fuzz_targets/resample.rs`, `oracle/resample.sh`, `examples/oracle_resample.rs`, the
  `fuzz-derived` job in `.github/workflows/ci.yml`, the resample steps in `oracle.yml`.
- **Code the rule uses:** `src/model/cube.rs` (`Body`, `Cube::eval`), `src/model/lut3d.rs`
  (`bake`), `src/model/lut1d.rs`, `src/error.rs`, `src/lib.rs` (re-exports).

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. Homebrew rustc otherwise comes first and gives false
failures (`guidance/toolchain-brief.md`, last section). The oracle runs natively by default
(`oracle/run.sh`); `ociobakelut` comes from its venv. The shell is zsh: run word-list loops
under `sh`. Write long output to a file and read it with the file tool.

### Decisions and constraints

- `DEC-006` (gains the Compose bullet), `DEC-009` (the OCIO bound 1e-6, oracles shown red),
  `DEC-010` (fuzz targets ship with their code; 10 minutes in CI), `DEC-014` (fuzz crate).
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables

- **Tests first:** `tests/compose.rs` with T1 to T5, failing to compile or failing before `compose`
  exists; record that in the first commit's message. The oracle self-test cases are written before
  the script's checks they exercise, and shown red against the unfinished script.
- **The function:** `compose`, re-exported at the crate root, rustdoc with the rule, the loss
  paragraph and one example.
- **T4's pins reproduce unchanged.** If any of the 36 differs, STOP (the spec says why).
- **Nearest wrong behaviours:** build each one T1 names in a scratch edit, show the test that
  catches it, restore. Record each in the handback.
- **Fuzz:** `fuzz/fuzz_targets/compose.rs`, its `[[bin]]`, `FUZZ_TARGETS: resample compose` in
  `fuzz-derived`, the five `fuzz-long.yml` matrices and its summary step, the target-list
  comments; a local run of 60 seconds (`FUZZ_TARGETS=compose FUZZ_SECONDS=60 sh ci/gates.sh
  fuzz`) clean.
- **Oracle:** `oracle/compose.sh`, `oracle/compose_pairs.tsv`, `examples/oracle_compose.rs`, the
  steps in both `oracle.yml` jobs and its `paths`; `./oracle/compose.sh` (last line) and
  `--selftest` (every case) run natively.
- **Docs:** as the spec's Outputs list; `just decisions-index --check`.
- **Checks:** `just gates`; `just validate`; `REQUIRE_ALL=1 just gates-selftest` once at the end,
  logged to a file.

## Out of Scope

- Any change to `eval`, `bake`, `resample`, existing DEC-006 rules, or the existing fuzz targets.
- A domain argument (question `compose-chosen-domain`), extrapolation, or composing three tables.
- `lut_from_hald` (SPEC-033).
- Renaming the `fuzz-derived` job (its name is about to be a required check).
- An OCIO check of the two pairs in probe 3, or a trilinear OCIO check.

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
