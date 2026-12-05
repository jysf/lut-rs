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
  id: HANDOFF-034
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 16697758           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 150
  branch: verify/spec-010
  pr: 52
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "Floor: measured from the verify subagent transcript before the final commit. No Opus 5.5 rates in docs/cost-tracking.md, so estimated_usd is null. Verdict at PR head f60edce."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-04
---

# HANDOFF-034: Verify SPEC-010 (error taxonomy, security fixtures, `parse` fuzz target), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-010` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-010-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md`. Your checklist is "Behaviour", "Nearest wrong behaviour", "Failing Tests" and "Verify plan".
- **DEC-014:** `./decisions/DEC-014-fuzz-crate-and-toolchain.md`, the fuzz crate's dependencies, toolchain and flags.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-033-build-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md`. Read its handback, the builder's mutant list and its deviations.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-001, DEC-003, DEC-005, DEC-009, DEC-010, DEC-011, DEC-012, DEC-014.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `no-new-top-level-deps-without-decision`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- **SPEC-007 to SPEC-009** (`specs/done/`): the reader the properties rest on.
- **PR https://github.com/jysf/lut-rs/pull/52:** the build under review. Its CI includes the first Linux run of the `fuzz` job (10 minutes per target).

### How to run this round

**1. Run every mutant family in this round.** Run each family in the spec's "Verify plan" as one family now:
- P1 to P6, in both directions: a checker too strict fails on the corpus, and a checker too loose misses a wrong position;
- the generator's reachability, and whether it reaches the deep paths;
- each gate step: flags, corpus order, lock check, tier-1 guard, `FUZZ_SECONDS`;
- the memory bound;
- the pinned texts and the api-contract table;
- the security fixtures.

Include every item in "Nearest wrong behaviour", and an order mutant for every "X before Y". Start from the builder's mutant list: re-run a sample of its kills and add what it missed.

**2. Inject at least two real parser faults** in a copy of `src/`. For example, an off-by-one column in a different error kind than the builder's `ValueCount` one, and strict accepting a `+5` token. Check that `tests/properties.rs`, or a short `FUZZ_SECONDS=60` fuzz run, finds each one. A real fault the property check cannot find is a finding.

**3. Apply the stop rule.** A surviving mutant goes on the punch list only if it changes what the gate, the tests or the docs would report for a real input or a real fault. Record equivalent or exotic survivors as accepted residue.

**4. Also check:**
- **The builder's three equivalents.** Agree or disagree with each: P3 removed, P5 table checks removed, and the table-bytes term of the memory bound.
- **The builder's deviations:**
  - no `cargo fuzz init`;
  - `nightly-2026-07-11` reports commit 375b1431b (2026-07-10), not the host `nightly`'s be8e82435. DEC-014 pins the date, and the date is what CI installs;
  - extra pure functions in `check.rs`;
  - the generator's "mood" choice;
  - the tier-1 guard and the two extra self-test cases;
  - the shaper worst case corrected to 340,161 rows (about 4.1 MB).
  Judge each one, and whether DEC-014 or the spec needs a note.
- **The fuzz dependency tree.** `cargo metadata` on `fuzz/` must give exactly DEC-014's table. `fuzz/Cargo.lock` must be committed. No dependency may appear in the main crate, and `deny.toml` must be untouched.
- **`unsafe`.** It must appear only in `fuzz/src/bin/memory_bound.rs` (use `git grep`), with a comment pointing at DEC-014.
- **Gates, run yourself:**
  - `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`;
  - `REQUIRE_ALL=1 ./ci/gates-selftest.sh`, which must show the fuzz cases red for the stated reasons;
  - `cargo test --locked` on the host and on MSRV 1.90, and the wasm strategy;
  - `just gates`, `just validate`, and `just decisions-audit --changed main`.
- **CI on PR #52.** Before you return APPROVED, check `gh pr checks 52`. The `fuzz` job and the gate self-test job must both pass on Linux. If they are still pending, say so in the verdict, and give the SHA they must pass at.
- **Cost.** The builder's figure (43.97M) is a floor; do not re-sum it.

## Expected Deliverables

Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code: report, do not fix.
- The 24-hour pre-release run.
- Fuzzing the writer and the evaluator.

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

- **Branch / PR:** https://github.com/jysf/lut-rs/pull/52 at head `f60edce`. The verify records are on local branch `verify/spec-010` and have not been pushed.
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** No. See the punch list below: item 1 is the fuzz gate's own limit, and item 2 is that the check harness is never shown red end to end.
- **For `verify`:** ⚠ PUNCH LIST

**Punch list**

1. **`-malloc_limit_mb=1` is lower than the documented memory bound allows inside `-max_len=65536`. The fuzz gate can therefore report a crash on a real input that the parser handles correctly.**
   - **Input:** `A\n` repeated 16,385 times (32,770 bytes). Lenient mode keeps each unknown keyword in `Cube::extra`, a `Vec<(String, String)>` with 48-byte elements.
   - **Result:** the `parse` fuzz binary run on this input gives `==ERROR: libFuzzer: out-of-memory (malloc(1572864))`. The same input with 16,384 lines runs clean.
   - **Why it is a false crash:** the parse stays within the api-contract bound (24.5 bytes per input byte). The 10-minute job or the 24-hour run can hit this whenever libFuzzer grows an input past about 32 KiB of unknown keywords.
   - **Fix needs a design note:** the limit, the alloc red case (the 2 MiB hook) and `-max_len` all come from the spec and DEC-014. Options include a single-malloc limit above `48 x 32768` bytes (at least 2 MiB) with the alloc hook raised above it, or a smaller `-max_len`. Either way, add a fixture for this input in `tests/security.rs` or a self-test case.
2. **The check harness is never shown red as a whole (`oracles-shown-red`).** The mutants of `fuzz/src/check.rs` below survive the whole suite (`--test properties --test security`). Each one stops the fuzz gate and the tests from seeing a class of real faults:
   - **`check` never panics** (the `check_all` result is ignored): every test stays green.
   - **P1 not applied to an `Err` result in `check_all`:** this is the error path; warnings are covered by `check_parsed`. A real error-position fault would pass, such as HANDOFF-033's `ValueCount` one or a `MissingSize` end position.
   - **P6 not called from `check_all`.**
   - **`same_cube_bits` with a body comparison dropped:** dropping any of the 3D table, the 3D domain, the shaper, or the shaped body's 3D table and domain survives. `cube_comparison_is_bitwise_and_covers_every_field` covers only `Body::D1`, so a lenient-only change to a 3D table (for example `-0` read as `+0`) would pass P2.

   To fix: inject a fault into each piece and show it red. For example, move the parse calls out of `check_all`, so that a pure `check_results(src, lenient, strict, lenient2, strict2)` can be given a synthetic `ParseError` at a bad position. Also add D3 and shaped cases to the bitwise comparison test.

**Mutant families (this round; scratch copies only, every mutation restored)**

| Family | Run | Killed | Survived | Accepted residue |
|---|---|---|---|---|
| P1 checker, too strict and too loose: LF-only split, BOM counted, no `n + 1`, `column <= len`, final line dropped, CRLF as two terminators, `n + 2`, `len + 2`, line 0, column 0, any column on `n + 1`, warnings unchecked | 12 | 12 | 0 | 0 |
| P1 for errors in `check_all` | 1 | 0 | 1 | punch 2 |
| P2: float `==`, lenient warnings, title, comments, extra, dialect, video range, domain bits, body kind, strict ok with lenient error, corollary | 11 | 11 | 0 | 0 |
| P2 for D3 and shaped bodies: 3D domain, 3D table, shaper, shaped 3D table | 4 | 0 | 4 | punch 2 |
| P3 reversed, P3 removed | 2 | 1 | 1 | P3 removed is equivalent (agreed) |
| P4; P5 shaped is Resolve; P5 Adobe has no video flags; P6 compare | 4 | 4 | 0 | 0 |
| P5 table length, entry finiteness, domain finiteness | 3 | 0 | 3 | equivalent (agreed: private fields, and the constructors enforce them) |
| P6 not called; `check` a no-op | 2 | 0 | 2 | punch 2 |
| Generator: declared rows 0, rows untied, `case:mixed`, mood always 0, mood never 0, `-2` delta, non-ASCII event, CRLF, final terminator, BOM, 8 header lines, cursor stuck | 12 | 12 | 0 | 0 |
| Generator: size cap removed; an edge token dropped from the menu; 200 seeds instead of 2,000 | 3 | 0 | 3 | residue. No test asserts the file size; with the cap removed the test ran for minutes and I stopped it by hand. Menu completeness is not a reachability property. Fewer seeds only lower coverage. |
| Gate: no `-malloc_limit_mb`, corpus order swapped, lock checksum after the run, tier-1 guard removed, no `-rss_limit_mb`, `memory_bound` step removed, `FUZZ_SECONDS` ignored | 7 | 7 | 0 | 0 |
| Gate: cargo-fuzz version check removed; `-print_final_stats` dropped | 2 | 0 | 2 | residue. CI installs the pinned version, and the stats are output only. |
| Memory bound: ratio fixed | 1 | 1 | 0 | 0 |
| Memory bound: final heap (read while the result is alive) instead of peak; table-bytes term removed | 2 | 0 | 2 | residue. No measured input peaks above 32 bytes per input byte, so peak and final heap give the same verdict. The table term is equivalent (agreed). |
| Fault hooks: alloc hook at 1 MiB; panic hook removed from `parse_structured` | 2 | 0 | 2 | residue. libFuzzer still reports `malloc(` at 1 MiB. The `parse` target fails first, so `parse_structured`'s hook is never exercised; no real-input effect. |
| Taxonomy: the builder's mutants (old `DialectMix` text, `Strict(_)` text, an api-contract row dropped) | read, not re-run | | | Covered by `display_text_is_pinned` and `api_contract_lists_every_kind`. Note: the api-contract test's error list is hand-written, so it would not catch a new `ParseErrorKind`. No real-input effect. |

I re-ran these builder kills, and each was killed as the builder reported:
- the P1 set: LF-only, BOM, `n + 1`, `column <= len`, final line, and the loose mutants;
- the P2 set, and P3 reversed;
- generator `case:mixed` and untied rows;
- gate: no `-malloc_limit_mb`, corpus order, lock order;
- memory bound: ratio fixed.

One disagreement: the builder lists "final heap instead of peak" as killed by `fuzz-memory`. My version of that mutant reads the current heap while the result is still alive, and it survives: at ratio 1 the comment-line case still breaches. I recorded it as residue (see the table).

**Real parser faults (scratch copy of `src/`, restored)**

| Fault | `tests/properties.rs` | Fuzz, 60 s | Other tests |
|---|---|---|---|
| F1: strict accepts `+5` | found by `lenient_error_implies_strict_error_not_conversely` | not run: P1 to P6 cannot see it, because both modes accept | manifest and unit tests |
| F2: `Crlf`/`LoneCr` column one past `len + 1` | found by `corpus_satisfies_properties` and `generated_files_satisfy_properties` | `parse` and `parse_structured` both crash at once (`property failed: ... position (1, 15) is outside the input`) | 12 more tests |
| F3: `NonAscii` column + 1 | not found: the column stays in bounds, and P1 is only a bounds check | not found in 60 s on either target | `tests/security.rs` `non_ascii_bytes`, plus manifest and unit tests |
| F4: lenient drops the first header comment | found by `corpus_satisfies_properties` and `generated_files_satisfy_properties` | `parse_structured` crashes at once (`strict and lenient differ: comments differ`) | 7 more tests |

F3 is not a finding. An off-by-one column in the middle of a line still lies inside the input, and the exact-position fixtures catch it.

**Builder's equivalents.** I agree with all three:
- P3 is the contrapositive of P2's first clause.
- P5's length and finiteness checks cannot fail for any `Lut`, because its fields are private and its constructors enforce both.
- The table-bytes term cannot change the exit status. The 65-size input peaks at 2.0 bytes per input byte, and at ratio 1 other cases breach anyway.

**Builder's deviations:**
- **No `cargo fuzz init`:** accepted. The layout and `[package.metadata] cargo-fuzz = true` match what `init` writes, and the gate builds.
- **`nightly-2026-07-11` reports `375b1431b 2026-07-10`:** accepted. A dated nightly is built from the previous day's commit, and DEC-014 pins the date that CI installs. The spec's design probe quotes the host `nightly` (`be8e82435`), a different build. That is worth a one-line note in the spec, not a punch item.
- **Extra pure functions in `check.rs`:** accepted. They are what kills the too-loose P2 to P6 mutants; punch item 2 asks for the same on the error path.
- **The generator's mood choice:** accepted. It is what makes `generator_reaches_the_deep_paths` pass, because it produces files strict mode accepts.
- **The tier-1 guard and the two extra self-test cases:** accepted. With the guard removed, only `fuzz-corpus-order` fails, so it is the case that kills that mutant.
- **Shaper worst case of 340,161 rows (about 4.1 MB):** accepted; the arithmetic is right (65,536 + 65³). The spec's "about 3.3 MB" is the 3D table alone and should be corrected.

**Other checks:**
- **Fuzz dependency tree** (`cargo metadata --locked` on `fuzz/`): exactly DEC-014's ten crates and versions. `fuzz/Cargo.lock` is committed, and `Cargo.toml`, `Cargo.lock` and `deny.toml` are unchanged.
- **`unsafe`:** appears only in `fuzz/src/bin/memory_bound.rs`, with a comment naming DEC-014. The only other match is `forbid(unsafe_code)` in `src/lib.rs`.
- **`FUZZ_SECONDS=60 ./ci/gates.sh fuzz`:** exit 0. `parse` ran 1,250,393 inputs and `parse_structured` 2,331,618. The `memory_bound` ratios were 12.0, 24.5, 0.0, 0.0, 2.0, 0.7 and 0.0.
- **`REQUIRE_ALL=1 ./ci/gates-selftest.sh`:** 27 passed, 0 failed, 0 skipped. Each fuzz red case failed for its stated reason.
- **Tests on each toolchain:** `cargo test --locked` passes on the host. `./ci/gates.sh msrv` (rustc 1.90.0) and `./ci/gates.sh wasm-test` pass; both new test files run under wasmtime.
- **Repo gates:** `just gates`, `just validate` and `just decisions-audit --changed main` (advisory) pass.
- **CI on PR #52 at `f60edce`:** every check passes.
  - `gates self-test`: 7m33s.
  - The first Linux `fuzz` job: 21m32s. In 601 s each, `parse` ran 3,442,463 inputs and `parse_structured` 7,309,917, and `memory_bound` passed.

### Cost self-report

- **Tokens (total):** 16,697,758 (a floor: measured before the final commit)
- **Estimated USD:** null: `docs/cost-tracking.md` has no Opus 5.5 rates.
- **Duration (minutes):** about 150
- **Source of the number:** the session transcript (`subagents/agent-a09aeb88d720cc04a.jsonl`), each `message.id` counted once with its largest output. `basis: transcript`.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier.
- **Follow-up work identified:**
  - Punch item 1 needs a note in DEC-014 and the spec: the libFuzzer limits against the memory bound.
  - Spec text: the design probe's nightly commit, and the "about 3.3 MB" shaper worst case.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the wording. The gate mutants are slow: each needs the fuzz self-test (about 6 minutes), and the `FUZZ_SECONDS`-ignored mutant needs 20.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `oracles-shown-red` was listed, and punch item 2 rests on it.

3. **If you did this task again, what would you do differently?**
   — Check the fuzz flags against the documented bound first. Punch item 1 is arithmetic (48 bytes times the next power of two above 16,384) and needed no fuzzing.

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
