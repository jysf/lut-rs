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
  id: HANDOFF-090
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 21980425           # REAL combined count — what cost-audit reads
  estimated_usd: 3.46               # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 82
  branch: feat/spec-031-resample
  pr: null
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "Oracle pin corrected by the architect to 39 files (tier 3 included) after a mid-build STOP; random-table C 61.67. Deviations: fuzz-long summary step sets FUZZ_TARGETS to all six targets; RESAMPLE_ONLY accepts commas or spaces. tokens_total re-summed by the orchestrator from the subagent transcript (both runs, before and after the STOP; dedupe by message id). The user must add the fuzz-derived job name to the main ruleset required checks."
  synced_at: 2026-12-20
---

# HANDOFF-090: `Lut3d::resample` (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-031` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `Lut3d::resample` (a few lines) and `tests/resample.rs` (six tests), tests first;
- the `resample` fuzz target and its own CI job, `fuzz-long.yml`'s five matrices;
- `oracle/resample.sh` with its self-test, `oracle.py cube-table` and `examples/oracle_resample.rs`;
- the DEC-006 bullet, api-contract, FINDINGS, fuzzing.md, CHANGELOG and the technical brief line.

Branch: `feat/spec-031-resample`, cut from `origin/main` and already checked out.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read (through `just agents-section`) and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-031-lut3d-resample.md`. Read "What
  the design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer" twice. The
  rule, the DEC-006 wording, the bound (128), the pinned error (index 13, channel 0) and
  `EXPECTED_FILES=38` are fixed there; do not change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-006-derived-tables.md`.
- **Code to copy the shape of:**
  - `src/model/lut3d.rs` (`identity`, `bake`), `src/error.rs`;
  - `fuzz/fuzz_targets/eval.rs` (the reader, the domain decoding, `fault()`), `fuzz/Cargo.toml`;
  - `oracle/per_sample.sh` (file selection, `case_run`, the self-test), `oracle/oracle.py`
    (`compare`, a subcommand's parser), `examples/oracle_samples.rs` (the fault variable);
  - `.github/workflows/ci.yml` (`fuzz` job), `oracle.yml`, `fuzz-long.yml`;
  - `tests/apply_f32.rs` (a digest test and its xorshift), `tests/support/golden.rs`.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. Homebrew rustc otherwise comes first and gives false
failures (`guidance/toolchain-brief.md`, last section). The oracle runs natively by default
(`oracle/run.sh`); `ociobakelut` comes from its venv.

### Decisions and constraints

- `DEC-006` (gains the Resample bullet), `DEC-009` (the OCIO bound 1e-6, oracles shown red),
  `DEC-010` (fuzz targets ship with their code; 10 minutes in CI), `DEC-014` (fuzz crate).
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables

- **Tests first:** `tests/resample.rs` with T1 to T6, failing to compile or failing before
  `resample` exists; record that in the first commit's message.
- **The function:** `Lut3d::resample`, rustdoc with the rule and one example.
- **Nearest wrong behaviours:** build each one the spec names (no copy branch; the other
  interpolation; `Domain::UNIT`; the other node grouping) in a scratch edit, show the test that
  catches it, restore. Record each in the handback.
- **Fuzz:** `fuzz/fuzz_targets/resample.rs`, its `[[bin]]`, the `fuzz-derived` job, the five
  `fuzz-long.yml` matrices, the target-list comments; a local run of 60 seconds
  (`FUZZ_TARGETS=resample FUZZ_SECONDS=60 sh ci/gates.sh fuzz`) clean.
- **Oracle:** `oracle/resample.sh`, `oracle.py cube-table`, `examples/oracle_resample.rs`, the two
  `oracle.yml` steps in each job; `./oracle/resample.sh` (last line) and `--selftest` (every case)
  run natively.
- **Docs:** as the spec's Outputs list; `just decisions-index --check`.
- **Checks:** `just gates`; `just validate`; `REQUIRE_ALL=1 just gates-selftest` once at the end,
  logged to a file; `cargo test --test resample` under wasm32 through `just gates` (`wasm-test`).

## Out of Scope

- Any change to `eval`, `bake`, existing DEC-006 rules, or the `eval` fuzz target (signal
  `tetra-eval-overflow-near-max` is for later).
- `compose` and `lut_from_hald`.
- Renaming the existing `fuzz` CI job (a required check).
- A trilinear OCIO check, or any bound for non-refining sizes.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push `feat/spec-031-resample`. Do not open the PR; the orchestrator opens it after reconciling.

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

- **Branch / PR:** `feat/spec-031-resample` (pushed; no PR opened)
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** yes, with the architect's correction of the oracle pin to 39 files. The 10-minute CI fuzz run and the CI platforms (x86_64, aarch64 runners) are not run locally; wasm32 ran in `just gates`.
- **Commits:** `e664468` tests first (red: `cargo test --test resample` did not compile, 8 `error[E0599]` no method `resample`); `99f73fb` the function, T6 digest pinned; `b586e5b` fuzz target, CI jobs, oracle script, `cube-table`, example (stopped at the file count); `f78a60c` architect's pin correction; then the docs and pin-39 commit.
- **T1 to T6:** all green. T6 digest `0x3967344A19E09AF2` (aarch64 macOS; also passes on wasm32 debug in `just gates`).
- **T3 worst C:** corpus 3.53 (`tier2/resolve_shaper_3d_17.cube`; other tier-2 1.76 to 2.00; tier 1 at most 2.00); random tables: size 2 2.09, 3 2.02/4.03, 5 3.34/6.67, 9 8.34/14.84, 17 14.17/26.67, 33 28.67/61.67 (domain 0 and 1 / domain 2 where they differ); overall 61.67. Bound 128.
- **Nearest wrong runs** (scratch edit, caught, restored): no copy branch fails T1 and T6; other interpolation fails T2, T3, T5 and T6; `Domain::UNIT` fails T2, T3 and T6; other node grouping (in `axis`) fails T2 only.
- **Oracle:** `RESAMPLE files=39 pass=39 worst=6.55651e-07 worst_file=tier3/green_to_white.cube worst_size=65`. `--selftest`: resample_control, resample_interp_control, resample_interp, resample_bump_over, resample_bump_under, resample_file_count_control, resample_file_count, resample_unknown_fault_control, resample_unknown_fault, resample_cube_table_control, resample_cube_table_bad_row, resample_cube_table_bad_count: all ok.
- **Fuzz (60 s local, `FUZZ_TARGETS=resample`):** clean, 234,978 runs in 61 s, 330 new units, peak RSS 556 MB, memory bound printed, `fuzz/Cargo.lock` unchanged.
- **Checks:** `just gates` rc 0 (12 gates; 2,728 tests passed, 0 failed, counting every gate's runs); `just validate` and `just decisions-index --check` pass; `REQUIRE_ALL=1 just gates-selftest`: 86 passed, 0 failed, 0 skipped.
- **User action:** add the new job's name, `gate fuzz (derived tables, 10 minutes each, then the memory bound)`, to the `main` ruleset's required checks.

### Cost self-report

- **Tokens (total):** null; the orchestrator re-sums it from the transcript (basis `transcript`)
- **Estimated USD:** null
- **Duration (minutes):** about 150, mostly the gate runs and the 86-case self-test
- **Source of the number:** none available to the agent

### Drift and new artifacts

- **New decisions emitted:** none (the DEC-006 bullet is an addition to an existing decision).
- **Deviations from spec:**
  - The oracle checks 39 files, not 38 (tier 3's `green_to_white` is included); corrected in the spec by the architect (`f78a60c`).
  - `fuzz-long.yml`'s `summary` step sets `FUZZ_TARGETS` to all six targets, so the 24-hour run judges `resample` (architect's decision); `ci/gates.sh`'s default list is unchanged.
  - `RESAMPLE_ONLY` accepts commas as well as spaces (the self-test uses commas for two files).
  - Extra self-test cases: `resample_unknown_fault` with its control and `resample_cube_table_bad_count`; the example's new path is also in `oracle.yml`'s `paths`.
  - The doc table of differences for 9, 18, 33 and 65 is measured on a 37-point grid, tetrahedral then trilinear, so its figures differ from the design probe's (which used another grid).
- **Follow-up work identified:** signal `tetra-eval-overflow-near-max` (out of scope here); T3 takes 40 to 75 s in debug, which the test jobs pay on every platform.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The oracle's file count (the design said 38; the corpus gives 39 once tier 3's `green_to_white` is counted), and how the fuzz target should pick sizes; both took a loop to settle. The rest was close to a transcription.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A note that the refinement bound had to be stated only for the range T3 tests. I copied the spec's wording (every `size - 1` multiple of `N - 1`) into DEC-006, the rustdoc and the CHANGELOG, and verify found it wider than the test.

3. **If you did this task again, what would you do differently?**
   — Write each public statement of a bound from the test's own parameters (k, largest size) instead of copying the design's sentence, and make the oracle count its comparisons, not only the files. Run T3 once in release mode first: it takes 40 to 75 s in debug.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — fidelity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
