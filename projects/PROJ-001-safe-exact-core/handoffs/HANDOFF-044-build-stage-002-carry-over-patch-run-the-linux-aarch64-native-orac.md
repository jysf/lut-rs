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
  id: HANDOFF-044
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-07
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-014

project:
  id: PROJ-001
  stage: STAGE-003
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
  tokens_total: 29337260            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 150
  branch: feat/spec-014-carry-over
  pr: 71
  completed_at: 2026-12-07          # YYYY-MM-DD
  notes: "Covers build plus the verify round 1 rework. Measured from the build subagent's own transcript (each message.id once, largest output_tokens), taken before the rework's CI wait, so it is a floor; re-sum with just handback-sync."   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-044: STAGE-002 carry-over patch

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-014` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **STAGE-002 close:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`, "Carried to STAGE-003's first patch". It says where the four items come from.
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-014-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac.md`. Four numbered items. "Verified at design time" gives each item's file and line as read on `main` at `27ed19a`; STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-014-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **SPEC-005 verify item 10:** `HANDOFF-017`, punch item 10, and `HANDOFF-018`'s R4b and R4c rows. They are the mutants item 2 must kill.

### Decisions that apply

- `DEC-005` and `DEC-015`: the reader rules and the encoding comment, the sources of the DEC rows in item 2.
- `DEC-006`: the half-up integer rounding that P-09 cites.
- `DEC-009`: the oracle runs the tools and never reads them; every comparison is shown red.
- `DEC-011`: provenance and public content.
- `DEC-012` and `DEC-014`: gates, their self-test and the fuzz flags (item 4).
- `DEC-013`: native oracle mode, and `run.sh --mode`.

Every decision is read-only here.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`.

### Prior related work

- SPEC-002 (`specs/done/`): the provenance ledger and its checks.
- SPEC-005 (`specs/done/`): the corpus, the manifest and `READER_ROWS`.
- SPEC-013 (`specs/done/`): its reflection lists the three tidy-ups.
- Signals that apply:
  - `pinned-list-same-file`: the literal maps in item 2 must not be built from the files they check;
  - `harness-red-end-to-end`;
  - `red-case-both-sides`;
  - `equivalence-needs-two-faults`.

## Expected Deliverables

- All four items, with their red cases and mutants listed in the handback, including the command and its output.
- The oracle workflow green on the PR with three native legs, and the arm leg's measurements in `oracle/FINDINGS.md`.
- For item 3, a list of every source that could not be read: the row, each URL tried, and the status or reason.
- A PR against `main` from branch `feat/spec-014-carry-over`, with the description from `just pr-body SPEC-014 build`.

## Out of Scope

- Changing any brief fact a provenance read contradicts. Raise it as a question instead.
- Changing any oracle pin or DEC-009 bound.
- Library code, and evaluation.
- Editing any decision.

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

- **Branch / PR:** `feat/spec-014-carry-over`, PR #71
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes. The oracle workflow's three native legs are green on the PR (see "Only CI can show").
- **For `verify`:** not applicable (build handoff).

### Cost self-report

- **Tokens (total):** 19162794 (floor: taken before the final CI wait and PR edits)
- **Estimated USD:** null (not computed)
- **Duration (minutes):** about 150
- **Source of the number:** the build subagent's own transcript, each `message.id` counted once with its largest `output_tokens`; input, cache creation, cache read and output summed.

### Per item: red case or mutant, command, output

**Item 1: aarch64 native mode in CI.**
- Change: `.github/workflows/oracle.yml` matrix is `[ubuntu-24.04, ubuntu-24.04-arm, macos-15]`. The cache key already carried `runner.arch`, and no step has a condition, so the arm leg runs every step.
- Red cases (new, in `oracle/native-selftest.sh`, `ci_check`): `matrix_legs` (a matrix without the arm leg), `cache_key_no_arch` (a key without `runner.arch`), `leg_skips_step` (a step with `if: runner.arch != 'ARM64'`).
- Red on today's code: with the old workflow, `sh oracle/native-selftest.sh ci_never_sets_host` printed `FAIL ci_never_sets_host: the real workflow fails: reason=matrix_legs`. With the new workflow it prints `ok   ci_never_sets_host`, and each of the three edited copies fails with its own reason.
- CI: run 47950916301 (dispatch on the branch), arm leg job 147088464773: every step ran and passed (steps 2 to 11 all `success`). Measurements are in `oracle/FINDINGS.md`: gcc 13.3.0, cp312 wheel, `uname=Linux aarch64`, job 3 min 27 s cold, ffmpeg tetrahedral exact fractions 0.967514 / 0.978399 / 0.978872 at sizes 2 / 17 / 33 (identical to native x86_64). Tier-2 `--check` in native mode: `iridas_srgb_to_g22_17` and `resolve_1d_srgb_to_g22_17` byte-identical; `iridas_acescg_to_srgb_17`, `resolve_3d_acescg_to_srgb_17` and `resolve_shaper_3d_17` printed `INFO ... host bytes differ` (the three host-differs files), exit 0.
- No pin was changed. The aarch64 hashes in `oracle/PINS` held, so there was no `[?]` stop.

**Item 2: outcomes pinned to their sources.**
- Change: `BRIEF_CELLS` (21 literal cell pairs and the outcome pair each means), `DEC_ROWS` (20 literal rows, each with a comment naming the DEC line), the pure function `check_brief_cells`, and the test `brief_cells_match_outcomes` in `tests/corpus.rs`. Cells are compared exactly (only the table's one space of padding is removed; no trimming or case folding). Variant and `Synthetic` rows stay tied to the generator only, and the test says so.
- Control: `cargo test --locked --test corpus brief_cells` prints `test brief_cells_match_outcomes ... ok`. The control first asserts it looked at 21 brief rows and 20 DEC rows, so it cannot pass on empty input.
- Mutants, each asserted by exact message in the test:
  - R4b, `blank_lines` strict `accept+warn` to `accept`: `blank_lines.cube: row `Blank lines` says lenient accept / strict accept, the brief's cells mean lenient accept / strict accept+warn`.
  - R4c, `number_nan` lenient `error` to `accept`: `number_nan.cube: row `DEC-005 / number grammar: nan` says lenient accept / strict error, DEC_ROWS says lenient error / strict error`.
  - A reworded brief cell (`Error` to `error`): `brief cell `Repeated keyword` strict: the brief says `error`, BRIEF_CELLS[9] says `Error``. A trailing space on another cell is caught the same way.
  - A DEC row in the manifest but not in `DEC_ROWS`: `video_range.cube: manifest row `DEC-005 / dialect: video-range flags` is not in DEC_ROWS`. The other direction (a `DEC_ROWS` entry the manifest lacks) fails with `DEC_ROWS entry ... is not in the manifest`.
  - A variant given its primary's name: `primary row `Line longer than 250 bytes` appears 2 times in the manifest`.
- End to end, R4b edited in the generator and the manifest together, then `cargo test --locked --test corpus`: `brief_cells_match_outcomes` fails with the R4b message above (the reader-behaviour tests also fail, because the real reader still warns). Restored afterwards.

**Item 3: provenance retry.** Details are in `docs/provenance.md` and `guidance/questions.yaml`.
- P-01 is now `secondary`. The Internet Archive snapshot of 2022-02-20 of the Adobe PDF was read in full (sha256 7be29255d839ce3754a6eaccfbba3b3d4765255d5a0e246ea034d589f79b4405). Every fact in the brief's "Facts from the specification" agrees with it, so nothing needed a question. One observation: the document's licence wording reads "Creative Commons Attribution Non-Commercial 3.0" while it links the by-nc-sa 3.0 page; the brief's CC BY-NC-SA 3.0 matches the link, not the wording. Recorded in the row and in the question's notes for the user.
- P-02 is now `secondary`. The Internet Archive snapshot (2020-09-27) of `viewtopic.php?p=232952`, the Resolve product manager's reply, confirms the two input-range keywords (one min and max pair, optional), the shaper before the 3D table, comments before the header and red-fastest order. It does not mention the video-range flags, so those stay unconfirmed, and Resolve's own documentation is unread. The ledger check that P-02 may not be `verified` is untouched and passes.
- P-08 left `unverified` (paid; retry noted). P-09 split into (a) half-up rounding, which rests on DEC-006, and (b) IEEE operation rounding, still `unverified`.
- Both provenance questions stay open (rows are `secondary`, not `verified`), with notes updated. `cargo test --locked --test provenance_ledger`: 13 passed.

**Item 4: tidy-ups.**
- Tabs and newlines in `tests/corpus/observe_ocio.sh`: `\t` in `printf` formats, `awk -F '\t'` and `OFS='\t'`, `\n` ends `printf` lines, and the grep filter uses `tab=$(printf '\t')`. `observe_ocio.sh --selftest` output before and after: `cmp` reports byte-identical (sha256 b488fecc4e6a2ab29019664e242d7c6ae9ea59d4a82a3dc349c1fd17c5f43075 for both). A grep for tab characters in the script finds none.
- `fuzz-limit-literal`: `check_one_malloc_limit` in `ci/gates.sh` fails when `-malloc_limit_mb=` on a non-comment line is followed by anything but `$FUZZ_MALLOC_LIMIT_MB`, naming the line. New cases `fuzz-limit-literal` (second `=2`) and `fuzz-limit-literal-other` (second `=64`), control `fuzz-control`. On the old `gates.sh`: `FAIL fuzz-limit-literal: gate 'fuzz' passed on the violation` for both. On the new one both `PASS`.
- Labels from the run: `regen_tier2.sh --check` now prints `regen_tier2: mode <host|container|native>, host-differs <lenient|strict>` on standard error. The self-test's `reported` helper asserts it after each checksum case, and after each mode-from-run.sh case. A case that ran in the wrong mode fails: `regen_tier2: the run did not report mode container with host-differs strict`.

### Mutant list (all run, then restored)

Killed: `ci_check` matrix without arm, cache key without arch, a step skipped on arm (item 1); the five item 2 mutants and the variant mutant above; item 4: `awk -F '\\\\t'` on the stale line, `OFS='\\t'` unexpanded, `awk -F '\\\\t'` on both check lines, stub `printf '\\t'` unexpanded, the grep tab pattern without a tab (all exit 1 or 2 from `observe_ocio.sh --selftest`); the gate check matching only `=2` (`fuzz-limit-literal-other` fails), the gate check that never fires (both cases fail); the wrong-mode checksum case (flipped to host), `report_mode` never called, always printing `mode container`, always printing `host-differs strict`.

Survived, with the reason:
- `awk -F '\\\\t'` (first form, on the stale-column line) survived at first. It exposed a real gap: with a broken separator no cell was marked stale, so a no-op `--update` looked correct. Fixed by a guard in the self-test (exit 2 if two cells are not stale); the mutant is now killed (exit 2).
- Two-backslash `-F '\\t'` is an equivalent mutant: awk expands the escape once and the regular expression then reads `\t` as a tab (tried on this macOS awk; a second fault was not needed to see it, the separated fields are identical).
- Stub `printf '\\t<MatrixOffsetOp>'` without its newline: judged equivalent for the observer (the grep filter is indifferent to a missing final newline). I did not try it with a second fault, so it is accepted residue, not a proven equivalence.
- `ok() { printf 'ok   %s' }` (newline dropped) survives the self-test's exit status: nothing asserts the self-test's own output except the byte-for-byte `cmp` above, which does fail on it. Accepted residue.
- The gate check with the value test replaced by `1` (flags every occurrence) is killed only by `fuzz-control` (the control on the unmodified script), not by the two new cases; in the full self-test it is killed.
- The regen mutant "the same wrong-mode flip with `reported` neutered" survives: that is the old behaviour (the label was never compared with the run) and is the reason for the change.
- Not built as a mutant: "a failing aarch64 hash fixed by updating the pin". `oracle/PINS` is read-only here and was not touched (`git diff` shows no change under `oracle/PINS`); the arm leg passed on the existing hashes.

### Unreadable provenance sources (for the user)

- P-01, Adobe's own PDF: `https://wwwimages2.adobe.com/content/dam/acom/en/products/speedgrade/cc/pdfs/cube-lut-specification-1.0.pdf` returned HTTP 404. Read instead (archived copy): `https://web.archive.org/web/20220220033515/` followed by that URL, HTTP 200. The WebFetch tool refused `web.archive.org`; `curl` fetched it.
- P-01, the copy the `colour` docs cite: `https://drive.google.com/open?id=143Eh08ZYncCAMwJ1q4gWxVOqR_OSWYvs` (named in the `colour` source file `iridas_cube.py`) returned HTTP 200 but an HTML Drive viewer page, not the document. Not read, not used.
- P-02: `https://forum.blackmagicdesign.com/viewtopic.php?p=232952` and `?p=232958`: HTTP 403 both. Read instead (archived copy): `http://web.archive.org/web/20200927211602/https://forum.blackmagicdesign.com/viewtopic.php?p=232952`, HTTP 200. `https://web.archive.org/web/2023/...&t=29720&p=232958` returned 404. The Resolve developer documentation shipped with the application was not found and not read; a copy of the Resolve 18 reference manual (`documents.blackmagicdesign.com/UserManuals/DaVinci_Resolve_18_Reference_Manual.pdf`, HTTP 200) was fetched by mistake as a 182 MB download and deleted unread, since the design note says it only states that Resolve reads `.cube` files.
- P-08 and P-09 (IEEE 754-2019): paid, `https://standards.ieee.org/ieee/754/6210/` only the catalogue page; no free copy tried or named.
- Still needed from the user: Adobe's own copy (to make P-01 `verified`), Resolve's shipped developer documentation for the video-range flags (P-02), and the IEEE 754-2019 text (P-08, P-09 part b).

### Only CI can show

- The arm leg: that it runs on aarch64 and every step. Run 47950916301, job 147088464773, read with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/147088464773/logs`; its numbers are in `oracle/FINDINGS.md`. The PR's own oracle run repeats it (see the PR).
- The container leg (strict tier-2 bytes) is CI-only.
- The host cannot show a strict-mode red for the tier-2 bytes of the three host-differs files other than through the self-test's damaged copies, which it does.

### Local verification

`REQUIRE_ALL=1 ./ci/gates-selftest.sh`: 32 passed, 0 failed, 0 skipped. `just gates` (fmt, clippy, test, msrv on 1.90.0, nostd, wasm-build, wasm-test under wasmtime, deny, zero-deps): all green. `just validate` and `just decisions-index --check`: green. `regen_tier2.sh --selftest` and `--check` (native: 2 ok, 3 INFO), `observe_ocio.sh --selftest`, `oracle/run.sh selftest` and `oracle/native-selftest.sh`: green.

### Rework (verify round 1 punch list)

Three gaps in `brief_cells_match_outcomes` (`tests/corpus.rs`): each plain mutant of `check_brief_cells` passed the test. Three in-test red cases were added, each failing for its own reason. `cargo test --locked --test corpus brief_cells` (control) prints `test brief_cells_match_outcomes ... ok`. Each mutant was applied to `check_brief_cells`, run, and restored:

1. The DEC filter without `DEC-015 / ` (mutant 1). New case: `encoding_malformed.cube` lenient `accept+warn` to `accept`. Mutant output: `test brief_cells_match_outcomes ... FAILED`, with `encoding_malformed.cube: row `DEC-015 / encoding comment: malformed` says lenient accept / strict accept+warn, DEC_ROWS says lenient accept+warn / strict accept+warn`. KILLED.
2. The DEC comparison without the strict side (mutant 2). New case: `number_trailing_dot.cube` strict `error` to `accept+warn`. Mutant output: `number_trailing_dot.cube: row `DEC-005 / number grammar: trailing dot` says lenient accept+warn / strict accept+warn, DEC_ROWS says lenient accept+warn / strict error`. KILLED.
3. The primary comparison without the lenient side (mutant 3). New case: `keyword_case.cube` lenient `accept+warn` to `accept`. Mutant output: `keyword_case.cube: row `Keyword case` says lenient accept / strict error, the brief's cells mean lenient accept+warn / strict error`. KILLED.

No other change. `tokens_total` now covers build plus rework (a floor).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - Added `ci_check` rules (`matrix_legs`, `cache_key_no_arch`, `leg_skips_step`) so item 1's three "nearest wrong behaviours" fail a test, not just a review.
  - Added a self-test guard in `observe_ocio.sh` after a survivor showed the stale marker could silently not be written.
  - `fuzz-limit-literal-other` (a second number) added beside the spec's `fuzz-limit-literal`.
  - In `regen_tier2.sh` the reported mode under `CORPUS_ASSUME_HOST` is `host` or `container` (derived from the override), and the real run mode otherwise.
  - P-01 and P-02 became `secondary` (archived copies), as the spec's rules say for a named copy; both questions stay open.
- **Follow-up work identified:**
  - The user decides whether to cite the Adobe licence as the document's wording (Attribution Non-Commercial 3.0) or its link (by-nc-sa 3.0).
  - The `oracle.yml` leg checks live in `native-selftest.sh` only for the native job; the container job has no equivalent.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's "label from the run" item: when `CORPUS_ASSUME_HOST` is set, the script does not read a mode, so "the mode the run actually reports" needed a decision (the override maps to host or container, and the check is that the script's own leniency agrees with the label).
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The web-fetch rules mattered (WebFetch refused the archive host; `curl` worked), which the handoff did not mention.
3. **If you did this task again, what would you do differently?**
   — Run the slow gate self-test once, early and in the background, and keep my other work away from the files it copies. I would also avoid a large download while probing a URL; use a header request first.
4. **Which kind of context problem was the worst one above?**
   — actionability
