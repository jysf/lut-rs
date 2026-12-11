---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-013
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-002
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-005, DEC-009, DEC-012, DEC-013, DEC-014]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, oracles-shown-red, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-005, SPEC-006, SPEC-010, SPEC-011, SPEC-012]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-012]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-002's <capability>". Optional; null is acceptable.
value_link: "infrastructure enabling STAGE-002 to close with no carried debt: every corpus and oracle check shown to fail on the fault it guards"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 40000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "orchestrator session (design, design probe, handoff, build prompt), main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-042
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 38816699
      estimated_usd: 6.60
      duration_minutes: 89
      recorded_at: 2026-12-07
      notes: "Re-summed by the orchestrator from the complete build subagent transcript (175 messages, each message.id counted once at its largest output, including the push, PR and CI wait), replacing the 27,479,515 floor. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-aebaa7715636b33ab (each message.id once): input 362, output 125,299, cache write 5m 617,952 / 1h 0, cache read 38,073,086. tokens_total re-summed from the full transcript: was 38,168,747 (a floor)."
    - cycle: verify
      handoff: HANDOFF-043
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 14036407
      estimated_usd: 5.31
      duration_minutes: 21
      recorded_at: 2026-12-07
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (85 messages, each message.id counted once at its largest output), replacing the 11,751,205 floor. Verdict approved at 67d88ed in round 1. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a3274541798d94a23 (each message.id once): input 172, output 69,540, cache write 5m 234,622 / 1h 0, cache read 13,732,073."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 52853106
    estimated_usd: 11.91
    session_count: 4
shipped_at: 2026-12-07
---

# SPEC-013: Corpus and oracle hardening patch: the carried STAGE-001 follow-ups (pin `HOST_DIFFERS`, container red case for the sidecar checksum, OCIO guard in `observe_ocio.sh --update`, `nested()` message check, `regen_tier2.sh` keyed to native mode)

## Context

STAGE-001's close carried five corpus and oracle items into this stage. SPEC-010 to SPEC-012 each shipped with small follow-ups that nobody needed to block on. Each item is a check that can pass for the wrong reason, or a number kept in two places. None of them changes what the library does on real input, except one `Display` text. This spec collects them so STAGE-002 closes with no carried debt.

## Goal

Close every item below. Each fix comes with a red case or a mutant shown killed in the handback, so the check it hardens is shown to fail.

## Verified at design time (AGENTS.md section 12 probe)

Read on 2026-12-06 against `main` at `040efc9`. Nothing was run that changes the repository.

1. **`HOST_DIFFERS`.**
   - **The list.** `tests/corpus/regen_tier2.sh` line 42 holds it as a literal: `iridas_acescg_to_srgb_17`, `resolve_3d_acescg_to_srgb_17`, `resolve_shaper_3d_17`. Tier 2 has five files. The other two (`iridas_srgb_to_g22_17`, `resolve_1d_srgb_to_g22_17`) are host-stable.
   - **The red case.** The self-test's host-mode case "a host-stable file with other bytes fails" covers only `iridas_srgb_to_g22_17`.
   - **The gap.** STAGE-001's verify left mutant N7 surviving: a host-stable file added to `HOST_DIFFERS` (signal `pinned-list-same-file`).
2. **The sidecar checksum.** Its three red cases (a stale sha256 on a host-stable file, a stale sha256 on a listed file, and a wrong sha256) all run in host mode (`CORPUS_ASSUME_HOST=1`) only. No container-mode case exists.
3. **`observe_ocio.sh --update`** rewrites the manifest's `ocio` column with whatever `ociochecklut` ran. It never compares the tool's version with `OCIO_VERSION=2.6.0` in `oracle/PINS`. `ociochecklut -v` prints `OCIO Version: <v>` on its first line.
4. **`nested()` in `oracle/selftest.sh`.** For a passing case (`n_want=0`), it accepts exit 77 without checking the hook's message (`selftest: stopped after pins_match: ...`). Any other path that exits 77 would pass (SPEC-006 round 3, H02).
5. **`regen_tier2.sh`'s leniency** is `[ "${CORPUS_ASSUME_HOST:-${ORACLE_HOST:-}}" = 1 ]`. Native mode, the default, sets neither variable. So a macOS run in the default mode fails on the three listed files unless `CORPUS_ASSUME_HOST=1` is set. `.github/workflows/oracle.yml` line 79 sets it for the native job. `oracle/run.sh --mode` prints the mode a run resolves to.
6. **The fuzz single-allocation ceiling is written twice:**
   - `-malloc_limit_mb=2` in `ci/gates.sh` line 109;
   - `SINGLE_ALLOC_CEILING = 2 * 1024 * 1024` in `fuzz/src/bin/memory_bound.rs` line 24, which `LUT_RS_SINGLE_ALLOC_LIMIT` overrides.
   Changing one without the other passes.
7. **The kind list.** `api_contract_lists_every_kind` (`tests/parse_core.rs` line 454) compares the doc's table rows against a hand-written list of kind names. A new `ParseErrorKind` or `WarningKind` variant that is added to neither passes. The enums are `#[non_exhaustive]`, so a match in an integration test needs a wildcard; only code inside the crate can match them exhaustively.
8. **The `ffmpeg-missing` case.** In `tests/write_oracle.sh --selftest`, it takes the venv's python from `oracle/native.sh paths`, which prints a path without checking it. It relies on the earlier `control` case having provisioned the venv. `oracle/native.sh provision venv` builds what is missing and checks the rest.
9. **`WarningKind::NonAsciiText`'s `Display`** is "non-ASCII text in a comment" (`src/parse/diag.rs` line 94). The same kind is reported for `TITLE` text (DEC-005), so a title error says "in a comment". `docs/api-contract.md` line 284 already says "in a comment or `TITLE` text". The text is pinned in `tests/parse_core.rs` line 335.
10. **`other_whitespace_is_not_padding`** (SPEC-012) reads the writer's output back in lenient mode only.
11. **DEC-014's Validation** says the fuzz gate is shown red "three ways". The gate self-test now has seven fuzz red cases:
    - `fuzz-panic`, `fuzz-alloc`, `fuzz-memory`;
    - `fuzz-single-alloc`, `fuzz-lock`, `fuzz-corpus-order`;
    - `fuzz-write`.
    Each has a control. Rewording an accepted decision is the user's call. The design PR asks for it, and this spec does not touch DEC-014.

## Inputs

- **Decisions:** DEC-009 (the oracle and corpus), DEC-012 (gates and their self-test), DEC-013 (native mode), DEC-014 (the fuzz flags), DEC-005 (text fields).
- **Code:**
  - `tests/corpus/regen_tier2.sh` and `tests/corpus/tier2/*.cmd`;
  - `tests/corpus/observe_ocio.sh`, `tests/corpus/README.md`;
  - `oracle/selftest.sh`, `oracle/run.sh`, `oracle/native.sh`, `oracle/PINS`, `oracle/FINDINGS.md`;
  - `.github/workflows/oracle.yml`;
  - `ci/gates.sh`, `ci/gates-selftest.sh`, `fuzz/src/bin/memory_bound.rs`;
  - `src/parse/diag.rs`, `src/write.rs`;
  - `tests/parse_core.rs`, `tests/encoding.rs`, `tests/write_oracle.sh`, `tests/corpus.rs`;
  - `docs/api-contract.md`, `guidance/toolchain-brief.md`.

## Outputs

Files modified: each item names its own. No new public API. There is one changed `Display` text (item 9). No dependency, and no new fuzz target or gate.

## Behaviour

### Item 1: host-differing files come from the sidecars

- **The sidecar field.** Each tier-2 sidecar (`*.cmd`) gains one line, `host_differs: yes` or `host_differs: no`:
  - `yes` for the three listed files;
  - `no` for the two host-stable files.
- **Reading it.** `regen_tier2.sh` reads the set from the sidecars, and the `HOST_DIFFERS` literal is removed. A sidecar without the line, or with another value, fails `--check` with exit 1 and the message `tier2/<name>.cmd: host_differs must be yes or no`. The check reports that before it runs any tool.
- **`--adopt`** keeps the line as it is.
- **A pin in a different file.** `tests/corpus.rs` gains a host-only test, `tier2_host_differs_pinned`. It reads the five sidecars and asserts that exactly the three named files say `yes`. The list now lives in two different files, and a consistent edit of both is a deliberate act (`pinned-list-same-file`).
- **The red case loops.** The self-test's host-mode red case "a host-stable file with other bytes fails" now runs over every `no` file. A new red case marks a host-stable file `yes` in a copy and expects the Rust pin to fail. Show that one in the handback as a mutant, since the Rust test is not part of the shell self-test.

### Item 2: the checksum red cases run in container mode too

- The self-test runs each of the three sidecar-checksum red cases in container mode (`CORPUS_ASSUME_HOST=0`) as well, with the same expected message, `sidecar sha256 does not match`.
- The checksum is checked before the mode matters, and these cases show it.

### Item 3: `observe_ocio.sh --update` refuses a tool that is not the pinned one

- **The version check.** For each file, `observe_ocio.sh` reads the version from `ociochecklut -v`'s `OCIO Version:` line, and the pinned version from `oracle/PINS` (`OCIO_VERSION`).
- **With `--update`:** if any run's version differs, or the line is missing, it prints `observe_ocio: OpenColorIO <seen> is not the pinned <pinned>; --update refused`, exits 2, and leaves `MANIFEST.tsv` byte-identical.
- **Without `--update`:** it prints the same text to standard error as a note, and the exit status follows the existing rules.
- **The test hooks.**
  - `OBSERVE_OCIO_RUN_SH` names the `run.sh` to use; the default is `oracle/run.sh`.
  - `OBSERVE_OCIO_TIER1` names the tier-1 directory; the default is the real one.
- **`--selftest`:**
  - A stub `run.sh` prints `OCIO Version: 2.6.0` and a fixed accept. `--update` on a copy of the manifest exits 0 and writes the column. That is the control.
  - The same stub prints `OCIO Version: 0.0.0`. `--update` exits 2, and the copy's sha256 is unchanged. That is the red case.
  - The selftest prints both, and exits 1 if either is wrong.

### Item 4: `nested()` checks the hook's message

- For a passing case, `nested()` requires exit 77 **and** the line `selftest: stopped after pins_match` in the nested output. Otherwise it fails with the case name and the last two lines.
- **Shown red, as a mutant in the handback:** change the hook's message text, and the passing cases must fail.

### Item 5: the tier-2 leniency follows the mode

- `host_lenient` is true when `CORPUS_ASSUME_HOST=1`, false when it is `0`, and otherwise depends on the run's mode (`"$run_sh" --mode`): `host` or `native` means lenient, and `container` means strict.
- `ORACLE_HOST=1` no longer decides it directly, because `run.sh --mode` already turns it into `host`.
- **The workflow.** `.github/workflows/oracle.yml` drops `CORPUS_ASSUME_HOST: "1"` from the native job, so the default path is the one CI runs. On `ubuntu-24.04` all five files match, so the job stays green.
- **The docs.** `tests/corpus/README.md` and `oracle/FINDINGS.md` are updated to say the default native run on macOS needs no variable.
- **The self-test** gains two cases with `CORPUS_ASSUME_HOST` unset and a stub `CORPUS_RUN_SH` whose `--mode` prints `container`, then `native`. A listed file damaged, with its checksum kept consistent, must fail under `container` and pass with `INFO` under `native`.

### Item 6: one number for the single-allocation ceiling

- **One variable.** `ci/gates.sh` defines `FUZZ_MALLOC_LIMIT_MB=2` once. It passes `-malloc_limit_mb=$FUZZ_MALLOC_LIMIT_MB` to every target.
- **Passing it on.** It runs `memory_bound` with `LUT_RS_SINGLE_ALLOC_LIMIT` set to `FUZZ_MALLOC_LIMIT_MB × 1,048,576`, unless that variable is already set, as the `fuzz-single-alloc` red case does.
- **No default.** `memory_bound` has no built-in ceiling. If `LUT_RS_SINGLE_ALLOC_LIMIT` is unset or not a positive integer, it exits 2 with a message, before it measures anything.
- **Shown red, as a mutant in the handback:** set `FUZZ_MALLOC_LIMIT_MB=1`. The gate must fail in `memory_bound`, because the `extra` list legitimately reaches 1,572,864 bytes. Before this spec, that change passed `memory_bound` and failed only on a long fuzz run.
- **The docs.** `guidance/toolchain-brief.md` names the variable.

### Item 7: the kind list cannot miss a new variant

- **An exhaustive match in the crate.** A unit test inside the crate (`src/parse/diag.rs`, under `#[cfg(test)]`) builds the list of every `ParseErrorKind`, `WarningKind` and `NumberError` name from an exhaustive `match`, with no wildcard. Adding a variant then fails to compile until it is listed.
- **The same for the writer.** The same applies in `src/write.rs` for `WriteError` and `TextError`.
- **Reading the doc.** The test reads `docs/api-contract.md` with `include_str!`, so it runs on every target, wasm included. It asserts that each kind has a row in its table. For each table where one exists, it also asserts that each row names a kind.
- **The integration test** `api_contract_lists_every_kind` is removed, or reduced to a call of the same check. Do not keep two lists.

### Item 8: `ffmpeg-missing` stands alone

- Before its case, `tests/write_oracle.sh --selftest` runs `oracle/native.sh provision venv`. If that fails, the case fails with `ffmpeg-missing: native venv not available`, not with an exit 2 from the case under test.
- **Shown in the handback:** run `--selftest` with only that case. Use a test-only `WRITE_ORACLE_SELFTEST_ONLY=ffmpeg-missing`, or explain how you ran it alone, with an empty `ORACLE_CACHE`, and show it passing for the right reason.

### Item 9: the `NonAsciiText` text names both places

- The text becomes `non-ASCII text in a comment or title`.
- The strict form follows from it: `... (not allowed in strict mode)`.
- Update the pinned text in `tests/parse_core.rs`, and any test that quotes it.
- The api-contract row already reads correctly.

### Item 10: the written comments are read back in strict mode too

`other_whitespace_is_not_padding` also reads each written file back in strict mode:
- the VT and FF comments give `Ok`, no warnings, and the comment kept;
- the no-break space comment gives `Strict(NonAsciiText)` at 1:2.

## Nearest wrong behaviour, per item

1. **`host_differs`:**
   - a missing line treated as `no`;
   - the field read from the cube instead of the sidecar;
   - the Rust pin built from the same sidecars it checks. It must hold the three names literally;
   - the loop over `no` files replaced by its first file.
2. **Container checksum:** a case run with `CORPUS_ASSUME_HOST=1` by mistake. Grep the output for the mode label.
3. **`observe_ocio`:**
   - the version compared with a prefix (`2.6` matches `2.6.0`);
   - the check made after the manifest is written;
   - the check made only on the first file;
   - exit 1 instead of 2.
4. **`nested()`:** the message checked only for failing cases.
5. **Leniency:**
   - `--mode` read once from the wrong `run.sh` (not `CORPUS_RUN_SH`);
   - `native` treated as strict;
   - `CORPUS_ASSUME_HOST=0` ignored when the mode is native.
6. **The ceiling:**
   - `memory_bound` keeping a fallback default;
   - the gate passing mebibytes where bytes are expected;
   - the red case's override clobbered by the gate.
7. **The kind list:**
   - a wildcard arm;
   - the doc read at run time from a path that wasm cannot open;
   - only one direction checked.
8. **`ffmpeg-missing`:** provisioning run after the case.
9. **The text:** changed in the doc but not in `Display`, or the reverse.
10. **The strict read-back:** asserting only `is_ok()`.

## Acceptance Criteria

- [ ] Items 1 to 10 behave as specified. Each has its red case run, or its mutant killed, listed in the handback with the command and its output.
- [ ] `regen_tier2.sh --selftest` and `observe_ocio.sh --selftest` pass in native mode. `oracle/run.sh selftest` passes.
- [ ] The oracle workflow is green on the PR, with the native job running without `CORPUS_ASSUME_HOST`.
- [ ] `tests/write_oracle.sh --selftest` passes in native mode, including `ffmpeg-missing` run alone.
- [ ] `FUZZ_SECONDS=60 ./ci/gates.sh fuzz` and `REQUIRE_ALL=1 ./ci/gates-selftest.sh` pass. The `fuzz` CI job is green.
- [ ] `cargo test --locked` passes on the host, MSRV 1.90 and wasmtime. `just gates`, `just validate` and `just decisions-index --check` pass.
- [ ] No dependency, no `unsafe` outside `memory_bound`, and no change to any decision.

## Failing Tests

Written before build and watched failing first.

- **`tests/corpus.rs`:** `tier2_host_differs_pinned` (host-only).
- **`regen_tier2.sh --selftest`:**
  - the looped host-stable case;
  - the container-mode checksum cases;
  - the `host_differs` missing and bad-value cases;
  - the two mode-driven leniency cases.
- **`observe_ocio.sh --selftest`:** the control and the version red case.
- **`src/parse/diag.rs` and `src/write.rs` unit tests:** the exhaustive kind lists against the doc.
- **`tests/parse_core.rs`:** `display_text_is_pinned` with the new `NonAsciiText` text.
- **`tests/encoding.rs`:** `other_whitespace_is_not_padding` with the strict read-back.
- **`tests/write_oracle.sh --selftest`:** `ffmpeg-missing` alone.
- **Mutants shown in the handback:**
  - the `nested()` message change;
  - `FUZZ_MALLOC_LIMIT_MB=1`;
  - a host-stable sidecar marked `yes`;
  - each "Nearest wrong behaviour" item.

## Verify plan (for the first verify round)

- **Mutants.** Build each "Nearest wrong behaviour" item as its own mutant, plus the order mutants: the version check after the write, and provisioning after the case.
- **The shell red cases by hand.** Run each in native mode, and read their output, not only the exit codes.
- **The oracle workflow on the PR.** Confirm the native job ran without `CORPUS_ASSUME_HOST`. Read its log with `gh api --allow-escape-sequences`.
- **The two-fault rule** (`equivalence-needs-two-faults`) applies to any equivalence claim.
- **Stop rule:** a survivor is punch-listed only if it lets a script, a gate or a test pass on a real fault it is meant to catch, or changes the one `Display` text.

## Non-Goals

- **Other STAGE-001 carry-overs.** These stay open for the stage close:
  - the Linux aarch64 native run;
  - provenance rows P-01, P-02, P-08 and P-09;
  - pinning outcomes to the brief's cells.
- **Rewording DEC-014.** It is the user's call, raised in the design PR.
- **Any reader, writer or encoding behaviour,** beyond item 9's text.
- **New gates, fuzz targets or dependencies.**

## Notes for the Implementer

- **Container-only cases.** Some checks can only be shown in the container, or in CI. Say which in the handback (`selftest-host-cannot-show-strict-red`). Item 5's `container` stub makes most of this host-runnable.
- **Shell style.** Keep the scripts POSIX `sh`, as they are.
- **Exit codes.** Keep the scripts' rule: 0 for pass, 1 for a finding, 2 for "could not run".
- **Constraints to tick in the PR:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-042) and verify round 1 (HANDOFF-043); edit if you disagree.*

1. **What would I do differently next time?**
   — Ask, in the design, for each red case to prove its own cause, not only its exit code. Two of the builder's fixes were about this:
   - The container-mode checksum case first passed for the wrong reason. On a macOS host, the other listed files fail strict mode, so exit 1 came from them. A one-file copy fixed it.
   - Removing `memory_bound`'s default ceiling needed a gate case of its own, `fuzz-ceiling-unset`, before a restored default would go red.
   This spec was approved in round 1, at 52.21M tokens against a 40M estimate.

2. **Does any template, constraint, or decision need updating?**
   — **DEC-014.** Its Validation paragraph is reworded with your explicit approval: the fuzz gate is now shown red eight ways, and the ceiling has one source. Nothing else in the decision changed.
   **Signals** in `guidance/signals.yaml`:
   - `harness-red-end-to-end` is now at N=4.
   - SPEC-013 evidence is added to `mutant-family-first-round`, `verify-stop-rule`, `verifier-own-worktree` and `estimate-low-by-half`.
   - The accepted STAGE-001 signals `pinned-list-same-file` and `selftest-host-cannot-show-strict-red` were applied here. The pin moved to a different file, and the stub `--mode` cases stand in for the container.
   Template edits remain yours, at the stage close that comes next.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Three optional tidy-ups go to the stage close list:
   - `observe_ocio.sh`'s self-test holds literal tabs and newlines inside `printf` and `awk` strings;
   - nothing stops a second literal `-malloc_limit_mb=2` coming back, because `fuzz-control` pins `=2`;
   - the checksum cases' labels come from the same variable as their mode.
   The other STAGE-001 carry-overs are still open for the stage close: the Linux aarch64 native run, provenance rows P-01, P-02, P-08 and P-09, and pinning outcomes to the brief's cells.

4. **Where was the worst defect caught?** — build. The builder found that the checksum red case passed for the wrong reason; verify found nothing.

5. **What can a user do now that they couldn't before?**
   — `none`: this is test and oracle infrastructure. The only library change is clearer `NonAsciiText` text ("in a comment or title"). STAGE-002 now closes with every carried corpus and oracle check shown to fail on the fault it guards, and a default native oracle run on macOS needs no extra variable.
