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
  id: HANDOFF-091
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-20
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-031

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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 15922775           # REAL combined count — what cost-audit reads
  estimated_usd: 5.28               # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 51
  branch: feat/spec-031-resample
  pr: 161
  completed_at: 2026-12-20         # YYYY-MM-DD
  notes: "Punch list of 3, all text: (1) the refinement bound in DEC-006, the rustdoc and CHANGELOG is stated for every size - 1 multiple of N - 1 but fails at legal sizes outside the tested k 2 to 4, size <= 129 (random 65 to 193 tetrahedral C 138.9, 86 to 256 C 162.3, 128 to 255 C 163.3); (2) docs/fuzzing.md says fuzz-derived is a required check (it is not yet) and gives the target sizes as 0 to 257; (3) HANDOFF-090's reflection is unanswered. Code, tests, fuzz target, oracle and CI pass; 16 wrong behaviours built, all caught except two (one equivalent, one oracle coverage gap). tokens_total re-summed by the orchestrator from the subagent transcript (dedupe by message id); duration from the harness."      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-20
---

# HANDOFF-091: `Lut3d::resample` (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-031` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. A Sonnet 5.5 builder did the build (HANDOFF-090). You
did neither the design nor the build. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-031-lut3d-resample.md`. Its
  probe findings, Outputs, Acceptance Criteria and Failing Tests are the contract. The architect
  corrected two figures mid-build (`f78a60c`): the oracle's file count 38 to 39 (tier 3 was
  missed) and the random-table constant 55.67 to 61.67.
- **Build:** HANDOFF-090 and its handback, including the deviations. Treat its claims as claims,
  not evidence. Deviations to judge: the `fuzz-long.yml` summary step sets `FUZZ_TARGETS` to all
  six targets; `RESAMPLE_ONLY` accepts commas or spaces; two extra oracle self-test cases;
  `examples/oracle_resample.rs` in `oracle.yml`'s `paths`; the api-contract difference table
  measured on a 37-point grid.
- **The change:** `git diff 51dab51..1b5007b` (51dab51 is main with the design merged;
  `5dd843b` and `57dd3dc` are cycle and cost bookkeeping). The PR is #161.
- **Code:** `src/model/lut3d.rs` (`resample`), `tests/resample.rs`, `fuzz/fuzz_targets/resample.rs`,
  `oracle/resample.sh`, `oracle/oracle.py` (`cube-table`), `examples/oracle_resample.rs`,
  `.github/workflows/ci.yml` (`fuzz-derived`), `oracle.yml`, `fuzz-long.yml`, `ci/gates.sh`.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively (`oracle/run.sh`); `ociobakelut`
is in its venv. The shell is zsh: run word-list loops under `sh`.

### Decisions and constraints

- `DEC-006` (the new Resample bullet), `DEC-009` (OCIO bound 1e-6, oracles shown red),
  `DEC-010`, `DEC-014`.
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each acceptance line** checked from the tree and your own runs, not the handback.
2. **Adversarial.** Rebuild at least five wrong behaviours in a scratch copy and show which check
   catches each, including at least one in the fuzz target's own assertions (for example, a
   target that accepts `Err(Length)` or skips the node check) and one in the oracle (for example,
   a `cube-table` that drops a row, or a file-count check that counts skipped files). Say plainly
   any wrong behaviour nothing catches.
3. **Numerics.** Check the rule against DEC-006's existing bullets (node formula, exactness
   caveat), the size check's order, the copy at own size (`-0.0` kept), and the non-finite
   reporting. Is the 128 bound's margin honest given the measured 61.67 and the sampling density?
4. **Oracle.** Run `./oracle/resample.sh` and `./oracle/resample.sh --selftest` natively. Judge
   whether skipping non-unit-domain and non-`D3` files is correct and complete, and whether
   EXPECTED_FILES=39 is pinned against an independent source.
5. **CI.** The `fuzz-derived` job is a true copy of `fuzz`; the existing job's name is unchanged;
   the docs-only skip applies; the 24-hour workflow and its summary cover `resample`. Run
   `actionlint` on the changed workflows if it is installed.
6. **No regressions.** `just gates`; `REQUIRE_ALL=1 just gates-selftest` (86 expected), once,
   logged to your scratch directory, no tree edits while it runs; `just validate`;
   `just decisions-index --check`. Also a short `FUZZ_TARGETS=resample FUZZ_SECONDS=60 sh
   ci/gates.sh fuzz`.
7. **Text against code.** DEC-006, `docs/api-contract.md`, `oracle/FINDINGS.md`,
   `docs/fuzzing.md`, CHANGELOG, the technical brief line and the rustdoc match the code and the
   measured figures (grep every figure: 128, 61.67, 3.53, 39, 6.56e-7, index 13).
8. **Your own cold read:** what you read, and whether it was enough.
9. **Verdict:** exactly one of ✅ APPROVED (at commit SHA), ⚠ PUNCH LIST (numbered, each with its
   input, and whether it is in code, tests or text), ❌ REJECTED. Weaknesses that need no change
   before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- The `eval` overflow near `f32::MAX` (signal `tetra-eval-overflow-near-max`), except as it bears
  on `resample`'s error type.
- `compose` and `lut_from_hald`.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict in your final message. Do not commit or push; the orchestrator commits your handback.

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

- **Branch / PR:** `feat/spec-031-resample` at `6cd18ac` (code head `1b5007b`), PR #161. Nothing committed or pushed by verify.
- **Completed at:** 2026-12-20
- **All acceptance criteria met?** The code, test, fuzz, oracle, CI and safety criteria: yes. Docs and DEC: written, but three texts state the refinement bound wider than it holds (punch item 1).
- **For `verify`:** ⚠ PUNCH LIST (3 items, all text; no code change needed).

**Punch list**

1. **Text: the refinement bound is stated for every refinement, and it fails outside the tested range.** `decisions/DEC-006-numeric-contract-and-determinism.md` (the Resample bullet), the rustdoc of `Lut3d::resample` (`src/model/lut3d.rs`, "When `size - 1` is a multiple of `N - 1`...") and `CHANGELOG.md` (the Unreleased resample line) all claim `128 * f32::EPSILON * max|entry|` for any `size - 1` that is a multiple of `N - 1`. T3 tests only `k` in 2 to 4 with `size <= 129`, and `docs/api-contract.md` says so. At legal sizes outside that range the claim is false. Inputs: random tables built as T3 builds them (xorshift seed `0xABCD_EF01_2345_6789 ^ N`, values in [-0.5, 1.5]), with C measured as T3 measures it:
   - `N = 65` on [0, 100]^3 resampled to 193 (k = 3), tetrahedral: C = 138.9 (300,000 random points) and 121.0 on the 37^3 grid.
   - `N = 86` resampled to 256 (k = 3), tetrahedral: C = 162.3 on [0, 100]^3 and 143.7 on the unit domain.
   - `N = 128` resampled to 255 (k = 2), trilinear on [0, 100]^3: C = 163.3 (257^3 grid).
   C grows roughly with `N` when `k` is odd. The fix is text: narrow the three statements to what is tested (`k` 2 to 4, `size <= 129`), as api-contract already does, or raise the bound and extend T3. The spec's own DEC wording (Outputs) has the same gap; the builder copied it.
2. **Text, `docs/fuzzing.md`.** "Its name is a required check of the `main` ruleset, like the first's" is not true yet: the rulesets API lists `gate fuzz (parse targets, ...)` and not the derived job (the handback's user action is still open). In the same file, the target-table row says "resampled to a size from 0 to 257". The target picks 0, 1, 257 or 2 to 17.
3. **Text, HANDOFF-090.** The four reflection questions are unanswered (`<answer>`), so verify check 6 fails. Record them, or record that the builder did not answer.

**What I ran (all on this host, aarch64 macOS, unless CI is named)**

- `just gates`: rc 0. `wasm-test` ran `tests/resample.rs` under wasm32 in debug and in release (5 tests each, T3 excluded by cfg; the T6 digest passes).
- `REQUIRE_ALL=1 just gates-selftest`: **86 passed, 0 failed, 0 skipped** (log in the verifier's scratch directory; no tree edits while it ran).
- `just validate`, `just decisions-index --check`: pass. `just decisions-audit --changed main`: advisory list only (DEC-002, 004, 006, 009, 010, 012, 013, 014). All referenced DECs have confidence 0.8, so §16 raises no yellow flag.
- `cargo test --release --test resample -- --nocapture`: T1 to T6 green. T3 prints worst C 3.53 (corpus) and 61.67 (random, size 33 on [0, 100]). T6 digest `0x3967344A19E09AF2`.
- CI on `6cd18ac`, read through `gh api .../jobs/<id>/logs`: x86_64 `gate test` runs every resample test (T6 included) green in all three feature configurations. `fuzz-derived` ran `cargo fuzz run resample ... -max_total_time=600`: "Done 789872 runs in 601 second(s)", success. All four oracle jobs print `RESAMPLE files=39 pass=39` and "resample selftest: all cases passed". The worst e is 6.56e-7 on aarch64 Linux and macOS, and 5.07e-7 (`saturation_half_17` at 9) on x86_64 native and in the container. When I last looked, the `fuzz` (parse targets) and `gates self-test` CI jobs were still running.
- `./oracle/resample.sh` (native): `RESAMPLE files=39 pass=39 worst=6.55651e-07 worst_file=tier3/green_to_white.cube worst_size=65`, rc 0, 156 comparisons. The worst over tiers 1 and 2 alone is 5.96e-7, as FINDINGS says. `--selftest`: all 12 cases ok.
- `FUZZ_TARGETS=resample FUZZ_SECONDS=60 sh ci/gates.sh fuzz` on an unmodified scratch worktree at `6cd18ac`: rc 0, 357,126 runs in 61 s, peak RSS 533 MB, memory bound printed, lock unchanged.
- `actionlint` on `ci.yml`, `oracle.yml` and `fuzz-long.yml`: clean.
- The api-contract difference table, recomputed independently (37-point grid, 9/18/33/65, both interpolations): every cell matches.
- `EXPECTED_FILES=39`, cross-checked independently: a Python reading of the manifest columns plus a keyword scan of the files gives 38 unit-domain 3D files without keywords, plus `input_range_unused.cube` (a 3D table with an unused `LUT_1D_INPUT_RANGE`, lenient accept+warn, OCIO accept) = 39. The skips are 1D (3), shaped (5), a non-unit domain (`domain_only`, `input_range_only`) and the tier-3 1D file. Skipping non-unit domains is correct (OCIO ignores the domain). Skipping shaped files is complete, because the example rejects any non-`D3` body.

**Wrong behaviours built (in a scratch `git worktree`, then removed) and what caught each**

| # | Wrong behaviour | Caught by |
|---|---|---|
| L1 | no copy branch (bake-of-eval at the own size) | T1, T6 |
| L2 | copy that turns `-0.0` into `+0.0` (`v + 0.0`) | T1, T6 |
| L3 | `NonFinite` reported as `Length` | T5 |
| L4 | `Err(Length)` at target size 6 only | no test; **fuzz target** (panics at `resample.rs:197`) |
| L5 | trilinear at target size 6 only | no test; **fuzz target** (entry check, `resample.rs:178`) |
| F1 + L4 | fuzz target accepts any `Err` (harness mutant) paired with L4 | nothing: the 30 s run is clean (145,741 runs), so the `Err(other) => panic!` arm is what catches L4 |
| F2 + L5 | fuzz target skips the node check, paired with L5 | nothing: the run is clean (313,206 runs), so the node check is what catches L5 |
| L6 | the explicit size check removed | **survives, equivalent**: `bake` checks the size before it allocates, and the copy branch cannot match an out-of-range size. Pair L6b (no check, plus a copy branch that also fires for `size > 256`) fails T4. L6c (that same copy fault with the check present) passes, so the check comes first and masks it, as the rule requires |
| L9 | copy only for tetrahedral (trilinear bakes) | T1, T6 |
| O1 | `oracle.py cube-table` drops the first data row | main run exit 2 (`compare` reason=length); self-test `resample_control` |
| O2 | the file count also counts skipped files | main run `reason=file_count got 50`; self-test `resample_control` |
| O3 | the file-count check disabled | self-test `resample_file_count` (exit 2, wanted 1) |
| O4 | `MAX_REL` loosened to 1e-5 | self-test `resample_bump_over` |
| O5 | the example does not skip non-unit domains | main run `reason=file_count got 41` |
| O7 | the size list shortened to `2 9 33` | **nothing**: the main run and the self-test both pass (the summary's worst moves to size 9). The harness never checks how many comparisons ran |

The builder's own nearest-wrong runs (`Domain::UNIT`, the other interpolation, the other node grouping) were not rebuilt. L1 matches their result.

**Numerics.** The rule matches DEC-006's node formula. The copy branch is justified by the existing node-exactness caveat, and L1 shows it is load-bearing. The size check comes first (L6/L6b/L6c). `-0.0` is kept (L2). Non-finite reporting gives the first entry in table order, and T5 rescans to confirm index 13. Inside the tested range the margin is about 2x and honest, though the 37^3 grid undersamples: 33 to 97 tetrahedral on [0, 100] gives 61.83 on 300,000 random points and 65.67 on a 193^3 grid, against 128. Outside the range the bound does not hold (punch item 1).

**CI.** `fuzz-derived` is a true copy of `fuzz`; a diff of the two jobs shows only the id, the name, the `FUZZ_TARGETS` env and the artifact name. The `fuzz` job's name is unchanged and still the required one. Both jobs use the same `changes` condition, so the docs-only skip applies. `fuzz-long.yml` has `resample` in all five matrices. The summary step's `FUZZ_TARGETS` deviation is needed: without it, `fuzz-summary` judges only the default five targets, and the 24-hour run would never judge `resample`. The other deviations (commas in `RESAMPLE_ONLY`, two extra self-test cases, the example in `oracle.yml`'s `paths`, the 37-point table grid) are sound.

### Cost self-report

- **Tokens (total):** null. The orchestrator sums it from this session's transcript (basis `transcript`); the agent cannot read its own count.
- **Estimated USD:** null
- **Duration (minutes):** about 165, mostly the gate run and the 86-case self-test
- **Source of the number:** none available to the agent; transcript to be summed by the orchestrator

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none by verify. The build's deviations are judged above.
- **Follow-up work identified:**
  - `oracle/resample.sh`: assert the number of comparisons (156) or the size list in the summary, so that O7 goes red.
  - The worst oracle `e` depends on the platform (6.56e-7 on aarch64, 5.07e-7 on x86_64). `docs/api-contract.md` quotes 6.56e-7 without a platform; FINDINGS names macOS arm64.
  - The default fuzz target list now lives in two places (`ci/gates.sh` and the `fuzz-long.yml` summary step). A seventh target must touch both, or the 24-hour summary silently skips it.
  - If the bound is to cover every legal refinement, a bound that scales with `N` (measured C up to 163 at `N = 128`) and a T3 extension (release-only or `#[ignore]`) would be needed.
  - User action is still open: add `gate fuzz (derived tables, 10 minutes each, then the memory bound)` to the `main` ruleset's required checks.
  - Signal `tetra-eval-overflow-near-max` stands, unchanged by this spec.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff asked whether the 128 margin is honest "given the sampling density". The real gap was the range of sizes the claim covers, and only measuring beyond the tested `M <= 129` showed it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The spec's checklist item 11 ("every member" claims narrowed to where they are tested) was the right rule. It was applied to the api-contract text but not to the DEC wording the spec itself supplied.

3. **If you did this task again, what would you do differently?**
   — I would start the 86-case self-test first, with nothing else running, since it dominates the wall time. I would also measure the bound at the largest legal sizes in the first minutes, before anything else.

4. **Which kind of context problem was the worst one above?**
   — fidelity
