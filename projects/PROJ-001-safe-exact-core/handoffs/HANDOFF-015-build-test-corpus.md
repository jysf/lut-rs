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
  id: HANDOFF-015
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-4-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-03
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-005

project:
  id: PROJ-001
  stage: STAGE-001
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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: transcript
  tokens_total: 41446740
  estimated_usd: null
  duration_minutes: 37
  branch: feat/spec-005-test-corpus
  pr: 29
  completed_at: 2026-12-03
  notes: "Re-summed by the orchestrator from the complete build subagent transcript (140 messages before the rework turn, each message.id counted once at its largest output), replacing the 39,852,271 floor. The rework turn after verify round 1 (10,368,024) is recorded as a second build session in the spec; this handback.tokens_total is the first build session only. estimated_usd null: list rates were not available."
  synced_at: 2026-12-03
---

# HANDOFF-015: Test corpus

## Delegation Summary

One sentence: `<from_agent>` (acting as `<from_role>`) hands `SPEC-005`
to `<to_agent>` (acting as `<to_role>`) for the **`<cycle>`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-005-test-corpus.md` (read "Verified at design time", "Outputs" and "Failing Tests" twice; the 65-point identity is not committed, on purpose, pending the architect)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-005-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-009` — the four tiers, the per-file licence rule, shown-red; do not edit it.
- `DEC-005` — the reader table and defaults the manifest records.
- `DEC-011` — public-friendly content (no home paths or usernames in sidecars).
- `DEC-012` — tests run on the MSRV toolchain and under wasmtime.

### Constraints that apply

`provenance-and-clean-room`, `oracles-shown-red`, `public-friendly-content`, `zero-runtime-dependencies`.

### Prior related work

- SPEC-004 (`oracle/`): use `oracle/run.sh` with `ORACLE_HOST=1`; do not start Docker. Its verify rounds found checks that could not tell a right call from a wrong one that gives the same output, boundary cases without an at-the-bound control, and a stale file masking a failed tool run. Give each red case here a control, an at-the-bound case and a check that deletes stale output before running a tool.
- Cost: sum your transcript after your last commit and CI wait, or label it a floor.

## Expected Deliverables

- Everything in the spec's "Outputs"; `cargo test --locked`, `just gates`, `tests/corpus/regen_tier2.sh --check` and `tests/corpus/fetch_selftest.sh` pass.
- A PR from `feat/spec-005-test-corpus` with the description from `just pr-body SPEC-005 build`.
- In the handback: which tier-3 files (if any) and how each licence was confirmed; whether macOS and Linux tier-2 bytes are equal; what `resolve_cube` wrote without a shaper; every row where OCIO disagreed with the brief; whether `tests/corpus.rs` runs on WASI.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered
  honestly (*"nothing was unclear"* is suspicious)?
- Decision drift — run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- For any criterion claiming **runtime behavior** (a component registers, a hook
  fires, a binary resolves on PATH, a config takes effect), confirm the
  *behavioral* surface was exercised — not just the shape validated. That is the
  defect class that escapes (AGENTS.md §12).
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Any parser, writer or evaluator; any test that the crate reads these files.
- Fuzz seeds and benchmark inputs.
- Dev-dependencies of any kind.
- Editing DEC-005 or DEC-009 (report in `guidance/questions.yaml`).
- Committing the 65-point identity, or any third-party file without a read and confirmed licence.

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

- **Branch / PR:** `feat/spec-005-test-corpus`, PR number in the `handback.pr` field above.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Yes, with one limit stated here: `oracle/run.sh exec` was run in host mode locally and in the pinned container only by the oracle job on this PR (Docker was not started locally, as instructed).
- **Checks run (all green):** `cargo test --locked` on the host and on 1.90.0 (inside `just gates`), `just gates` (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps), `tests/corpus/regen_tier2.sh --check` and `--selftest`, `tests/corpus/fetch_selftest.sh`, `oracle/run.sh selftest` (with `ORACLE_HOST=1`), `just validate`.
- **`tests/corpus.rs` on WASI:** gated off with `#![cfg(not(target_os = "wasi"))]`; the wasm32-wasip1 run builds it and runs 0 tests. DEC-012 says the wasm32 run executes the test binaries; this one is an empty binary there by design (it reads files).
- **Tier-3 files (2) and how each licence was confirmed:**
  - `tier3/green_to_white.cube`, from `cybars69/lut-s` at commit `8a99c70f07b010394a2947697c4a3cb7724d0084`: read the repository's `LICENSE` at that commit (standard CC0 1.0 Universal legal code, sha256 `a2010f34...0499`) and its root listing (that file, `LICENSE` and two LUTs; nothing marks a file as different).
  - `tier3/gyroflow_legal_to_full.cube`, from `IRCGraphic/D-Cinelike-and-Normal-Blockbuster-LUTs` at commit `1e210c0ee822fb85ca2e4c570d27be2f60539e13`: read its `LICENSE` (the same text, same sha256), its `README.md` (no licensing statement, no per-file exception) and its listing. The other LUTs in that repository (about 7 MB each) were not taken.
  - Neither file names an author (open question `corpus-tier3-authorship`). The two other sources named in the spec (the free packs marked no redistribution) were not touched. Ledger rows P-13 and P-14.
- **macOS versus Linux tier-2 bytes:** not equal for three of five files. The first oracle run on this PR (linux x86_64 container) re-baked the five files: `iridas_srgb_to_g22_17` and `resolve_1d_srgb_to_g22_17` matched the host's bytes; `iridas_acescg_to_srgb_17`, `resolve_3d_acescg_to_srgb_17` and `resolve_shaper_3d_17` differed (204 and 848 rows, by 1e-6 in the last printed digit). Per the spec the committed bytes are now the container's: the workflow keeps the fresh files as an artifact and `regen_tier2.sh --adopt` wrote them in; the host `--check` prints `INFO` for those three and does not fail. The macOS host run twice gave identical bytes. A local aarch64 Linux container was not run.
- **What `resolve_cube` wrote without a shaper:** for a transform with channel crosstalk (ACEScg to sRGB texture) a file with only `LUT_3D_SIZE 17` and the rows, **byte-identical to the `iridas_cube` file** for the same command (equal sha256). For a transform without crosstalk (sRGB texture to gamma 2.2) it wrote a 1D file (`LUT_1D_SIZE 17`, rows). No `LUT_*_INPUT_RANGE` or `DOMAIN_*` line in either case. With `--shaperspace ACEScct --shapersize 1024` it wrote `LUT_1D_SIZE 1024`, `LUT_1D_INPUT_RANGE -0.006917 222.860901`, `LUT_3D_SIZE 17`, shaper rows then 3D rows. It refuses a shaper space when the input-to-shaper conversion has crosstalk. Question `corpus-resolve-3d-only-identical`.
- **Rows where OCIO disagreed with the expected lenient outcome (14 of 54 files, each with a note):** OCIO accepts, expected error: `domain_min_ge_max` (reversed domain), `keyword_repeated`, `comment_invalid_utf8`, `number_nan`, `number_inf`, `number_hex`, `number_too_large` (1e38 kept), `rows_1d_wrong` (extra 1D row ignored). OCIO rejects, expected accept with warning: `comment_trailing`, `keyword_unknown`, `keyword_after_data`, `bom`, `lone_cr`, `domain_and_range`. OCIO's own maximum 3D size is 129. Question `corpus-ocio-accept-reject`.
- **Brief versus DEC-005:** two rows differ (DOMAIN/INPUT_RANGE mix, keyword case); the manifest records DEC-005 with an `OPEN:` note. Question `corpus-brief-vs-dec005-rows`. No DEC was edited.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** see `handback.tokens_total` above: 271 input, 395,091 cache creation, 39,280,099 cache read and 176,810 output tokens over 136 messages, from the agent's own transcript (each `message.id` once, largest `output_tokens`), measured after the last push and the green CI run and before the final commit that records it. A small floor. Two CI rounds (the first oracle run failed on the container's different tier-2 bytes) are included.
- **Estimated USD:** null; the list rates of the model that ran (`claude-sonnet-5-5`) are not known to the build agent.
- **Duration (minutes):** about 37 of wall time, from the transcript's first timestamp.
- **Source of the number:** the session transcript under the agent's `subagents/` directory (`basis: transcript`).

### Drift and new artifacts

- **New decisions emitted:** none. The `exec` mode of `oracle/run.sh` is small tooling, not a decision.
- **Deviations from spec:**
  - `oracle/run.sh` gained an `exec <command> [args]` mode (host and container). The spec's Outputs do not list the file, but "runs `ociochecklut` ... via `oracle/run.sh`" and the tier-2 bake are impossible without it: `run.sh` could only run `oracle.py` subcommands. SPEC-006 also edits `run.sh`; expect a small merge there.
  - `tier1_manifest_complete`: "every reader-row name appears once" and "two files for rows that depend on a pair" conflict. Resolved as: the brief's row name appears exactly once (the primary file), and variants use `<row> / <variant>`; the DEC-005 additions use `DEC-005 / ...`; synthetic files use `Synthetic / ...`.
  - "Record the row as `open`" conflicts with "`lenient`/`strict` use only the three allowed values". Resolved as: the DEC-005 outcome in the columns and a note starting `OPEN:`.
  - 54 tier-1 files, not "about twenty": 21 row files, 12 variants and controls (including the 250-byte at-the-bound file), 12 DEC-005 number-grammar and text-field files, 9 synthetic. Identities are named `identity_2.cube`, `identity_17.cube`, `identity_33.cube`, `identity_1d_2.cube`, `identity_1d_17.cube`.
  - Tier 2 has five files (the committed bytes are the container's): an Adobe in-range file, an Adobe out-of-range file, a Resolve 3D-only file (identical bytes to the Adobe one), a Resolve 1D-only file and a Resolve shaper file (171 KB).
  - Extras beyond the Outputs: `regen_tier2.sh --selftest` (the failing test for `--check`, also run by the workflow), a brief-table check (`brief_table_matches_row_list`), a `tier3: none` rule in the `NOTICE` test, `identity_65_in_memory`, provenance row P-15 (the OCIO built-in configuration), and the `oracle/selftest.sh` slack mutants run inside the self-test (the self-test itself shows each tightened margin red against a sed-edited copy of `oracle.py`) plus three `1e-6` cases.
  - Workflow: also triggers on `tests/corpus/**`, keeps the container's freshly baked tier-2 files as an artifact (`actions/upload-artifact`, pinned by commit SHA, v7.0.2) and runs the later corpus steps even if the byte check fails. `regen_tier2.sh` gained `--adopt DIR`, a host-informational mode and `CORPUS_*` variables.
- **Selftest margins:** `compare_max_abs_just_over` now uses `0.49999999999999994` (one double below 0.5) and `compare_min_exact_just_over` `0.9950000000000001` (one double above 0.995). Run for real against `oracle/oracle.py` with the comparison edited to add slack: `+1e-5` on max_abs, `+1e-6` on max_abs and `-1e-5` on min_exact each failed the self-test at the just-over case (the old 1e-4 margins would not have caught 1e-5). The `1e-6`-on-`1e-6` case is also shown red by `compare_max_abs_1e6_just_over` against an error one f32 above 1e-6.
- **Follow-up work identified:** the STAGE-002 tests that the real writer reproduces the tier-1 bytes and that the reader meets the manifest's expected outcomes; settling the five questions above; if the container run shows other digits, regenerate tier 2 from it.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Three internal conflicts (see Deviations): "appears once" against "two files for pair rows", "record as open" against the three allowed values, and that `oracle/run.sh` could not run a tool at all although the spec says to run `ociochecklut` through it. The spec also never said where the tool's failure modes (a "could not be located" message versus a real rejection, or a build-time error that is not a parse error) must be told apart; the first run of `observe_ocio.sh` hit both.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — SPEC-006 (native oracle mode) changes `oracle/run.sh` and `selftest.sh` too; the handoff said to keep SPEC-005's margins but did not warn that `run.sh` is shared. DEC-012's wasm run is a decision that this spec has to carve out of (gating the file off on WASI); it is listed only in the acceptance criteria, not in the handoff's decisions.

3. **If you did this task again, what would you do differently?**
   — Run the tool over a small sample of the reader files before writing the manifest rules, since OCIO disagreed on 14 of them and the divergence rule (a note is required) then shaped the checks; and keep the large red-case list in `tests/corpus.rs` smaller by building the damaged copies from one helper.

4. **Which kind of context problem was the worst one above?** — one word from the fixed vocabulary:
   — actionability

### Rework after verify (HANDOFF-017 punch list, new PR from `feat/spec-005-rework`)

Items 1 to 9 and 11 are fixed; item 10 is deferred (see below). Each fix was checked by re-running the verifier's mutant, or a new one, and each goes red for the stated reason.

| # | Fix | Mutant that now goes red |
|---|---|---|
| 1 | `regen_tier2.sh --selftest` shows the container-strict path (`CORPUS_ASSUME_HOST=0`): a `HOST_DIFFERS` file with other bytes (sidecar checksum kept consistent) must fail there and is informational only in host mode. `CORPUS_STRICT` is gone; the self-test no longer forces a mode on every case. | S1 (leniency without the host condition): `container mode: a HOST_DIFFERS file with other bytes fails` |
| 2 | `--check` compares every committed cube with its sidecar sha256 first (fails in both modes), and host INFO applies only to the three named files (`HOST_DIFFERS`). README rewritten to match. | R3d/e (changed byte, stale sidecar): `host mode: a changed cube whose sidecar sha256 is stale fails`; widening the leniency to any file: `host mode: a host-stable file with other bytes fails`; dropping the checksum check: red |
| 3 | `--selftest` runs on a macOS host: controls use the host-stable files, the damaged copies carry a re-summed sidecar so only the byte comparison can notice. Passes on the host here; in the container the same cases run unchanged (the INFO bound is shown by simulated damage, not by real host differences). | the host control used to fail; it now passes |
| 4 | Sidecar output names `../x.cube`, `/x.cube`, `.hidden.cube`, `sub/x.cube` are refused before anything runs. | S4 (rule dropped): `output name ../x.cube was not refused` |
| 5 | A tier-3 `NOTICE` entry must carry non-empty `source`, `commit` and `licence` fields (the set is pinned to the three); red case per missing and per empty field. | R5c (check disabled) and a reduced field set: red |
| 6 | A primary reader row given to a second file fails naming the row and the count 2. | R7 (`count != 1` weakened to `== 0`): `tier1_manifest_complete` |
| 7 | `BUDGET_BYTES` is the literal 4,194,304 and the tests assert 4,194,304 passes and 4,194,305 fails, independent of the constant. | R6 (`BUDGET_BYTES + 1`): `corpus_size_budget` |
| 8 | A CRLF file with one extra lone CR fails `crlf` ("9 LF, 9 CRLF, 10 CR"). | R8 (`cr == lf` dropped): `tier1_property_checks` |
| 9 | The marker set is pinned by a literal `assert_eq!`; the account name is no longer a marker (the `/Users/` and `/home/` prefixes cover home paths). | R11 (`/Users/` removed) or any added marker: red |
| 11 | `oracle/selftest.sh` uses one variable each (`MAX_ABS_JUST_OVER`, `MIN_EXACT_JUST_OVER`) for the case and its slack mutant. | loosening `MIN_EXACT_JUST_OVER` to 0.9951 (O4/O9): `mutant_min_exact_slack_1e-5` fails; likewise for max_abs |

**Deferred: item 10** (pin each primary row's expected lenient and strict value to the brief's cell text, and the DEC-005 rows to a literal list). Low priority per the verifier; a change to the generator and manifest together (R4b/c) still survives. A follow-up spec or the STAGE-002 reader tests can take it.

**Not verified:** the container's own run of the reworked `--selftest` and `--check` (the oracle job on the rework PR is the first run; Docker was not started). On the host: `cargo test --locked` (host and 1.90.0 through `REQUIRE_ALL=1 just gates`, exit 0), `just validate`, `regen_tier2.sh --check` and `--selftest`, `fetch_selftest.sh` and `oracle/run.sh selftest` (host mode) all pass.
