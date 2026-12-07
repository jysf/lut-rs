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
  id: HANDOFF-042
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-06
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-013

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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 27479515           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-013-hardening
  pr: null
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "A floor: summed from this build session transcript (140 messages, each counted once, largest output_tokens) before the push, the PR and the CI wait. Includes the fuzz and mutant runs. Deviations: one added gate self-test case, fuzz-ceiling-unset (see the Handback section)."   # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-042: Corpus and oracle hardening patch

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-013` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md`
- **STAGE-001 close:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`, "Carried to the next stage's backlog". It says where items 1 to 5 come from.
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-013-corpus-and-oracle-hardening-patch-the-carried-stage-001-foll.md`. Ten numbered items. "Verified at design time" gives each item's file and line as read on `main` at `040efc9`; STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-013-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-009`: the oracle runs the tools and never reads them; every comparison is shown red.
- `DEC-013`: native oracle mode is the default, and `run.sh --mode`.
- `DEC-012`: gates and their self-test.
- `DEC-014`: the fuzz flags. Do not edit it; its Validation wording is the user's call, raised in the design PR.
- `DEC-005`: the text fields, for item 9.

### Constraints that apply

`no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- SPEC-005 and SPEC-006 (`specs/done/`): the corpus, the sidecars and the oracle self-test.
- SPEC-010 to SPEC-012 (`specs/done/`): each reflection lists the item this spec carries.
- Signals that apply:
  - `pinned-list-same-file`;
  - `selftest-host-cannot-show-strict-red`;
  - `harness-red-end-to-end`;
  - `equivalence-needs-two-faults`.

## Expected Deliverables

- All ten items, with their red cases and mutants listed in the handback, including the command and its output.
- The oracle workflow green on the PR, with the native job running without `CORPUS_ASSUME_HOST`.
- A PR against `main` from branch `feat/spec-013-hardening`, with the description from `just pr-body SPEC-013 build`.

## Out of Scope

- The other STAGE-001 carry-overs: the Linux aarch64 native run, the provenance rows, and pinning outcomes to the brief's cells.
- Editing any decision.
- Reader, writer or encoding behaviour beyond item 9's text.
- New gates, fuzz targets or dependencies.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback

### Execution notes

- **Branch / PR:** `feat/spec-013-hardening`; the PR number is on the build line of the timeline.
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes locally (every command below). The oracle workflow and the `fuzz` CI job are read on the PR; the native job runs `regen_tier2.sh --check` with no `CORPUS_ASSUME_HOST` (the variable is gone from the workflow).

All shell commands ran in native mode (the default), on macOS arm64.

### Per item: the red case or mutant, the command, the result

Mutants were built with a throwaway script that applies one literal edit to the file, runs the command and restores the file.

1. **`host_differs` in the sidecars.**
   - Control: `sh tests/corpus/regen_tier2.sh --selftest` passes, and `--check` exits 0 with `INFO` for the three `yes` files.
   - Red cases in the self-test: a missing line (a `no` file, a `yes` file) and the values `maybe`, `Yes`, `yes ` and empty, each exit 1 with `tier2/<name>.cmd: host_differs must be yes or no` and no tool run (a spy `run.sh` records its use); the host-stable red case now loops over both `no` files.
   - Mutants, all killed: a missing line treated as `no` (`a sidecar without host_differs (a no file) is refused` fails); the field read from the cube (`control, host mode (all files...)` fails); the second `no` file treated as lenient (`host mode: host-stable resolve_1d_srgb_to_g22_17 with other bytes fails: --check exited 0, wanted 1`); the validation after the first tool run (`a tool ran before the sidecars were checked`).
   - Rust pin: `cargo test --locked --test corpus tier2_host_differs_pinned` passes; with `iridas_srgb_to_g22_17.cmd` set to `host_differs: yes` it fails (`left`/`right` show `yes` against the literal `no`). The shell self-test cannot see that mutant, as the spec says: it reads the same sidecars.
2. **Container-mode checksum cases.** The three checksum red cases run in `host` and `container` mode (the labels say which). Each uses a copy holding only its file, so the exit status can only come from that file (on a host the other listed files differ in strict mode and would give exit 1 anyway; that hid the mutant at first). Mutant: the checksum failure not counted in container mode: `container mode: a changed cube whose sidecar sha256 is stale fails: --check exited 0, wanted 1`. Killed.
3. **`observe_ocio.sh`.** `--selftest` (stub `run.sh`, copy of the manifest): control exit 0 with the column written; red cases for another version, the wrong version on the second file only, the prefix `2.6`, the longer `2.6.0.1`, and no version line: each exit 2, the refusal text and a byte-identical manifest. Without `--update`: the note, exit 0, manifest untouched. Mutants, all killed: prefix comparison; only the first file checked; exit 1 instead of 2; the check after the manifest is written; a missing line accepted; no refusal. The real tool: `observe_ocio.sh --update` exits 0 and leaves `MANIFEST.tsv` unchanged (OCIO 2.6.0). The self-test also runs in the oracle workflow (new step, native job).
4. **`nested()`.** Mutant: the hook message `stopped after pins_match` changed to `halted after pins_match`: `oracle/run.sh selftest` fails with `pins_match call site, default_exact_ok: exit 77 without the hook's line`. Killed. The same mutant with the new check removed (the old behaviour) survives: `MUTANT SURVIVED`, `oracle selftest: all cases passed`.
5. **Leniency follows the mode.** The workflow no longer sets `CORPUS_ASSUME_HOST`. New self-test cases with the variable unset and a stub `run.sh` whose `--mode` prints `container`, `native`, `host`: a listed file with damage (checksum kept consistent) fails under container, is `INFO` under native and host; a host-stable file fails under native; `CORPUS_ASSUME_HOST=0` beats a native mode. Mutants, all killed: the mode read from the real `run.sh` instead of `CORPUS_RUN_SH` (`mode container ... a listed file with other bytes did not fail`); `native` treated as strict (`unknown run mode native`); `CORPUS_ASSUME_HOST=0` ignored (`container mode: a host_differs: yes file with other bytes fails: --check exited 0, wanted 1`). `sh tests/corpus/regen_tier2.sh --check` in the default mode exits 0 with no variable.
6. **One ceiling.** `FUZZ_MALLOC_LIMIT_MB=2` is defined once in `ci/gates.sh`. `memory_bound` run with the variable unset, `abc` or `0`: exit 2 and a message. Mutants: `FUZZ_MALLOC_LIMIT_MB=1` with `FUZZ_SECONDS=1`: `memory_bound: BREACH on "max_len unknown keywords" (lenient): single allocation of 1572864 bytes reaches the ceiling 1048576 bytes`, gate exit 1 (killed). With `FUZZ_SECONDS=3` libFuzzer's own `-malloc_limit_mb=1` can hit it first, and the gate fails either way. MiB passed where bytes are expected: `BREACH ... reaches the ceiling 2 bytes` (killed). The override clobbered by the gate: the gate passes with `LUT_RS_SINGLE_ALLOC_LIMIT=1000000`, so `fuzz-single-alloc` would fail on it (killed there). `memory_bound` with a fallback default: run with the variable unset it exits 0 (the new case `fuzz-ceiling-unset` is red on it). `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`: exit 0, ceiling 2097152.
7. **Kind lists.** `src/doc_kinds.rs` (test-only) holds `variant_names!`, which expands to an exhaustive `match` with no wildcard and the list of names. Tests `parse::diag::tests::api_contract_lists_every_kind` (three tables, both directions) and `write::tests::api_contract_names_every_write_kind` (the Writing section has no per-kind table, so one direction only). The integration test is removed. Mutants, all killed: a new `WarningKind` variant with its `Display` arm (`error[E0004]: non-exhaustive patterns: &diag::WarningKind::Mutant not covered`, at `src/doc_kinds.rs`); the `Bom` row removed; a `Bogus` row added; `ValueTooLarge` no longer named in the Writing section. A wildcard arm in the macro lets the same variant compile, but each use then raises `unreachable pattern` warnings, which `clippy -D warnings` fails.
8. **`ffmpeg-missing`.** The case provisions the venv first and fails with `ffmpeg-missing: native venv not available` if that fails; it also requires `ffmpeg could not be run` in the output, since a missing python also exits 2. `ORACLE_CACHE=<empty dir> WRITE_ORACLE_SELFTEST_ONLY=ffmpeg-missing sh tests/write_oracle.sh --selftest`: `selftest ffmpeg-missing exit 2 expected 2`, exit 0, venv built into the empty cache. Mutant: the provisioning removed (the same as provisioning after the case, at the time the case runs), empty cache: killed, `no "ffmpeg could not be run" in the output`. The full `--selftest` passes with a warm cache.
9. **`NonAsciiText` text.** `non-ASCII text in a comment or title`; the strict form follows (`display_text_is_pinned` runs every kind). Mutant: the old text in `Display`: `left: "non-ASCII text in a comment"` against `right: "non-ASCII text in a comment or title"`. Killed. The api-contract row is not pinned by any test (it already read correctly).
10. **Strict read-back.** `other_whitespace_is_not_padding` reads each written file in strict mode: VT and FF give `Ok`, no warnings, the comment kept; the no-break space gives exactly `ParseError { line: 1, column: 2, kind: Strict(NonAsciiText) }`. Mutant: the reader accepts non-ASCII comment text in strict mode: `cargo test --test encoding other_whitespace` fails at the new assertion. Killed.

### Mutant list summary

About 30 mutants over the ten items, all killed. Survivors: the two that were meant to survive on the old code (item 4 with the new check removed; item 6, the `memory_bound` default, before `fuzz-ceiling-unset`), and the wildcard arm of item 7 (compiles, warns). The doc row text of `NonAsciiText` is not pinned by any test.

### Whole-run results

`regen_tier2.sh --selftest` and `--check`, `observe_ocio.sh --selftest`, `oracle/run.sh selftest`, `tests/write_oracle.sh --selftest` and the plain run, `oracle/native-selftest.sh` (ci_never_sets_host included): all exit 0. `cargo test --locked` on the host and on `+1.90`: pass. `ci/gates.sh all` (clippy, fmt, test, msrv, nostd, wasm-build, wasm-test on wasmtime, deny, zero-deps): exit 0. `just validate` and `just decisions-index --check`: pass. `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`: exit 0. `REQUIRE_ALL=1 ./ci/gates-selftest.sh`: `30 passed, 0 failed, 0 skipped`.

### Cases only the container or CI can show

- The `container` job's strict tier-2 bytes for all five files (`ORACLE_MODE=container`; the mode-driven stub cases stand in for it on the host).
- The native job on `ubuntu-24.04`, where all five files match the committed bytes, run without `CORPUS_ASSUME_HOST`.
- The `fuzz` CI job.
- The `--network none` self-test run, and the Linux aarch64 native run (out of scope).

### Cost self-report

- **Tokens (total):** 27,479,515, a floor: the transcript of this session summed before the push, the PR and the CI wait.
- **Estimated USD:** null (no rate applied)
- **Duration (minutes):** not measured
- **Source of the number:** transcript

### Drift and new artifacts

- **New decisions emitted:** none. DEC-014 is untouched.
- **Deviations from spec:**
  - One extra gate self-test case, `fuzz-ceiling-unset` (the gate stops handing `memory_bound` its ceiling; it must exit 2 with `LUT_RS_SINGLE_ALLOC_LIMIT is not set`). Without it nothing killed "`memory_bound` keeps a fallback default". The fuzz self-test now has eight red cases, which matters to the DEC-014 wording the user is deciding.
  - New `src/doc_kinds.rs` (test-only) instead of putting the helper in `diag.rs`; both unit tests are where the spec put them.
  - `tests/write_oracle.sh` also checks the case's output for `ffmpeg could not be run`.
  - A step added to the oracle workflow's native job running `observe_ocio.sh --selftest`.
  - The checksum cases use a one-file copy (`only`), so the exit status comes from that file.
- **Follow-up work identified:** none new.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Item 7's "list built from an exhaustive match" does not say how to get the names without values; a macro that writes both the match and the list is what makes it work. Item 6 had no test for "no default", so I added a case.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start from the trimmed self-test (fuzz cases only) for mutants of the gate, and check each mutant is not accidentally killed by `set -e` (an `A && B` list exits 1 when `A` fails in this shell).

4. **Which kind of context problem was the worst one above?**
   — actionability
