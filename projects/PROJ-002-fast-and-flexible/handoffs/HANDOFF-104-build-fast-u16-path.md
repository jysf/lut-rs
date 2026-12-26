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
  id: HANDOFF-104
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-26
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-035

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

# HANDOFF-104: Fast `u16` path (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-035` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `one` and `run` in `src/fast_u8.rs` made generic over the sample type and shared, in their own
  commit, with every bench path measured right after it;
- the fast path in a new private `src/fast_u16.rs`, called by `apply_u16`: tables on the heap per
  call for buffers of at least 262,144 pixels, except a plain 3D table under trilinear, with the
  general path on an allocation failure;
- T1 (`tests/apply_u16_corpus.rs`, release only), T2 to T4 (unit tests), T5 (in
  `tests/apply_int.rs`), the `test` gate's release line, `just u16-corpus`, the gate self-test case
  `test-u16-corpus`, and the fuzz target's tiled mode;
- the ten nearest wrong behaviours, each built, caught and restored;
- rustdoc, api-contract, the DEC-006 sentence, benchmarks.md (host figures and the design probe's
  per-body table), the toolchain brief line, the fuzz comment and the CHANGELOG.

Branch: `feat/spec-035-fast-u16-path`, to be cut from `origin/main` after the design PR merges.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-035-fast-u16-path.md`. Read "What the
  design probe found", "The coverage argument", "Outputs", "Failing Tests" and "Notes for the
  Implementer" twice. The threshold (2^18 pixels), the routing rule, the table layout (`u8` cell
  indices, `f32` fractions, no `x` table), T1's 580 cases and last line, T3's counts, the mutant
  table and the DEC-006 sentence are fixed there; do not change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **The code you reuse:** `src/fast_u8.rs` whole (its tables, `look`, `one`, `run`, `d3`, `d1` and
  its tests, which T2 and T4 follow); `src/apply.rs` (`check`, `apply_samples`, `blend`,
  `clamp_strength`, `Sample`); `src/model/lut3d.rs` (`locate`, `locate_channel`, `interpolate`, the
  inlining comment above `place`); `src/model/lut1d.rs` (`eval_channel`); `src/eval.rs` (`cell`).
- **Tests to copy from:** `tests/apply_u8_exhaustive.rs` (the corpus walk, the MANIFEST check, the
  count pin, the threads, the last line); `tests/apply_int.rs` (`run_matrix`); `src/gpu.rs`
  (`extern crate std` in a unit test).
- **Gates:** `ci/gates.sh` (`test`'s release line; `fuzz`'s `-max_len` and malloc limit);
  `ci/gates-selftest.sh` (`v_u8_corpus_count` and its `run_case` line; `v_bench_slowdown`, whose
  awk edits the `pixel(...)` line of `one`; keep that line's text).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool. T1 and T3 run in release only (`just u16-corpus`; `cargo test --release --lib
fast_u16`). The bench crate runs with `cd bench && cargo run --release --locked -- run`; measure
the merge base (a clean `git worktree` of `origin/main`) and your branch on the same host, each
twice, and quote both runs. Run the bench again after the shared-loop commit. For the gate
self-test's `bench-slowdown` case, do not source `ci/gates-selftest.sh` (it runs every case,
about an hour): copy the repository to a scratch directory, `git init` it, commit it as A, apply
`v_bench_slowdown`'s edits, commit as B, and run `BENCH_BASE=<A> sh ci/gates.sh bench` there.

### Decisions that apply

- `DEC-006`: the integer-path rule the fast path implements; it gains one dated sentence.
- `DEC-010`: the bench suite, its pinned digests and the same-job slowdown gate.
- `DEC-014`: the fuzz toolchain and its `-malloc_limit_mb=2`, which is why the tiled mode is `Rgb`.

### Constraints that apply

- `test-before-implementation`: T1 to T5 are written before the fast path; they pass on the
  general path, and the mutants show they bite.
- `numeric-contract-operations`: only the existing functions, in the same order.
- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

### Prior related work

- SPEC-020 (the integer paths and their definition), SPEC-034 (the `u8` fast path and the shared
  per-channel steps), PATCH-004 (the tetrahedral overflow T4's `f32::MAX` table relies on).
- The ci fix 1e90af7 on SPEC-034's branch: the `bench-slowdown` self-test case failed in CI because
  it slowed only the general pixel loop. This spec moves `apply_u16`'s tetrahedral path onto the
  shared `one`, so check that case on the host before pushing.

## Expected Deliverables

- **Tests first:** T1 to T5 written and passing on the general path before the fast path (the
  table builders as stubs that return the general step); say so in the first commit's message.
- **The shared loop** (`one` and `run` generic) in its own commit; every bench path measured after
  it (two runs), every digest unchanged.
- **The fast path** and `apply_u16` calling it; T1 to T5 green; `ci/package-files.txt` gains
  `src/fast_u16.rs`; the `test` gate's release line gains `--test apply_u16_corpus`; `just
  u16-corpus` in `app.just`.
- **The gate self-test:** `test-u16-corpus` added and shown red on the host the same way (its test
  fails with exit 101 and the expected line); `bench-slowdown` run on the host, its six ratios and
  the gate's `bench: FAIL (6 paths)` line recorded.
- **Fuzz:** the tiled mode in `fuzz/fuzz_targets/apply.rs`; the `fuzz` gate's `apply` target run on
  the host for its normal time, with its summary line; and once with M1 in place for 120 seconds,
  saying whether it found it (this is a record, not a STOP).
- **Nearest wrong behaviours:** M1 to M10 from the spec's table, each a scratch edit, each test its
  row names shown failing with its failure line, restored.
- **Bench:** two host runs on the merge base and two on the branch, all seven lines with digests,
  recorded in `docs/benchmarks.md` ("After SPEC-035", host only; CI figures come at ship).
- **Docs:** as the spec's Outputs list.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`; T1's and T3's threaded
  host times and the release `test` gate's time before and after.
- Push the branch. Do not open the PR.

## Out of Scope

- `apply_u8` beyond the shared-loop refactor, `apply_f32`, strided apply (SPEC-036), the
  interpolation code itself, any output bit or DEC-006 rule, a prepared type or any new public
  item, new bench paths, and `unsafe`, SIMD, threads or a dependency in `src/`.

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
