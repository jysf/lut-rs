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
  id: HANDOFF-033
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-010

project:
  id: PROJ-001
  stage: STAGE-002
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 43969194               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 200
  branch: feat/spec-010-fuzz-and-taxonomy
  pr: 52
  completed_at: 2026-12-04               # YYYY-MM-DD
  notes: "Floor: measured from the build session transcript before the final commit, push, PR and CI wait, so it is low by those steps. No Sonnet 5.5 list rates are in docs/cost-tracking.md, so estimated_usd is null."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-033: Error taxonomy, security fixtures and the `parse` fuzz target

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-010` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-010-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md`. Read "Behaviour", "Nearest wrong behaviour" and "Failing Tests" twice. The design-time probe numbers in it are measured facts; do not re-derive them.
- **DEC-014:** `./decisions/DEC-014-fuzz-crate-and-toolchain.md` (proposed with this design). It fixes the fuzz crate's dependencies, the toolchain pin and the flags.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-010-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-010`: fuzz targets in a separate crate, 10 minutes each in CI, seeded from the corpus.
- `DEC-014`: `libfuzzer-sys = "=0.4.13"` only, `nightly-2026-07-11`, `cargo-fuzz` 0.13.2, the flags, and the licence review including NCSA.
- `DEC-012`: every gate is one case of `ci/gates.sh`, shown red by `ci/gates-selftest.sh`.
- `DEC-001`: licence policy.
- `DEC-003`: no `unsafe` in the library.
- `DEC-005`, `DEC-009`, `DEC-011`.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `no-new-top-level-deps-without-decision` (DEC-014 covers `fuzz/Cargo.toml`), `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- SPEC-007 to SPEC-009 (`specs/done/`) hold the error positions and the rule table that P1 to P3 rest on.
- The host has `nightly-2026-07-11` (as `nightly`) and `cargo-fuzz` 0.13.2. If `nightly-2026-07-11` is not installed under that name, install it with `rustup toolchain install nightly-2026-07-11 --profile minimal`.

## Expected Deliverables

- Code changes implementing SPEC-010's Acceptance Criteria.
- All of SPEC-010's Failing Tests passing.
- The fuzz gate run locally with `FUZZ_SECONDS=60`, and the gate self-test's four fuzz cases run.
- The "Nearest wrong behaviour" mutants, each listed in the handback with its killing test, or a reason it is equivalent.
- A PR against `main` from branch `feat/spec-010-fuzz-and-taxonomy`, with the description from `just pr-body SPEC-010 build`.

## Out of Scope

- Fuzzing the parse, write, parse round trip (SPEC-011), or `eval` and `apply_*` (STAGE-003).
- New reader rules or `ParseOptions` fields; renaming error kinds.
- Any dependency in the main crate, or any change to `deny.toml`.
- Editing DEC-010 or DEC-014. A contradiction goes to `guidance/questions.yaml` and the handback.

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

- **Branch / PR:** `feat/spec-010-fuzz-and-taxonomy`; the PR number is in the front-matter `pr` field.
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes, except that the 10-minute CI run of each target is for the `fuzz` CI job to show. Locally: `FUZZ_SECONDS=60 ./ci/gates.sh fuzz` exit 0 (`parse`: 1,574,703 runs, cov 1605, 25.8k exec/s; `parse_structured`: 2,356,695 runs, cov 1855, 38.6k exec/s; peak RSS about 600 MB) and `memory_bound` passed with the design-time ratios (12.0, 24.5, 0.0, 0.0, 2.0, 0.7, 0.0).
- **Tests and gates:** `cargo test --locked` on the host, MSRV 1.90 and wasmtime; `just gates`, `just validate`, `just cost-audit`, `just decisions-index --check`; `REQUIRE_ALL=1 ./ci/gates-selftest.sh` 27 passed, 0 failed, 0 skipped (fuzz-control, fuzz-panic, fuzz-alloc, fuzz-memory, fuzz-lock, fuzz-corpus-order).
- **Fuzz dependency tree:** exactly DEC-014's table (libfuzzer-sys 0.4.13, arbitrary 1.5.0, cc 1.13.0, jobserver 0.1.35, libc 0.2.191, shlex 2.0.1, find-msvc-tools 0.1.17, cfg-if 1.0.5, getrandom 0.4.3, r-efi 6.0.0), read with `cargo metadata`.
- **Mutants (each run, tests restored):**
  - P1 checker too strict: LF-only split, BOM counted, `n + 1` not allowed, `column <= len`, final unterminated line dropped. Killed by `position_check_counts_lines_as_the_scanner_does`, `position_check_rejects_wrong_positions`, `generated_files_satisfy_properties`, `truncated_files`, `corpus_satisfies_properties` (varies by mutant).
  - P1 checker too loose: `line <= n + 2`, `column <= len + 2`, line 0 allowed, column 0 allowed, any column on line `n + 1`. Killed by `position_check_rejects_wrong_positions`.
  - P2: float `==` on table entries, lenient warnings not required empty, title, comments, extra, dialect, video range or domain not compared, strict-warning corollary dropped. Killed by `cube_comparison_is_bitwise_and_covers_every_field` and `the_check_refuses_results_the_parser_never_gives`.
  - P3: direction reversed. Killed by `lenient_error_implies_strict_error_not_conversely` and the corpus.
  - P4, P5 (shaped-is-Resolve, Adobe-has-no-video-flags), P6 dropped. Killed by `the_check_refuses_results_the_parser_never_gives`.
  - Generator: `case:mixed` made unreachable and an event made unreachable (`generator_reaches_every_choice`); row count not tied to the declared size (`generator_reaches_the_deep_paths`).
  - Taxonomy: trailing newline in a `Display`, `Strict(_)` not naming the warning, old `DialectMix` text (`display_is_one_line`, `display_text_is_pinned`); a row dropped from the api-contract table (`api_contract_lists_every_kind`).
  - Gate: no `-malloc_limit_mb` (the alloc case then fails with `out-of-memory (used: ...)`, so `fuzz-alloc`'s pattern fails); corpus directories swapped (`fuzz-corpus-order`); lock checksum taken after the run (`fuzz-lock`); `FUZZ_SECONDS` ignored and `-max_len` dropped (the control's log pattern in `fuzz-control`).
  - Memory bound: final heap instead of peak, and ratio fixed instead of read from the environment (both make the gate pass under `LUT_RS_MEMORY_RATIO=1`, so `fuzz-memory` fails).
  - Real parser fault in a copy of `src/`: `ValueCount` "too few" column one past the end. Found by `generated_files_satisfy_properties` (position (10, 11) on a 9-byte line); the corpus alone did not find it.
  - Equivalent, recorded: P3 removed (P2's first clause is its contrapositive: strict ok implies lenient ok), P5 table length and finiteness removed (the `Lut` constructors enforce both and their fields are private, so no parser output reaches them), and the table-bytes term of the memory bound (the 65-size input peaks at 2.0 per byte, far under 32, and under any ratio at which the gate passes).
- **Order mutants:** lock checksum taken after the run, corpus directories swapped: both killed by self-test cases (above).

### Cost self-report

- **Tokens (total):** 43,969,194 (input + cache creation + cache read + output, each message counted once, largest output).
- **Estimated USD:** null: no Sonnet 5.5 rates in `docs/cost-tracking.md`.
- **Duration (minutes):** about 200.
- **Source of the number:** the session transcript, `basis: transcript`. It is a floor: taken before the final commit, push and PR, and no CI wait.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `cargo fuzz init` was not run: the `init` command was refused by the sandbox in this session, so `fuzz/Cargo.toml` and the targets were written by hand to the same shape.
  - `check.rs` exposes `check_parsed`, `check_modes` and `check_same` (the pure parts of P1 and P4 to P6, P2 and P3, P6) besides `check` and `check_position`, so tests can feed a checker a result the parser never gives; the spec only named `check` and the position function.
  - The generator has a "mood" choice (first byte): mood 0 makes a file strict mode accepts silently, so deep paths are reached in both modes. All other choices are as in the spec.
  - The gate also fails if `tests/corpus/tier1` changes (a guard for the corpus directory order), and the self-test has two more red cases for it and the lock check (`fuzz-lock`, `fuzz-corpus-order`), and the control checks the flags in the log.
  - The shaper worst case in `docs/api-contract.md` is 4.1 MB (340,161 rows at 12 bytes); the spec's "about 3.3 MB" is the 3D table alone.
  - `nightly-2026-07-11` was not installed; I installed it. It reports `rustc 1.99.0-nightly (375b1431b 2026-07-10)`, not the `nightly` toolchain's `be8e82435`.
- **Follow-up work identified:**
  - None needed. The 10-minute CI run is the `fuzz` job's.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The design said "four cases" for the self-test but the harness runs a control per case; and the table-bytes term of the memory bound cannot change the gate's exit status at any useful ratio.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `no-unsafe-no-panics` for the shared check files (they compile as test targets under the deny-level lints) needed `#[allow]` on the `#[path]` modules.

3. **If you did this task again, what would you do differently?**
   — Split the checker into pure functions from the start, so the "too loose" mutants die without a parser fault.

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

## Rework 1 (verify round 1, punch list of two)

### What changed

- **Item 1, the malloc limit.** `-malloc_limit_mb=2` in `ci/gates.sh` (the `fuzz` CI job and `just fuzz` run that script), the self-test's control pattern, `guidance/toolchain-brief.md`, DEC-014 and the spec. The repro (`A\n` x 16385) now runs clean with the 2 MB limit and still reports `out-of-memory (malloc(1572864))` with the old 1 MB limit. The `alloc` fault is 4 MiB (`malloc(4194304)`), and the self-test pattern matches that text.
- **`memory_bound`** tracks the largest single allocation and asserts it is under 2 MiB on four 65,536-byte worst cases, each in both modes. The self-test has a new red case, `fuzz-single-alloc` (`LUT_RS_SINGLE_ALLOC_LIMIT=1000000`), about 25 seconds.
- **DEC-014** (user-approved edit): the flag, the 1.5 MiB sentence in the Decision paragraph, the single-allocation check in Validation; the Context bullets are untouched. **Spec**: the flag, the 4 MiB fault, the shaper worst case (340,161 rows, about 4.1 MB) and the nightly quote (`rustc 1.99.0-nightly (375b1431b 2026-07-10)`, as `rustc +nightly-2026-07-11 -vV` prints it). `docs/api-contract.md` states the single-allocation bound.
- **Item 2, the harness.** `check.rs` is split: `check_results` (the pure decision over the lenient, strict and two repeat results), `check_all` (parse four times, call it) and `check` (call `check_all`, panic on `Err`). Test builds (`cfg(test)`, so never in the fuzz crate) can install a stand-in for `parse` with `set_test_parse`, so `check` itself is tested with `#[should_panic]` on a violating and a nondeterministic parse. New tests: `check_results_*` (valid pair, P1 on an error in each mode, P1/P4/P5 on an accepted result, P6 per mode, P2/P3), `check_panics_on_a_p1_violation`, `check_panics_on_a_p6_violation`, `check_does_not_panic_without_a_violation`, and `bitwise_comparison_covers_3d_and_shaped_bodies` (3D table bit, domain bit, value, size; shaper table bit, domain, size; shaped lut table bit, domain, size; body kinds).

### Measured largest single allocation (65,536-byte inputs, `memory_bound`)

| Input | Lenient | Strict |
|---|---|---|
| 32,768 `A\n` (unknown keywords, no header; the largest case, the `extra` list) | 1,572,864 | 0 (strict stops at the first one) |
| 32,768 `#\n` (comments) | 786,432 | 786,432 |
| `LUT_3D_SIZE 65` and rows (65,535 bytes) | 131,052 | 131,052 |
| `LUT_1D_SIZE 65536` and rows (65,532 bytes) | 131,040 | 131,040 |

Ceiling 2,097,152. Unknown keywords with no header are the larger case: a header in front only takes a few entries from the list.

### Mutants of `check.rs` (all run against the new tests, then restored)

- Killed: `check` never panics, and `check` never calls `check_all` (`check_panics_on_a_p1_violation`, `check_panics_on_a_p6_violation`); P1 not applied on the Err path (`check_results_applies_p1_to_an_error_in_either_mode`, `check_panics_on_a_p1_violation`); P6 not called for lenient, and for strict (`check_results_applies_p6_to_each_mode`); P2/P3 not called (`check_results_applies_p2_and_p3`); P1 not applied on the Ok path, warning position skipped, model not checked (`check_results_applies_p1_p4_and_p5_to_an_accepted_result`); `same_cube_bits` dropping the 3D table, the 3D domain, the shaper, the shaped lut table, the shaped lut domain, the 1D domain, the 1D table, and "different body kinds are fine" (`bitwise_comparison_covers_3d_and_shaped_bodies`, `cube_comparison_is_bitwise_and_covers_every_field`).
- Survivors of single mutants: the size comparison dropped (3D, shaped lut, 1D) and the table length comparison dropped, each alone. They guard each other (tables of different sizes have different lengths), and dropping a size check together with the length check also survived until I added `bitwise_comparison_tells_a_prefix_table_from_the_longer_one` (an all-zero table of size 2 against size 3); with it, the three size-plus-length pairs are killed.
- Round 1's mutants were run again against the new code: the same three equivalents remain (P3 removed, P5 length, P5 finiteness); the rest are killed.
