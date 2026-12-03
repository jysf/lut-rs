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
  id: HANDOFF-017
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8487253         # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 9
  branch: verify/spec-005
  pr: 29
  completed_at: 2026-12-03         # YYYY-MM-DD
  notes: "Verify round 1 of merged PR 29 (main at fea208f), local branch verify/spec-005, not pushed. tokens_total is summed from this agent's own transcript (each message.id once, largest output_tokens) just before the commit that records it, so it is a small floor. estimated_usd is null because the list rates of claude-opus-5-5 are not in docs/cost-tracking.md; the orchestrator can price it from the same transcript."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-017: Test corpus (verify)

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-005` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle. PR 29 was merged before verify, so you review merged `main` at fea208f, on branch `verify/spec-005`.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work. Keep the
list tight, but don't omit anything necessary.

### Check beyond the acceptance criteria

- Build handoff and handback: `HANDOFF-015`. Spec: `specs/SPEC-005-test-corpus.md`. Decisions DEC-005, DEC-009, DEC-011, DEC-012; constraints `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`.
- **Mutate, do not just run.** For each rule in `tests/corpus.rs`, `regen_tier2.sh --check/--selftest`, `fetch_tier4.sh`, `fetch_selftest.sh` and the tightened `oracle/selftest.sh` margins: for each, ask whether it can tell the right behaviour from the nearest wrong one that gives the same output (generator off by one node, a manifest row swapped, a file edited by one byte, a manifest expectation flipped, a notice entry removed, the size budget +1, slack of 1e-5 on the two margins). List each mutant and the case that caught it; a survivor is a punch-list item. Restore every mutation.
- **Spec ambiguities the builder resolved alone:** row naming for pair rows, and recording `open` rows as DEC-005 values with an `OPEN:` note. Judge both.
- **Tier 3:** read both licence pages yourself (CC0 claim, commit pins, checksums); confirm the two no-redistribution sources were not touched and `NOTICE` matches the files.
- **Tier 2:** committed bytes are the container's; host `--check` prints INFO for three files. Is that a silent pass for a real fault? Does `--check` still go red for a damaged file on those three?
- **OCIO disagreement (14 of 54):** each has a manifest note and question; confirm none is hidden.
- **`oracle/run.sh exec` addition**: any way it lets a tool run unpinned or with an implicit interpolation.
- **Scope and hygiene:** nothing under `src/`, no dependency, public-friendly (DEC-011), no network at `cargo test` time, wasm32-wasip1 gate sensible, corpus size budget.
- The builder's cost (39,852,271) is a floor; do not re-sum it.

### Context the Receiving Agent Needs (primary)

### Primary

- **Project brief:** `./projects/PROJ-001-<slug>/brief.md`
- **Stage:** `./projects/PROJ-001-<slug>/stages/STAGE-001-<slug>.md`
- **Spec:** `./projects/PROJ-001-<slug>/specs/SPEC-005-<slug>.md`
- **Reviewer brief (OPTIONAL, verify handoffs):** `./guidance/agents/<lens>.md` —
  pick a lens if this review should look at one thing hard. Omit for a
  general review; see `./guidance/agents/README.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md` — this repo's test
  framework, lint quirks, runtime globals and gotchas. Read it; it exists so a
  cold agent doesn't rediscover them (DEC-004 rule 5).

### Decisions that apply

- `DEC-NNN` — <one-line summary of why this matters here>
- `DEC-MMM` — <one-line summary>

### Constraints that apply

Check `./guidance/constraints.yaml` for full text. These constraints
apply to the paths touched by this task:

- `constraint-id-1` — <one-line summary>
- `constraint-id-2` — <one-line summary>

### Prior related work

- `HANDOFF-YYY` — <one-line summary, if relevant>
- `PR #NNN` — <link, if relevant>

## Expected Deliverables

*(For a `verify` handoff, replace this block with the verify contract below.)*

- Code changes implementing SPEC-005's Acceptance Criteria.
- All failing tests in SPEC-005 now passing.
- Any new tests required to cover edge cases.
- A PR against `main` from branch `feat/spec-XXX-<slug>`.
- PR description from `just pr-body SPEC-005 build`: it fills this
  handoff ID, the spec, stage and project IDs, the referenced and new
  `DEC-*`, and the constraints the diff touches (tick the ones you checked).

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

Explicit list of what this handoff does NOT include. If the receiving agent
thinks any of these need to happen, they should create a new spec in
the stage's backlog, not expand this handoff.

- Editing code, corpus files or decisions (report; do not fix).
- Starting Docker. Use `ORACLE_HOST=1`; the container ran in CI only and its green run is evidence.
- SPEC-006 (native oracle) and its `oracle/run.sh` overlap.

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

- **Branch / PR:** reviewed merged PR 29 (main at fea208f, identical tree to the PR head 8b0d8d1); notes on the local branch `verify/spec-005`, not pushed.
- **Completed at:** 2026-12-03
- **All acceptance criteria met?** Mostly. The corpus, manifest, tier 2, tier 3, tier 4 and the oracle margins do what the spec asks, and every check passes. But mutation testing found checks that can be weakened with nothing going red (the punch list below), and the handback's claim that `regen_tier2.sh --selftest` passes on the host no longer holds.
- **For `verify`:** ⚠ PUNCH LIST (11 items, below).

**Checks run (host, macOS arm64, `ORACLE_HOST=1`, no Docker):**

- `REQUIRE_ALL=1 just gates`: green (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps). `tests/corpus.rs` runs 10 tests on the host and on 1.90.0 and 0 on `wasm32-wasip1` (gated with `#![cfg(not(target_os = "wasi"))]`; it reads files, so the gate is sensible). `just validate`: green. No change under `src/`, `Cargo.toml`, `Cargo.lock` or `deny.toml`. The corpus is 2,949,174 bytes, under the 4 MiB budget. `cargo test` uses no network.
- `oracle/run.sh selftest`: green with `ORACLE_PYTHON` set to the Python that can import PyOpenColorIO. It fails at `pins_match` with the default `python3`, which is an environment issue, not a fault.
- `regen_tier2.sh --check` on the host exits 0 and prints `INFO` for the three ACES files. `--selftest` on the host **fails at its own control** (`control: --check failed on an undamaged copy`), because the control runs strict on all five files and three of them differ on macOS. It passes when given a copy that holds only the two files whose host bytes match the container's. The PR 29 oracle job (container, head 8b0d8d1) shows all five files `ok`, `--selftest` green and `fetch_selftest.sh` green.
- `fetch_selftest.sh`: green.
- `observe_ocio.sh` re-run on the host: all 54 verdicts and messages equal the manifest's `ocio` column exactly. All 14 rows where OCIO disagrees with the lenient column have a note, and the test enforces that (mutant R14). The two `OPEN:` rows also have notes. Nothing is hidden.
- Tier 3 was checked through the GitHub API and raw files at the pinned commits. Both `LICENSE` files are the CC0 1.0 legal code, with sha256 `a2010f34…0499` as recorded. Both committed files are byte-identical to the upstream files (sha256 `a071ca4e…3b6f` and `90549cff…c80a`). The file lists match the handback. The IRCGraphic repository also holds a zip that was not taken. Its README describes the Gyroflow LUT as the author's own utility and gives no per-file terms. No file from the RocketStock or FilterGrade packs was touched (the names appear only in the spec). `NOTICE` matches the files, and ledger rows P-13 to P-15 are present.

**Mutants** (each applied to the working tree, run, and restored byte for byte; `git status` was clean afterwards; script at the scratchpad `mutate.py`):

| # | Mutant | Caught by |
|---|---|---|
| R1a | generator: node 3 of the 2-point table `1 1 1` | `tier1_files_match_generator` |
| R1b | generator: invert uses green for blue | `tier1_files_match_generator` |
| R1c | generator: long line built at 252 bytes | `tier1_files_match_generator` |
| R2a | manifest: row names of crlf and lone_cr swapped | `tier1_manifest_complete` |
| R2b | manifest: file names of bom and crlf rows swapped | `tier1_manifest_complete` |
| R2c | manifest: ocio cells of comments and bom swapped | `tier1_manifest_complete` |
| R3a | tier 1 `identity_2.cube` one byte | `tier1_files_match_generator` |
| R3b | tier 3 `green_to_white.cube` one byte | `notice_matches_files` |
| R3c | tier 2 `resolve_shaper_3d_17.cube` one byte | `notice_matches_files` (cargo) |
| R3d/e | the same damage, and one byte in host-stable `iridas_srgb_to_g22_17.cube`, under host `--check` | **SURVIVED** (exit 0, INFO for every file) |
| R4a | manifest only: blank_lines strict flipped | `tier1_manifest_complete` |
| R4b/c | generator and manifest flipped together (blank_lines strict; number_nan lenient) | **SURVIVED** |
| R5a/b | NOTICE: tier-3 entry removed / tier-2 entry removed | `notice_matches_files` |
| R5c | NOTICE: source, commit and licence fields removed (sha kept) | **SURVIVED** |
| R6 | `BUDGET_BYTES` + 1 | **SURVIVED** (8 MiB is caught by `corpus_size_budget`, `identity_65_in_memory`) |
| R7 | "appears once" weakened to "appears at least once" | **SURVIVED** |
| R8 | crlf predicate without `cr == lf` | **SURVIVED** |
| R9 | tier-1 length difference ignored | `tier1_files_match_generator` |
| R10 | sidecar sha256 not compared | `notice_matches_files` |
| R11 | `/Users/` removed from the private markers | **SURVIVED** |
| R12 | bom predicate checks two bytes | `tier1_property_checks` |
| R13 | long_line predicate `>=` | `tier1_property_checks` |
| R14 | OCIO divergence needs no note | `tier1_manifest_complete` |
| S1 | regen: host INFO leniency applies without `ORACLE_HOST` (so in CI too) | **SURVIVED** `--selftest` |
| S2 | regen: byte comparison always ok | `--selftest` (cubesize 16) |
| S3 | regen: tool version not compared | `--selftest` (version) |
| S4 | regen: output-name rule (`*/* \| .*`) dropped | **SURVIVED** `--selftest` |
| S5 | regen: stale output not removed before bake | survived; equivalent in the current flows (fresh temp dir per run, a failed bake already `fail`s) |
| S6 | regen: `ociobakelut` prefix rule dropped | `--selftest` |
| F1–F6 | fetch: checksum skipped; `..` allowed; stale file kept; every curl failure treated as "no network"; `http://` allowed; download written straight to the cache name | `fetch_selftest.sh`: each caught (wrong checksum, `a..b.cube`, stale file, missing source, http url, wrong checksum) |
| O1/O2/O3 | `oracle.py` +1e-5 on max_abs, −1e-5 on min_exact, +1e-6 on max_abs | `compare_max_abs_just_over`, `compare_min_exact_just_over`, `compare_max_abs_just_over` |
| O10 | min_exact slack applied before the comparison (the line itself untouched) | `compare_min_exact_just_over` |
| O5 | max_abs case loosened to 0.4999 and +1e-5 slack | `compare_max_abs_1e6_just_over` (the 1e-6 case backs it up) |
| O4/O9 | min_exact case loosened to 0.9951 (alone; and with a −1e-5 slack set before the comparison) | **SURVIVED** |

**Judgements asked for in the handoff:**

- Pair-row naming (`<row> / <variant>`, primary name exactly once; `DEC-005 / …`, `Synthetic / …`): sound, and it keeps "appears once" meaningful. But "once" is only tested against zero (item 6).
- `open` rows recorded as DEC-005 values with an `OPEN:` note: sound. DEC-005 lines 40–41 decide both rows, the three-value invariant holds, and the question is raised. I checked every primary and DEC-005 row's two columns by hand against the brief's table and DEC-005, and all are right today.
- Tier 2 on the host: yes, a silent pass for a real fault. Host `--check` treats every byte difference as INFO, including the two files the README says match. It never compares a committed cube with its sidecar sha256. `cargo test` (sha) and the container job do catch unrecorded damage.
- `oracle/run.sh exec`: the container path runs with `--network none` in the pinned image. Baking samples an analytic built-in transform at grid nodes, and the OCIO evaluations in the notes are at nodes, so there is no implicit interpolation. In host mode `exec` runs whatever is on PATH without a pins check. `regen_tier2.sh` guards this with its version comparison, but `observe_ocio.sh --update` does not (non-blocking).

**PUNCH LIST**

1. `regen_tier2.sh --selftest` never exercises the non-strict path: every case sets `CORPUS_STRICT=1`. Dropping the `ORACLE_HOST = 1` condition from the INFO branch (S1) turns the oracle job's own `--check` (which sets no `CORPUS_STRICT`) into INFO-and-exit-0 for any difference, and the self-test stays green. Add a red case that runs `--check` on a damaged copy without `CORPUS_STRICT` in the container path and expects exit 1.
2. Host `--check` prints INFO and exits 0 for a byte difference in **any** tier-2 file. That includes the two files whose host bytes match the container's, which contradicts `tests/corpus/README.md` ("prints `INFO` for those three files"), and it never checks the committed cube against its sidecar `sha256:` (R3d/e). Keep host leniency to the files known to differ, or check the sidecar sha256 first so committed-file damage is red on every platform. Make the README match.
3. `regen_tier2.sh --selftest` fails on the host at its control since the container bytes were adopted, but HANDOFF-015 lists it among the checks that pass. Make it runnable on the host (for example, a strict control over the host-stable files only), or state in the README that it runs only in the container.
4. No red case for `bake`'s output-name rule (`*/* | .*`): with the rule deleted, `--selftest` stays green (S4). Add a sidecar whose output name is `../x.cube` (and `/x.cube`) and expect it refused before anything runs.
5. `notice_matches_files` checks only `file:` and `sha256:` on tier-3 entries. An entry with its source, commit and licence removed passes (R5c), though the acceptance criterion requires source URL, commit, licence location and sha256. Require those fields, with a red case.
6. "Every reader-row name appears once" is only shown red for zero. Weakening the check to `count == 0` survives (R7). Add a red case with a primary row listed twice.
7. The 4 MiB budget is not pinned: `BUDGET_BYTES + 1` survives (R6) because the boundary assertions use the constant itself. Assert the boundary against the literal 4,194,304.
8. The crlf predicate's `cr == lf` clause has no red case (R8). Add a CRLF file with one extra lone CR that must fail `crlf`.
9. `public_friendly_text`'s red loop iterates `PRIVATE_MARKERS` itself, so removing a marker survives (R11). Pin the expected set. Also reconsider committing the local account name as a marker (`tests/corpus.rs:1480`). The `/Users/` and `/home/` prefixes already catch home paths, and the name is not otherwise in the corpus files.
10. The expected outcomes are tied only to the generator, not to their sources. Changing the generator and the manifest together (blank_lines strict, number_nan lenient) survives (R4b/c). Pin each primary row's lenient and strict values to the brief's cell text (a literal cell-to-outcome map checked against `brief_table_rows`), and the DEC-005 rows to a literal list. Low priority, because all values are right today.
11. The tightened min_exact margin lives in two copies of one literal (`oracle/selftest.sh` lines 229 and 258). Loosening the case alone back to `0.9951` survives, and does so even with a real −1e-5 slack set before the comparison (O4/O9). Use one variable for the case and its mutant. max_abs is backed up by the 1e-6 case (O5).

### Cost self-report

- **Tokens (total):** 8,487,253, of which 99 input, 226,004 cache creation, 8,212,838 cache read and 48,312 output tokens over 50 messages. A small floor, measured just before the commit that records it.
- **Estimated USD:** null (the list rates of `claude-opus-5-5` are not in `docs/cost-tracking.md`).
- **Duration (minutes):** 9, from the transcript's first and last timestamps.
- **Source of the number:** this agent's transcript under the session's `subagents/` directory, counting each `message.id` once at its largest `output_tokens` (`basis: transcript`). It does not re-sum the builder's 39,852,271.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The builder's deviations (`oracle/run.sh exec`, 54 files, extras) are reasonable and recorded in HANDOFF-015.
- **Follow-up work identified:** the 11 punch items, as one rework PR. Separately and non-blocking: `observe_ocio.sh --update` has no OCIO version guard in host mode.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff said to run the checks with `ORACLE_HOST=1` but not that `oracle/run.sh selftest` then needs `ORACLE_PYTHON` pointing at the OCIO tool's Python, or that `regen_tier2.sh --selftest` cannot pass on a macOS host against the container's bytes. Both looked like failures until I found out why.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The spec's "Tier 2" text ("the host check prints the difference as informational") leaves open which files may be informational. That is where item 2 came from. Nothing else was missing.

3. **If you did this task again, what would you do differently?**
   — Write the mutation driver first and run the host-only workarounds (a host-stable tier-2 copy, `ORACLE_PYTHON`) as its controls, before reading the code in full.

4. **Which kind of context problem was the worst one above?** — one word from the fixed vocabulary:
   — fidelity
