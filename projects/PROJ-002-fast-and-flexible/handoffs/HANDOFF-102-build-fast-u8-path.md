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
  id: HANDOFF-102
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-25
  status: rejected                 # pending | accepted | completed | rejected

task:
  spec_id: SPEC-034

project:
  id: PROJ-002
  stage: STAGE-007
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
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-034-fast-u8-path
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: "Stopped at step 4 (nearest wrong behaviours): M3 is not caught by T1; see Handback. Steps 1 to 3 done, steps 5 to 8 not started. tokens_total left for the orchestrator to re-sum."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-102: Fast `u8` path (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-034` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- one definition of each per-channel step: `Lut3d::locate_channel` and `Lut3d::interpolate`,
  `Lut1d::eval_channel`, called by the existing `eval`s, with no output bit moved;
- the fast path in a new private `src/fast_u8.rs`, called by `apply_u8` for every body and
  strength, its tables built per call on the stack;
- T1 (`tests/apply_u8_exhaustive.rs`, release only, every 2^24 input for the 58 corpus tables),
  T2 (in `tests/apply_int.rs`) and T3 (unit tests), the `test` gate's release line, `just
  u8-exhaustive`;
- the nine nearest wrong behaviours, each built, caught and restored;
- rustdoc, api-contract, the DEC-006 sentence, benchmarks.md (host figures), the toolchain brief
  line and the CHANGELOG.

Branch: `feat/spec-034-fast-u8-path`, cut from `origin/main` and already checked out.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-034-fast-u8-path.md`. Read "What the
  design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer" twice. The test
  list (58 tables: `D1` 5, `D3` 48, `Shaped` 5), the 348 cases, T1's last line, the mutant table
  and the DEC-006 sentence are fixed there; do not change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **The general path you must reproduce:** `src/apply.rs` (`check`, `apply_samples`,
  `apply_pixel`, `blend`, `clamp_strength`, `Sample`, `quantise`), `src/model/lut3d.rs` (`eval`,
  `locate`, `tetrahedral_at`, `corners`), `src/model/lut1d.rs` (`eval`), `src/model/cube.rs`
  (`Cube::eval`), `src/eval.rs` (`map`, `cell`, `trilinear`).
- **Tests to copy from:** `tests/apply_int.rs` (`cubes()`, `run_matrix`, `ref_quantise`),
  `tests/resample.rs` (`corpus_tables`), `src/gpu.rs:454` (release-only `ignore`),
  `tests/write.rs:476` (threads), `tests/corpus/tier1/MANIFEST.tsv` (the `lenient` column).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool. T1 runs in release only: `just u8-exhaustive`. The bench crate runs with `cd
bench && cargo run --release --locked -- run`; measure the merge base (a clean `git worktree` of
`origin/main`) and your branch on the same host, each twice, and quote both runs.

### Decisions that apply

- `DEC-006`: the integer-path rule the fast path implements; it gains one dated sentence.
- `DEC-010`: the bench suite, its pinned digests and the same-job slowdown gate.

### Constraints that apply

- `test-before-implementation`: T1 to T3 are written before the fast path; they pass on the
  general path, and the mutants show they bite.
- `numeric-contract-operations`: only the existing functions, in the same order.
- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

### Prior related work

- SPEC-020 (the integer paths and their definition), SPEC-024 (`tetrahedral_at`), PATCH-004
  (the tetrahedral overflow T3b's `f32::MAX` table relies on).

## Expected Deliverables

- **Tests first:** T1, T2 and T3 written and passing on the general path before the fast path;
  say so in the first commit's message.
- **The refactor** (`locate_channel`, `interpolate`, `eval_channel`) in its own commit, with
  `just gates` green and every digest unchanged.
- **The fast path** and `apply_u8` calling it; T1 to T3 green; `ci/package-files.txt` gains
  `src/fast_u8.rs`; the `test` gate's release line gains `--test apply_u8_exhaustive`; `just
  u8-exhaustive` in `app.just`.
- **Nearest wrong behaviours:** M1 to M9 from the spec's table, each a scratch edit, the test
  that catches it named with its failure line, restored. M8 is caught only by T3b.
- **Bench:** two host runs on `main` and two on the branch, both `u8` lines and their digests,
  recorded in `docs/benchmarks.md` ("After SPEC-034", host only; CI figures come at ship).
- **Docs:** as the spec's Outputs list.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`; T1's threaded host
  time and the release `test` gate's time before and after.
- Push the branch. Do not open the PR.

## Out of Scope

- `apply_u16` and `apply_f32` (SPEC-035), strided apply (SPEC-036), the interpolation code itself, any output bit
  or DEC-006 rule, the `apply` fuzz target's logic, and `unsafe`, SIMD, threads or a dependency in
  `src/`.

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

- **Branch / PR:** `feat/spec-034-fast-u8-path`, pushed, no PR.
- **STOPPED at step 4.** The spec's STOP rule: a nearest wrong behaviour is not caught by the test the spec names.
  M3 (green's fraction read from blue's table) passes T1 with `mismatches=0` in both readings
  (lookup `look(&cells.f[2], g)` in the pixel loop; table build `f[1] = locate_channel(2, ..)`):
  no D3 or Shaped corpus table has per-channel-different domains (only `D1`/`D3` rows with DOMAIN
  keywords are `domain_*`, `keyword_after_data` and `green_to_white`, all with the same bounds on every
  channel), so the green and blue tables hold the same values. T3a (build reading) and T3b and T2
  (both readings) do catch it, on non-unit per-channel domains. Architect decision needed: accept
  T3a/T3b/T2 as M3's catchers, or add a per-channel-domain table to T1.
- **Commits:** 431c72d test: T1, T2 and the gate wiring; 090642d refactor; 6501a76 test: fast_u8 tables and T3 (stub `apply`); 4b09972 feat: fast path.
- **T1/T2/T3 on the general path first:** 431c72d ran `U8_EXHAUSTIVE tables=58 cases=348 pixels=5838471168 mismatches=0` (T1 19.8 s total incl. build, test body 18.38 s threaded), T2 green, with `apply_u8` still the general path; 6501a76 ran T3a/T3b green with the module's `apply` a stub calling `apply_samples`.
- **After the fast path:** same T1 line, 16.60 s threaded (12 threads, host M4 Pro). Refactor commit: `just gates` green, 8:17 total, digests unchanged.
- **Mutants run so far (T1 = release `apply_u8_exhaustive`, lib = `fast_u8` unit tests, T2 = `apply_u8_sample_every_layout`):**
  M1: T1 mismatches (e.g. `invert_17 Tetrahedral PerPixel: first pixel 1588 gave [127,128,128], wanted [128,128,128]`), T3a `x[3]`, T2 `pixel 906 sample 2 gave 66 wanted 65`.
  M2: T1 (`gamma2_17 ... first pixel 0 gave [1,1,1], wanted [0,0,0]`), T3a `at[0][0]`, T2 `gave 24 wanted 0`.
  M3: NOT caught by T1; T3b `Rgb Trilinear Uniform(1.0)`, T2 `pixel 0 sample 0 gave 94 wanted 79`; table-build variant also T3a `f[1][1]`.
  M4 to M9: not run.
- **Not done:** M4 to M9, bench (merge base worktree at the scratchpad `base` is built and the pre-change gate line took 13.4 s), docs, DEC-006 sentence, gates after the fast path, validate, decisions-index.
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
