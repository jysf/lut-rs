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
  id: HANDOFF-108
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-27
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-038

project:
  id: PROJ-002
  stage: STAGE-008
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model)
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # left for the orchestrator to re-sum from the transcript
  estimated_usd: null
  duration_minutes: null
  branch: feat/spec-038-compare
  pr: null
  completed_at: 2026-12-28
  notes: "No STOP rule fired; T1 to T7 passed first run with the spec's counts and digest, M1 to M13 each failed the tests their row names. The build prompt limits files to the spec's Outputs, the timeline and this handoff, so the spec's task.cycle is left for the orchestrator's advance-cycle."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-108: `compare` (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-038` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `compare`, `CompareOptions`, `Comparison` and `CompareError` in a new `src/compare.rs`, exactly as
  the spec's "The API" and "The rule" say;
- the corpus loader moved from `tests/canonical.rs` into `tests/support/corpus.rs`, shared;
- T1 to T7 in `tests/compare.rs`, written first;
- the nearest wrong behaviours M1 to M13;
- fuzz properties C1 to C5 in the `compose` target and the `LUT_RS_FUZZ_FAULT=compare` hook;
- `--test compare` on the `wasm-test` gate's release line, `src/compare.rs` in
  `ci/package-files.txt`;
- rustdoc with a doctest, api-contract, the README and the CHANGELOG.

Branch: `feat/spec-038-compare`, cut from `origin/main` after the design PR merges.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-038-compare.md`. Read "What the
  design probe found", "The API", "The rule", "The code shape", "Outputs", "Failing Tests" and
  "Notes for the Implementer" twice. The rule is normative. T1's and T2's printed counts, T7's
  digest and the mutant table are fixed there; if one comes out different, stop.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-008-compare-canonical-bytes-and-release.md`.
- **The code you read:** `src/compose.rs` (input domain by body, rustdoc shape), `src/model/mod.rs`
  (`axis`), `src/model/cube.rs` (`Cube::eval`), `src/model/domain.rs` (`Domain::new`),
  `src/error.rs` (`HaldError`, `DomainError`, their `Display` and `std` impls),
  `src/parse/options.rs` (the `ParseOptions` precedent), `src/lib.rs`.
- **Tests to copy from:** `tests/canonical.rs` (the embedded corpus to move, the FNV digest);
  `tests/eval_overflow.rs` (the overflow point); `tests/resample.rs` and `tests/write.rs`
  (`#[path = "support/golden.rs"]`, the sharing pattern).
- **Fuzz:** `fuzz/fuzz_targets/compose.rs` (the two decoded cubes, `fault`).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool.

- **wasm32 by hand:** `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime cargo test --release --target
  wasm32-wasip1 --test compare` (the gate sets the runner; a bare run exits 126).
- **The fuzz gate:** `FUZZ_TARGETS=compose FUZZ_SECONDS=60 LUT_RS_FUZZ_FAULT=compare sh
  ci/gates.sh fuzz` (must exit 1 with `compare property failed:`), the same without the hook
  (clean), and a 300-second run without it. Do not source `ci/gates-selftest.sh` (about an hour).
- No bench run is needed: `compare` is on no bench path and changes no existing code path.

### Decisions that apply

- `DEC-006`: evaluation and the bake-node formula `compare` reuses; it adds no rule.
- `DEC-003`: no `unsafe`, no panic path; the `Vec`s follow `compose` and `to_rgba_f32`.
- `DEC-004`: `Cube` and its fields; `compare` reads only the body.
- `DEC-012`: the wasm32 target the digest is pinned on.
- `DEC-014`: the fuzz toolchain and its limits (the spec shows 11,664 bytes of lists a call at
  most, under `-malloc_limit_mb=2`).

### Constraints that apply

- `test-before-implementation`: T1 to T7 are written first and fail to compile before `compare`
  exists; the mutants show they bite.
- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

### Prior related work

- SPEC-031 (`resample`) and SPEC-032 (`compose`): evaluation-based derived functions, the
  `Result` deviation from the brief; SPEC-037 (`canonical_bytes`): the embedded corpus and the
  digest on three targets.

## Expected Deliverables

- **Tests first:** the corpus move (with `tests/canonical.rs` still green and unchanged in its
  printed lines), then T1 to T7 written against the public names; the first test commit says they
  do not compile yet without `compare`.
- **The code:** `src/compare.rs` and the `lib.rs` lines; T1 to T7 green in debug and release; the
  printed lines `COMPARE oracle=400`, `COMPARE symmetric=316` and
  `COMPARE digest = 0x313D070725260EE3`, also on wasm32.
- **Nearest wrong behaviours:** M1 to M13, each a scratch edit of `src/compare.rs`, run with
  `cargo test --release --test compare`, the failing tests and one failure line each recorded,
  restored. Each must fail at least the tests its row names.
- **Fuzz:** C1 to C5 and the hook; the three host runs, their summary lines quoted.
- **Gate line and package list:** `--test compare` on the `wasm-test` release line (its time
  before and after) and `src/compare.rs` in `ci/package-files.txt`.
- **Docs:** as the spec's Outputs list.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`.
- Push the branch. Do not open the PR.

## Out of Scope

- Any change to `Cube::eval`, `axis`, `compose`, an existing output bit or an existing test's
  expectation; a combined figure other than the largest channel; colour-space differences; a new
  DEC; `unsafe`; a dependency.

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

- **Branch / PR:** `feat/spec-038-compare`, pushed; no PR opened (as instructed).
- **Completed at:** 2026-12-28
- **All acceptance criteria met?** yes. T1 to T7 green in debug, release and wasm32; M1 to M13 each fail what their row names; the fuzz hook is red and the two clean runs are clean; `just gates` exits 0 (all 12 gates), `just validate` and `just decisions-index --check` pass.
- **Commits** (oldest first, base `2f53bf2`):
  - `b65cfbc` test(SPEC-038): move the embedded corpus loader to tests/support/corpus.rs
  - `bec448d` test(SPEC-038): T1 to T7 for compare, written before the code
  - `88f02ad` feat(SPEC-038): compare, the maximum and p99 difference of two cubes
  - `02384a3` test(SPEC-038): fuzz properties C1 to C5 and the compare hook, compare in the wasm-test gate and the package list
  - `1dfd776` docs(SPEC-038): compare in the api contract, the README and the CHANGELOG
  - a last commit with this handback and the timeline.
- **Tests written before the code:** `bec448d` has `tests/compare.rs` and not `src/compare.rs`; `cargo test --test compare` at that commit gave `error[E0432]: unresolved imports lut_rs::CompareError, lut_rs::CompareOptions, lut_rs::Comparison, lut_rs::compare`. `88f02ad` is the first commit with the code.
- **Corpus move:** `tests/canonical.rs` printed the same lines before (at `2f53bf2`) and after (`b65cfbc`), release: `CANONICAL decoded=118`, `T5 digest = 0xD956A0C26BDDB988`, `CANONICAL roundtrip=109 skipped=9`; 6 passed.
- **`tests/compare.rs` printed lines** (debug, release and wasm32 all equal): `COMPARE oracle=400`, `COMPARE symmetric=316`, `COMPARE digest = 0x313D070725260EE3`. wasm32 (`wasm32-wasip1`, wasmtime, release): digest `0x313D070725260EE3`. Times: debug test run 3.13 s (4.0 s wall with the compile cached); release 0.10 s; wasm32 release 0.31 s.
- **Nearest wrong behaviours** (each a scratch edit of `src/compare.rs`, `cargo test --release --test compare`, restored with `git checkout`); failing tests, then the first failure line:
  - M1 (rank floor): T1, T4. `compare_rank` at tests/compare.rs:408 `left == right` (Trilinear).
  - M2 (p99 is the maximum): T1, T3, T4, plus T7. `compare_rank` :408.
  - M3 (no same-bits case): T6. `compare_non_finite` :495 (against itself not 0).
  - M4 (combined is the sum): T1, T5, T6, plus T7. `compare_non_finite` :499.
  - M5 (default domain is `a`'s): T1, T2, T5, plus T7. `compare_self_and_symmetry` :323 (`comment_mentions_lut_rs.cube` vs `domain_only.cube`).
  - M6 (grid of `samples + 1`, last dropped): T1, T3, T4, T5, T6, plus T7. `compare_non_finite` :498.
  - M7 (signed difference): T1, T2, T3, T4, T5, plus T7. `compare_rank` :406.
  - M8 (samples up to 255): T5. `compare_options_and_errors` :424.
  - M9 (`worst` on a tie): T1, T2, T5, T6, plus T7. `compare_non_finite` :495.
  - M10 (`a` always tetrahedral): T1, T2, T6, plus T7. `compare_non_finite` :501.
  - M11 (each p99 is the combined p99): T1, T3, plus T7. `compare_red_pairs` :350.
  - M12 (`Shaped` domain from its 3D table): T1, T2, plus T7. `compare_self_and_symmetry` :309 (`shaper_ranges.cube`).
  - M13 (overflowing union falls back to `a`'s domain): T5. `compare_options_and_errors` :464.
  Every mutant failed at least the tests its row names; T7 also fails where the row does not list it (the digest is a sixth view of the same figures).
- **Fuzz** (`FUZZ_TARGETS=compose`, host, `ci/gates.sh fuzz`):
  - 60 s with `LUT_RS_FUZZ_FAULT=compare`: exit 1, `compare property failed: C2 compare(a, b) and compare(b, a) differ in bits`, `stat::number_of_executed_units: 59`.
  - 60 s without: exit 0, `Done 82293 runs in 61 second(s)`, `stat::average_exec_per_sec: 1349`, `stat::peak_rss_mb: 446`; `memory_bound` ran and passed.
  - 300 s without: exit 0, `Done 420093 runs in 301 second(s)`, `stat::average_exec_per_sec: 1395`, `stat::peak_rss_mb: 472`; `memory_bound` ran and passed.
  - `fuzz/Cargo.lock` unchanged.
- **The `wasm-test` gate's release line:** 7 s (cold) then 5 s without `--test compare`; 5 s with it (the same 5 s warm, the compile cached). The whole `just gates` took 9 min 19 s.
- **Gate counts:** `just gates` exit 0 over fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs, agents; the `test result` lines of the run add up to 2,984 passed, 0 failed, 34 ignored across its cargo test runs (host debug and release, `--no-default-features`, `--features std`, msrv, wasm32). `just validate`: 42 artifacts valid. `just decisions-index --check`: up to date (16 decisions).

### Cost self-report

- **Tokens (total):** null; the orchestrator re-sums it from the transcript.
- **Estimated USD:** null
- **Duration (minutes):** not measured; about 70 minutes, most of it the fuzz runs (about 8) and `just gates` (9).
- **Source of the number:** none available to this session.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - None in the rule or the API. Two small choices the spec left open: `compare` takes its sample grid from `model::axis` (the bake-node formula, same bits as rule 2 and as the oracle's own written-out axis), and the p99 returns 0 instead of calling `select_nth_unstable_by` with an index past the end (it cannot happen for 8 or more samples; it keeps the function free of a panic path). The fuzz hook shares one `fault_name()` reader with the existing hooks.
  - The spec's `task.cycle` is not advanced here (the build prompt limits the files to touch); `just advance-cycle SPEC-038 verify` is the orchestrator's.
- **Follow-up work identified:** none.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing. T1 to T7 and M1 to M13 were precise enough to transcribe, and every count and the digest came out as stated on the first run.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Time the `wasm-test` line cold and warm separately from the start: the compile dominates it, so a before/after pair on a warm cache shows no difference.

4. **Which kind of context problem was the worst one above?**
   — none
