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
  id: HANDOFF-094
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-032

project:
  id: PROJ-002
  stage: STAGE-006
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
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-032-compose
  pr: null
  completed_at: 2026-12-21         # YYYY-MM-DD
  notes: "tokens_total and estimated_usd left null for the orchestrator to re-sum from the transcript. Every STOP condition was clear: all 36 T4 pins matched, T3 failed at index 13 channel 0, the oracle ran 11 pairs with worst e 7.15256e-07. Two small deviations: oracle comparison_count is checked before size_count, and ci/package-files.txt lists src/compose.rs."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-094: `compose` (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-032` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `compose` in a new `src/compose.rs` (a few lines on `Lut3d::bake` and `Cube::eval`) and
  `tests/compose.rs` (five tests, 36 pinned figures in T4), tests first;
- the `compose` fuzz target, added to the `fuzz-derived` job and `fuzz-long.yml`;
- `oracle/compose.sh` with its self-test, `oracle/compose_pairs.tsv` and
  `examples/oracle_compose.rs`;
- the DEC-006 bullet, api-contract, FINDINGS, fuzzing.md, CHANGELOG and the technical brief line.

Branch: `feat/spec-032-compose`, cut from `origin/main` and already checked out.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-032-compose.md`. Read "What the
  design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer" twice. The rule,
  the DEC-006 wording, T3's pin (index 13, channel 0), T4's 36 pins and sample, the 11 oracle pairs
  and their counts are fixed there; do not change them without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-006-derived-tables.md`.
- **The previous spec, to copy the shape of:** `projects/PROJ-002-fast-and-flexible/specs/done/SPEC-031-lut3d-resample.md`
  and its code: `Lut3d::resample` in `src/model/lut3d.rs`, `tests/resample.rs`,
  `fuzz/fuzz_targets/resample.rs`, `oracle/resample.sh`, `examples/oracle_resample.rs`, the
  `fuzz-derived` job in `.github/workflows/ci.yml`, the resample steps in `oracle.yml`.
- **Code the rule uses:** `src/model/cube.rs` (`Body`, `Cube::eval`), `src/model/lut3d.rs`
  (`bake`), `src/model/lut1d.rs`, `src/error.rs`, `src/lib.rs` (re-exports).

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. Homebrew rustc otherwise comes first and gives false
failures (`guidance/toolchain-brief.md`, last section). The oracle runs natively by default
(`oracle/run.sh`); `ociobakelut` comes from its venv. The shell is zsh: run word-list loops
under `sh`. Write long output to a file and read it with the file tool.

### Decisions and constraints

- `DEC-006` (gains the Compose bullet), `DEC-009` (the OCIO bound 1e-6, oracles shown red),
  `DEC-010` (fuzz targets ship with their code; 10 minutes in CI), `DEC-014` (fuzz crate).
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables

- **Tests first:** `tests/compose.rs` with T1 to T5, failing to compile or failing before `compose`
  exists; record that in the first commit's message. The oracle self-test cases are written before
  the script's checks they exercise, and shown red against the unfinished script.
- **The function:** `compose`, re-exported at the crate root, rustdoc with the rule, the loss
  paragraph and one example.
- **T4's pins reproduce unchanged.** If any of the 36 differs, STOP (the spec says why).
- **Nearest wrong behaviours:** build each one T1 names in a scratch edit, show the test that
  catches it, restore. Record each in the handback.
- **Fuzz:** `fuzz/fuzz_targets/compose.rs`, its `[[bin]]`, `FUZZ_TARGETS: resample compose` in
  `fuzz-derived`, the five `fuzz-long.yml` matrices and its summary step, the target-list
  comments; a local run of 60 seconds (`FUZZ_TARGETS=compose FUZZ_SECONDS=60 sh ci/gates.sh
  fuzz`) clean.
- **Oracle:** `oracle/compose.sh`, `oracle/compose_pairs.tsv`, `examples/oracle_compose.rs`, the
  steps in both `oracle.yml` jobs and its `paths`; `./oracle/compose.sh` (last line) and
  `--selftest` (every case) run natively.
- **Docs:** as the spec's Outputs list; `just decisions-index --check`.
- **Checks:** `just gates`; `just validate`; `REQUIRE_ALL=1 just gates-selftest` once at the end,
  logged to a file.

## Out of Scope

- Any change to `eval`, `bake`, `resample`, existing DEC-006 rules, or the existing fuzz targets.
- A domain argument (question `compose-chosen-domain`), extrapolation, or composing three tables.
- `lut_from_hald` (SPEC-033).
- Renaming the `fuzz-derived` job (its name is about to be a required check).
- An OCIO check of the two pairs in probe 3, or a trilinear OCIO check.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the branch; do not open the PR. Return a short report in your final message.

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

- **Branch / PR:** `feat/spec-032-compose` (pushed; no PR opened, as instructed)
- **Completed at:** 2026-12-21
- **All acceptance criteria met?** yes, for everything that runs on this host. The CI-only ones (x86_64 and wasm32 digest, the 10-minute `fuzz-derived` run, both oracle jobs) are not run here.
- **Commits** (on `origin/main..HEAD`):
  1. `test(SPEC-032): compose tests T1 to T5, red before the function exists`
  2. `feat(SPEC-032): compose, tests T1 to T5 green`
  3. `feat(SPEC-032): compose fuzz target, fuzz-derived and fuzz-long lists, wasm release test`
  4. `test(SPEC-032): oracle compose self-test cases, red against the unfinished script`
  5. `feat(SPEC-032): oracle compose check, pair list, example, oracle.yml steps`
  6. `docs(SPEC-032): DEC-006 Compose bullet, api-contract, FINDINGS, fuzzing, CHANGELOG, brief; package list`
  7. the handback commit (timeline, this file)
- **Red evidence, tests:** before `compose` existed, `cargo test --test compose` failed to compile: `error[E0432]: unresolved import lut_rs::compose` (commit 1; T5's digest was a placeholder `0` until the function existed).
- **Red evidence, oracle:** `sh oracle/compose.sh --selftest` against the stub driver (commit 4): `FAIL compose_control: exit 2, wanted 0: compose.sh: reason=harness the driver is not written yet`. The cases after the first never ran; the finished script passes all of them.
- **Nearest wrong behaviours** (scratch edits of `src/compose.rs`, each restored; `git status` clean after). Every one failed `compose_entries_are_sequential_eval_at_nodes` (T1); the others that failed too are listed:
  - `then`'s domain: T1, T4, T5.
  - the 3D table's domain for a `Shaped` first: T1, T4, T5.
  - `then` before `first`: T1, T3, T4, T5.
  - fixed tetrahedral interpolation for `first`: T1, T4, T5.
  - fixed trilinear interpolation for `then`: T1, T3, T4, T5.
  - `Shaped` first evaluated without its shaper: T1, T4, T5.
  - own-size shortcut (`B` first at size 14 hands its entries to `then`): T1 only.
  - other node grouping (`lo + k * ((hi - lo) / (M - 1))`): T1 only.
- **T4:** all 36 pins matched on this host (aarch64 macOS); the test prints each `e_max` and its bits, and they equal the spec's table. Examples: case 1 size 17 `0x3e4019d1` and `0x3e3a1b27`; case 4 size 17 `0x3ea45d27` and `0x3e852bca`; case 6 size 65 `0x3f544485` twice.
- **T3:** the scan and the error both give index 13, channel 0 (trilinear `Ok`).
- **T5 digest:** `0xBCAD_AA9B_36E2_F420`, computed on this host; the x86_64 and wasm32 runs are CI's.
- **Oracle, last line** (native, OCIO 2.6.0, 44 comparisons): `COMPOSE pairs=11 pass=11 worst=7.15256e-07 worst_pair=tier3/green_to_white.cube+tier2/iridas_srgb_to_g22_17.cube worst_size=65`.
- **Oracle self-test**, all 16 results `ok`: `compose_control`, `compose_interp_control`, `compose_interp`, `compose_order_control`, `compose_order`, `compose_bump_over`, `compose_bump_under`, `compose_pair_count_control`, `compose_pair_count` (got 10 wanted 11), `compose_size_count_control`, `compose_size_count` (got 3 wanted 4), `compose_size_repeat` (got 3 wanted 4), `compose_domain`, `compose_domain_control`, `compose_unknown_fault_control`, `compose_unknown_fault`.
- **Fuzz, 60 s** (`FUZZ_TARGETS=compose FUZZ_SECONDS=60 sh ci/gates.sh fuzz`): exit 0; `Done 117243 runs in 61 second(s)`, 1,922 exec/s, 788 new units, peak RSS 454 MB; `memory_bound` and the lock check passed.
- **Gates:** `just gates` exit 0, all 12 gates (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs, agents), 2,761 tests passed and 0 failed summed over the log's `test result` lines. `just validate` and `just decisions-index --check` pass. `REQUIRE_ALL=1 just gates-selftest` (log `/private/tmp/claude-501/s/948065006017/scratchpad/selftest.log`): `gates-selftest: 86 passed, 0 failed, 0 skipped`.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** null: left for the orchestrator to re-sum from the transcript (basis `transcript`)
- **Estimated USD:** null (same)
- **Duration (minutes):** about 150, most of it the gates and the gate self-test
- **Source of the number:** none available inside the session

### Drift and new artifacts

- **New decisions emitted:**
  - none (the DEC-006 Compose bullet was added as the spec says)
- **Deviations from spec:**
  - `oracle/compose.sh` checks `comparison_count` before `size_count`. The spec's prose lists `size_count` first, but its own cases need this order: `COMPOSE_SIZES=2,9,33` must give `comparison_count` (3 distinct sizes would otherwise give `size_count`), and `2,9,33,33` passes the comparison count (4) and fails on distinct sizes.
  - `ci/package-files.txt` gained `src/compose.rs` (the `package` gate fails without it); the spec's Outputs do not name that file.
  - `cargo fmt` reformatted the `compose` signature onto one line.
  - The FINDINGS "worst per platform" is only this host's figure so far; CI's platforms add theirs.
- **Follow-up work identified:**
  - none

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing blocked me. The spec's order for the two oracle size checks was the only prose that disagreed with its own cases.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The `package` gate's file list (`ci/package-files.txt`) needs every new `src/` file; it was not in the Outputs.

3. **If you did this task again, what would you do differently?**
   — Run `cargo fmt` and the `package` gate right after adding `src/compose.rs`, not at the end of a 15-minute gate run.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — actionability
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
