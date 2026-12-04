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
  id: HANDOFF-032
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-009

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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 9495096            # a floor; REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-009
  pr: 48
  completed_at: 2026-12-04         # YYYY-MM-DD
  notes: "tokens_total is a FLOOR: summed from this agent's own transcript (subagents/agent-a0e3bcc1cbffa9176.jsonl, 61 messages, each message.id once at its largest output_tokens: input 122, cache creation 203438, cache read 9250066, output 41470), measured before the handback edit and the commit. estimated_usd is null: no list rates for claude-opus-5-5 were available, and the four components above can be priced by the orchestrator."
  synced_at: 2026-12-04
---

# HANDOFF-032: Verify SPEC-009 (Resolve dialect and shaper), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-009` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-009-resolve-dialect-and-shaper-dialect-detection-rule-input-rang.md`. Your checklist is in it: "Behaviour", "New tier-1 fixtures", the pinned rows, "Nearest wrong behaviour" and "Verify plan".
- **The shipped SPEC-008:** `./projects/PROJ-001-safe-exact-core/specs/done/SPEC-008-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md`. Its "Behaviour" still holds except where SPEC-009 changes it.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-031-build-resolve-dialect-and-shaper-dialect-detection-rule-input-rang.md`. Read its handback and the builder's list of mutants.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions and constraints

DEC-003, DEC-004, DEC-005, DEC-009, DEC-010, DEC-011 and DEC-012. Constraints: `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red` and `public-friendly-content`.

### Prior related work

- **SPEC-008 (HANDOFF-029, HANDOFF-030):** round 1 found four order mutants (an "X before Y" the tests did not pin), all missing tests; round 2 approved.
- **PR https://github.com/jysf/lut-rs/pull/48** is the build under review.

### How to run this round

**1. Run every mutant family in this round.** Take the families in the spec's "Verify plan" and run each as one family, now. A family covers:
- where the token starts and ends, and its spelling and case;
- its position on the line and in the file: the header, the first data row, after the data, the boundary between the shaper and the 3D table, the last line, and a file with and without a final terminator;
- both modes.

Include every item in "Nearest wrong behaviour". For every "X before Y" or "checked at A, not at B" in the spec, write an order mutant, and confirm that a test with X and Y on adjacent lines kills it. Start from the builder's 89 mutants: re-run a sample of its kills, and add what it missed.

**2. Apply the stop rule.** A surviving mutant goes on the punch list only if it changes the output for input a real `.cube` file could contain. The output is the result, the error kind, the line, the column, the warnings, or any `Cube` field, including `dialect` and `video_range`. Record equivalent or exotic survivors as accepted residue, with one line each saying why.

**3. Also check:**
- **The builder's two equivalents.** Agree or disagree with M8 (the mix check before the repeat check) and S8 (a shaper constructor error placed at the 3D size).
- **The builder's deviation on `DOMAIN_MIN 0 nan 0` in a Resolve header.** It gives `Strict(DialectMix)` in strict mode and `BadNumber` in lenient mode. The spec's keyword-line order puts the mix rule before the values, so strict refuses the line first. The spec's test text says `BadNumber` without naming a mode. Judge whether the code follows the spec's order. This is a spec-wording slip unless you find otherwise; do not punch-list it if the order is right.
- **OCIO structure, by hand.** Run `ociochecklut <file>` (host OCIO 2.6.0 in `~/.local/bin`) on the accepted Resolve fixtures. Confirm that the parsed domains, table lengths and shaper order match the operators OCIO builds: `input_range_only`, `input_range_1d`, `shaper_3d`, `shaper_3d_reversed`, `shaper_ranges`, and the tier-2 `resolve_shaper_3d_17`.
- **The corpus.** Confirm that exactly eight manifest rows were added and no existing cell changed. Confirm that the `ocio` cells for the new rows match what `ociochecklut` does now, that the four notes match the spec's text exactly, that each new file has a property, and that the generator regenerates the files byte for byte.
- **Removal of `Unsupported`.** It must appear nowhere in `src/` or `tests/`, and `PENDING_SPEC_009` must be gone.
- **Strict-mode branching.** There must be no `if strict` outside `diag.rs` (use `git grep`).
- **Never-panic.** Run inputs through `parse` that the builder did not try: a shaper header followed by long runs of one byte, both sizes at their maximum limits with a tiny body, and many Resolve keywords in a row.
- **Hygiene and gates.** No new dependency; `Cargo.lock` unchanged; no home path or user name; DEC-004 and DEC-005 untouched. Run `cargo test --locked` on the host and on MSRV 1.90, the wasm strategy, `just gates`, `just validate` and `just decisions-audit --changed main`. Check that `docs/api-contract.md` and `docs/data-model.md` are accurate.
- **Cost.** The builder's figure (30.46M) is a floor; do not re-sum it.

## Expected Deliverables

Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code. Report it; do not fix it.
- Per-sample agreement with OCIO (STAGE-003).
- The writer (SPEC-011) and fuzzing (SPEC-010).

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

- **Branch / PR:** PR https://github.com/jysf/lut-rs/pull/48 reviewed at head `3c3b030`; verify records on local branch `verify/spec-009` (not pushed).
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes.
- **For `verify`:** ✅ APPROVED at commit `3c3b030`.

**Mutant families (round 1, my own mutants, 30 run).** Each mutant was applied to a copy of the source, the whole suite was run (`cargo test --locked --no-fail-fast`), and the source was restored. Afterwards `diff -r` of each copy's `src/` against the worktree was empty, and the worktree's `src/` is unchanged. 25 were killed and 5 survived; all 5 are equivalent.

| Family | Mutants | Killed | Survived (residue) |
|---|---|---|---|
| Detection | V-D1 (the dialect taken from the first dialect keyword), V-D2 (`dialect` left to `Cube::new`), V-C1 (`Cube::new(Shaped)` gives `Adobe`) | 3 | 0 |
| Mix rule (both orders, both completions) | V-M1/V-M2 (only one of the two size keywords completes the pair), V-M3/V-M4 (`DOMAIN_MAX` or `DOMAIN_MIN` never completes it), V-M6 (only a full `DOMAIN_*` pair counts), V-M7 (`DOMAIN_*` values skipped in a Resolve file), V-O2 (the mix after the values), V-M8 (the mix before the repeat), V-M5 (`TITLE` re-fires the mix) | 7 | 2 (V-M8, V-M5) |
| Ranges | V-R1 (inverted at `lo`), V-R2 (equal bounds accepted), V-R3 (check skipped on the line), V-R4 (a repeated range keeps the first value) | 3 | 1 (V-R4) |
| Unused range | V-U1/V-U2 (reported at the first data row), V-O3 (checked before the `DOMAIN_*` pair), V-O5 (3D checked before 1D) | 2 | 2 (V-O3, V-O5) |
| Video-range flags | V-V1 (a flag after data sets the field), V-V2 (a value accepted in lenient mode) | 2 | 0 |
| Shaper rows and row count | V-S1 (`found <= N1` blames `LUT_1D_SIZE`), V-S2 (zero rows blames `LUT_3D_SIZE`), V-S3 (too many reported at the last extra row), V-S4 (split one row early), V-S5 (too few blames the size keyword that came last), V-O4 (first row's values read before the header-end checks) | 6 | 0 |
| Rule table | V-T1 (`DialectMix` lenient accepts silently), V-T2 (`UnusedRange` strict only warns) | 2 | 0 |

Builder sample re-run: my V-O2, V-M3/V-M4, V-M6, V-M7, V-S1, V-S5, V-U1, V-C1, V-R1, V-R2, V-R3, V-V1, V-V2 and V-T1/V-T2 are independent versions of the builder's M9, M14/M15, M12, M7, S3c, S3a/b, U3, D6, R3a, R6, R5, D5a, V1 and T1 to T6. All died, and on the same tests the builder named.

**Accepted residue (one line each):**
- V-M8, the mix before the repeat (the builder's M8): equivalent. A line that repeats a keyword can never be the first line to complete a mix. Every path to a mix completes it at an earlier, non-repeated line. Strict mode has already stopped there, and in lenient mode the second mix warning is deduplicated and `RepeatedKeyword` is an error in both modes.
- V-M5, `TITLE` re-firing the mix: equivalent, for the same reason (the warning is deduplicated, and strict mode stops at the first mix).
- V-R4, a repeated range keeps its first value: equivalent. `RepeatedKeyword` is an error in both modes, so the value is never used.
- V-O3, the unused-range check before the `DOMAIN_*` pair: equivalent. Any range makes the file Resolve, and a Resolve file never checks the pair.
- V-O5, the 3D unused range before the 1D one: equivalent. Both can only fire when neither size was seen, and that is `MissingSize` first.
- S8, the builder's shaper constructor error at the 3D size: I agree it is equivalent. `RowCount` is an error in both modes, so the shaper gets exactly `N1` rows. The size and limit were checked by `declared_1d_rows`, the domain is already valid, and `parse_number` yields only finite values. So `Lut1d::from_table` cannot fail on input that reaches it.

**`DOMAIN_MIN 0 nan 0` in a Resolve header:** the code follows the spec's keyword-line order (case, unknown, repeat, mix, values). Strict mode stops at the mix (`Strict(DialectMix)`, col 1), and lenient mode warns and then gives `BadNumber`. With `DOMAIN_*` before the range there is no mix yet, so both modes give `BadNumber`; `mix_domain_value_still_converted` pins all three. The spec's test text simply did not name the mode. This is a wording slip, not a defect.

**OCIO structure (by hand, `ociochecklut <file>`, host OCIO 2.6.0):**
- `input_range_only`: matrix 0.5/0.25, then Lut3D grid 2.
- `input_range_1d`: the same matrix, then Lut1D length 2.
- `shaper_3d`, `shaper_3d_reversed`: Lut1D length 2 (max 1), then Lut3D grid 2.
- `shaper_ranges`: matrix 0.5/0.25, Lut1D (max 2), matrix 0.5/0, then Lut3D grid 2.
- tier-2 `resolve_shaper_3d_17`: matrix scale 0.0044869646 = 1/(222.860901 + 0.006917), offset 3.1036e-5, then Lut1D length 1024, then Lut3D grid 17.

All of these match the spec and the parsed domains, table lengths and shaper order pinned in `parsed_tables_are_exact` and `other_tiers_parse`.

**Corpus:**
- The manifest diff against `origin/main` adds exactly eight rows and removes or changes nothing.
- The four notes match the spec's text byte for byte; the other four new rows have no note.
- `ORACLE_HOST=1 observe_ocio.sh --update` leaves the manifest unchanged.
- Each of the eight stems has a `check_property` arm.
- `tier1_files_match_generator` passes without bless, so the generator reproduces the files byte for byte.
- The pinned rows match the spec's table.

**Other checks:**
- `git grep Unsupported|PENDING_SPEC_009 -- src tests` finds nothing.
- `git grep 'if strict'` outside `diag.rs` finds nothing.
- No change to `Cargo.toml`, `Cargo.lock` or `decisions/`; no home path or user name in the diff.
- `docs/api-contract.md`, `docs/data-model.md` and `tests/corpus/README.md` describe what landed.

**Never-panic (a separate probe crate against the PR source, debug and release builds, both modes, both default and raised limits): no panic.** Inputs:
- a shaper header followed by 200,000 copies of each of 14 bytes (`0`, space, LF, CR, `#`, tab, `.`, `-`, `e`, `9`, `A`, `"`, NUL, 0xFF);
- a shaper header followed by 200,000 rows;
- both sizes at the default and raised limits (`65536`/`256`, `4294967295`/`65535`, and others) with one row or none; the reserve stays bounded (`RowCount { expected: 16842752, found: 1 }`);
- 100,000 Resolve keywords cycled, 100,000 video flags, and `DOMAIN_MIN` followed by 100,000 ranges;
- a 2,000-input sweep over three-line combinations of the Resolve keyword lines.

Edge probes (results correct):
- a flag or range as the last line with no terminator;
- a comment, a blank line or a keyword at the shaper and lut boundary;
- CRLF in a shaped file;
- near-miss spellings and odd case;
- a trailing comment on a flag line and on a range line;
- `-0 0` as a range (inverted);
- span-overflow `DOMAIN_*` in a Resolve file.

**Gates:**
- `cargo test --locked` on the host passes.
- `just gates` passes: fmt, clippy, test, msrv 1.90.0, nostd, wasm-build, wasm-test under wasmtime 51, deny and zero-deps.
- `just validate` and `just decisions-audit --changed main` pass (the latter is advisory only).
- PR 48 CI at `3c3b030`: all green except the two "oracle native self-test" jobs, which were pending at review time.

### Cost self-report

- **Tokens (total):** 9,495,096, a floor (input 122, cache creation 203,438, cache read 9,250,066, output 41,470; 61 messages), measured before the handback edit and the commit.
- **Estimated USD:** null (no list rates for `claude-opus-5-5`).
- **Duration (minutes):** about 75.
- **Source of the number:** transcript (`subagents/agent-a0e3bcc1cbffa9176.jsonl`, deduplicated by `message.id`, largest `output_tokens` per id).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - None in the code.
  - The spec's line for `mix_domain_value_still_converted` says `BadNumber` without naming a mode; only lenient mode gives it (see above).
- **Follow-up work identified:**
  - A combined shaper plus 3D size limit for SPEC-010 (the builder's note).
  - `-3e38` in a range line is `BadNumber { TooLarge }` under SPEC-007's number grammar, not a SPEC-009 matter. This is noted only because a span-overflow range cannot be written as a test input.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only the `DOMAIN_MIN 0 nan 0` line, which the handoff had already flagged. Running the full suite once per mutant took about 3 minutes, so I ran the mutants in parallel on four source copies.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would start with parallel source copies instead of mutating the worktree, so the probes and the OCIO check could run at the same time.

4. **Which kind of context problem was the worst one above?**
   — clarity
