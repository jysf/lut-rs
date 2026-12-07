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
  id: HANDOFF-043
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11751205           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 25
  branch: verify/spec-013
  pr: https://github.com/jysf/lut-rs/pull/64
  completed_at: 2026-12-07         # YYYY-MM-DD
  notes: "tokens_total is a floor: this verify session's transcript (subagents/agent-a3274541798d94a23.jsonl), each message.id once at its largest output_tokens, measured before the handback edit and the final commit (75 messages: input 152, cache creation 218,941, cache read 11,476,237, output 55,875); cache-read dominated. estimated_usd is null: no list rates for claude-opus-5-5 are recorded in the repository. Verdict APPROVED at 67d88ed."
  synced_at: 2026-12-07
---

# HANDOFF-043: Verify SPEC-013 (corpus and oracle hardening), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-013` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-013-corpus-and-oracle-hardening-patch-the-carried-stage-001-foll.md`. The ten items, "Nearest wrong behaviour" and "Verify plan" are your checklist.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-042-build-corpus-and-oracle-hardening-patch-the-carried-stage-001-foll.md`. Read the per-item evidence, about 30 mutants, and the deviations.
- **STAGE-001 close:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`, "Carried to the next stage's backlog".
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-005, DEC-009, DEC-012, DEC-013, DEC-014. DEC-014 is untouched by this spec, and its Validation wording is a pending user decision. Do not judge or edit it.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

### Prior related work

- PR https://github.com/jysf/lut-rs/pull/64 at head `67d88ed`. Both CI and the oracle workflow are green: container, native macos-15 and native ubuntu-24.04. The native job runs without `CORPUS_ASSUME_HOST`.

### How to run this round

**1. Run the mutant families, all in this round:**
- **One family per item** (1 to 10), including every "Nearest wrong behaviour" item.
- **The order mutants:**
  - the version check after the manifest write;
  - venv provisioning after the `ffmpeg-missing` case;
  - the `host_differs` validation after the first tool run.
- **The builder's mutants.** Re-run a sample of its kills (at least 10, across items), and write your own versions; do not reuse its patches.

**2. Inject at least two real faults** that the hardened checks are meant to catch. For example:
- a tier-2 cube changed in a copy, with a stale sidecar sha256, under `ORACLE_MODE=container`'s stub;
- a manifest `ocio` cell rewritten by an `--update` run whose stub tool prints `2.6.1`.
Check that the hardened check catches each one.

**3. Apply the stop rule.** A survivor goes on the punch list only if it lets a script, a gate or a test pass on a real fault it is meant to catch, or changes the one `Display` text. Record the rest as accepted residue, with one line each. The rule `equivalence-needs-two-faults` applies to every equivalence claim.

**4. Also check:**
- **The builder's deviations.** Judge each one:
  - the extra gate case `fuzz-ceiling-unset`. The fuzz self-test now has eight red cases; just record the count;
  - `src/doc_kinds.rs` as a test-only module;
  - the `ffmpeg could not be run` grep;
  - the one-file copy for the checksum cases;
  - the workflow step added for `observe_ocio.sh --selftest`.
- **The test-only helper:** `src/doc_kinds.rs` must be `#[cfg(test)]` only. Confirm it is not in the published API, and that `cargo build` without tests does not compile it.
- **Item 7's one-direction check for the writer.** Judge it, given that the Writing section has no per-kind table.
- **The oracle workflow log on PR #64.** Read it with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`, and confirm the native macOS job's env and its `INFO` lines.
- **Run in native mode:**
  - `regen_tier2.sh --selftest` and `--check`;
  - `observe_ocio.sh --selftest`;
  - `oracle/run.sh selftest`;
  - `tests/write_oracle.sh --selftest`;
  - `WRITE_ORACLE_SELFTEST_ONLY=ffmpeg-missing` with an empty `ORACLE_CACHE`.
- **Gates:**
  - `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`;
  - `REQUIRE_ALL=1 ./ci/gates-selftest.sh`;
  - `cargo test --locked` on the host and on MSRV 1.90, and the wasm strategy;
  - `just gates`, `just validate`, `just decisions-index --check`;
  - `gh pr checks 64`.
- **Cost:** the builder's figure (27.48M) is a floor; do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- DEC-014's wording.
- The STAGE-001 carry-overs this spec leaves out: the Linux aarch64 native run, the provenance rows, and pinning outcomes to the brief's cells.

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

- **Branch / PR:** https://github.com/jysf/lut-rs/pull/64 at head `67d88ed`; reviewed on the local branch `verify/spec-013`.
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** yes. Every item behaves as specified; each has a red case run or a mutant killed (below).
- **For `verify`:** ✅ APPROVED at `67d88ed`.

All shell runs were in native mode (the default; `oracle/run.sh --mode` printed `native`, no `ORACLE_*` or `CORPUS_*` variable set), on macOS arm64. Each mutant is one edit applied by a script that runs the command and restores the file byte for byte (`cmp` checked). Gate mutants (item 6) ran on a scratch copy of 67d88ed, never the worktree.

### Whole-run results

- `regen_tier2.sh --check`: exit 0, `INFO` for the three `host_differs: yes` files, `ok` for the two others, no variable set. `--selftest`: all `ok`, including the two looped host-stable cases, the six checksum cases (three per mode), the five mode-driven cases and the six `host_differs` refusals.
- `observe_ocio.sh --selftest`: 7 `ok`, exit 0. The real tool: `observe_ocio.sh --update` exits 0 and leaves `MANIFEST.tsv` unchanged (`git status` clean).
- `oracle/run.sh selftest`: `oracle selftest: all cases passed`.
- `tests/write_oracle.sh --selftest`: exit 0 (five cases). `ORACLE_CACHE=<empty dir> WRITE_ORACLE_SELFTEST_ONLY=ffmpeg-missing sh tests/write_oracle.sh --selftest`: `selftest ffmpeg-missing exit 2 expected 2`, exit 0, and the venv was built into the empty cache.
- `cargo test --locked`: pass on the host and on `+1.90.0` (lib 78 tests, including both doc-kind tests). The wasm strategy (`ci/gates.sh wasm-test`, wasmtime 51.0.0) runs the same 78 lib tests.
- `ci/gates.sh all` (`just gates`): exit 0. `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`: exit 0, `memory_bound` ceiling 2097152. `REQUIRE_ALL=1 ./ci/gates-selftest.sh`: `30 passed, 0 failed, 0 skipped`. The fuzz self-test has eight red cases.
- `just validate`, `just decisions-index --check`: pass. No file under `decisions/` changed; no dependency; no new `unsafe`.
- `gh pr checks 64`: 15 of 15 pass at `67d88ed` (CI run 47777860775, `gate fuzz` 31m22s, `gates self-test` 13m50s; oracle run 47777860778: container, native macos-15, native ubuntu-24.04).
- Oracle workflow log (job 146491850354, `macos-15-arm64`): the step `Re-bake the tier-2 corpus` has only `CORPUS_FRESH_DIR` in its env, and prints `INFO` for `iridas_acescg_to_srgb_17`, `resolve_3d_acescg_to_srgb_17` and `resolve_shaper_3d_17`, `ok` for the other two. The new `observe_ocio.sh --selftest` step ran (7 `ok`). Ubuntu native: five `ok`. Container job: `ORACLE_MODE: container`, five `ok`.

### Mutant families (my own patches; K = killed, S = survived)

1. **`host_differs`.** K missing line accepted as `no` (`a sidecar without host_differs (a no file) is refused: no host_differs message`); K field read from the cube (`control, host mode (all files...): --check exited 1`); K second `no` file lenient (`host-stable resolve_1d_srgb_to_g22_17 with other bytes fails: --check exited 0`); K order: validation after `tool_version` (`a tool ran before the sidecars were checked`). S the loop cut to its first file, alone and with the resolve_1d fault (test-weakening paired with a fault: it shows the loop is what kills that fault). Rust pin: a host-stable sidecar marked `yes` fails `tier2_host_differs_pinned` (left/right differ on `iridas_srgb_to_g22_17`). The pin holds the names as literals in `tests/corpus.rs`.
2. **Container checksum.** K checksum not counted in container mode (`container mode: a changed cube whose sidecar sha256 is stale fails: --check exited 0`); K not counted in host mode (the host label fails). So each mode's cases really run in that mode. S the container cases passed `1` instead of `$assume` together with the container fault: the label comes from the same loop variable, so the label alone cannot show a mislabelled case (residue).
3. **`observe_ocio`.** K prefix compare (`a prefix of the pinned version (2.6) (exit 0)`); K order: check after the write (`another version ... (exit 2 ...)`: the manifest changed); K first file only (`another version on the second file only (exit 0)`); K exit 1; K missing line accepted (`no OCIO Version line (exit 0)`); K note silent without `--update`. S the note sent to stdout instead of stderr (the self-test merges the streams; residue, no fault passes).
4. **`nested()`.** K hook text changed (`exit 77 without the hook's line`); K a silent `exit 77` on the call-site path. S the new `else` branch removed with the hook text changed (`all cases passed`): the old code, shows the new check is load-bearing.
5. **Leniency.** K mode read from the real `oracle/run.sh` (`mode container, CORPUS_ASSUME_HOST unset: a listed file with other bytes did not fail`); K `native` strict; K `CORPUS_ASSUME_HOST=0` ignored.
6. **The ceiling** (scratch copy). K `FUZZ_MALLOC_LIMIT_MB=1` (`memory_bound: BREACH on "max_len unknown keywords" (lenient): single allocation of 1572864 bytes reaches the ceiling 1048576 bytes`); K MiB passed as bytes (`ceiling 2 bytes`); K override clobbered (trimmed gate self-test: `FAIL fuzz-single-alloc: gate 'fuzz' passed on the violation`); K `memory_bound` fallback default (`FAIL fuzz-ceiling-unset: gate 'fuzz' passed on the violation`). The trimmed self-test's control passed both cases. S a second literal `-malloc_limit_mb=2` put back with `FUZZ_MALLOC_LIMIT_MB=4` (residue: it reverts the fix; libFuzzer still enforces 2 MiB; `fuzz-control` pins `=2` only).
7. **Kind lists.** K new `WarningKind` variant (`cargo build` passes; the test build fails `E0004 ... WarningKind::Mutant not covered` at `src/doc_kinds.rs:21`); K new `WriteError` variant; K `Bom` row removed; K `Bogus` row added; K `ValueTooLarge {` and `EncodingMarker` unnamed in Writing (`not named in ## Writing`); K wildcard arm alone (`clippy -D warnings`: four `unreachable pattern`); K wildcard arm plus a new variant: the test passes but clippy still fails through the other four enums. S a bogus write kind named in the Writing prose (the one-direction check; residue, judged below).
8. **`ffmpeg-missing`** (empty cache each run). K order: provisioning after the case (`no "ffmpeg could not be run" in the output`); K provisioning removed; red path: provisioning fails gives `ffmpeg-missing: native venv not available`, exit 1. S provisioning after the case with the text check removed (exit 2 from the missing python passes): shows the `ffmpeg could not be run` check is load-bearing.
9. **Text.** K the old text in `Display`; K `... comment or TITLE` (`display_text_is_pinned`).
10. **Strict read-back.** K strict accepts non-ASCII comment text (`tests/encoding.rs:865`); K a strict-only column off by one (`left: ParseError { line: 1, column: 3, ...}`, the new assertion); K strict refuses the VT comment (`tests/encoding.rs:874`). (A column fault in both modes is killed by the older lenient assertion.)

Builder's kills re-run with my own patches: 1 (four), 2, 3 (six), 4, 5 (three), 6 (four), 7 (five), 8, 9, 10: more than ten across items, all killed.

### Real faults injected

- **RF1.** A copy of tier 2 holding only `resolve_shaper_3d_17`, one digit of its cube changed, sidecar sha256 stale; `CORPUS_ASSUME_HOST` unset and a stub `run.sh` whose `--mode` prints `container`: `tier2/resolve_shaper_3d_17.cube: sidecar sha256 does not match the committed cube`, exit 1. With the sha256 made consistent: `bytes differ from a fresh run of its sidecar command (char 91, line 4)`, exit 1.
- **RF2.** `observe_ocio.sh --update` on a copy of tier 1 with a stub tool printing `OCIO Version: 2.6.1` and a reject: `observe_ocio: OpenColorIO 2.6.1 is not the pinned 2.6.0; --update refused`, exit 2, manifest byte-identical. Control: the same stub at 2.6.0 exits 0 and rewrites both cells to `reject ...`, so the refusal is what kept them.
- **RF3.** `iridas_srgb_to_g22_17.cmd` set to `host_differs: yes`: `regen_tier2.sh --check` exits 0 (as the spec expects), `tier2_host_differs_pinned` fails, and `--selftest` also fails (its `want_file` is fixed to that file).
- **RF4.** `FUZZ_MALLOC_LIMIT_MB=1`: the gate fails in `memory_bound` (family 6).
- `--adopt` on a copy keeps every `host_differs` line; the only difference is the default `produced_by` text.

### Accepted residue (one line each)

- Item 1: the shell self-test cannot see a `yes`/`no` flip in a sidecar other than `want_file`; the Rust pin in a second file is the designed check.
- Item 1: Rust's `sidecar_value` trims, the shell's does not; `yes ` is refused by the shell before any comparison, so no fault passes.
- Item 2: the mode label is derived from the loop variable; the per-mode checksum faults show the modes are real.
- Item 3: the note goes to stderr but the self-test reads both streams; no fault passes.
- Item 6: re-adding a literal `-malloc_limit_mb` reverts the fix; libFuzzer still enforces its limit on long runs.
- Item 7: the writer check is one-way (no per-kind table to read back).
- `observe_ocio.sh`'s self-test block has literal tabs and newlines inside `printf`/`awk` strings and two long runs of spaces (lost line continuations); it works and reads oddly.

`equivalence-needs-two-faults`: no survivor is claimed equivalent. Each one that could hide a fault was run with that fault (families 1, 2, 4, 6, 7, 8).

### Deviations judged

- **`fuzz-ceiling-unset`:** accepted, and needed: without it nothing kills "`memory_bound` keeps a default" (my mutant killed only by it). The fuzz self-test has eight red cases.
- **`src/doc_kinds.rs` test-only:** accepted. `#[cfg(test)] mod doc_kinds;` is private. A `compile_error!` in it leaves `cargo build`, `--release` and `--features std` green and fails only the test build. The doc is read with `include_str!`, so wasm runs it.
- **`ffmpeg could not be run` grep:** accepted and load-bearing: without it the case passes on a missing python (two-fault survivor in family 8).
- **One-file copy for the checksum cases:** accepted. Without it, on a host, the other listed files fail strict container mode, so the exit code cannot be attributed.
- **Workflow step for `observe_ocio.sh --selftest`:** accepted. It ran green on the macOS native job.
- **Item 7's one-direction writer check:** accepted. The Writing section is prose plus a field table; prose names many non-kinds (`TextField`, `Title`, `Fixed(`), so a reverse check has nothing to parse.

### Cost self-report

- **Tokens (total):** 11,751,205, a floor (measured before this edit and the final commit).
- **Estimated USD:** null (no list rates for claude-opus-5-5 in the repository).
- **Duration (minutes):** about 25.
- **Source of the number:** transcript, `subagents/agent-a3274541798d94a23.jsonl`, each `message.id` once at its largest `output_tokens`.

### Drift and new artifacts

- **New decisions emitted:** none. DEC-014 is untouched; its Validation wording is a pending user decision.
- **Deviations from spec:** none by the verifier.
- **Follow-up work identified:** none blocking. Optional: tidy `observe_ocio.sh`'s self-test strings.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. "Grep the output for the mode label" (item 2) cannot tell a mislabelled case, since the label and the mode come from one variable; a per-mode fault is the real check.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Build the trimmed gate self-test (cases defined, helpers kept) first; my first trim dropped the helper definitions along with the case lines.

4. **Which kind of context problem was the worst one above?**
   — clarity
