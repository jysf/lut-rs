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
  id: HANDOFF-031
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model)
  verdict: null                    # verify handoffs only
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 30462681           # a floor: measured before the final commit and push
  estimated_usd: null              # no list rates for this model were available to price it
  duration_minutes: 33
  branch: feat/spec-009-resolve-dialect
  pr: 48
  completed_at: 2026-12-04
  notes: "tokens_total is a FLOOR: summed from this agent's own transcript (112 messages, each message.id once, largest output_tokens: input 224, cache creation 381325, cache read 29934113, output 147019) before the last commit, the push and the closing report. estimated_usd is null because I had no list rates for claude-sonnet-5-5 and will not invent them; the orchestrator can price the four components above."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-031: Resolve dialect and shaper: dialect detection rule, `*_INPUT_RANGE`, shaper plus 3D, video-range flags, dialect recorded

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-009` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-009-resolve-dialect-and-shaper-dialect-detection-rule-input-rang.md`. Read "Behaviour", "New tier-1 fixtures", the pinned rows and "Nearest wrong behaviour" twice.
- **The shipped SPEC-008:** `./projects/PROJ-001-safe-exact-core/specs/done/SPEC-008-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md`. Its Behaviour stands except where SPEC-009 changes it.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-009-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-005`: dialect detection and the mix rule. Do not edit it.
- `DEC-004`: `Body::Shaped`, `dialect`, `video_range`.
- `DEC-003`: deny-level panic lints.
- `DEC-009`: the manifest is the oracle; the `ocio` column is observed and never edited to agree.
- `DEC-010`, `DEC-011`.
- `DEC-012`: `tests/parse.rs` runs under wasmtime and reads no files.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- **SPEC-008:** HANDOFF-028 to HANDOFF-030, and PRs #43 to #46.
  - All four round-1 survivors there were order mutants. This spec lists its orders, and wants each one tested with the two events on adjacent lines.
  - `tests/corpus.rs` holds the generator, `PENDING_SPEC_009`, the pinned table and the red cases.
- **Host OpenColorIO 2.6.0** is at `~/.local/bin`, for `ORACLE_HOST=1 tests/corpus/observe_ocio.sh --update`.

## Expected Deliverables

- Code changes implementing SPEC-009's Acceptance Criteria.
- All of SPEC-009's Failing Tests passing. Write the pinned rows first.
- The eight new tier-1 fixtures: generated, blessed, each with a property and a manifest row (observed `ocio` cell and the four notes).
- The "Nearest wrong behaviour" mutants, run by you, each listed in the handback with the test that killed it or why it is equivalent.
- A PR against `main` from branch `feat/spec-009-resolve-dialect`, with the description from `just pr-body SPEC-009 build`.

## Out of Scope

- Per-sample OCIO agreement or any evaluation (STAGE-003).
- The writer (SPEC-011) and encoding metadata (SPEC-012).
- A dialect-specific comment rule.
- Edits to DEC-004, DEC-005, or any existing manifest cell or corpus file.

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

- **Branch / PR:** `feat/spec-009-resolve-dialect`, PR #48 against `main`.
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes. Every pinned row agreed with what the spec's rules give on the generated bytes; none was changed.
  - Model: `Body::Shaped`, `Dialect`, `VideoRange`, `Cube::dialect`, `Cube::video_range`, `Cube::new` setting the dialect from the body, `Send + Sync` asserted, `Unsupported` gone from `src/` and `tests/`.
  - Behaviour: detection, the mix rule, ranges, unused ranges, the video-range flags and the shaper, in both modes, with exact kinds, lines, columns and warnings (`tests/parse.rs`, 121 tests).
  - Corpus: all 62 tier-1 files (54 existing, 8 new) give their pinned outcome in both modes; `PENDING_SPEC_009` and its special case are removed; the pinned-vs-manifest check covers every row; `resolve_shaper_3d_17.cube` reads as a 1024-entry shaper over `[-0.006917, 222.860901]` and a 17-point lut over `UNIT`, `Resolve`; every other tier-2 and tier-3 file is `Adobe`.
  - Manifest: `git diff` shows eight added rows and no removed or changed line. The four notes are written exactly as the spec gives them.
  - Mutants: see below.
  - Gates: `cargo test --locked` (host), `just gates` (fmt, clippy, test, msrv 1.90.0, nostd, wasm-build, wasm-test under wasmtime, deny, zero-deps), `just validate` and `just cost-audit` all pass.
- **For `verify`:** n/a (build handoff).

### Cost self-report

- **Tokens (total):** 30,462,681, a floor (input 224, cache creation 381,325, cache read 29,934,113, output 147,019; 112 messages)
- **Estimated USD:** null (no list rates available for `claude-sonnet-5-5`)
- **Duration (minutes):** 33
- **Source of the number:** transcript (`subagents/agent-aae09892008cc936c.jsonl`, deduplicated by `message.id`)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `rule_table_new_rows`: the spec lists it under `tests/parse.rs` ("pins the two new rows in both modes") and also says `rule_table_rows` in `diag.rs` "gains the two rows". I did both: the two rows are in the `diag.rs` unit test `rule_table_rows` (outcome table, both modes), and `tests/parse.rs::rule_table_new_rows` pins them through `parse` (the outcome function is not public).
  - The row-count total for a shaped body is computed in `end_header` (so the reserve and the extra-row position use it); the `TooLarge` branch on `checked_add` overflow is unreachable and untested, as the spec says.
  - `Unsupported` is also gone from the docs (`docs/api-contract.md` keeps one sentence saying it was removed).
- **No `ocio` cell restored:** `observe_ocio.sh --update` rewrote the whole column; `git diff` showed only the eight new cells added and no existing cell changed, so nothing had to be restored.
- **Mutants** (89 run by me; every mutant was applied to a copy-restored source file and the whole suite run; 87 killed, 2 equivalent; the runner is not committed):
  - `D1` detection: DOMAIN_* makes the file Adobe even with a Resolve keyword: killed by 6 test(s), e.g. `mix_both_sizes_then_domain`, `mix_domain_then_range`, `mix_domain_then_second_size`
  - `D2` detection: one size keyword alone makes Resolve: killed by 31 test(s), e.g. `domain_checked_at_first_data_row`, `domain_checked_before_row_count`, `domain_equal_bounds`
  - `D3a` detection: LUT_1D_INPUT_RANGE does not count: killed by 7 test(s), e.g. `detect_each_resolve_keyword`, `mix_range_then_domain`, `parsed_tables_are_exact`
  - `D3b` detection: LUT_3D_INPUT_RANGE does not count: killed by 15 test(s), e.g. `detect_each_resolve_keyword`, `keyword_after_data_does_not_change_dialect`, `mix_checked_after_the_case_rule`
  - `D3c` detection: LUT_IN_VIDEO_RANGE does not count: killed by 5 test(s), e.g. `detect_each_resolve_keyword`, `mix_domain_values_ignored`, `mix_range_then_domain`
  - `D3d` detection: LUT_OUT_VIDEO_RANGE does not count: killed by 5 test(s), e.g. `detect_each_resolve_keyword`, `mix_domain_values_ignored`, `mix_range_then_domain`
  - `D4` detection: both sizes left out of the Resolve set: killed by 7 test(s), e.g. `detect_both_sizes`, `keyword_between_shaper_and_lut_rows`, `mix_both_sizes_then_domain`
  - `D5a` detection: a LUT_IN_VIDEO_RANGE after data counts: killed by 2 test(s), e.g. `keyword_after_data_does_not_change_dialect`, `keyword_after_the_first_data_row_does_not_change_dialect`
  - `D5b` detection: a LUT_1D_SIZE after data counts: killed by 2 test(s), e.g. `keyword_after_data_does_not_change_dialect`, `keyword_after_the_first_data_row_does_not_change_dialect`
  - `D6` detection: Cube::new(Shaped) gives Adobe: killed by 1 test(s), e.g. `cube_new_dialect`
  - `D7` detection: the parser always records Adobe: killed by 17 test(s), e.g. `detect_both_sizes`, `detect_each_resolve_keyword`, `keyword_after_data_does_not_change_dialect`
  - `D8` detection: the parser always records Resolve: killed by 9 test(s), e.g. `keyword_after_data_does_not_change_dialect`, `keyword_after_the_first_data_row_does_not_change_dialect`, `mix_both_sizes_then_domain`
  - `M1` mix: a DOMAIN_* line never completes it: killed by 8 test(s), e.g. `mix_both_sizes_then_domain`, `mix_checked_after_the_case_rule`, `mix_domain_value_still_converted`
  - `M2` mix: a Resolve keyword never completes it: killed by 7 test(s), e.g. `mix_domain_then_range`, `mix_domain_values_ignored`, `mix_warned_once`
  - `M3` mix: reported at the first keyword of the pair (line before): killed by 12 test(s), e.g. `mix_both_sizes_then_domain`, `mix_checked_after_the_case_rule`, `mix_domain_then_range`
  - `M3b` mix: reported at the wrong column: killed by 12 test(s), e.g. `mix_both_sizes_then_domain`, `mix_checked_after_the_case_rule`, `mix_domain_then_range`
  - `M4a` mix: both sizes left out of the Resolve set (DOMAIN_* with a shaper): killed by 1 test(s), e.g. `mix_both_sizes_then_domain`
  - `M4b` mix: the second size keyword does not complete it: killed by 5 test(s), e.g. `mix_domain_then_second_size`, `parse_matches_manifest`, `parse_matches_manifest_red`
  - `M4c` mix: the first size keyword completes it: killed by 5 test(s), e.g. `domain_one_sided`, `mix_domain_then_second_size`, `mix_warned_once`
  - `M5` mix: DOMAIN_* values applied in a Resolve file: killed by 1 test(s), e.g. `mix_domain_values_ignored`
  - `M6` mix: the inversion check runs on ignored DOMAIN_* values: killed by 1 test(s), e.g. `mix_domain_values_ignored`
  - `M7` mix: DOMAIN_* values not converted in a Resolve file: killed by 1 test(s), e.g. `mix_domain_value_still_converted`
  - `M8` mix: checked before the repeat rule: **SURVIVED**
  - `M9` mix: checked after the values: killed by 1 test(s), e.g. `mix_domain_value_still_converted`
  - `M10` mix: fires on every Resolve keyword even with no DOMAIN_*: killed by 34 test(s), e.g. `detect_each_resolve_keyword`, `keyword_after_data_does_not_change_dialect`, `mix_checked_after_the_case_rule`
  - `R1` ranges: three values accepted per channel: killed by 32 test(s), e.g. `detect_each_resolve_keyword`, `keyword_after_data_does_not_change_dialect`, `mix_checked_after_the_case_rule`
  - `R2` ranges: the 1D range applied to the 3D table and the reverse: killed by 12 test(s), e.g. `mix_domain_then_range`, `mix_domain_values_ignored`, `mix_range_then_domain`
  - `R2b` ranges: the shaper takes the 3D range only: killed by 6 test(s), e.g. `other_tiers_parse`, `parsed_tables_are_exact`, `range_1d_on_d1`
  - `R2c` ranges: the lut takes the 1D range only: killed by 10 test(s), e.g. `mix_domain_then_range`, `mix_domain_values_ignored`, `mix_range_then_domain`
  - `R3a` ranges: inverted check positioned at lo: killed by 6 test(s), e.g. `parse_matches_pinned_outcomes`, `pinned_classes_match_manifest_red`, `range_equal_bounds`
  - `R3b` ranges: inverted check positioned at the keyword: killed by 6 test(s), e.g. `parse_matches_pinned_outcomes`, `pinned_classes_match_manifest_red`, `range_equal_bounds`
  - `R3c` ranges: inverted check on the wrong line: killed by 6 test(s), e.g. `parse_matches_pinned_outcomes`, `pinned_classes_match_manifest_red`, `range_equal_bounds`
  - `R4` ranges: never checked (ignored): killed by 8 test(s), e.g. `parse_matches_manifest`, `parse_matches_manifest_red`, `parse_matches_pinned_outcomes`
  - `R6` ranges: equal bounds accepted: killed by 2 test(s), e.g. `range_equal_bounds`, `range_inverted_even_if_unused`
  - `R7a` ranges: a 3D range before the size keyword ignored: killed by 4 test(s), e.g. `detect_each_resolve_keyword`, `range_before_size`, `unused_3d_range_on_d1`
  - `R7b` ranges: a 1D range before the size keyword ignored: killed by 10 test(s), e.g. `detect_each_resolve_keyword`, `parse_matches_manifest`, `parse_matches_manifest_red`
  - `R8` ranges: lo and hi swapped (hi first): killed by 31 test(s), e.g. `detect_each_resolve_keyword`, `keyword_after_data_does_not_change_dialect`, `mix_checked_after_the_case_rule`
  - `R9` ranges: one channel only: killed by 10 test(s), e.g. `mix_domain_then_range`, `mix_domain_values_ignored`, `mix_range_then_domain`
  - `U1` unused: silently ignored: killed by 10 test(s), e.g. `detect_each_resolve_keyword`, `parse_matches_manifest`, `parse_matches_manifest_red`
  - `U3` unused: reported at the first data row: killed by 8 test(s), e.g. `detect_each_resolve_keyword`, `parse_matches_pinned_outcomes`, `pinned_classes_match_manifest_red`
  - `U3b` unused: reported at the wrong column: killed by 8 test(s), e.g. `detect_each_resolve_keyword`, `parse_matches_pinned_outcomes`, `pinned_classes_match_manifest_red`
  - `U4` unused: a shaped file's ranges treated as unused: killed by 9 test(s), e.g. `other_tiers_parse`, `parse_matches_manifest`, `parse_matches_manifest_red`
  - `U4b` unused: the 3D range never unused: killed by 3 test(s), e.g. `detect_each_resolve_keyword`, `unused_3d_range_on_d1`, `unused_range_position_is_the_keyword`
  - `U4c` unused: the 1D range never unused: killed by 9 test(s), e.g. `detect_each_resolve_keyword`, `parse_matches_manifest`, `parse_matches_manifest_red`
  - `U5` unused: judged before the missing-size check: killed by 1 test(s), e.g. `unused_range_is_judged_when_the_header_ends`
  - `T1` rule table: DialectMix lenient is an error: killed by 16 test(s), e.g. `mix_both_sizes_then_domain`, `mix_checked_after_the_case_rule`, `mix_domain_then_range`
  - `T2` rule table: DialectMix strict is a warning: killed by 13 test(s), e.g. `mix_both_sizes_then_domain`, `mix_domain_then_range`, `mix_domain_then_second_size`
  - `T3` rule table: UnusedRange lenient is an error: killed by 14 test(s), e.g. `detect_each_resolve_keyword`, `mix_domain_then_range`, `mix_range_then_domain`
  - `T4` rule table: UnusedRange strict is a warning: killed by 11 test(s), e.g. `detect_each_resolve_keyword`, `rule_table_rows`, `parse_matches_manifest`
  - `T5` rule table: UnusedRange lenient accepts silently: killed by 11 test(s), e.g. `detect_each_resolve_keyword`, `rule_table_rows`, `parse_matches_manifest`
  - `T6` rule table: DialectMix lenient accepts silently: killed by 13 test(s), e.g. `mix_both_sizes_then_domain`, `mix_checked_after_the_case_rule`, `mix_domain_then_range`
  - `T7` rule table: DialectMix warns as UnusedRange: killed by 13 test(s), e.g. `mix_both_sizes_then_domain`, `mix_checked_after_the_case_rule`, `mix_domain_then_range`
  - `V1` video flags: a value accepted: killed by 1 test(s), e.g. `video_flag_with_value_is_value_count`
  - `V2` video flags: input and output swapped: killed by 3 test(s), e.g. `resolve_keyword_token_must_be_whole`, `video_flag_any_case`, `video_flags_set_fields`
  - `V3` video flags: output flag shares the input flag (repeat): killed by 9 test(s), e.g. `mix_warned_once`, `parse_matches_manifest`, `parse_matches_manifest_red`
  - `V4` video flags: both always false: killed by 4 test(s), e.g. `parsed_tables_are_exact`, `resolve_keyword_token_must_be_whole`, `video_flag_any_case`
  - `V5` video flags: input always true: killed by 11 test(s), e.g. `detect_both_sizes`, `keyword_after_data_does_not_change_dialect`, `keyword_after_the_first_data_row_does_not_change_dialect`
  - `V6` video flags: output always true: killed by 11 test(s), e.g. `detect_both_sizes`, `keyword_after_data_does_not_change_dialect`, `keyword_after_the_first_data_row_does_not_change_dialect`
  - `S1` shaper: 3D rows first when LUT_3D_SIZE precedes LUT_1D_SIZE: killed by 10 test(s), e.g. `detect_both_sizes`, `mix_both_sizes_then_domain`, `mix_domain_then_second_size`
  - `S2` shaper: expected is N3^3 only: killed by 23 test(s), e.g. `detect_both_sizes`, `keyword_between_shaper_and_lut_rows`, `mix_both_sizes_then_domain`
  - `S3a` shaper: too few always at LUT_3D_SIZE: killed by 5 test(s), e.g. `second_size_keyword_is_not_a_repeat`, `shaper_limits_each_size`, `shaper_row_count_total`
  - `S3b` shaper: too few always at LUT_1D_SIZE: killed by 5 test(s), e.g. `parse_matches_pinned_outcomes`, `pinned_classes_match_manifest_red`, `shaper_row_count_total`
  - `S3c` shaper: boundary found == N1 blames the 1D size: killed by 1 test(s), e.g. `shaper_too_few_at_boundary`
  - `S3d` shaper: boundary found == N1 - 1 blames the 3D size: killed by 2 test(s), e.g. `shaper_too_few_at_boundary`, `shaper_too_few_in_shaper_points_at_1d_size`
  - `S4` shaper: the second size keyword treated as a repeat: killed by 23 test(s), e.g. `detect_both_sizes`, `keyword_between_shaper_and_lut_rows`, `mix_both_sizes_then_domain`
  - `S5a` shaper: 1D size checked with the 3D limit: killed by 36 test(s), e.g. `body_1d`, `detect_both_sizes`, `detect_each_resolve_keyword`
  - `S5b` shaper: 3D size checked with the 1D limit: killed by 88 test(s), e.g. `body_3d_red_fastest`, `comment_boundary`, `comment_text_verbatim`
  - `S6` shaper: the lut takes the shaper domain: killed by 4 test(s), e.g. `other_tiers_parse`, `parsed_tables_are_exact`, `range_before_size`
  - `S7` shaper: the shaper takes the lut domain: killed by 4 test(s), e.g. `other_tiers_parse`, `parsed_tables_are_exact`, `range_before_size`
  - `S8` shaper: shaper errors reported at the 3D size: **SURVIVED**
  - `S9` shaper: too many rows reported at the size instead of the extra row: killed by 8 test(s), e.g. `later_strict_error_wins_over_row_count`, `parse_matches_pinned_outcomes`, `pinned_classes_match_manifest_red`
  - `K1` tokens: keyword matched as a prefix: killed by 5 test(s), e.g. `parse::keyword::tests::near_misses_are_not_keywords`, `parse::lines::tests::title_must_be_a_whole_token`, `parse::lines::tests::title_rule_is_only_for_the_title_keyword`
  - `K2` tokens: Resolve keywords require exact upper case: killed by 2 test(s), e.g. `range_repeated`, `video_flag_any_case`
  - `K3` tokens: flag keywords not recognised: killed by 15 test(s), e.g. `detect_each_resolve_keyword`, `mix_domain_then_range`, `mix_domain_values_ignored`
  - `X1` removal: any path still failing a Resolve keyword: killed by 15 test(s), e.g. `detect_each_resolve_keyword`, `mix_domain_then_range`, `mix_domain_values_ignored`
  - `R5` ranges: checked when the header ends, for used tables only: killed by 2 test(s), e.g. `range_inverted_checked_on_its_line`, `range_inverted_even_if_unused`
  - `R5b` ranges: checked when the header ends, for every range: killed by 1 test(s), e.g. `range_inverted_checked_on_its_line`
  - `R10` ranges: the 3D range shares the 1D range repeat flag: killed by 8 test(s), e.g. `parse_matches_manifest`, `parse_matches_manifest_red`, `parse_matches_pinned_outcomes`
  - `R11` ranges: the 1D range shares the 3D range repeat flag: killed by 8 test(s), e.g. `parse_matches_manifest`, `parse_matches_manifest_red`, `parse_matches_pinned_outcomes`
  - `M12a` mix: a DOMAIN_* line after only LUT_1D_INPUT_RANGE is no mix: killed by 2 test(s), e.g. `mix_range_then_domain`, `rule_table_new_rows`
  - `M12b` mix: a DOMAIN_* line after only LUT_3D_INPUT_RANGE is no mix: killed by 7 test(s), e.g. `mix_checked_after_the_case_rule`, `mix_domain_value_still_converted`, `mix_domain_values_ignored`
  - `M12c` mix: a DOMAIN_* line after only LUT_IN_VIDEO_RANGE is no mix: killed by 1 test(s), e.g. `mix_range_then_domain`
  - `M12d` mix: a DOMAIN_* line after only LUT_OUT_VIDEO_RANGE is no mix: killed by 1 test(s), e.g. `mix_range_then_domain`
  - `M13a` mix: LUT_1D_INPUT_RANGE after DOMAIN_* is no mix: killed by 1 test(s), e.g. `mix_domain_then_range`
  - `M13b` mix: LUT_3D_INPUT_RANGE after DOMAIN_* is no mix: killed by 6 test(s), e.g. `mix_domain_then_range`, `mix_domain_values_ignored`, `parse_matches_manifest`
  - `M13c` mix: LUT_IN_VIDEO_RANGE after DOMAIN_* is no mix: killed by 3 test(s), e.g. `mix_domain_then_range`, `mix_domain_values_ignored`, `mix_warned_once`
  - `M13d` mix: LUT_OUT_VIDEO_RANGE after DOMAIN_* is no mix: killed by 2 test(s), e.g. `mix_domain_then_range`, `mix_domain_values_ignored`
  - `M14` mix: DOMAIN_MAX alone does not count as the Adobe side: killed by 2 test(s), e.g. `mix_domain_then_range`, `mix_domain_then_second_size`
  - `M15` mix: DOMAIN_MIN alone does not count as the Adobe side: killed by 3 test(s), e.g. `mix_domain_then_range`, `mix_domain_then_second_size`, `mix_domain_values_ignored`
  - Equivalent, and why:
    - `M8` (the mix check placed before the repeat check): a line that is both a repeat and completes a mix cannot exist, because the first occurrence of a keyword is the line that completes the mix. A repeat on a later line of a mixed header gives the same lenient result (the mix warning is deduplicated, then `RepeatedKeyword`), and strict mode has already stopped at the first mix.
    - `S8` (a shaper table-constructor error positioned at the 3D size): `Lut1d::from_table` cannot fail for input that reaches it (size range and the limit were checked by `declared_1d_rows`, the length equals the declared count, and `parse_number` never yields a non-finite value). The error is mapped, not trusted, and cannot be produced by a real file.
  - Tests added because of the mutant pass (before the run): `keyword_after_the_first_data_row_does_not_change_dialect` and `resolve_keyword_token_must_be_whole`.
  - The first form of `R5` (range checked at the end of the header) did not compile (`DomainError` is not `Copy`); it was redone storing the bounds and is counted once.
- **Follow-up work identified:**
  - `ParseOptions` and the limits are unchanged. A Resolve file with a very large shaper plus a 3D table is bounded by each size's own limit only (`max_1d_size` and `max_3d_size`); SPEC-010 may want a combined limit.
  - OCIO's Resolve reader rejects comments after the header; no rule here (decision 4 in the design PR). The tier-1 `comments.cube` row stays accepted.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The one ambiguity was the name `rule_table_new_rows` (two places, two meanings), and the strict-mode outcome of `DOMAIN_MIN 0 nan 0` in a Resolve header: the spec says `BadNumber`, but the order (the mix rule before the values) makes strict give `Strict(DialectMix)` and only lenient give `BadNumber`. I wrote the test for the order and recorded both.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. A table of the exact token columns for each keyword in the spec's pinned rows would have saved some hand counting (they all came out right).

3. **If you did this task again, what would you do differently?**
   — Write the mutant runner before the tests, so each "X before Y" test could be checked against its order mutant as it was written, rather than in one pass at the end.

4. **Which kind of context problem was the worst one above?**
   — none
