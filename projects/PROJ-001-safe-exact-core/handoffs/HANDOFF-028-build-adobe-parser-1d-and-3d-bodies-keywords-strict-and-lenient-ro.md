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
  id: HANDOFF-028
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-008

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
  agent: claude-sonnet-5-5         # message.model in the transcript
  verdict: null                    # verify handoffs only
  basis: transcript
  tokens_total: 24571092           # input 184 + cache creation 373020 + cache read 24041676 + output 156212 over 91 messages, a floor
  estimated_usd: null              # no list rates for claude-sonnet-5-5 in the repo; not invented
  duration_minutes: 130
  branch: feat/spec-008-adobe-parser
  pr: 44
  completed_at: 2026-12-04
  notes: "Floor: this agent's own subagent transcript, messages deduplicated by message.id with the largest output_tokens each, measured before the handback commit, the push and the CI wait. No sub-agents were spawned."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-028: Adobe parser: 1D and 3D bodies, keywords, strict and lenient rows, `Cube` construction, corpus manifest check

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-008` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-008-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md` (read "Behaviour", the pinned outcomes table and "Nearest wrong behaviour" twice)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-008-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md` — this repo's test
  framework, lint quirks, runtime globals and gotchas. Read it; it exists so a
  cold agent doesn't rediscover them (DEC-004 rule 5).

### Decisions that apply

- `DEC-005` — every reader rule, the number grammar and the size limits. Do not edit it; contradictions go to `guidance/questions.yaml` and the handback.
- `DEC-004` — `Cube` and `Body`, validated tables with private fields; the spec settles `Cube`'s visibility (`#[non_exhaustive]`, public fields, `Cube::new`).
- `DEC-003` — panic lints are deny-level outside tests; use `get`, iterators and `checked_*`.
- `DEC-009` — the corpus manifest is the oracle for reader outcomes; every comparison is shown red.
- `DEC-010` — the fuzz target arrives in SPEC-010; keep `parse` callable on arbitrary bytes.
- `DEC-011` — public-friendly content.
- `DEC-012` — tests run on the MSRV toolchain and under wasmtime (`tests/parse.rs` must not read files).

### Constraints that apply

- `no-unsafe-no-panics` — no `unsafe`, no panic path; sizes checked before allocation.
- `zero-runtime-dependencies` — none, dev-dependencies included.
- `test-before-implementation` — write the failing tests first and watch them fail.
- `oracles-shown-red` — each new rule-table row mutated once; the manifest comparison shown red.
- `public-friendly-content`.

### Prior related work

- `HANDOFF-022` to `HANDOFF-027` and SPEC-007 (`specs/done/`) — the reader core this builds on; its reflection explains why token ends and rule owners are spelled out in this spec.
- SPEC-005 — the corpus generator, the manifest and the check-function pattern in `tests/corpus.rs`.
- PRs #40 to #42 (SPEC-007 build, verify records, ship).

## Expected Deliverables

- Code changes implementing SPEC-008's Acceptance Criteria.
- All failing tests in SPEC-008 now passing, the pinned outcomes table first.
- The "Nearest wrong behaviour" mutants run by you, each listed in the handback with the test that killed it or why it is equivalent.
- A PR against `main` from branch `feat/spec-008-adobe-parser`.
- PR description from `just pr-body SPEC-008 build`: it fills this
  handoff ID, the spec, stage and project IDs, the referenced and new
  `DEC-*`, and the constraints the diff touches (tick the ones you checked).

## Out of Scope

- The Resolve dialect (`*_INPUT_RANGE`, shaper, video-range flags, `dialect`): SPEC-009. Refuse it with `Unsupported` exactly as the spec says.
- The final error taxonomy, security fixtures, the fuzz target, caps on comments or unknown keywords: SPEC-010.
- The writer and encoding metadata: SPEC-011, SPEC-012.
- Any edit to DEC-004, DEC-005, the corpus files, or any manifest cell other than the two notes the spec names.
- Matching OpenColorIO where it disagrees.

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

- **Branch / PR:** `feat/spec-008-adobe-parser`, #44
- **Completed at:** 2026-12-04
- **All acceptance criteria met?** yes. Every pinned row held on the committed bytes (no stop needed); the manifest comparison, the pinned table, the exact-table checks and the other tiers pass on the host, MSRV 1.90 and wasm (`tests/parse.rs` and `tests/parse_core.rs` ran under wasmtime; `tests/corpus.rs` is host-only); `just gates`, `just validate` and `just cost-audit` pass.
- **For `verify`:** not applicable.

### Cost self-report

- **Tokens (total):** 24571092 (input 184 + cache creation 373020 + cache read 24041676 + output 156212 over 91 messages, a floor)
- **Estimated USD:** null (no list rates for the model in the repo)
- **Duration (minutes):** about 130
- **Source of the number:** harness transcript, measured per docs/cost-tracking.md; a floor (measured before the final commit and CI)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - None in behaviour. Test-side additions beyond the named tests: `keywords_and_values_split_on_tabs`, `title_curly_quotes_are_text`, `title_token_must_be_whole`, `keyword_between_rows`, `warnings_in_order_first_seen`, `declared_count_is_not_reserved`, `never_panics_on_a_header_followed_by_each_byte_pair`, and `sizes_are_returned_with_the_rows` in `limits.rs`.
  - `is_padding` in `lines.rs` became `pub` so the reader can find where a `TITLE` rest starts.
  - `NonFinite` and `SpanNotFinite` from `Domain::new`, and the three `TableError` mappings, are written as the spec says and untested (accepted residue).
  - `Rule::DomainInverted` goes through `decide` with the real sink, so a table edit that turned it into a warning would be visible.
- **Follow-up work identified:** none new. SPEC-009 removes `Unsupported` and adds `Body::Shaped`; SPEC-010 owns caps on comments and unknown keywords (each is a few dozen bytes per input line).

### Mutants (run by the builder; each restored after its run; 128 mutants, 124 killed, 4 survivors)

Each entry lists the first test that failed. Families: words as numbers (W), unknown keywords (U), Resolve keywords and second size (R), repeat (P), keyword-line order (O), `TITLE` (T), comments (C), value counts (V), domain (D), missing size and end of input (M), row count (Rc), keyword after data (K), streaming (S), size tokens (Z), manifest comparison (X), rule-table rows (RT, each row mutated in both columns where it has a difference).

  - `W1-all-letter-first-are-keywords`: nan_row_in_header_and_after_data
  - `W2-case-sensitive`: number_words_any_case
  - `W3-prefix-match`: number_word_must_be_whole_token
  - `W4-only-after-data`: nan_row_in_header_and_after_data
  - `W5-only-in-header`: nan_row_in_header_and_after_data
  - `W6-infinity-missing`: number_words_any_case
  - `W7-nan-missing`: nan_row_in_header_and_after_data
  - `U1-key-uppercased`: number_word_must_be_whole_token
  - `U2-rest-keeps-leading-space`: keywords_and_values_split_on_tabs
  - `U3-inner-spacing-collapsed`: unknown_keyword_key_and_rest
  - `U4-second-unknown-dropped`: unknown_keywords_all_kept_one_warning
  - `U4b-repeated-unknown-dropped`: unknown_keywords_all_kept_one_warning
  - `U5-warning-once-per-keyword`: unknown_keywords_all_kept_one_warning
  - `U6-repeat-rule-on-unknown`: unknown_keywords_all_kept_one_warning
  - `U7-unknown-kept-in-strict-column-swap`: keywords_and_values_split_on_tabs
  - `U8-unknown-not-kept`: keywords_and_values_split_on_tabs
  - `U9-key-column-at-rest`: number_word_must_be_whole_token
  - `R1-resolve-as-unknown-lenient`: other_tiers_parse
  - `R2-second-size-as-repeat`: second_size_keyword_unsupported
  - `R2b-second-size-3d-as-repeat`: parse_matches_manifest
  - `R3-resolve-after-data-unsupported`: resolve_keyword_after_data_is_keyword_after_data
  - `R4-resolve-accepted-in-strict-only-unsupported-lenient`: other_tiers_parse
  - `R5-second-size-accepted`: second_size_keyword_unsupported
  - `R6-resolve-column-off`: other_tiers_parse
  - `P1-case-sensitive-repeat`: case_rule_before_repeat
  - `P2-reported-on-previous-line`: case_rule_before_repeat
  - `P2b-reported-at-column-1`: repeat_reported_at_second
  - `P3-size-repeat-allowed`: case_rule_before_repeat
  - `P3b-domain-repeat-allowed`: repeat_any_case
  - `P4-title-exempt`: repeat_any_case
  - `P5-domain-min-exempt`: repeat_any_case
  - `P6-size1d-exempt`: repeat_same_value
  - `P7-repeat-strict-only`: case_rule_before_repeat
  - `O1-repeat-before-case`: case_rule_before_repeat
  - `O2-values-before-repeat`: repeat_before_value
  - `O3-case-rule-skipped-in-strict`: case_rule_before_repeat
  - `O4-resolve-before-case`: resolve_keywords_unsupported
  - `T1-last-closing-quote`: title_trailing_text
  - `T2-interior-trimmed`: title_quoted_keeps_inner_text
  - `T3-empty-quotes-none`: title_empty_quotes
  - `T4-bare-title-none`: title_bare
  - `T4b-bare-title-error`: title_bare
  - `T4c-bare-title-column`: title_bare
  - `T5-trailing-column-at-quote`: title_trailing_hash_text
  - `T5b-trailing-column-after-quote`: title_trailing_hash_text
  - `T6-trailing-text-kept`: title_trailing_hash_text
  - `T7-unterminated-keeps-quote`: title_unterminated
  - `T7b-unterminated-column-after-quote`: title_unterminated
  - `T8-single-quote-accepted`: title_single_quote_is_text
  - `T9-fixed-offset-after-title`: title_after_tab
  - `T10-unquoted-column-at-line-start`: parse_matches_pinned_outcomes
  - `T11-unquoted-verbatim-trimmed`: parsed_tables_are_exact
  - `T12-trailing-text-no-warning`: title_trailing_hash_text
  - `T13-trailing-padding-counted-as-text`: SURVIVED (equivalent, see below)
  - `C1-comments-kept-after-data`: comment_boundary
  - `C1b-comments-dropped-after-size`: comment_boundary
  - `C2-hash-kept`: comment_boundary
  - `C3-leading-space-stripped`: comment_boundary
  - `C4-trailing-space-stripped`: comment_text_verbatim
  - `C5-trailing-comment-in-content`: later_strict_error_wins_over_row_count
  - `C6-indented-comment-includes-indent`: indented_comment_text
  - `C7-comments-not-kept`: comment_boundary
  - `V1-count-error-at-line-start`: bad_number_in_extra_row_wins
  - `V1b-count-error-always-past-end`: bad_number_in_extra_row_wins
  - `V2-found-capped`: value_count_domain
  - `V3-count-before-values`: value_left_to_right
  - `V4-size-token-grammar-accepts-dot`: parse::limits::tests::size_token_forms
  - `V5-extra-tokens-ignored`: bad_number_in_extra_row_wins
  - `V6-fewer-tokens-padded`: bad_number_in_extra_row_wins
  - `V8-column-of-count-error-for-keyword-line`: data_before_size
  - `D1-domain-checked-per-line`: data_before_size
  - `D2-always-max-line`: domain_max_then_min
  - `D3-always-min-line`: domain_equal_bounds
  - `D3b-later-line-ties-to-min`: SURVIVED (equivalent, see below)
  - `D4-channel-column-off-by-one`: domain_checked_before_row_count
  - `D4b-channel-value-off-by-one`: domain_checked_before_row_count
  - `D5-default-min`: body_1d
  - `D5b-default-max`: body_1d
  - `D6-domain-after-data-applied`: domain_after_data_ignored
  - `D7-domain-ignored-for-1d`: domain_on_1d
  - `D8-equal-bounds-accepted`: domain_cases_table
  - `D9-domain-check-skipped`: domain_checked_before_row_count
  - `D10-domain-checked-after-row-count`: domain_checked_before_row_count
  - `D11-nonfinite-position`: domain_checked_before_row_count
  - `M1-data-before-size-accepted`: data_before_size
  - `M1b-missing-size-at-line-start`: bom_only
  - `M2-end-column-plus-one`: bom_only
  - `M2b-end-column-minus-one`: bom_only
  - `M2c-end-line-after-terminator`: comments_only
  - `M2d-end-line-no-terminator`: bom_only
  - `M3-missing-size-at-first-token-ignores-padding`: data_before_size
  - `Rc1-3d-rows-not-cubed`: body_3d_red_fastest
  - `Rc2-too-many-at-last-row`: rows_extra_at_first_extra
  - `Rc2b-too-many-at-end-of-input`: later_strict_error_wins_over_row_count
  - `Rc3-too-few-at-end-of-input`: declared_count_is_not_reserved
  - `Rc3b-too-few-at-size-keyword`: declared_count_is_not_reserved
  - `Rc4-found-counts-stored-only`: later_strict_error_wins_over_row_count
  - `Rc5-count-reported-before-later-bad-number`: bad_number_in_extra_row_wins
  - `Rc6-extra-rows-stored`: SURVIVED (equivalent, see below)
  - `Rc7-reserve-declared-up-front`: SURVIVED (equivalent, see below)
  - `Rc8-row-count-checked-when-strict-only`: later_strict_error_wins_over_row_count
  - `Rc9-1d-row-count-off-by-one`: body_1d
  - `K2-case-rule-on-ignored-line`: keyword_after_data_skips_case_rule
  - `K3-only-known-keywords-after-data`: keyword_after_data_ignored
  - `K4-reported-per-line`: domain_after_data_ignored
  - `K5-after-data-column`: unknown_keyword_after_data
  - `K6-title-after-data-stored`: keyword_after_data_ignored
  - `S1-scan-everything-first`: errors_in_file_order
  - `S2-scanner-continues-after-error`: parse::lines::tests::scanner_streams
  - `S2b-scanner-continues-after-bom-error`: parse::lines::tests::scanner_streams
  - `S3-warnings-lost-on-error-not-relevant-order`: bom_only
  - `Z1-ten-digit-cap-kept`: parse::limits::tests::refusals_3d
  - `Z2-leading-zeros-counted-in-value`: parse::limits::tests::refusals_3d
  - `X1-unsupported-never-returned-for-shaper`: second_size_keyword_unsupported
  - `RT-UnknownKeyword`: number_word_must_be_whole_token
  - `RT-UnquotedTitle`: parse::diag::tests::rule_table_new_rows
  - `RT-TitleTrailingText`: parse::diag::tests::rule_table_new_rows
  - `RT-KeywordAfterData`: domain_after_data_ignored
  - `RT-RepeatedKeyword`: case_rule_before_repeat
  - `RT-RowCount`: later_strict_error_wins_over_row_count
  - `RT-DomainInverted`: domain_checked_before_row_count
  - `RT-RepeatedKeyword-strict`: errors_in_file_order
  - `RT-RowCount-strict`: parse::diag::tests::rule_table_new_rows
  - `RT-DomainInverted-strict`: domain_checked_before_row_count
  - `RT-UnknownKeyword-lenient`: number_word_must_be_whole_token
  - `RT-UnquotedTitle-lenient`: parse::diag::tests::rule_table_new_rows
  - `RT-TitleTrailingText-lenient`: parse::diag::tests::rule_table_new_rows
  - `RT-KeywordAfterData-lenient`: domain_after_data_ignored

Survivors, all equivalent or code-review items:

- `T13-trailing-padding-counted-as-text`: equivalent. The scanner trims trailing spaces and tabs from a `TITLE` line, so the bytes after the closing quote never end in padding and `padding < after.len()` equals `!after.is_empty()`.
- `D3b-later-line-ties-to-min`: equivalent. `DOMAIN_MIN` and `DOMAIN_MAX` are each on their own line (a repeat is an error), so their line numbers never tie.
- `Rc6-extra-rows-stored`: equivalent in output. The row-count error is decided at the end of input before the table is built, so stored extra rows never reach a `Lut`; only memory differs. The `with_capacity` bound and the "rows past the count are only counted" rule are the guard, checked by reading `data_row`.
- `Rc7-reserve-declared-up-front`: the spec's "code review" item. The output is identical; `declared_count_is_not_reserved` documents the case (a short file that declares 65^3 rows) and the `reserve` line is `Vec::with_capacity(declared.min(room))`.

Spec items with no mutant able to change the output: "a trailing comment stored" cannot be written in the reader (the scanner's `Line` drops it); the nearest mutant, `C5` (the scanner hands the comment on in `content`), is killed.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Very little. The pinned table and the token-end table were enough to write every test before the parser. Two small calls: "the later of the two `DOMAIN_*` lines" for the inverted-domain position (each keyword is on its own line, so ties cannot happen), and which sink the domain rule uses (I passed the real one).

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. A note that `scan_lines` and the `__test_support` re-exports stay as they are would have saved a look.

3. **If you did this task again, what would you do differently?**
   — Write the mutant harness first and keep it in the build prompt: running 128 mutants took about 12 minutes once the harness existed, and writing the mutants as data caught two equivalent ones (T13, D3b) that I would otherwise have argued about.

4. **Which kind of context problem was the worst one above?**
   — none

### Rework 1 note (verify round 1)

Verify round 1 returned a punch list of missing tests; no parser code changed. Added to `tests/parse.rs`:

- `repeat_title_before_value` (`TITLE "a"` then `TITLE b`: `RepeatedKeyword` at (2,1), both modes). Mutant O4 (title quoting checked before the repeat) killed.
- `domain_checked_at_first_data_row` (inverted domain, then `nan 0 0`: `BadDomain` at (3,14), both modes). Mutant D12 (values converted before the header-end domain check) killed; `nan_row_in_header_and_after_data` also fails on it.
- `keyword_after_data_value_ignored` (`LUT_3D_SIZE 999` after the rows: only `KeywordAfterData (10,1)`, strict `Strict(KeywordAfterData)`). Mutant K8 (value converted on the ignored line) killed.
- `scanner_and_reader_rules_run_line_by_line` (warning order `UnknownKeyword (2,1)`, `NonAsciiText (3,6)`; and `RepeatedKeyword (2,1)` ahead of a non-ASCII byte on line 3). Mutant S3 (the next line scanned before the reader handles this one) killed.

Added to `tests/corpus.rs`: `pinned_classes_match_manifest_red` (a doctored manifest cell for `bom.cube` gives exactly one failure naming that file; the committed manifest is the control).

`just gates` (host, MSRV 1.90, wasm and the rest) passes. Tokens for this rework turn alone: 2,388,774 (input 14, cache creation 11,792, cache read 2,368,060, output 8,908, 6 messages), a floor measured before the final commit and push. `tokens_total` in the front-matter above still covers the original build turn; `cost.sessions` is left to `just handback-sync`.
