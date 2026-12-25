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
  id: HANDOFF-100
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-4-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-24
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-004

project:
  id: PROJ-002
  # No stage: a patch attaches to the project.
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
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 24830348           # REAL combined count — what cost-audit reads
  estimated_usd: 4.13              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 37            
  branch: patch/patch-004
  pr: null
  completed_at: 2026-12-24         # YYYY-MM-DD
  notes: "tokens_total re-summed by the orchestrator from the subagent transcript (113 message ids, largest output_tokens each: input 226, cache creation 289,955 (all 5m), cache read 24,444,008, output 96,159) at claude-sonnet-5-5 list rates; duration from the harness (2,228,089 ms). Handed back blocked on the fuzz half of item 4 (question fuzz-compose-256-malloc-limit); the user dropped that half on 2026-12-24, so the handoff is completed. Pushed at 31eccb2."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-100: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-004` to `claude-sonnet-5-5` (acting as
implementer) for the **patch pass**: design and build fused, test first. Verify is a
separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/build.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec for this pass):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-004-oracle-lists-pinned-by-content-tetrahedral-overflow-document.md`. Problem, Decision, Fix, Failing Tests and Out of Scope are all there; follow it.
- **Code:**
  - `oracle/resample.sh`, `oracle/compose.sh`, `oracle/hald.sh`: the drivers' count checks and `run_selftest` with its `case_run` helper; `oracle/run.sh` (`run_local`); `oracle/native.sh` (`sha256_of`), read only; `oracle/FINDINGS.md`;
  - `src/hald.rs` (`lut_from_hald`), `src/error.rs` (`TableError`), read only;
  - `tests/compose.rs` (T2), `fuzz/fuzz_targets/compose.rs`, `fuzz/fuzz_targets/eval.rs`;
  - the `eval` implementations under `src/` and their rustdoc; `docs/api-contract.md`;
  - `.github/workflows/ci.yml`; `.github/workflows/oracle.yml` (the uninstall step to copy), read only.
- **Background, read only:** SPEC-031, SPEC-032 and SPEC-033 in `projects/PROJ-002-fast-and-flexible/specs/done/`; the five signals the patch names, in `guidance/signals.yaml`.

### Toolchain

Run **every** cargo, `just` and `sh oracle/...` command with `export PATH=$HOME/.cargo/bin:$PATH`. Oracle runs on this Mac are native mode (`ORACLE_MODE` unset); the first run may provision tools into a cache, so run long commands in the background and log them to the scratch directory. Do not pipe a command you need the exit code of into `tail`.

### Decisions and constraints

- `DEC-006` (output bits and evaluation rules: nothing here may change them), `DEC-009` (the oracle).
- `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

1. **Tests first.** Write the seven oracle self-test cases, the two eval tests and the compose-256 test. Record each one's result before the fix as the patch's Failing Tests section says. Do mutants in scratch copies under `/private/tmp/claude-501/s/948065006017/scratchpad/patch004/`, never in the working tree. Then run every margin mutant in the patch's table and record which case catches each.
2. **The fix,** items 1 to 6 of the patch's Fix section, in any order. Compute the `oracle/LIST_PINS` hashes from the current lists.
3. **Checks:**
   - `just gates`;
   - `cargo test --all-features`;
   - each oracle's `--selftest`, natively, with its pass count, logged;
   - the three full native oracle runs, logged, with the summary lines unchanged;
   - `actionlint`;
   - `just validate`.
4. **Wrap up:**
   - Fill PATCH-004's `## Patch Completion`.
   - Run `just advance-cycle PATCH-004 verify`.
   - Fill this handoff's handback, listing every existing test or self-test case you edited and why (signal `disclose-test-edits`), and every finiteness claim you narrowed (from a grep).
   - Commit on branch `patch/patch-004`, which already exists and is checked out; do not create another. Push it. Do **not** open the PR.

## Out of Scope

- Everything in the patch's Out of Scope section, in particular the new OCIO pairs and any evaluation change.
- New gates, recipes, flags or environment variables. If a fix seems to need one, stop: add a question to `guidance/questions.yaml` and hand back `blocked`.
- `AGENTS.md`, the CHANGELOG, signal updates and `just archive-patch`: those are ship.
- Repository settings, including required checks.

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

- **Branch / PR:** `patch/patch-004`, pushed; no PR (the patch pass does not open one).
- **Completed at:** 2026-12-24
- **All acceptance criteria met?** No. The fuzz half of item 4 (size 256 in the compose fuzz target) cannot be
  done without a gate change: a size-256 table is one 201,326,592-byte allocation and the gate runs every
  target with `-malloc_limit_mb=2`. A scratch target that picked 256 and the input of two all-zero 1D cubes
  followed by the two selecting bytes stopped with `libFuzzer: out-of-memory`, exit 71, under the gate's own
  flags (`fz_big256_gate.log`). Question `fuzz-compose-256-malloc-limit` is in `guidance/questions.yaml`; the
  compose fuzz target is unchanged; `task.blocked` is true in PATCH-004; `just advance-cycle` was not run.
  Everything else is done.
- **For `verify`:** not applicable.

**Failing tests, before and after** (before: the HEAD drivers with the seven new cases added, run natively in a
scratch copy; each case exits 0 where it must exit 1):

| Case | Before | After |
|---|---|---|
| `resample_size_repeat` | exit 0, no `size_set` | exit 1, `reason=size_set got "2 9 33" wanted "2 9 33 65"` |
| `resample_size_other` | exit 0 | exit 1, `size_set got "2 9 33 64"` |
| `resample_file_swap` | exit 0 | exit 1, `reason=list_pin` (count still 39). The swap: `identity_2` marked not accepted by OpenColorIO and `comment_trailing` (lut-rs accepts, OpenColorIO rejects) marked accepted |
| `compose_pair_substitute` | exit 0 | exit 1, `reason=list_pin` |
| `compose_size_other` | exit 0 | exit 1, `size_set got "2 9 33 64"` |
| `hald_look_substitute` | exit 0 | exit 1, `reason=list_pin` |
| `hald_level_other` | exit 0 | exit 1, `level_set got "2 3 4 6 8 15"` |

- `hald_ffmpeg_interp`, natively, in a scratch copy where the hook's read moves from `hald.sh` into `oracle.py`'s
  `hald-apply`: with HEAD's `run.sh`, `HALD_ONLY=7 HALD_FFMPEG_FAULT=trilinear` exits 1 with 6 `max_codes`
  reasons (the case passes, the gap); with the new `run.sh` it exits 0 with none (the case fails).
- `eval_finite_at_reader_limit`: passes today; red against a scratch `tetrahedral_at` with `+ (w3 * f32::MAX)`
  added.
- `eval_tetrahedral_overflow_documented`: passes today; red against a scratch `eval` that clamps `inf` to
  `f32::MAX`.
- `compose_size_256_is_accepted`: passes today; red against a scratch `Lut3d::MAX_SIZE = 255` (that mutant also
  fails `compose_size_out_of_range`, which pins `max: 256`).
- `src/hald.rs`: a scratch extra `TableError` variant gives E0004 at `src/hald.rs:87` with the named arms; with
  HEAD's wildcard no error is reported at `src/hald.rs` (the only error left is the exhaustive match in
  `src/parse/reader.rs`).

**Margin mutants** (scratch copies; each selftest run stops at the first failing case):

| Mutant | Caught by |
|---|---|
| resample size check on the count of distinct sizes only | `resample_size_other` (`resample_size_repeat` still passes on the mutant, its count of 3 differs from 4; `resample_size_other` is the first case to exit 0) |
| compose size check on the count only | `compose_size_other` |
| hald level check on the count only | `hald_level_other` |
| hald list pin over the first nine rows (pin recomputed for nine rows so the control passes) | `hald_look_substitute` |
| list pin hashed after `*_ONLY` narrows the list (resample, compose, hald) | the **controls**: `resample_control`, `compose_control` and `hald_control` fail with `reason=list_pin` at once. Not the `*_substitute` cases: the narrowed hash never equals the pin, so each substitute case exits 1 with `list_pin` on the mutant too. Those cases could only tell the two apart un-narrowed, where both behave the same |
| eval fuzz bound `f32::MAX` in place of `1e37` | the target's own check, run on a crafted 300-byte mode-B input (size-2 table of `f32::MAX`, triple `(0.2, 0.1, 0)` last-but-one, last byte `0x08` for tetrahedral): the mutant panics, "gave a non-finite output: [0.2, 0.1, 0.0] -> [inf, inf, inf]"; the new target passes it (exit 0); HEAD's target panics on it |

**Checks** (all on the final tree, logs under `/private/tmp/claude-501/s/948065006017/scratchpad/patch004/`):
- `just gates`: exit 0 (`final_gates.log`), including wasm-test with the new tests and msrv.
- `cargo test --all-features`: 524 passed, 0 failed, 2 ignored (`final_cargo_test.log`); 3 new tests. The
  size-256 test ran in about 9 s in a debug build with tetrahedral alone (the whole `compose` test binary 9.26
  s); with both interpolations it ran in about 29 s, so only tetrahedral is kept, as the patch says.
- Self-tests, native: resample 17 `ok` lines (14 before), compose 18 (16 before), hald 23 (21 before); each
  ends `... selftest: all cases passed`.
- Full native runs, summary lines unchanged from the HEAD runs of this session:
  - `RESAMPLE files=39 pass=39 worst=6.55651e-07 worst_file=tier3/green_to_white.cube worst_size=65`
  - `COMPOSE pairs=11 pass=11 worst=7.15256e-07 worst_pair=tier3/green_to_white.cube+tier2/iridas_srgb_to_g22_17.cube worst_size=65`
  - `HALD looks=10 levels=6 comparisons=120 pass=120 identity=6 identity_worst=1.0000 worst_low=-0.015084 worst_high=1.020335 worst_look=tier1/out_of_range.cube worst_level=16 worst_interp=tetrahedral`
- `actionlint`: clean. `just validate`: clean. `shellcheck` on the four scripts: clean.
- The eval fuzz target, built with `nightly-2026-07-11`, ran 30 s on its own corpus without a crash (about
  18,000 exec/s).

**Existing tests edited:** none. Test and self-test cases were only added: `tests/compose.rs` gained
`compose_size_256_is_accepted`; `tests/eval_overflow.rs` is new; the three drivers gained seven cases and no
existing case changed.

**Finiteness claims narrowed** (from a grep for `finite`, `overflow` and `never overflow` over `src`, `docs`,
`tests`, `fuzz`, `oracle/FINDINGS.md`, `README.md`):
- `fuzz/fuzz_targets/eval.rs`: the module comment ("a finite table gives a finite output") and the assertion,
  now only for entries within `1e37`.
- `docs/api-contract.md`, "Saturation" bullet: "A non-finite result cannot come from integer input through a
  finite table" now says a table within `1e37`.
- New statements, all stating the bound: `docs/api-contract.md` "Finite output", and the rustdoc of
  `Lut3d::eval`, `Lut1d::eval` and `Cube::eval`.
- Left alone: `SPEC-020` design note and `SPEC-016` (done specs, historical); the `src/apply.rs:133` sentence
  about NaN and infinite samples (about samples, not table magnitude).

### Cost self-report

- **Tokens (total):** null. The session has no token counter I can read; the orchestrator re-sums it from the
  transcript.
- **Estimated USD:** null
- **Duration (minutes):** about 150
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - The fuzz half of item 4 is not done (blocked, above). The compose fuzz target is unchanged.
  - Item 4's test runs tetrahedral only (the patch allows this above 10 s).
  - Item 1's `LIST_PINS` is read by each driver in a subshell, not sourced into the shell: its keys
    `RESAMPLE_SIZES`, `COMPOSE_SIZES` and `HALD_LEVELS` are also the self-test override variables, and a plain
    `.` would overwrite them.
  - Item 6: the patch says tetrahedral overflow occurs "at about 10% of points"; the size-2 `f32::MAX` table
    gave none in 100,000 random points and 132 of 42,333 grid points (0.3%) on grids of 3, 5, 11, 17 and 33
    points per axis. The contract states no rate. The pinned input is `(0.2, 0.1, 0)`, found on the 11-point grid.
  - The `1e37` bound is argued as at most `8e37` (three levels of linear steps, each at most twice its larger
    input), and `4e37` for tetrahedral.
  - A comment added to `ci.yml` sits above the first stable install only, as the patch says.
  - `hald_look_substitute` uses the row `tier1/number_1e37.cube` as text, not a `git show` of history (a
    self-test must not need history).
- **Follow-up work identified:**
  - Question `fuzz-compose-256-malloc-limit` (options in the question).
  - The old SPEC-020 note, "a 2-point table with corners at +-`f32::MAX` gave no non-finite output from integer
    input", is now known to be about a grid that missed the overflowing points.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Item 4's fuzz half: the rate "at most 1 in 256" does not matter when the one allocation is 96 times the gate's ceiling.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The gate's `-malloc_limit_mb=2` ceiling (toolchain brief, "The ceiling is written once") for any fuzz target change that grows an allocation.

3. **If you did this task again, what would you do differently?**
   — Run the size-256 fuzz input under the gate's flags before writing anything else, and run a script that is being re-run while editing it only on a copy.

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
