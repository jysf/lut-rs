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
  id: HANDOFF-106
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-26
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-036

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

# HANDOFF-106: Strided `apply_*` (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-036` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `Rows`, `apply_f32_strided`, `apply_u16_strided` and `apply_u8_strided`, and the
  `ApplyError::Stride` and `ApplyError::RowsLength` variants;
- the row loop in its own `#[inline(never)]` functions (`Cube::apply_rows`, `fast_u8::run_rows`),
  reached through `fast_u8::drive`, with `one`, `run` and the general pixel loop unchanged, in its
  own commit, every bench path measured right after it;
- T1 to T4 in `tests/apply_strided.rs`, the fuzz target's strided mode and its
  `LUT_RS_FUZZ_FAULT=strided` hook;
- the nearest wrong behaviours M1 to M11, the bench runs and the 1080p timing;
- rustdoc, api-contract, `docs/video.md`, `raw_video`'s doc line, the README, benchmarks.md and
  the CHANGELOG.

Branch: `feat/spec-036-strided-apply`, to be cut from `origin/main` after the design PR merges.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-036-strided-apply.md`. Read "What
  the design probe found", "The API", "The code shape", "Outputs", "Failing Tests" and "Notes for
  the Implementer" twice. The names, the check order, the `needed` and `row` formulas, the
  strength indexing, T1's 3,600 cases, the mutant table and the code shape are fixed there; do not
  change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **The code you change:** `src/apply.rs` (`check`, `apply_samples`, `apply_pixel`),
  `src/fast_u8.rs` (`one`, `run`, `apply`, `d3`, `d1` and the comment above `one`),
  `src/fast_u16.rs` (`apply`, `with_tables`, `d3`, `d1`, `tables_pay`, `MIN_PIXELS`),
  `src/error.rs` (`ApplyError`), `src/lib.rs`.
- **Tests to copy from:** `tests/apply_int.rs` (`XorShift`, `nonsep_lut`, `wild_lut`, `d1_cube`,
  `shaped_cube`); `tests/apply_u8_exhaustive.rs` (`#[cfg_attr(debug_assertions, ignore)]`).
- **Fuzz:** `fuzz/fuzz_targets/apply.rs` (`check_cube`, `from_end`, `per_pixel_slice`,
  `check_type`, `check_tiled`, the `fault_name` hook).
- **Gates:** `ci/gates.sh` (`bench`, `fuzz`, `test`); `ci/gates-selftest.sh` `v_bench_slowdown`
  edits the `pixel(...)` line of `one`: keep that line's text.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool.

- **The bench gate:** `BENCH_BASE=<merge base> sh ci/gates.sh bench` on your branch (it builds the
  base in its own worktree; about 4 minutes). Run it twice after the refactor commit and twice on
  the final branch, and quote all seven lines of each run.
- **The 1080p timing:** a scratch example (not committed) that times, best of 15, `apply_u16`
  and `apply_u8` on a contiguous 1920 x 1080 `Rgb` buffer, the strided form on the same image with
  stride 5,824 (64 samples of padding), and a row-by-row loop of the contiguous form, for a `D1`
  of 1,024 entries (`[x * x, x.sqrt(), 1 - x]`) and `Lut3d::identity(33)`, tetrahedral, strength
  1, each buffer restored from a copy before each repetition. The design probe's figures are in
  the spec's finding 2; yours go in `docs/benchmarks.md`.
- **The fuzz gate:** `FUZZ_TARGETS=apply FUZZ_SECONDS=300 sh ci/gates.sh fuzz` for the normal run,
  and the 60-second runs with and without `LUT_RS_FUZZ_FAULT=strided`. Do not source
  `ci/gates-selftest.sh` (about an hour).

### Decisions that apply

- `DEC-006`: the numeric contract the strided forms do not change (no new sentence).
- `DEC-010`: the bench suite, its digests and the same-job slowdown gate.
- `DEC-014`: the fuzz toolchain and `-malloc_limit_mb=2` (the strided mode allocates no more
  than the decoded buffer and a per-row copy).

### Constraints that apply

- `test-before-implementation`: T1 to T4 are written first and fail to compile or fail before the
  strided forms exist; the mutants show they bite.
- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

### Prior related work

- SPEC-019 and SPEC-020 (the apply checks and the integer definition), SPEC-027 (`raw_video`,
  `docs/video.md`), SPEC-034 and SPEC-035 (the fast paths, `one`, `run`, the inlining hints and
  signal `shared-definition-inlining`).

## Expected Deliverables

- **Tests first:** T1 to T4 written against the public names; the first commit says they do not
  compile yet (or fail) without the strided forms.
- **The refactor** (`Rows` internal plumbing, `check_rows`, `for_rows`, `apply_rows`, `drive`,
  `run_rows`, the `rows: Option<Rows>` parameters) in its own commit with every existing test
  green and every digest unchanged; then the two bench gate runs. STOP if any path is below 0.97
  in both runs.
- **The public forms** and the error variants; T1 to T4 green; T2 runs in the `test` gate's
  release line.
- **Fuzz:** the strided mode and the `strided` hook; the three host runs.
- **Nearest wrong behaviours:** M1 to M8 and M11, each a scratch edit at the place the table names,
  run against T1 to T4, the failing tests and their failure lines recorded, restored. M9 with the
  1080p timing; M10 with one bench gate run (or the bench's `run` mode against the merge base).
- **Bench:** the two final host gate runs, and the 1080p timing on the branch.
- **Docs:** as the spec's Outputs list.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`; `cargo build
  --no-default-features --target thumbv7m-none-eabi` and the wasm gates pass inside `just gates`.
- Push the branch. Do not open the PR.

## Out of Scope

- Any change to an output bit, a DEC-006 rule, `one`'s or `run`'s body, the fast paths' tables,
  threshold or `tables_pay`; a bench path; `raw_video`'s frame loop; planar or YUV layouts; a
  stride in bytes or a negative stride; `unsafe`, SIMD, threads or a dependency in `src/`.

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
