Cycle: ship. PR https://github.com/jysf/lut-rs/pull/52 for SPEC-010 (error taxonomy, security fixtures, `parse` fuzz target) was APPROVED by verify round 2 (HANDOFF-035) at head 4e26f2e. Merge PR 52 at that commit.

**Round 1 (HANDOFF-034, at `f60edce`)** gave a punch list of two:
- `-malloc_limit_mb=1` was below the parser's legitimate 1.5 MiB allocation within `-max_len=65536`;
- the check harness was never shown red end to end.

**Rework 1 (`4e26f2e`)** fixed both. It did not touch library code; the diff under `src/` is empty.
- The flag is now `-malloc_limit_mb=2`, and the `alloc` fault is 4 MiB.
- `memory_bound` checks the largest single allocation on four 65,536-byte worst cases, with a new red case, `fuzz-single-alloc`.
- `check.rs` is split into `check_results`, `check_all` and `check`. A `cfg(test)` parse stand-in drives `check` through `#[should_panic]` tests, and new bitwise tests cover the 3D and shaped bodies.

**What the round 2 verifier found:**
- It reproduced item 1:
  - `A\n` x 16,385 and x 32,768 run clean under the new flags, and both still give `out-of-memory (malloc(1572864))` at 1 MB;
  - the measured largest allocations match the arithmetic (1,572,864; 786,432; 131,052; 131,040).
- It rebuilt its own versions of round 1's seven check-harness survivors, and a new test kills each one.
- It ran 8 more mutants in the reworked check code, and all were killed.
- It ran 8 mutants of the single-allocation check:
  - Killed: dropping the unknown-keyword case, dropping lenient mode, not tracking `realloc`, and tracking the total instead of the largest.
  - Accepted as residue, with no effect on any real input: the ceiling raised, a dominated case dropped, peak heap instead of the largest allocation (an over-approximation), and `>` instead of `>=`.
- It agrees with the builder's equivalents: the size check or the length check dropped alone. With both dropped, `bitwise_comparison_tells_a_prefix_table_from_the_longer_one` kills the mutant.
- Local checks passed: host and MSRV 1.90 tests, `just gates`, the full `REQUIRE_ALL=1 ./ci/gates-selftest.sh` (28 passed, 0 skipped), `just validate`, and `just decisions-audit --changed main` (advisory only).
- PR 52's CI at 4e26f2e is fully green, including `gate fuzz` (21m33s) and `gates self-test` (7m4s).

Before shipping, settle the cost entries. Do not re-sum any of these:
- **Build:** HANDOFF-033's front matter records 43,969,194 tokens (transcript basis, a floor). The rework adds 17.08M, also a floor.
- **Verify round 1:** HANDOFF-034's `handback.tokens_total` is 16,697,758 (a floor).
- **Verify round 2:** HANDOFF-035's `handback.tokens_total` is 6,845,637 (a floor).

Ship steps for this cycle (coordinator, main loop):
- Merge PR 52 at 4e26f2e.
- Flip DEC-014 (`decisions/DEC-014-fuzz-crate-and-toolchain.md`) from `proposed` to `accepted`, with the user as the decider. The user approved the rework-1 edits to its flag line and Validation.
- Append the "## Reflection" block to the spec. Draft it from the build handback (HANDOFF-033, including "Rework 1") and both verify rounds (HANDOFF-034 and HANDOFF-035).
- Record the sessions with `just handback-sync SPEC-010`. Then add a `cycle: ship` cost session (numerics null, main-loop, not separately metered) and set `cost.totals` to the sum of the metered sessions. Stamp `task.complexity_actual`.
- `just cost-audit` must pass. Then run `just advance-cycle SPEC-010 ship --verdict approved` and `just archive-spec SPEC-010`.
- Record template and process lessons in `guidance/signals.yaml`. Candidates:
  - Check fuzzer resource flags against the documented memory bound by arithmetic at design time. Round 1's punch item 1 needed no fuzzing to find.
  - An oracle harness needs its own end-to-end red, not just red tests of its parts. Making the decision a pure function over the parse results, plus a test-only stand-in for the parser, made that cheap.
- Update STAGE-002's backlog to mark SPEC-010 shipped.
- Non-blocking follow-ups (all optional):
  - Wording: change "red three ways" to "four ways" (adding `fuzz-single-alloc`) in DEC-014's Validation, `guidance/toolchain-brief.md`, the comment at `ci/gates-selftest.sh` line 300 and the spec. None of them misstates what is checked today.
  - Tie `SINGLE_ALLOC_CEILING` in `fuzz/src/bin/memory_bound.rs` to the `-malloc_limit_mb` in `ci/gates.sh`, so that changing one without the other fails.
  - The api-contract test's hand-written error list would not catch a new `ParseErrorKind` (round 1 note).
