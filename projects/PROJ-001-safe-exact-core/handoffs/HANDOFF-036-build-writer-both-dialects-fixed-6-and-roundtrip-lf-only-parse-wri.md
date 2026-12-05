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
  id: HANDOFF-036
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-04
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-011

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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 53476691            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 62
  branch: feat/spec-011-writer
  pr: 56
  completed_at: 2026-12-05          # YYYY-MM-DD
  notes: "tokens_total is a floor: measured before the handback commit and the CI wait. estimated_usd is null because the list rates for claude-sonnet-5-5 are not in the repository. Basis: transcript, each message.id once, largest output_tokens."   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-036: Writer: both dialects, `Fixed(6)` and `RoundTrip`, LF only, `parse(write(c)) == c`, OCIO and ffmpeg load every written file, parse-write-parse fuzz target

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-011` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-011-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md`. Read these sections twice: "The format", "Refusals and their order", "The round-trip guarantee", "Nearest wrong behaviour" and "Failing Tests". The design-time probe results (the digits, the reader's text rules, and the OCIO and ffmpeg table) are measured facts. Do not re-derive them; STOP if you observe something different.
- **DEC-007:** `./decisions/DEC-007-writer-and-encoding-metadata.md`, the writer's contract.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-011-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-007`: one explicit dialect, LF only, byte-identical output, `Fixed(6)` and `RoundTrip`, errors instead of lossy collapse.
- `DEC-004` and `DEC-005`: `Cube`, `Body`, the dialects, the keywords and the number grammar.
- `DEC-006` and the constraint `numeric-contract-operations`: `src/write.rs` is on its path list.
- `DEC-009` and `DEC-013`: the oracle runs the tools, never reads them, and runs in native mode by default.
- `DEC-010` and `DEC-014`: the new fuzz target, its flags, and the fuzz crate's dependencies, which stay unchanged.
- `DEC-012`: every gate is one case of `ci/gates.sh`, shown red by `ci/gates-selftest.sh`.
- `DEC-003`: no `unsafe`, deny-level panic lints.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `numeric-contract-operations`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- SPEC-008 to SPEC-010 (`specs/done/`). The reader's rules are the arbiter of what the writer may emit.
- `fuzz/src/check.rs` already has `same_cube_bits`, `check_results` and a test-only parse stand-in. Reuse that pattern for `check_write`.
- The host has OCIO 2.6.0 and ffmpeg 9.0.2. The native oracle mode provisions the pinned versions (`oracle/native.sh`).

## Expected Deliverables

- Code implementing SPEC-011's Acceptance Criteria, with all of its Failing Tests passing.
- The golden file, generated once with `LUT_RS_BLESS=1` and checked by eye before it is committed.
- `tests/write_oracle.sh` and `--selftest` run in native mode, with their output in the handback.
- `just write-exhaustive` run once, with its count and failures in the handback.
- The fuzz gate run locally with `FUZZ_SECONDS=60` for all three targets, and the gate self-test run with `REQUIRE_ALL=1`.
- The "Nearest wrong behaviour" mutants, each listed in the handback with the test that killed it, or a reason it is equivalent.
- A PR against `main` from branch `feat/spec-011-writer`, with the description from `just pr-body SPEC-011 build`.

## Out of Scope

- The encoding comment and the `encoding` field (SPEC-012).
- `std::io::Write` streaming.
- Per-sample tool agreement (STAGE-003).
- New reader rules or `ParseOptions` fields.
- Any dependency, or a change to `deny.toml`.
- Editing DEC-007, DEC-010 or DEC-014. A contradiction goes to `guidance/questions.yaml` and the handback.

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

- **Branch / PR:** `feat/spec-011-writer`, https://github.com/jysf/lut-rs/pull/56
- **Completed at:** 2026-12-05
- **All acceptance criteria met?** Yes, with one item that only CI can show: `parse_write_parse` for 10 minutes in the `fuzz` job, and `golden_bytes_match` on x86_64 (it passes here on aarch64, on MSRV 1.90 and under wasmtime). See the PR's checks.
- **Test-first.** `write` started as a stub returning a fixed error; `tests/write.rs` then failed 49 of 53 (the 3 that passed were the error-type tests) and the `tests/properties.rs` additions failed 5, each for the stub's error. The writer was then built until they passed. No reader behaviour changed and no round trip failed on the current reader.

### Gates run here

- `cargo test --locked` on the host: 76 + 16 + 2 + 121 + 10 + 2 + 29 + 13 + 9 + 18 + 53 passed, 1 ignored (the exhaustive test).
- `./ci/gates.sh all` (fmt, clippy, test x3, msrv 1.90.0, nostd, wasm-build, wasm-test under wasmtime, deny, zero-deps): exit 0. `golden_bytes_match` passed on each of the host, MSRV and wasmtime.
- `just validate` and `just decisions-index --check`: pass.
- `FUZZ_SECONDS=60 ./ci/gates.sh fuzz` on nightly-2026-07-11 with cargo-fuzz 0.13.2: exit 0. `parse` 1,308,893 runs (21,457 exec/s), `parse_structured` 2,057,278 runs (33,725 exec/s), `parse_write_parse` 599,181 runs (9,822 exec/s), no crash, peak RSS 698, 628 and 547 MB; `memory_bound` clean.
- `REQUIRE_ALL=1 ./ci/gates-selftest.sh`: 29 passed, 0 failed, 0 skipped, including the new `fuzz-write` (fails with `write property failed: W1`).

### The exhaustive digits run

`just write-exhaustive` (release, 10 threads, each 16^3 cube written by `write` with `RoundTrip` and read back by `parse`, compared by bits): `exhaustive: 4192304006 values, 0 failures`, finished in 55.49 s.

### The write oracle (native mode: ffmpeg 9.0.2 built from the checksummed tarball, OpenColorIO 2.6.0 from the hashed wheel)

`tests/write_oracle.sh`, exit 0. Columns: file, tool, result, expected. All 26 match the spec's table; the TSV's quoted reasons are contained in the tools' own messages.

```
adobe_3d_identity_fixed6.cube	ocio	load	load
adobe_3d_identity_fixed6.cube	ffmpeg	load	load
adobe_3d_random_roundtrip.cube	ocio	load	load
adobe_3d_random_roundtrip.cube	ffmpeg	load	load
adobe_3d_domain_roundtrip.cube	ocio	load	load
adobe_3d_domain_roundtrip.cube	ffmpeg	load	load
adobe_3d_title_comments.cube	ocio	load	load
adobe_3d_title_comments.cube	ffmpeg	load	load
adobe_1d_identity_fixed6.cube	ocio	load	load
adobe_1d_identity_fixed6.cube	ffmpeg	load	load
adobe_1d_domain_roundtrip.cube	ocio	load	load
adobe_1d_domain_roundtrip.cube	ffmpeg	load	load
adobe_3d_extra.cube	ocio	reject	reject
adobe_3d_extra.cube	ffmpeg	reject	reject
resolve_1d_roundtrip.cube	ocio	load	load
resolve_1d_roundtrip.cube	ffmpeg	load	load
resolve_1d_title.cube	ocio	reject	reject
resolve_1d_title.cube	ffmpeg	load	load
resolve_3d_roundtrip.cube	ocio	load	load
resolve_3d_roundtrip.cube	ffmpeg	reject	reject
resolve_shaped_roundtrip.cube	ocio	load	load
resolve_shaped_roundtrip.cube	ffmpeg	reject	reject
resolve_3d_video_in.cube	ocio	reject	reject
resolve_3d_video_in.cube	ffmpeg	reject	reject
resolve_3d_video_out.cube	ocio	reject	reject
resolve_3d_video_out.cube	ffmpeg	reject	reject
```

`tests/write_oracle.sh --selftest`, exit 0:

```
selftest	control	exit 0	expected 0
selftest	fault-truncate	exit 1	expected 1
selftest	tool-missing	exit 2	expected 2
```

With `WRITE_ORACLE_FAULT=truncate`, 17 of 17 expected-`load` results become `reject` (0 survive), 9 of 9 expected-`reject` results are unchanged, and the exit is 1. With `ORACLE_HOST=1 ORACLE_PYTHON=/nonexistent/python3` the tools cannot run and the exit is 2, not a reject.

### The mutants

137 mutants, run by a script that applies one change, runs `cargo test --locked --test write --test properties` (or `tests/write_oracle.sh --selftest` for the script's), and restores: **133 killed, 4 marked equivalent, 0 surviving** (round 1; the equivalence claims for 3 of the 4 were wrong and are corrected in "Rework 1" below: 136 killed, 1 equivalent). 13 mutants were not killed on the first run, and are shown here in their final state: 4 are the equivalents below; 5 survived because the checker's tests did not isolate a condition (a real CR, a long line or a warning also made the reader complain, and the Fixed(6) case was 1e-5 off where a bound of 1e-5 still passes it), so `check_write_red_each_condition_alone` was added and that case moved to 1e-6; 4 had a bad patch and were rewritten.

Families: format lines and order; digits and precision; each refusal row (both directions of the extra-key class); the order rules (each as a swap or a move of two adjacent checks); the checker, too strict and too loose (W1 to W4, the shape of the text, the warnings, the Fixed bound); `same_cube_bits` fields; the cube generator's reach; the oracle script's fault, its reject rule and its expected column.

Round 1 called four pre-checks in `key_reason` equivalent. That was wrong for three of them (see "Rework 1"): only the empty-key one is equivalent.

The real writer fault asked for in the verify plan, trailing `Padding` not checked (`ref-rest-trailing-padding-unchecked`), is found by `write_properties_on_generated_cubes` (and `extra_rest_cases`) in `tests/properties.rs`.

  - `fmt-crlf-rows`: killed by check_write_red, write_properties_on_generated_files, write_properties_on_generated_cubes (+more)
  - `fmt-crlf-size`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, resolve_d1_and_d3_pinned (+more)
  - `fmt-crlf-comment`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, comment_249_accepted (+more)
  - `fmt-no-final-lf`: killed by check_write_red, write_properties_on_generated_files, write_properties_on_generated_cubes (+more)
  - `fmt-two-spaces`: killed by check_write_red, comments_are_written_exactly_and_lines_end_in_lf_only, adobe_3d_identity_roundtrip (+more)
  - `fmt-leading-space`: killed by adobe_3d_identity_roundtrip, line_order_comments_title_size_domain_extra_rows, resolve_d1_and_d3_pinned (+more)
  - `fmt-comment-space`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, comment_249_accepted (+more)
  - `fmt-domain-always-adobe`: killed by adobe_3d_identity_fixed6, adobe_3d_identity_roundtrip, extra_line_length (+more)
  - `fmt-domain-by-eq`: killed by write_properties_on_generated_cubes, negative_zero_in_unit_domain_is_written
  - `fmt-range-skipped-1d`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files, resolve_shaped_roundtrip
  - `fmt-range-skipped-3d`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files, resolve_shaped_roundtrip (+more)
  - `fmt-shaper-after-3d`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, resolve_per_channel_names_the_shaper_first (+more)
  - `fmt-domain-max-first`: killed by adobe_1d_domain_extra_fixed6, domain_uses_roundtrip_digits_under_fixed, line_order_comments_title_size_domain_extra_rows (+more)
  - `fmt-title-unquoted`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, line_order_comments_title_size_domain_extra_rows (+more)
  - `fmt-video-swapped`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, adobe_refuses_video_input (+more)
  - `fmt-video-out-dropped`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, adobe_refuses_video_output (+more)
  - `fmt-extra-before-size`: killed by adobe_1d_domain_extra_fixed6, extra_line_length, line_order_comments_title_size_domain_extra_rows
  - `fmt-extra-key-only-space`: killed by line_order_comments_title_size_domain_extra_rows
  - `fmt-sizes-hex`: killed by write_properties_on_generated_cubes, tier1_parse_write_parse
  - `num-exp-e`: killed by check_write_red, adobe_3d_identity_roundtrip, comments_are_written_exactly_and_lines_end_in_lf_only (+more)
  - `num-debug`: killed by check_write_red, adobe_3d_identity_roundtrip, comments_are_written_exactly_and_lines_end_in_lf_only (+more)
  - `num-fixed-on-domains`: killed by write_properties_on_generated_cubes, domain_uses_roundtrip_digits_under_fixed, resolve_d1_and_d3_pinned (+more)
  - `num-fixed-on-domain-lines`: killed by write_properties_on_generated_cubes, adobe_1d_domain_extra_fixed6, domain_uses_roundtrip_digits_under_fixed (+more)
  - `num-fixed-half-away`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, fixed_rounds_half_even (+more)
  - `num-fixed-decimals-off-by-one`: killed by check_write_red, adobe_3d_identity_fixed6, adobe_1d_domain_extra_fixed6 (+more)
  - `num-max-f32`: killed by write_properties_on_generated_cubes, domain_too_large_refused, domain_before_values (+more)
  - `num-max-ge`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files, domain_too_large_refused (+more)
  - `num-max-lt-1e36`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files, domain_too_large_refused (+more)
  - `num-value-sign`: killed by write_properties_on_generated_cubes, domain_too_large_refused, value_too_large_at_index_and_channel
  - `ref-precision-gt10`: killed by write_properties_on_generated_cubes, precision_before_dialect, precision_ten_refused
  - `ref-precision-unchecked`: killed by write_properties_on_generated_cubes, precision_ten_refused, precision_before_dialect
  - `ref-shaper-unchecked`: killed by write_properties_on_generated_cubes, dialect_before_text, adobe_refuses_shaper
  - `ref-video-input-only`: killed by write_properties_on_generated_cubes, adobe_refuses_video_output
  - `ref-video-output-only`: killed by write_properties_on_generated_cubes, dialect_before_text, adobe_refuses_video_input
  - `ref-comment-lf-only`: killed by write_properties_on_generated_cubes, comment_before_title, comment_line_break_refused
  - `ref-comment-cr-only`: killed by write_properties_on_generated_cubes, comment_line_break_refused, extra_before_values (+more)
  - `ref-comment-break-unchecked`: killed by write_properties_on_generated_cubes, comment_line_break_refused, comment_before_title (+more)
  - `ref-comment-long-unchecked`: killed by write_properties_on_generated_cubes, comment_before_title, comment_too_long_refused_at_250 (+more)
  - `ref-comment-long-off-by-one`: killed by write_properties_on_generated_cubes, comment_249_accepted, tier1_parse_write_parse
  - `ref-comment-long-lax`: killed by write_properties_on_generated_cubes, comment_too_long_refused_at_250, comment_before_title (+more)
  - `ref-comment-long-chars`: killed by comment_too_long_refused_at_250
  - `ref-comment-quote`: killed by write_properties_on_generated_cubes
  - `ref-title-quote-unchecked`: killed by write_properties_on_generated_cubes, title_before_range, title_quote_refused (+more)
  - `ref-title-break-unchecked`: killed by write_properties_on_generated_cubes, reasons_within_one_text_are_checked_in_order, title_line_break_refused
  - `ref-title-long-off-by-one`: killed by title_too_long
  - `ref-title-frame-7`: killed by write_properties_on_generated_cubes, title_too_long
  - `ref-title-hash`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files, line_order_comments_title_size_domain_extra_rows (+more)
  - `ref-perchannel-unchecked`: killed by write_properties_on_generated_cubes, range_before_extra, resolve_per_channel_names_the_shaper_first (+more)
  - `ref-perchannel-lo-only`: killed by write_properties_on_generated_cubes, resolve_per_channel_hi_refused
  - `ref-perchannel-hi-only`: killed by range_before_extra, resolve_negative_zero_mix_refused, resolve_per_channel_lo_refused (+more)
  - `ref-perchannel-by-eq`: killed by resolve_negative_zero_mix_refused
  - `ref-perchannel-also-adobe`: killed by write_properties_on_generated_files, write_properties_on_generated_cubes, domain_too_large_refused (+more)
  - `ref-domain-large-unchecked`: killed by write_properties_on_generated_cubes, domain_before_values, domain_too_large_refused (+more)
  - `ref-domain-large-hi-only`: killed by write_properties_on_generated_cubes, domain_too_large_refused
  - `ref-key-unchecked`: killed by write_properties_on_generated_cubes, extra_key_cases, extra_key_before_its_rest (+more)
  - `ref-key-upper-case-only`: killed by write_properties_on_generated_cubes, extra_key_cases
  - `ref-key-number-word-unchecked`: killed by write_properties_on_generated_cubes, extra_key_cases
  - `ref-key-known-unchecked`: killed by write_properties_on_generated_cubes, extra_key_cases
  - `ref-key-copied-class-quote`: killed by write_properties_on_generated_cubes, extra_key_cases, text_accepted_round_trips
  - `ref-key-copied-class-del`: killed by write_properties_on_generated_cubes, extra_key_cases
  - `ref-key-copied-class-underscore`: equivalent: the whole-key scan by the reader's own line scanner refuses `_FOO` anyway
  - `ref-key-copied-class-digit`: killed by reasons_within_one_text_are_checked_in_order
  - `ref-key-hash-unchecked`: equivalent: the scanner reads `FO#O` as the key `FO` plus a comment, so its content differs from the key and the key is refused
  - `ref-key-space-unchecked`: killed by write_properties_on_generated_cubes, extra_key_cases
  - `ref-key-tab-unchecked`: killed by extra_key_cases
  - `ref-key-lf-unchecked`: equivalent: the scanner ends the line at the LF, so the key is refused
  - `ref-key-empty-ok`: equivalent: an empty key starts no keyword line, so `starts_a_keyword` refuses it
  - `ref-key-nonascii-unchecked`: killed by write_properties_on_generated_cubes, extra_key_cases, reasons_within_one_text_are_checked_in_order
  - `ref-rest-break-unchecked`: killed by write_properties_on_generated_cubes, extra_key_before_its_rest, extra_rest_cases
  - `ref-rest-lf-only`: killed by write_properties_on_generated_cubes, extra_rest_cases
  - `ref-rest-hash-unchecked`: killed by write_properties_on_generated_cubes, extra_key_before_its_rest, extra_rest_cases
  - `ref-rest-padding-unchecked`: killed by write_properties_on_generated_cubes, extra_key_before_its_rest, extra_rest_cases
  - `ref-rest-trailing-padding-unchecked`: killed by write_properties_on_generated_cubes, extra_rest_cases
  - `ref-rest-leading-padding-unchecked`: killed by write_properties_on_generated_cubes, extra_key_before_its_rest, extra_rest_cases
  - `ref-rest-nonascii-unchecked`: killed by write_properties_on_generated_cubes, extra_key_before_its_rest, extra_rest_cases
  - `ref-extra-long-unchecked`: killed by write_properties_on_generated_cubes, extra_line_length
  - `ref-extra-long-off-by-one`: killed by write_properties_on_generated_cubes, extra_line_length
  - `ref-extra-long-always-separator`: killed by extra_line_length
  - `ref-extra-long-no-separator`: killed by write_properties_on_generated_cubes, extra_line_length
  - `ref-value-unchecked`: killed by write_properties_on_generated_cubes, shaper_value_reported_before_lut_value, value_too_large_at_index_and_channel
  - `ref-value-channel-off`: killed by write_properties_on_generated_cubes, shaper_value_reported_before_lut_value, value_too_large_at_index_and_channel
  - `ref-value-index-off`: killed by write_properties_on_generated_cubes, shaper_value_reported_before_lut_value, value_too_large_at_index_and_channel
  - `ref-value-table-lut3d`: killed by shaper_value_reported_before_lut_value, value_too_large_at_index_and_channel
  - `ord-precision-after-all`: killed by write_properties_on_generated_cubes, precision_before_dialect
  - `ord-precision-after-dialect`: killed by write_properties_on_generated_cubes, precision_before_dialect
  - `ord-dialect-after-text`: killed by write_properties_on_generated_cubes, dialect_before_text
  - `ord-dialect-after-comments`: killed by write_properties_on_generated_cubes, dialect_before_text
  - `ord-title-before-comments`: killed by write_properties_on_generated_cubes, comment_before_title
  - `ord-range-before-title`: killed by write_properties_on_generated_cubes, title_before_range
  - `ord-domain-before-perchannel`: killed by write_properties_on_generated_cubes, range_before_extra
  - `ord-extra-before-ranges`: killed by write_properties_on_generated_cubes, range_before_extra
  - `ord-extra-before-domain-large`: killed by write_properties_on_generated_cubes, range_before_extra
  - `ord-values-before-extra`: killed by write_properties_on_generated_cubes, extra_before_values
  - `ord-values-before-domain`: killed by write_properties_on_generated_cubes, extra_before_values, domain_before_values
  - `ord-values-before-text`: killed by write_properties_on_generated_cubes, domain_before_values, extra_before_values
  - `ord-values-first`: killed by write_properties_on_generated_cubes, domain_before_values, extra_before_values
  - `ord-shaper-after-video`: killed by write_properties_on_generated_cubes, dialect_before_text
  - `ord-title-break-before-quote`: killed by title_line_break_refused
  - `ord-comment-long-before-break`: killed by reasons_within_one_text_are_checked_in_order
  - `ord-extra-rest-before-key`: killed by write_properties_on_generated_cubes, extra_key_before_its_rest
  - `ord-extra-reversed`: killed by write_properties_on_generated_cubes, extra_key_before_its_rest
  - `ord-comments-reversed`: killed by write_properties_on_generated_cubes, comment_before_title
  - `ord-rest-hash-before-break`: killed by extra_key_before_its_rest
  - `ord-rest-padding-before-hash`: killed by extra_key_before_its_rest
  - `ord-rest-nonascii-before-padding`: killed by extra_key_before_its_rest
  - `ord-key-nonascii-before-shape`: killed by write_properties_on_generated_cubes, extra_key_cases, reasons_within_one_text_are_checked_in_order
  - `chk-too-strict-warnings`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files, tier1_parse_write_parse
  - `chk-too-strict-strict-mode`: killed by check_write_red, write_properties_on_generated_files, write_properties_on_generated_cubes (+more)
  - `chk-too-strict-fixed-bound`: killed by check_write_red, write_properties_on_generated_cubes, tier1_parse_write_parse (+more)
  - `chk-too-loose-fixed-bound`: killed by check_write_red
  - `chk-too-loose-w4`: killed by check_write_red
  - `chk-too-loose-w2-accept`: killed by check_write_red
  - `chk-too-loose-w2-reason`: killed by check_write_red
  - `chk-too-loose-w2-refuse`: killed by check_write_red
  - `chk-too-loose-no-cr`: killed by check_write_red_each_condition_alone
  - `chk-too-loose-no-lf`: killed by check_write_red_each_condition_alone, check_write_red
  - `chk-too-loose-no-long`: killed by check_write_red_each_condition_alone
  - `chk-too-loose-w1-bits`: killed by check_write_red
  - `chk-too-loose-w3-shape`: killed by check_write_red
  - `chk-too-loose-w3-values`: killed by check_write_red
  - `chk-too-loose-warnings`: killed by check_write_red_each_condition_alone
  - `chk-too-loose-lenient-warn-clean`: killed by check_write_red_each_condition_alone
  - `chk-expected-dialect-ignored`: killed by write_properties_on_generated_cubes
  - `chk-cmp-no-dialect`: killed by cube_comparison_is_bitwise_and_covers_every_field
  - `chk-cmp-no-video`: killed by cube_comparison_is_bitwise_and_covers_every_field
  - `chk-cmp-no-title`: killed by cube_comparison_is_bitwise_and_covers_every_field, the_check_refuses_results_the_parser_never_gives
  - `chk-cmp-no-comments`: killed by cube_comparison_is_bitwise_and_covers_every_field
  - `chk-cmp-no-extra`: killed by cube_comparison_is_bitwise_and_covers_every_field
  - `chk-oracle-copied-writer-key`: killed by write_properties_on_generated_cubes
  - `gen-never-too-large`: killed by cube_generator_reaches_every_choice, write_properties_on_generated_cubes
  - `gen-no-negative-zero`: killed by cube_generator_reaches_every_choice
  - `gen-no-fixed10`: killed by cube_generator_reaches_every_choice, write_properties_on_generated_cubes
  - `gen-no-dirty-texts`: killed by cube_generator_reaches_every_choice
  - `orc-fault-not-applied`: killed by selftest exit 1
  - `orc-reject-any-nonzero`: killed by selftest exit 1
  - `orc-expected-from-run`: killed by selftest exit 1
  - `orc-tool-missing-exit1`: killed by selftest exit 1

### Cost self-report

- **Tokens (total):** 53,476,691, a FLOOR: it was measured from this session's transcript before the handback commit and the CI wait, so the later steps are not in it.
- **Estimated USD:** null: the list rates for `claude-sonnet-5-5` are not in the repository.
- **Duration (minutes):** about 62.
- **Source of the number:** transcript (`subagents/agent-a7ad3f6a22ecf20ac.jsonl`), each `message.id` once, the largest `output_tokens`, input + cache creation + cache read + output. About 98 percent of it is cache reads.

### Drift and new artifacts

- **New decisions emitted:** none. `guidance/questions.yaml` was not touched.
- **Deviations from spec:**
  - `parse::reader` is now `pub(crate)` and `is_number_word` is `pub(crate)` (the writer reuses it instead of copying the number-word rule), and `MAX_MAGNITUDE` is re-exported by the doc-hidden `__test_support`. No reader behaviour changed.
  - `check_write(cube, dialect, precision)` has the signature in the spec; two more functions sit under it for the red tests and the fuzz fault hook: `check_write_with(.., tamper)` and the pure `check_write_results(cube, opts, first, second, lenient, strict)`.
  - `tests/write_oracle.tsv` has seven columns: the reason column of the spec is two (OCIO and ffmpeg), and the script checks that a reject's message contains the quoted text. The OCIO and ffmpeg messages carry a temporary path, which the script prints to stderr only.
  - A reject is told from "tool cannot run" by the harness message (`OCIO failed on`, `ffmpeg failed (exit`), because `oracle.py` exits 2 for both.
  - The golden generator is shared as `tests/support/golden.rs` by `tests/write.rs` and `examples/write_samples.rs`. The example also writes `corners.f32` and `image.rgb48le` (a 2x2 image: black, red, cyan, white) into the directory.
  - The cube generator draws a "clean" flag first, so about half of the cubes use only what the writer accepts; the other half reach every refusal. Both halves are counted by `cube_generator_reaches_every_choice`.
  - An extra key whose first byte is non-ASCII is `NotUnknownKeyword`, not `NonAscii` (the table's first row comes first); `FOÖ` is `NonAscii`. The spec's table order was followed; `tests/write.rs::reasons_within_one_text_are_checked_in_order` pins it.
  - `WriteError::ValueTooLarge` has `index: usize` and `channel: u8`; the `Display` texts are mine, pinned by `write_error_display_is_pinned`.
  - Extra tests beyond the list: `resolve_d1_and_d3_pinned`, `line_order_...`, `negative_zero_in_unit_domain_is_written`, `extra_line_length`, `reasons_within_one_text_are_checked_in_order`, `golden_file_reads_back_to_the_cube`, `check_write_red_each_condition_alone`, `explain_refusal_follows_the_spec_table`, `cube_generator_is_deterministic_and_small_for_short_input`.
  - `tests/corpus/README.md` has a short "Written files" section for the golden file.
- **Follow-up work identified:** none. SPEC-012 will add the encoding comment to `render` and to `explain_refusal`.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The checker's role was clear, but the spec left open how the oracle script tells a reject from a missing tool (both exit 2 in `oracle.py`), and the order of the non-ASCII and not-a-keyword reasons for a key such as `Ö`. The `W1` red cases are easy to write so that a second check (the reader's warnings) hides the one under test; the survivors showed it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `provenance-and-clean-room` applies to the path list but the spec has no provenance entry to write, since the tools are run and the format facts come from DEC-005 and DEC-007.

3. **If you did this task again, what would you do differently?**
   — Write the isolating red cases for the checker (`check_write_red_each_condition_alone`) at the same time as the first ones, and build the mutant script before the tests, so each condition has a test of its own from the start.

4. **Which kind of context problem was the worst one above?**
   — none

### Rework 1 (verify round 1 punch list at 1339ed8)

All three items were test gaps; `src/write.rs` is unchanged.

- **Item 1, the key's reason.** `reasons_within_one_text_are_checked_in_order` now pins `NotUnknownKeyword` (exact `WriteError`, Adobe, `RoundTrip`, `D3(identity(2))`) for `F#Ö`, `FÖ#`, `FÖ\n`, `FÖ\r`, `_Ö`, `FÖ ` and `FÖ\t`, and `NonAscii` for `TITLEÖx`. Those five keys (`F#Ö`, `FÖ#`, `FÖ\n`, `FÖ\r`, `_Ö`) are also in the cube generator's `EXTRA_KEYS`, so W2 meets them.
- **Corrected equivalents.** My round-1 claim that the `_`, `#` and LF pre-checks were equivalent was wrong: with a non-ASCII byte in the key, dropping them changes the reason from `NotUnknownKeyword` to `NonAscii`, because the whole-key scan only runs for ASCII keys. Only `ref-key-empty-ok` is equivalent (an empty key starts no keyword line). The CR pre-check had the same gap.
- **Item 2.** New selftest case `ffmpeg-missing`: `ORACLE_HOST=1 ORACLE_PYTHON=<native venv python> FFMPEG=/nonexistent/ffmpeg`, so `oracle.py` runs, exits 2 with "cannot run ffmpeg", and the script must exit 2. The hook is the harness's own `FFMPEG` variable (host mode); the venv python comes from `oracle/native.sh paths`.
- **Item 3.** New selftest case `wrong-reason`: runs the script against a doctored copy of the TSV (`Unsupported tag: 'TITLE'` changed to `'FOO'`) and expects exit 1. The test-only hook is `WRITE_ORACLE_TSV`, which names the TSV to read.
- **Notes.** `docs/api-contract.md` now says "one ulp of the value read back". The generator spoils a value in 1 cube in 64 (was 1 in 128: the draw is made only for the non-clean half). The text menu has long multi-byte texts (120 to 130 `é`, 240 to 260 bytes), counted as `text_len_multibyte:N`.
- **Selftest output (native):** control 0, fault-truncate 1, tool-missing 2, ffmpeg-missing 2, wrong-reason 1.
- **Mutants re-run against the new tests:**
  - killed: `ref-key-copied-class-underscore`, `ref-key-hash-unchecked`, `ref-key-lf-unchecked`, and the new `ref-key-cr-unchecked` (by `reasons_within_one_text_are_checked_in_order`, and for three of them `write_properties_on_generated_cubes`); every other `ref-key-*` mutant;
  - killed by `--selftest` (exit 1): `orc-exit2-always-reject` (`elif [ "$rc" -eq 2 ]`), `orc-reason-mismatch-not-fatal` (no `mismatch=1`), and the four round-1 oracle-script mutants;
  - killed by `comment_too_long_refused_at_250` and `write_properties_on_generated_cubes`: the characters-not-bytes comment-length mutant (the generator now reaches it);
  - survivor: `ref-key-empty-ok` (equivalent, agreed).
- **Checks run:** `cargo test --locked` on host and MSRV 1.90 (inside `./ci/gates.sh all`), `tests/write_oracle.sh --selftest` in native mode, `just gates`-equivalent `./ci/gates.sh all`, `just validate`, `just cost-audit`, and a 15 s `./ci/gates.sh fuzz` for the new generator. `tokens_total` and `cost.sessions` are unchanged.
