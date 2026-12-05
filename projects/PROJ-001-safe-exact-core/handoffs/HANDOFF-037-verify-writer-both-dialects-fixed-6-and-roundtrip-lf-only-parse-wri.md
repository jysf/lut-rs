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
  id: HANDOFF-037
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-05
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 19772180             # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 26
  branch: verify/spec-011
  pr: https://github.com/jysf/lut-rs/pull/56
  completed_at: 2026-12-05               # YYYY-MM-DD
  notes: "round 1 at head 1339ed8; tokens_total is a floor, measured before the handback commit"  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-05
---

# HANDOFF-037: Verify SPEC-011 (the `.cube` writer), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-011` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-011-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md`. Your checklist is "Behaviour", "Nearest wrong behaviour", "Failing Tests" and "Verify plan".
- **DEC-007:** `./decisions/DEC-007-writer-and-encoding-metadata.md`, the writer's contract.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-036-build-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md`. Read its handback, the builder's mutant list (137 mutants: 133 killed, 4 equivalent) and its deviations.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-003, DEC-004, DEC-005, DEC-006, DEC-007, DEC-009, DEC-010, DEC-012, DEC-013, DEC-014.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `numeric-contract-operations`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- **SPEC-008 to SPEC-010** (`specs/done/`): the reader, which is the arbiter of what the writer may emit.
- **PR https://github.com/jysf/lut-rs/pull/56:** the build under review, at head `1339ed8`. CI is 15 of 15 green, including the `fuzz` job (31m37s, three targets) and the gate self-test.

### How to run this round

**1. Run every mutant family in this round.** Run each family in the spec's "Verify plan" as one family now:
- each format line, its order and its separator;
- digits and precision: `Fixed` ties, `Fixed(0)` and `Fixed(9)`, domains under `Fixed`, the `MAX_MAGNITUDE` boundary;
- each refusal row, and the extra-key class in both directions (too strict and too loose);
- every "X before Y" in "Refusals and their order", built with the two faults adjacent;
- W1 to W4 and `explain_refusal`, in both directions;
- the cube generator's reach;
- the oracle script: the fault, exit codes 0, 1 and 2, and the reject-reason match;
- the `fuzz-write` gate case.

Include every item in "Nearest wrong behaviour". Start from the builder's mutant list: re-run a sample of its kills (at least 15, spread over the families) and add what it missed. Write your own versions; do not reuse the builder's driver patches.

**2. Inject at least two real writer faults** in a copy of `src/write.rs`, different from the builder's trailing-`Padding` one. For example, a `TooLong` limit off by one, and `-0.0` written as `0` in a Resolve range. Check that `tests/write.rs`, `tests/properties.rs`, or a short `FUZZ_SECONDS=60` run of `parse_write_parse` finds each one. A real fault that none of these can find is a finding.

**3. Apply the stop rule.** A survivor goes on the punch list only if it changes:
- the written bytes;
- the result or the error for a `Cube` a caller can build;
- what the oracle script reports.
Record equivalent or exotic survivors as accepted residue, with one line each.

**4. Also check:**
- **The builder's four equivalents:** the redundant pre-checks in `key_reason` for a `_FOO` first byte, `#`, LF in a key, and an empty key. Agree or disagree with each. If one of them changes which `TextError` reason is reported, it is not equivalent.
- **The builder's deviations.** Judge each one:
  1. `parse::reader` and `is_number_word` are made `pub(crate)`, and `MAX_MAGNITUDE` is re-exported through `__test_support`. Reader behaviour must be unchanged: `git diff origin/main -- src/parse` holds only visibility changes.
  2. `check_write_with` and `check_write_results` sit under `check_write`.
  3. `tests/write_oracle.tsv` has seven columns.
  4. The script tells a tool's refusal from "cannot run" by the harness message.
  5. A key with a non-ASCII first byte gives `NotUnknownKeyword` (`FOÖ` gives `NonAscii`). Is this consistent with the spec's row order and with what the reader does?
  6. The golden generator is shared in `tests/support/golden.rs`, and the cube generator has a "clean" flag.
  7. The extra tests, and the README section.
- **The golden file:** read `tests/corpus/written/random9_roundtrip.cube` by eye (the first 20 rows and the special values). Confirm `golden_bytes_match` ran on CI's x86_64 test job (read the job log) and on wasmtime.
- **The tools:** run `tests/write_oracle.sh` and `--selftest` yourself in native mode. Read three written sample files by eye.
- **Digits:** run `just write-exhaustive`, about 1 minute on 10 cores.
- **Hygiene:**
  - no dependency in the main crate, `deny.toml` untouched, `fuzz/Cargo.lock` unchanged except for the new bin;
  - no float arithmetic in `src/write.rs` besides comparisons and `abs` (`numeric-contract-operations`);
  - no `unsafe` outside `fuzz/src/bin/memory_bound.rs`;
  - no panic paths in the library.
- **Gates, run yourself:**
  - `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`;
  - `REQUIRE_ALL=1 ./ci/gates-selftest.sh`;
  - `cargo test --locked` on the host and on MSRV 1.90, and the wasm strategy;
  - `just gates`, `just validate`, and `just decisions-audit --changed main`.
- **Docs:** `docs/api-contract.md` "Writing", `docs/data-model.md` and `guidance/toolchain-brief.md` match the code.
- **Cost:** the builder's figure (53.48M) is a floor; do not re-sum it.

## Expected Deliverables

### The verify contract

You are **not** the agent that implemented this. Review it cold.

- Are the acceptance criteria met? Do the tests actually pass? Is the build reflection honest?
- Decision drift: run `just decisions-audit --changed main`.
- Constraint violations, and non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code: report, do not fix.
- The encoding comment (SPEC-012). Per-sample tool agreement (STAGE-003).
- Matching what OCIO or ffmpeg accept, where the spec's table records a rejection.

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

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/56 at head `1339ed8`; this handback is committed on the local branch `verify/spec-011` only (not pushed).
- **Completed at:** 2026-12-05
- **All acceptance criteria met?** No, not fully: two test gaps break the stop rule (punch items 1 to 3). Everything else holds; the writer itself behaves as the spec says on every input I tried.
- **For `verify`:** ⚠ PUNCH LIST (3 items, below).

### Verdict: ⚠ PUNCH LIST

1. **The key's reason is not pinned when a row-1 fault comes with non-ASCII text.** The spec's key table puts `NotUnknownKeyword` (contains `#`, LF or CR; starts with a byte that does not start a keyword) before `NonAscii`. `src/write.rs` gets this right today, but nothing tests it: four mutants of `key_reason` survive `tests/write.rs` and `tests/properties.rs`, and each changes the error for a cube a caller can build, from `Text { ExtraKey { index: 0 }, NotUnknownKeyword }` to `Text { ExtraKey { index: 0 }, NonAscii }`:
   - `#` dropped from the pre-check: keys `"F#\u{d6}"` and `"F\u{d6}#"`;
   - LF dropped from the pre-check: key `"F\u{d6}\n"`;
   - CR dropped from the pre-check: key `"F\u{d6}\r"`;
   - a copied first-byte class that admits `_` (`starts_a_keyword(first) || first == b"_"`): key `"_\u{d6}"`.

   Each was shown with a probe that writes `Cube::new(D3(identity(2)))` with `extra = [(key, "")]`, Adobe, `RoundTrip`. Add these keys, with `NotUnknownKeyword`, to `reasons_within_one_text_are_checked_in_order`, and add one or two of them to the generator's `EXTRA_KEYS` so W2 covers the class. `explain_refusal` already predicts them correctly.
2. **`--selftest` does not show the reject-or-cannot-run rule red (deviation 4).** Mutant: `classify` takes exit 2 as a reject without checking the harness message (`elif [ "$rc" -eq 2 ]; then`). It survives `--selftest`, because the `tool-missing` case (`ORACLE_PYTHON=/nonexistent/python3`) never reaches `oracle.py`, so `run.sh` does not exit 2. It changes what the script reports for `ORACLE_HOST=1 ORACLE_PYTHON=<the native venv python> FFMPEG=/nonexistent/ffmpeg sh tests/write_oracle.sh`. The script as built exits 2 (`write_oracle: ffmpeg could not be run (exit 2): oracle.py: cannot run ffmpeg: ...`). The mutant reports every ffmpeg row as `reject` and exits 1. Make the self-test's missing-tool case one where `oracle.py` runs and fails as a harness error, for example a missing `FFMPEG`.
3. **`--selftest` does not show the reject-reason match red (deviation 3).** Mutant: on a reason mismatch the script prints the note but does not set `mismatch=1`. It survives `--selftest`. It changes the report for a TSV row whose quoted reason the tool's message does not contain: with `resolve_1d_title.cube`'s OCIO reason set to `Unsupported tag: 'FOO'`, the script as built exits 1 (the control goes red), and the mutant exits 0. Add a self-test case that runs with a wrong quoted reason (a fault mode or a temporary TSV) and must exit 1.

Not punch items (outside the stop rule, for the next round to fix if convenient):
- `docs/api-contract.md` "Writing" says each `Fixed` value is within `0.5 * 10^-n` "plus one ulp of the original". The spec and `within_fixed_bound` use the ulp of the value read back, `ulp(v')`.
- The cube generator spoils one value in about 1 in 128 cubes (1 in 64 of the non-clean half). The spec says "about one in 64". This is a reading of the spec, not a defect.

### Gates and checks run here (macOS arm64)

- `cargo test --locked` on the host: 76 + 16 + 2 + 121 + 10 + 2 + 29 + 13 + 9 + 18 + 53 passed, 1 ignored.
- `just gates` (fmt, clippy, test x3, msrv 1.90.0, nostd, wasm-build, wasm-test under wasmtime 51.0.0, deny, zero-deps): exit 0. `golden_bytes_match` passed 5 times: test x3, MSRV and wasmtime.
- `FUZZ_SECONDS=60 ./ci/gates.sh fuzz` (nightly-2026-07-11, cargo-fuzz 0.13.2): exit 0. `parse` 1,476,850 runs, `parse_structured` 2,057,731, `parse_write_parse` 670,096 (10,985 exec/s), no crash, peak RSS 690, 633 and 543 MB; `memory_bound` clean; `fuzz/Cargo.lock` and the tier-1 corpus unchanged.
- `REQUIRE_ALL=1 ./ci/gates-selftest.sh`: 29 passed, 0 failed, 0 skipped, including `fuzz-write`.
- `just write-exhaustive`: `exhaustive: 4192304006 values, 0 failures`, 56.6 s.
- `just validate`, `just decisions-index --check`: pass. `just decisions-audit --changed main` is advisory and flags DEC-003, 005, 007, 009, 010, 012 and 014. I re-read DEC-007 and DEC-014 against the diff. The writer follows DEC-007. The third target uses DEC-014's crate, flags, pins and corpus order, and adds no dependency.
- **CI on `1339ed8`:** 15 of 15 checks pass. In the x86_64 `gate test` job log, `golden_bytes_match ... ok` appears three times (default, no-default-features, std). The `gate wasm-test` job shows it once. The `fuzz` job ran `parse_write_parse` for 601 s, 1,535,434 runs, peak RSS 514 MB, with no crash.
- **The tools (native mode):** `tests/write_oracle.sh` exits 0, and all 26 results match the TSV and the spec's table. `--selftest` gives: control exit 0, fault-truncate exit 1, tool-missing exit 2. I read three written files by eye: `adobe_3d_title_comments.cube` (`# made by lut-rs`, `#`, `TITLE "t # x"`, Fixed(6) rows), `resolve_shaped_roundtrip.cube` (`LUT_1D_SIZE 16`, `LUT_1D_INPUT_RANGE 0 2`, `LUT_3D_SIZE 5`, `LUT_3D_INPUT_RANGE 0 1`, shaper rows, then the 3D rows) and `adobe_3d_domain_roundtrip.cube` (`DOMAIN_MIN -0 -0.5 0`, `DOMAIN_MAX 1 2 10000000000000000000000000000000000000`). They match the format table.
- **The golden file by eye:** 730 lines, longest 139 bytes, no CR, ends in LF, no exponent anywhere. The 16th-value substitutions sit where the generator puts them: value 15 `-0` (line 7), 31 `1e-45` written as 47 bytes (line 12), 47 `f32::MIN_POSITIVE` (line 17), 63 `MAX_MAGNITUDE` as 38 digits (line 23), 79 `-MAX_MAGNITUDE` (line 28).
- **Hygiene:**
  - `[dependencies]` is empty, `deny.toml` and `Cargo.lock` are untouched, and `fuzz/Cargo.lock` is unchanged (only `fuzz/Cargo.toml` gains the `[[bin]]`).
  - `unsafe` appears only in `fuzz/src/bin/memory_bound.rs`.
  - `src/write.rs` does no float arithmetic: it uses `abs`, `to_bits`, comparisons and `core::fmt`, and its only arithmetic is `saturating_add` on `usize`.
  - There are no panic paths: no `unwrap`, `expect` or indexing, and `put` drops the infallible `fmt::Result`. Clippy deny-level passes.
  - `git diff origin/main -- src/parse` holds only the two visibility changes.
- **Docs:** `docs/api-contract.md` "Writing", `docs/data-model.md` and `guidance/toolchain-brief.md` match the code, apart from the ulp wording above.

### The mutants (verifier's own, written from the spec, not the builder's driver)

The driver applied one literal change to a scratch copy of the repository, ran `cargo test --locked -q --test write --test properties`, and restored the file. It ran `tests/write_oracle.sh --selftest` for the script and TSV mutants. Cargo stops at the first failing test binary, and `properties` runs before `write`, so a "killed by" list names only the tests in the first binary that failed.

**156 mutants: 142 killed, 14 survived.** Of the 14, 6 are punch items 1 to 3 (`key-hash-not-break`, `key-lf-not-break`, `key-cr-not-break`, `key-first-allows-underscore`, `orc-reject-exit2-no-grep`, `orc-reason-match-off`). The other 8 are accepted residue (below). One more mutant, the `fuzz-write` hook made the identity, was run by hand: the target then runs clean (122,494 runs in 21 s), so the gate case's `write property failed: W1` grep cannot match and the case would fail. Unchanged, the hook fails at once with `W1: the text does not end with LF`.

| Family | Run | Killed | Survived |
|---|---|---|---|
| format lines, order, separators (`fmt-`) | 21 | 21 | 0 |
| digits and precision (`num-`) | 13 | 13 | 0 |
| refusal rows (`ref-`) | 26 | 26 | 0 |
| extra-key class, both directions (`key-`) | 19 | 13 | 6 |
| extra rest rows and line length (`rest-`, `extra-`) | 11 | 11 | 0 |
| order rules, two faults adjacent (`ord-`) | 19 | 19 | 0 |
| W1 to W4, `same_cube_bits`, `explain_refusal`, both directions (`chk-`) | 29 | 24 | 5 |
| the cube generator's reach (`gen-`) | 10 | 9 | 1 |
| the oracle script and TSV (`orc-`) | 8 | 6 | 2 |

I re-implemented more than 15 of the builder's kills in my own form, across the families: `fmt-crlf`, `fmt-no-final-lf`, `fmt-leading-space`, `fmt-comment-space`, `fmt-domain-always-adobe`, `fmt-domain-by-eq`, both range-skipped mutants, `fmt-shaper-after-3d`, `fmt-extra-before-size`, `num-debug`, `num-exp`, `num-fixed-on-domains`, `num-max-ge`, `num-max-f32`, `ref-perchannel-by-eq`, `ref-key-upper-case-only`, `ord-values-before-extra`, `chk-cmp-no-extra`, `gen-no-fixed10`, `orc-fault-not-applied`, `orc-reject-any-nonzero` and `orc-expected-from-run`. Each was killed again.

**Accepted residue (8), one line each:**
- `key-empty-ok`: equivalent. An empty key starts no keyword line, so `starts_a_keyword` refuses it with the same reason. An empty key holds no non-ASCII byte to change the reason.
- `key-final-scan-removed`: equivalent. Once the pre-checks pass, the whole-key scan never refuses: `FOO\0` and `A\u{1}` are accepted and read back. This is the reverse of the build note: the scan is redundant to the pre-checks, not the other way round. It is harmless.
- `chk-w3-count-off`: equivalent. `same_shape` already compares the sizes, so the value counts cannot differ.
- `chk-same-shape-no-dialect`: the dialect drops out of W3 only. The written dialect does not depend on precision, and W1 checks it on every `RoundTrip` write.
- `chk-oracle-channel`: `explain_refusal` becomes too strict, so this is not a looser writer. A spoiled value at channel 1 or 2 as the first refusal is too rare in 2,000 sampled cubes. The writer's channel is pinned by `value_too_large_at_index_and_channel`, and the CI fuzz exercises the oracle.
- `chk-oracle-perch-eq`: the same, for a Resolve domain that mixes `-0.0` and `0.0` across channels. The writer side is pinned by `resolve_negative_zero_mix_refused`.
- `chk-oracle-title-len`: the oracle's frame becomes 7. The generator's long texts are 245 to 260 bytes, as the spec says, so a title never lands on the 242 or 243 boundary. The writer side is pinned by `title_too_long`.
- `gen-edge-values-never`: the table edge values are not a counted choice, so the reach test cannot see them go. The writer side is covered by the golden file and the digits tests, and the writer's bytes do not change.

<details><summary>Every mutant and what killed it</summary>

  - `fmt-crlf-rows-rt`: killed by check_write_red, check_write_red_each_condition_alone, write_properties_on_generated_cubes (+more)
  - `fmt-leading-space-rt`: killed by adobe_3d_identity_roundtrip, golden_bytes_match, line_order_comments_title_size_domain_extra_rows (+more)
  - `fmt-domain-always-adobe`: killed by adobe_3d_identity_fixed6, adobe_3d_identity_roundtrip, extra_line_length (+more)
  - `fmt-range-skip-unit-1d`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files
  - `fmt-video-out-before-in`: killed by resolve_shaped_roundtrip
  - `fmt-keyonly-trailing-space`: killed by line_order_comments_title_size_domain_extra_rows
  - `fmt-adobe-size-zero-pad`: killed by check_write_red
  - `num-debug-rt`: killed by check_write_red
  - `num-fixed6-on-range`: killed by write_properties_on_generated_cubes
  - `num-fixed0-as-1`: killed by fixed_zero_and_nine
  - `num-max-f32max`: killed by write_properties_on_generated_cubes
  - `num-max-decimals-8`: killed by write_properties_on_generated_cubes
  - `ref-video-output-only`: killed by write_properties_on_generated_cubes
  - `ref-comment-len-no-hash`: killed by write_properties_on_generated_cubes
  - `ref-title-quote-unchecked`: killed by write_properties_on_generated_cubes
  - `ref-title-frame-7`: killed by write_properties_on_generated_cubes
  - `ref-perch-by-eq`: killed by resolve_negative_zero_mix_refused
  - `ref-perch-also-adobe`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files
  - `ref-dombig-lo-only`: killed by write_properties_on_generated_cubes
  - `ref-values-channel-from-1`: killed by write_properties_on_generated_cubes
  - `key-empty-ok (builder equiv)`: SURVIVED
  - `key-hash-not-break (builder equiv)`: SURVIVED
  - `key-first-byte-unchecked (builder equiv _FOO)`: killed by write_properties_on_generated_cubes, |
  - `key-known-upper-only`: killed by write_properties_on_generated_cubes
  - `key-nonascii-unchecked`: killed by write_properties_on_generated_cubes
  - `key-copied-class-rejects-del`: killed by write_properties_on_generated_cubes
  - `rest-hash-unchecked`: killed by write_properties_on_generated_cubes
  - `rest-padding-leading-unchecked`: killed by write_properties_on_generated_cubes
  - `extra-len-ge`: killed by write_properties_on_generated_cubes
  - `ord-precision-after-dialect`: killed by write_properties_on_generated_cubes
  - `ord-title-before-comments`: killed by write_properties_on_generated_cubes
  - `ord-perch-before-title`: killed by write_properties_on_generated_cubes
  - `ord-dombig-shaper-last`: killed by write_properties_on_generated_cubes
  - `ord-rest-before-key`: killed by write_properties_on_generated_cubes
  - `ord-key-nonascii-first`: killed by write_properties_on_generated_cubes
  - `ord-values-shaper-last`: killed by shaper_value_reported_before_lut_value
  - `chk-w2-refuse-when-accept-ok`: killed by check_write_red
  - `chk-w1-final-lf-off`: killed by check_write_red, check_write_red_each_condition_alone
  - `chk-w1-bits-off`: killed by check_write_red
  - `chk-w3-bound-0.4`: killed by write_properties_on_generated_cubes
  - `chk-w3-shape-off`: killed by check_write_red
  - `chk-warn-only-unknown`: killed by check_write_red_each_condition_alone, write_properties_on_generated_cubes, write_properties_on_generated_files
  - `chk-same-bits-no-extra`: killed by cube_comparison_is_bitwise_and_covers_every_field
  - `chk-oracle-key-known-case`: killed by write_properties_on_generated_cubes
  - `chk-oracle-channel`: SURVIVED
  - `gen-clean-always`: killed by cube_generator_reaches_every_choice, write_properties_on_generated_cubes
  - `gen-text-len-245-only`: killed by cube_generator_reaches_every_choice
  - `gen-no-video`: killed by cube_generator_reaches_every_choice, write_properties_on_generated_cubes
  - `gen-edge-values-never`: SURVIVED
  - `orc-reject-exit2-no-grep`: SURVIVED
  - `orc-reason-match-off`: SURVIVED
  - `key-first-allows-underscore`: SURVIVED
  - `key-first-allows-digit`: killed by reasons_within_one_text_are_checked_in_order
  - `key-first-allows-nonascii`: killed by write_properties_on_generated_cubes
  - `fmt-no-final-lf`: killed by check_write_red, check_write_red_each_condition_alone, write_properties_on_generated_cubes (+more)
  - `fmt-comment-space`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files
  - `fmt-domain-by-eq`: killed by write_properties_on_generated_cubes
  - `fmt-shaper-rows-after-3d`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files
  - `fmt-extra-before-size`: killed by adobe_1d_domain_extra_fixed6, extra_line_length, line_order_comments_title_size_domain_extra_rows
  - `fmt-domain-two-spaces`: killed by adobe_1d_domain_extra_fixed6, domain_uses_roundtrip_digits_under_fixed, line_order_comments_title_size_domain_extra_rows (+more)
  - `fmt-resolve-1d-size-zero-pad`: killed by resolve_d1_and_d3_pinned, resolve_shaped_roundtrip
  - `num-exp-rt`: killed by check_write_red
  - `num-fixed-ties-away`: killed by fixed_rounds_half_even, fixed_zero_and_nine
  - `num-fixed9-as-8`: killed by write_properties_on_generated_cubes
  - `num-max-sign`: killed by write_properties_on_generated_cubes
  - `ref-shaper-unchecked`: killed by write_properties_on_generated_cubes
  - `ref-comment-lf-only`: killed by write_properties_on_generated_cubes
  - `ref-comment-len-ge`: killed by write_properties_on_generated_cubes
  - `ref-title-lf-only`: killed by write_properties_on_generated_cubes
  - `ref-title-frame-9`: killed by write_properties_on_generated_cubes
  - `ref-perch-lo-only`: killed by write_properties_on_generated_cubes
  - `ref-perch-first-table-only`: killed by write_properties_on_generated_cubes
  - `ref-values-last-table-only`: killed by shaper_value_reported_before_lut_value
  - `ref-values-index-plus-1`: killed by write_properties_on_generated_cubes
  - `key-no-token-breaks`: killed by write_properties_on_generated_cubes, |
  - `key-lf-not-break (builder equiv)`: SURVIVED
  - `key-first-byte-copied-upper`: killed by write_properties_on_generated_cubes, |
  - `key-numword-unchecked`: killed by write_properties_on_generated_cubes
  - `key-final-scan-removed`: SURVIVED
  - `rest-lf-only`: killed by write_properties_on_generated_cubes
  - `rest-padding-space-only`: killed by write_properties_on_generated_cubes
  - `rest-nonascii-unchecked`: killed by write_properties_on_generated_cubes
  - `extra-len-always-sep`: killed by extra_line_length
  - `ord-dialect-after-comments`: killed by write_properties_on_generated_cubes
  - `ord-comment-long-before-break`: killed by reasons_within_one_text_are_checked_in_order
  - `ord-dombig-before-perch`: killed by write_properties_on_generated_cubes
  - `ord-extra-before-dombig`: killed by write_properties_on_generated_cubes
  - `ord-extra-len-before-rest`: killed by extra_key_before_its_rest
  - `ord-comments-reversed`: killed by write_properties_on_generated_cubes
  - `chk-w4-off`: killed by check_write_red, |
  - `chk-w2-accept-when-refuse-ok`: killed by check_write_red
  - `chk-w1-long-off`: killed by check_write_red_each_condition_alone
  - `chk-w1-reader-error-ok`: killed by check_write_red
  - `chk-w3-bound-5`: killed by check_write_red
  - `chk-w3-count-off`: SURVIVED
  - `chk-clean-strict-off`: killed by check_write_red, check_write_red_each_condition_alone
  - `chk-same-shape-no-dialect`: SURVIVED
  - `chk-oracle-comment-len`: killed by write_properties_on_generated_cubes
  - `chk-oracle-perch-eq`: SURVIVED
  - `gen-spoil-never`: killed by cube_generator_reaches_every_choice, write_properties_on_generated_cubes
  - `gen-write-dialect-adobe-only`: killed by write_properties_on_generated_cubes
  - `gen-no-shaped`: killed by cube_generator_reaches_every_choice, write_properties_on_generated_cubes
  - `orc-fault-noop`: killed by selftest: control exit 0 expected 0 | fault-truncate exit 0 expected 1 | tool-missing exit 2 expected 2
  - `orc-classify-fail-ignored`: killed by selftest: control exit 0 expected 0 | fault-truncate exit 1 expected 1 | tool-missing exit 1 expected 2
  - `orc-tsv-reason-wrong`: killed by selftest: control exit 1 expected 0 | fault-truncate exit 1 expected 1 | tool-missing exit 2 expected 2
  - `fmt-two-spaces-fixed`: killed by check_write_red
  - `fmt-title-tab-sep`: killed by line_order_comments_title_size_domain_extra_rows, resolve_shaped_roundtrip, text_accepted_round_trips
  - `fmt-range-skip-unit-3d`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files
  - `fmt-resolve-3d-before-1d`: killed by resolve_shaped_roundtrip
  - `fmt-title-before-comments`: killed by line_order_comments_title_size_domain_extra_rows, resolve_shaped_roundtrip
  - `fmt-range-two-spaces`: killed by domain_uses_roundtrip_digits_under_fixed, resolve_d1_and_d3_pinned, resolve_negative_zero_mix_refused (+more)
  - `fmt-domain-max-min-swapped`: killed by adobe_1d_domain_extra_fixed6, domain_uses_roundtrip_digits_under_fixed, line_order_comments_title_size_domain_extra_rows (+more)
  - `num-fixed6-on-domain`: killed by write_properties_on_generated_cubes
  - `num-fixed-plus-one`: killed by check_write_red
  - `num-max-ge`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files
  - `num-max-decimals-10`: killed by write_properties_on_generated_cubes
  - `ref-video-input-only`: killed by write_properties_on_generated_cubes
  - `ref-comment-cr-only`: killed by write_properties_on_generated_cubes
  - `ref-comment-quote-checked`: killed by write_properties_on_generated_cubes
  - `ref-title-cr-only`: killed by write_properties_on_generated_cubes
  - `ref-title-hash-checked`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files
  - `ref-perch-hi-only`: killed by range_before_extra, resolve_negative_zero_mix_refused, resolve_per_channel_lo_refused (+more)
  - `ref-dombig-first-table-only`: killed by write_properties_on_generated_cubes
  - `ref-values-first-channel-only`: killed by shaper_value_reported_before_lut_value, value_too_large_at_index_and_channel
  - `ref-values-table-lut3d`: killed by shaper_value_reported_before_lut_value, value_too_large_at_index_and_channel
  - `key-tab-not-break`: killed by extra_key_cases
  - `key-cr-not-break`: SURVIVED
  - `key-known-unchecked`: killed by write_properties_on_generated_cubes
  - `key-numword-lower-only`: killed by write_properties_on_generated_cubes
  - `key-copied-class-rejects-quote`: killed by write_properties_on_generated_cubes
  - `rest-cr-only`: killed by write_properties_on_generated_cubes
  - `rest-padding-trailing-unchecked`: killed by write_properties_on_generated_cubes
  - `rest-inner-tab-refused`: killed by write_properties_on_generated_cubes
  - `extra-len-on-key-field`: killed by write_properties_on_generated_cubes
  - `ord-video-before-shaper`: killed by write_properties_on_generated_cubes
  - `ord-title-break-before-quote`: killed by title_line_break_refused
  - `ord-perch-shaper-last`: killed by write_properties_on_generated_cubes
  - `ord-values-before-extra`: killed by write_properties_on_generated_cubes
  - `ord-rest-hash-before-break`: killed by extra_key_before_its_rest
  - `ord-extras-reversed`: killed by write_properties_on_generated_cubes
  - `chk-w2-any-refusal-ok`: killed by check_write_red
  - `chk-w1-cr-off`: killed by check_write_red_each_condition_alone
  - `chk-w1-long-strict`: killed by check_write_red_each_condition_alone
  - `chk-expected-dialect-is-cube`: killed by write_properties_on_generated_cubes, |
  - `chk-w3-no-ulp`: killed by write_properties_on_generated_cubes
  - `chk-warn-any-ok`: killed by check_write_red_each_condition_alone
  - `chk-clean-includes-extra`: killed by check_write_red_each_condition_alone, write_properties_on_generated_cubes, write_properties_on_generated_files
  - `chk-oracle-key-upper`: killed by write_properties_on_generated_cubes
  - `chk-oracle-title-len`: SURVIVED
  - `chk-oracle-max-ge`: killed by write_properties_on_generated_cubes, write_properties_on_generated_files
  - `gen-no-neg-zero-lo`: killed by cube_generator_reaches_every_choice
  - `gen-no-fixed10`: killed by cube_generator_reaches_every_choice, write_properties_on_generated_cubes
  - `gen-extra-rest-long-never`: killed by cube_generator_reaches_every_choice
  - `orc-reject-any-nonzero`: killed by selftest: control exit 0 expected 0 | fault-truncate exit 1 expected 1 | tool-missing exit 1 expected 2
  - `orc-expected-from-run`: killed by selftest: control exit 0 expected 0 | fault-truncate exit 0 expected 1 | tool-missing exit 2 expected 2
  - `orc-tsv-expected-flipped`: killed by selftest: control exit 1 expected 0 | fault-truncate exit 1 expected 1 | tool-missing exit 2 expected 2

</details>

### Real faults injected (each in a copy of `src/write.rs`; tests run with `--no-fail-fast`, then `parse_write_parse` for 60 s from an empty corpus)

| Fault | Tests | 60 s fuzz |
|---|---|---|
| `-0.0` written as `0` in a Resolve input range (`let lo = if lo == 0.0 { 0.0 } else { lo };`) | found: `resolve_negative_zero_mix_refused`, `write_properties_on_generated_cubes`, `write_properties_on_generated_files` | found: `W1: 3D table: domain ... lo: [0.0, ...] against ... [-0.0, ...]` |
| a comment's `TooLong` length counted in chars, not bytes | found: `comment_too_long_refused_at_250` | not found in 585,340 runs: the generator's long texts are ASCII only. `tests/write.rs` finds it, so this is not a finding. |
| `ValueTooLarge.index` counted across both tables of a shaped body | found: `shaper_value_reported_before_lut_value`, `write_properties_on_generated_cubes` | found: `W2: refused with ValueTooLarge { Lut3d, index: 601 }, the spec says ... index: 599` |
| the shaper's `LUT_1D_INPUT_RANGE` taken from the 3D table's domain | found: `tier1_parse_write_parse`, `write_properties_on_generated_cubes`, `write_properties_on_generated_files` | found: `W3: body shape differs` |

Every real fault is found by `tests/write.rs` or `tests/properties.rs`.

### The builder's four equivalents

- **Empty key:** agree, equivalent.
- **`_FOO` (a copied first-byte class):** disagree. `_FOO` itself still gets `NotUnknownKeyword`, through the whole-key scan, but a class that admits `_` turns `"_\u{d6}"` into `NonAscii` (punch item 1).
- **`#` in a key:** disagree. `"F#\u{d6}"` becomes `NonAscii` (punch item 1).
- **LF in a key:** disagree. `"F\u{d6}\n"` becomes `NonAscii` (punch item 1). CR, which the build did not list, behaves the same way.

### The builder's deviations

1. **`pub(crate)` reader items and the `MAX_MAGNITUDE` re-export:** accepted. `git diff origin/main -- src/parse` is the two visibility lines, and the reader is unchanged.
2. **`check_write_with` and `check_write_results` under `check_write`:** accepted. The pure decision is what makes `check_write_red` possible.
3. **A seven-column TSV:** accepted. `examples/write_samples.rs` reads the TSV for names and write options, and the script checks the quoted reason. The reason check is not shown red (punch item 3).
4. **Reject versus cannot-run by the harness message:** accepted as the right rule, since `oracle.py` exits 2 for both. It is not shown red (punch item 2).
5. **A non-ASCII first byte gives `NotUnknownKeyword`:** agree. It follows the spec's row order (row 1, "starts with a byte that does not start a keyword", comes before `NonAscii`). It also matches the reader: a line whose first byte is non-ASCII is a line-scanner error, not an unknown keyword, so the key could never read back. `FOÖ` gives `NonAscii`, also per the table.
6. **The shared golden generator, and the "clean" flag:** accepted. `cube_generator_reaches_every_choice` counts both halves.
7. **The extra tests and the README section:** accepted. They are useful, and the README text matches the test.

### Cost self-report

- **Tokens (total):** 19,772,180 (a floor: measured from this session's transcript before the final commit)
- **Estimated USD:** null. The list rates for `claude-opus-5-5` are not in `docs/cost-tracking.md`.
- **Duration (minutes):** 26
- **Source of the number:** transcript (`subagents/agent-a035092f18bbbd2db.jsonl`). Each `message.id` is counted once, with its largest `output_tokens`, as input + cache creation + cache read + output.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The builder's deviations are judged above.
- **Follow-up work identified:** none beyond the punch list.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff named the right question for the equivalents ("does it change which reason is reported"). Reading the spec's key table literally as an ordered list answered it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run the mutant driver with `--no-fail-fast` from the start, so each kill lists every test that catches it, not only the first failing binary's.

4. **Which kind of context problem was the worst one above?**
   — fidelity
   *(The build handback called three of the four `key_reason` pre-checks equivalent. They are not, for keys that also hold non-ASCII text.)*
