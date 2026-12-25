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
  id: HANDOFF-101
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 13491466           # REAL combined count — what cost-audit reads
  estimated_usd: 4.85              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 30
  branch: patch/patch-004
  pr: null                         # not opened (verify does not open the PR)
  completed_at: 2026-12-24         # YYYY-MM-DD
  notes: "re-summed by the orchestrator from the full verifier transcript (81 message ids, largest output_tokens each: input 162, cache creation 222,921 (all 5m), cache read 13,213,819, output 54,564) at claude-opus-5-5 list rates; the verifier measured 11,095,818 before its commit and 152 minutes from timestamps, the harness gives 1,827,787 ms. Verdict PUNCH LIST at f68274d (code at 31eccb2): two text items, the hald self-test split (7 controls, not 6) in FINDINGS and hald.sh exit-code list missing list_pin and level_set; the orchestrator confirmed both."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-101: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-004` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. You did not write this patch; the patch pass was
HANDOFF-100 (claude-sonnet-5-5). Judge the code at the pushed commit against the patch, not
against the builder's report.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-004-oracle-lists-pinned-by-content-tetrahedral-overflow-document.md`. Its `## Verification` section is your checklist. Item 4's fuzz half was **dropped by the user** (2026-12-24): a size-256 table cannot be allocated under DEC-014's 2 MiB fuzz limit. Do not count its absence against the patch; do check that the patch text and any doc say so consistently.
- **The patch pass's report:** HANDOFF-100's `## Handback` and PATCH-004's `## Patch Completion`. Treat their claims as claims to check.
- **The diff:** `git diff bfd906c..HEAD` on branch `patch/patch-004` (code at `31eccb2`).

### Toolchain

Run **every** cargo, `just` and `sh oracle/...` command with `export PATH=$HOME/.cargo/bin:$PATH`. Oracle runs on this Mac are native mode (`ORACLE_MODE` unset; tools are cached from earlier runs). Run long commands in the background, logged under `/private/tmp/claude-501/s/948065006017/scratchpad/patch004-verify/`; do not pipe a command you need the exit code of into `tail`. Mutants go only in scratch copies under that directory.

### Decisions and constraints

- `DEC-006` (no output-bit or evaluation change), `DEC-009` (the oracle), `DEC-014` (the fuzz allocation limit).
- AGENTS.md §15 design checklist lines 5 (a count is not a pin) and 12 (figures come from what was measured): check every figure the patch adds to prose against a run.

## Expected Deliverables

1. Every check in the patch's `## Verification` section, with each result logged: `just gates`, `cargo test --all-features`, the three native `--selftest` runs with counts, the three full native oracle runs with summary lines compared to the before lines, `actionlint`.
2. **Adversarial:** rebuild at least five wrong behaviours in scratch copies (including the misplaced ffmpeg hook and a count-only size check) and show the named case catches each. Then try to find another way through, as the patch lists.
3. **Text against code:** every finiteness claim, the `1e37` bound's argument, the reason lists, the `LIST_PINS` comments and the FINDINGS lines.
4. **CI:** the PR is not open yet; you do not need CI results. Say which claims only CI can show (arm and macOS oracle jobs, the `ci.yml` uninstall step).
5. **Wrap up:**
   - Fill this handoff's handback with `verdict:` approved, punch-list or rejected, and a `## Handback` that lists every finding with file, line and a reproduction.
   - Commit the handoff (and nothing else) on `patch/patch-004` and push. Do not fix findings yourself; do not open the PR.

## Out of Scope

- Fixing anything. A finding goes in the punch list.
- The patch's Out of Scope items (new OCIO pairs, evaluation changes).
- Repository settings.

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

Filled in by the verifier (claude-opus-5-5). Logs are under
`/private/tmp/claude-501/s/948065006017/scratchpad/patch004-verify/`. Every figure below comes from a run
in this session, against the code at `31eccb2` (HEAD `611b71d` differs from it only in project files).

### Execution notes

- **Branch / PR:** `patch/patch-004`; no PR (verify does not open one).
- **Completed at:** 2026-12-24
- **All acceptance criteria met?** Code, tests and checks: yes. Two text items do not match what was
  measured or what the patch asks (punch list below).
- **For `verify`:** ⚠ PUNCH LIST (2 items, both text; no code change needed)

### Punch list

1. **`oracle/FINDINGS.md:587` gets the Hald self-test's split wrong.** It says "23 lines: 17 cases and 6
   controls". The native self-test prints 23 `ok` lines, and 7 of them are controls: `hald_control`,
   `hald_swap_control`, `hald_codes_up_control`, `hald_identity_swap_control`, `hald_look_control`,
   `hald_level_control` and `hald_unknown_fault_control`. That leaves 16 cases. The old text ("21 lines: 15
   cases and 6 controls") was already wrong, since it was 14 cases and 7 controls, and the patch added 2 to
   each figure without counting again (§15 line 12). To reproduce: `sh oracle/hald.sh --selftest`, then
   `grep -c '^ok' log` gives 23 and `grep -c '_control$' log` gives 7 (`st-hald.log`).
2. **The exit-code list in `oracle/hald.sh` does not name the two new reasons.** At `oracle/hald.sh:37-39`,
   exit 1 still covers only "a failed comparison …, a failed identity check (reason=identity) or a count
   mismatch". A `list_pin` or `level_set` failure is not a count mismatch. The patch asks each driver to update
   its exit-code list, and `resample.sh` and `compose.sh` do (both name `reason=list_pin` and
   `reason=size_set` under exit 1). The new reasons do appear in the `hald.sh` header paragraph above
   (lines 32-35), but not in its exit-code list. To reproduce: read `oracle/hald.sh` lines 28-40 next to
   `oracle/compose.sh` lines 20-26.

**Advisory (not blocking):**
- `oracle/hald.sh:50` says run.sh "removes it from the environment of oracle.py in every mode". In
  container mode run.sh removes nothing: the container is simply never given the environment. In native mode,
  `native.sh provision` and `native.sh paths` run before the `unset` in `run_local`, so they still see the
  variable. The run.sh header (lines 25-28) describes this correctly ("in host and native mode … before it
  runs oracle.py, selftest.sh or an `exec` tool").
- The question `fuzz-compose-256-malloc-limit` records the user's answer as option (a). Option (a) as written
  includes "say so in docs/fuzzing.md", and `docs/fuzzing.md` was not changed. Nothing there is false: line 19
  says the target picks sizes 0, 1, 257 or 2 to 17. Item 4's fuzz half is also described as dropped, in the
  same terms, in the patch's Fix, Patch Completion and Ship sections and in the question.
- Accepted residue (it needs two coordinated edits, not one real file change): delete a key from
  `oracle/LIST_PINS` and export a variable of the same name, and the subshell read takes the environment's
  value. For example, delete `RESAMPLE_FILES_SHA256` and export any hash.

### Checks (all native, `ORACLE_MODE` unset, this Mac)

| Check | Result |
|---|---|
| `just gates` | exit 0. Stages: fmt, clippy, test, msrv, nostd, wasm-build, wasm-test (wasmtime 51.0.0, `eval_overflow` ran), deny, zero-deps, package, docs, agents (`gates.log`) |
| `cargo test --all-features` | exit 0: 524 passed, 0 failed, 2 ignored, over 25 test binaries (`test.log`) |
| `compose_size_256_is_accepted` (debug, run alone) | 8.32 s. Trilinear alone at 256, in a scratch test, took 20.0 s, so keeping tetrahedral only is right (the patch allows one interpolation above 10 s) |
| `oracle/resample.sh --selftest` | exit 0, 17 `ok` lines (6 controls), 31 s |
| `oracle/compose.sh --selftest` | exit 0, 18 `ok` lines (7 controls), 33 s |
| `oracle/hald.sh --selftest` | exit 0, 23 `ok` lines (7 controls), 173 s |
| `oracle/resample.sh` (full run) | exit 0, `RESAMPLE files=39 pass=39 worst=6.55651e-07 worst_file=tier3/green_to_white.cube worst_size=65`, identical to `FINDINGS.md:459` |
| `oracle/compose.sh` (full run) | exit 0, `COMPOSE pairs=11 pass=11 worst=7.15256e-07 worst_pair=tier3/green_to_white.cube+tier2/iridas_srgb_to_g22_17.cube worst_size=65`, identical to `FINDINGS.md:502` |
| `oracle/hald.sh` (full run) | exit 0, `HALD looks=10 levels=6 comparisons=120 pass=120 identity=6 identity_worst=1.0000 worst_low=-0.015084 worst_high=1.020335 worst_look=tier1/out_of_range.cube worst_level=16 worst_interp=tetrahedral`, identical to `FINDINGS.md:565` |
| `actionlint` | exit 0, no output |
| `ci.yml` | 16 `rustup toolchain install stable` lines, and the line before each one is `rustup toolchain uninstall stable \|\| true` (checked with awk). The comment appears once. No 1.90.0 or nightly line changed |
| `just decisions-audit --changed main` | advisory list only (DEC-006, 009, 010, 012, 013, 014). The `src/` diff changes doc comments plus one match arm, with no change to evaluation arithmetic (DEC-006) |

### Mutants (scratch copy `…/patch004-verify/copy`, restored after each; `diff`/`cmp` against the worktree clean after every family)

| Mutant | Caught by |
|---|---|
| O1 `resample.sh` size check compares only the number of distinct sizes | `resample_size_other` (exit 0, wanted 1) |
| O2 `compose.sh` size check compares only the number of distinct sizes | `compose_size_other` |
| O3 `hald.sh` level check compares only the number of distinct levels | `hald_level_other` |
| O4 `hald.sh` list pin over the first nine rows, with `LIST_PINS` recomputed for nine rows (a consistent edit) | `hald_look_substitute` (exit 0, wanted 1). Every earlier case passed |
| O5 `resample.sh` list pin moved after `RESAMPLE_ONLY` narrows the list (pin unchanged) | `resample_control`, the first case (exit 1 `list_pin`). The `*_substitute` case cannot catch it by itself: it narrows to a row the swap does not touch, so under this mutant it also exits 1 with `list_pin`. The compose and hald controls also narrow (`COMPOSE_ONLY=1,4`, `HALD_ONLY=1,7`), so the same holds there, but I did not run those two |
| O6 `resample.sh` list-pin check removed | `resample_file_swap` |
| O7 `compose.sh` list-pin check removed | `compose_pair_substitute` |
| H1 the `HALD_FFMPEG_FAULT` read moved from `hald.sh` into `oracle.py`'s `cmd_hald_apply` | `hald_ffmpeg_interp`, natively: the case's invocation exits 0 with 24 `reason=ok`, and the full self-test fails at that case. H2, the same mutant with the `unset` also removed from `run.sh`, exits 1 with 6 `max_codes` and 6 `floor_low`. That reproduces the old gap. Against the code as patched (H0) the invocation exits 1 with 6 `max_codes` |
| R1a tetrahedral sum gains `+ (w3 * p3 * 34.0)` | `eval_finite_at_reader_limit` (`tests/eval_overflow.rs:165`) |
| R1b `lerp` gains `+ (b * f * 34.0)` (trilinear and 1D) | `eval_finite_at_reader_limit` |
| R2 tetrahedral channel clamped to `±f32::MAX` | `eval_tetrahedral_overflow_documented` (`:186`) |
| R3 `compose` maps size 256 to 0 (accepts 2 to 255 only; `bake` untouched) | `compose_size_256_is_accepted` (`tests/compose.rs:194`) |
| R4 an extra `TableError::Extra` variant (with arms in `Display` and `parse/reader.rs`) | E0004 at `src/hald.rs:87`. With the `_ =>` wildcard put back, the crate compiles (exit 0) |
| F1 eval fuzz target `FINITE_BOUND = f32::MAX` | the target itself, `cargo +nightly-2026-07-11 fuzz run eval` on a crafted 292-byte mode-B input: a size-2 table of `f32::MAX`, 16 tail triples at `(0.2, 0.1, 0)`, last byte `0x08` for tetrahedral. It panics with "a table within 1e37 gave a non-finite output: [0.2, 0.1, 0.0] -> [inf, inf, inf]". The target as patched passes the same input (exit 0). The `bfd906c` target panics on it ("a finite table gave …"), which shows that the input reaches the overflow |

No mutant survived, so no equivalence claims were needed.

**Other ways through** (the hash command each driver uses, run on edited copies of `compose_pairs.tsv`):
- Two rows swapped: the hash changes and the edit fails. That is right, because the row numbers are what
  `*_ONLY` and the self-test cases name.
- A third column added, or a comment or blank line added: the hash is unchanged and the edit passes. That
  is right, because the driver does not read them.
- A trailing space in a column, or CRLF line endings: the hash changes and the edit fails. That is right,
  because the driver would read a different file name.
- `hald_looks.tsv` hashes only its first column (the one it reads), so the same holds for it.
- `resample` hashes the sorted checked names, so a manifest row order or an unread column passes (correct:
  the set is the same). A corpus file whose content changes under the same name passes too. The patch pins
  names, not content.

**Text against code:**
- `docs/api-contract.md` "Finite output", and the rustdoc of `Lut3d::eval`, `Lut1d::eval` and `Cube::eval`:
  the argument matches `src/eval.rs` and `src/model/lut3d.rs`. `map` and `cell` keep each fraction in [0, 1],
  so each tetrahedral weight is in [0, 1] and a channel is at most 4 × `1e37`. A `lerp` is at most |a| + |b|,
  which gives at most `8e37` over the three trilinear levels. The shaper's output only feeds `map`, which
  clamps.
- A probe (`probe.log`, 268,921 points per table) found no NaN from any finite table, and no trilinear
  overflow, on all-`f32::MAX`, alternating-sign and one-negative size-2 tables. Tetrahedral overflowed on each
  of them. So "can give `inf` under tetrahedral" holds, and README's "NaN only from non-finite input" is
  not contradicted. On the 11-point grid, 132 of 1,331 points overflow (the brief's "about 10%"). Trilinear
  gives 0 of them, which matches the test comment.
- The `LIST_PINS` comments match the drivers: the subshell read, the recompute commands (the compose and hald
  awk lines are the drivers' own) and "set to 0 to print the hash".
- The reason lists in `resample.sh` and `compose.sh` match. For `hald.sh`, see punch item 2.
- The three new FINDINGS paragraphs match the self-test cases. For the Hald count line, see punch item 1.
- The finiteness grep (`src`, `docs`, `fuzz`, `tests`, `oracle`, README, CHANGELOG) found no live claim left
  un-narrowed.

**Only CI can show:** the arm (ubuntu-24.04-arm) and macOS oracle jobs passing with the new checks; the
x86_64 oracle job (the platform that caught `number_1e37` by chance); the `ci.yml` uninstall step running on
a half-updated runner image; and the `fuzz`/`fuzz-derived` jobs with the narrowed eval assertion over
10 minutes. Read each job log with `gh api repos/<owner>/<repo>/actions/jobs/<id>/logs`.

### Cost self-report

- **Tokens (total):** 11,095,818. This is a floor, measured live from this transcript: input 140, cache
  creation 209,918 (5m), cache read 10,843,567, output 42,193, over 70 message ids.
- **Estimated USD:** 4.06 (claude-opus-5-5 list rates)
- **Duration (minutes):** 152 (from the transcript timestamps)
- **Source of the number:** harness transcript (`subagents/agent-a4ba2ca79ef2104e2.jsonl`)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none in the verify. I ran the "count-only" and "after narrowing" mutants
  separately for each driver where the margin table names them, and the "after narrowing" one only for
  resample (see O5).
- **Follow-up work identified:** the two punch items; nothing new for the backlog.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The margin "a list pin that hashes the rows after `*_ONLY` narrows them" cannot be caught by the
   `*_substitute` cases. It is caught by the controls, and the patch could say so.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — None.

3. **If you did this task again, what would you do differently?**
   — Count controls and cases from the self-test log before reading the FINDINGS prose, not after.

4. **Which kind of context problem was the worst one above?**
   — fidelity
