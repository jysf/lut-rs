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
  id: HANDOFF-095
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-22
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 11074370           # REAL combined count — what cost-audit reads
  estimated_usd: 4.97               # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 46
  branch: feat/spec-032-compose
  pr: 163
  completed_at: 2026-12-22         # YYYY-MM-DD
  notes: "Verified cold at 964ef11. Code and tests are sound: the 36 T4 pins, T3 (index 13, channel 0) and the T5 digest reproduce, 11 library mutants and 2 fuzz-harness pairs behave as expected, and 8 oracle mutants are caught except two recorded survivors. The punch list has three text items: the rustdoc says 0.07 where the T4 pin is 0.060, api-contract gives 0.97 for the [lo, 1] box where the pins reach 0.957, and FINDINGS lacks the per-platform worst. Cost re-summed by the orchestrator from the transcript (11,074,370 tokens, $4.97, 46 min)."
  synced_at: 2026-12-22
---

# HANDOFF-095: `compose` (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-032` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. A Sonnet 5.5 builder did the build (HANDOFF-094). You
did neither the design nor the build. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-032-compose.md`. Its probe
  findings, Outputs, Acceptance Criteria, Failing Tests (T1–T5, 36 pinned T4 figures), oracle
  self-test cases and checklist walk are the contract.
- **Build:** HANDOFF-094 and its handback, including the deviations. Treat its claims as claims,
  not evidence. Deviations to judge: `oracle/compose.sh` checks `comparison_count` before
  `size_count`; `ci/package-files.txt` lists `src/compose.rs` (not in the spec's Outputs);
  FINDINGS gives the oracle's worst for aarch64 only.
- **The change:** `git diff 295f015..ef17eef` (295f015 is main with the design merged;
  `b9e8e5e`, `cdccc66` and the commits after `ef17eef` are cycle, handback and cost bookkeeping).
  The PR is #163.
- **Code:** `src/compose.rs`, `src/lib.rs`, `tests/compose.rs`, `fuzz/fuzz_targets/compose.rs`,
  `fuzz/Cargo.toml`, `oracle/compose.sh`, `oracle/compose_pairs.tsv`,
  `examples/oracle_compose.rs`, `.github/workflows/ci.yml` (`fuzz-derived`), `oracle.yml`,
  `fuzz-long.yml`, `ci/gates.sh`.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively; `ociobakelut` is in its venv.
The shell is zsh: run word-list loops under `sh`. A pipe into `tail` hides the exit code.

### Decisions and constraints

- `DEC-006` (the new Compose bullet), `DEC-009` (OCIO bound 1e-6, oracles shown red),
  `DEC-010`, `DEC-014`.
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each acceptance line** checked from the tree and your own runs, not the handback.
2. **Adversarial.** Rebuild at least five wrong behaviours in a scratch copy and show which check
   catches each, including at least one in the fuzz target's own assertions (for example, a
   target that accepts the wrong error or skips its node check) and one in the oracle (for
   example, a pair list with a repeated or dropped row, a repeated size, or a domain check that
   lets a non-unit `first` through). Say plainly any wrong behaviour nothing catches.
3. **Numerics.** Check the rule against DEC-006's existing bullets (node formula via `bake`,
   exactness at nodes), the size check's order, the domain choice per body (`D1`, `D3`,
   `Shaped`), `interp` passed to both evals, and the non-finite reporting (T3: index 13,
   channel 0). Are the stated loss figures (0.07 to 0.32 on real looks, under 4e-7 affine, the
   shaped-first loss) honest against T4's pins and the sampling?
4. **Oracle.** Run `./oracle/compose.sh` and its self-test natively. Judge whether the 11 pairs
   cover the body combinations the spec claims, whether the two pairs recorded but not checked
   are documented with their figures, and whether the pair, size and comparison counts are
   pinned against independent sources.
5. **CI.** `fuzz-derived` runs `resample compose` and fits its time limit (about 22 minutes of
   fuzzing); the 24-hour workflow and its summary cover `compose`; `gate_wasm_test` runs
   `--test compose`; `oracle.yml` runs the new steps and its `paths` cover the new files. Run
   `actionlint` on the changed workflows if it is installed.
6. **No regressions.** `just gates`; `REQUIRE_ALL=1 just gates-selftest` (86 expected), once,
   logged to your scratch directory, no tree edits while it runs; `just validate`;
   `just decisions-index --check`. Also a short `FUZZ_TARGETS=compose FUZZ_SECONDS=60 sh
   ci/gates.sh fuzz`.
7. **Text against code.** DEC-006, `docs/api-contract.md`, `oracle/FINDINGS.md`,
   `docs/fuzzing.md`, CHANGELOG, the technical brief line (`TableError`, no `ComposeError`),
   STAGE-006's scope line and the rustdoc match the code and the measured figures (grep every
   figure: 7.15e-7, 1e-6, 0.07, 0.32, 4e-7, 11, 44, index 13).
8. **Your own cold read:** what you read, and whether it was enough.
9. **Verdict:** exactly one of ✅ APPROVED (at commit SHA), ⚠ PUNCH LIST (numbered, each with its
   input, and whether it is in code, tests or text), ❌ REJECTED. Weaknesses that need no change
   before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- The `eval` overflow near `f32::MAX` (signal `tetra-eval-overflow-near-max`), except as it bears
  on `compose`'s error type.
- The open question `compose-chosen-domain` (a caller-chosen domain); `lut_from_hald`.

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

- **Branch / PR:** `feat/spec-032-compose`, PR #163, verified at `964ef11` (the code is `ef17eef`'s).
- **Completed at:** 2026-12-22
- **All acceptance criteria met?** Yes for code and tests. Three text items stay open (punch list below).
- **For `verify`:** ⚠ PUNCH LIST (three text items)

**Acceptance lines, from my own runs (not the handback):**
- T1 to T5: `cargo test --release --test compose` gave 5 passed. All 36 T4 values print with the spec's bits. T3 scans to `(13, 0)`. T5 is `0xBCADAA9B36E2F420`. CI run 50899912904 shows `tests/compose.rs` passing in both `test` jobs (x86_64 and aarch64). The wasm-test job runs it debug and release (4 tests each; T4 is cfg'd out), and `gate_wasm_test`'s release line has `--test compose`.
- Oracle, native on this host (aarch64 macOS, OCIO 2.6.0): `COMPOSE pairs=11 pass=11 worst=7.15256e-07` with 44 ORACLE lines. `--selftest` gave all 16 cases `ok`. CI oracle run 50899912900 passed in all four jobs. Worst per job: ubuntu-24.04 7.15256e-7, ubuntu-24.04-arm 6.55651e-7, macos-15 7.15256e-7, container 7.15256e-7. Read from the job logs via `gh api .../jobs/<id>/logs`.
- Fuzz: the CI `fuzz-derived` job log shows `cargo fuzz run compose ... -max_total_time=600` with `Done 297693 runs in 601 second(s)`, clean. The job took 21.5 min of its 60. Locally, `FUZZ_TARGETS=compose FUZZ_SECONDS=60 sh ci/gates.sh fuzz` exited 0 (119,441 runs; memory bound and lock check passed). `fuzz-long.yml` has `compose` in all five matrices and in the summary's `FUZZ_TARGETS`. `actionlint` is clean on ci.yml, oracle.yml and fuzz-long.yml.
- Docs and DEC: written (see text checks). `just decisions-index --check`: up to date (15). `just validate`: ok.
- Safety: no `unsafe`, no indexing or unwrap in `src/compose.rs`, and no dependency change (`fuzz/Cargo.lock` unchanged). `just gates`: exit 0, 12 gates, 2,761 tests passed and 0 failed. `REQUIRE_ALL=1 just gates-selftest`: `86 passed, 0 failed, 0 skipped`. Logged to the scratchpad; no tree edits while it ran (11:22 to 12:06).

**Adversarial (scratch worktrees, removed afterwards; the tree was left clean):**
- Library mutants of `src/compose.rs`, run against `tests/compose.rs`:

  | Mutant | Caught by |
  |---|---|
  | `then`'s domain | T1, T4, T5 |
  | the 3D table's domain for a `Shaped` first | T1, T4, T5 |
  | order swapped | T1, T3, T4, T5 |
  | `first` fixed to trilinear | T1, T4, T5 |
  | `then` fixed to tetrahedral | T1, T3, T4, T5 |
  | shaper dropped | T1, T4, T5 |
  | own-size copy shortcut | T1 only |
  | non-finite values zeroed | T3 |
  | `Length` error at size 5 | no test (fuzz only) |
  | swap at size 3 only | no test (fuzz only) |
  | size 256 rejected | nothing |

- Fuzz-harness pairs, 60 s each:

  | Library fault | Harness | Result |
  |---|---|---|
  | `Length` at size 5 | original | crash at `compose.rs:229` |
  | `Length` at size 5 | arm that accepts any error | clean, 89,293 runs |
  | swap at size 3 | original | crash at `compose.rs:211` |
  | swap at size 3 | node check skipped | clean, 222,562 runs |

  Both of the harness's own assertions carry weight.
- Oracle mutants, run against `--selftest`:

  | Mutant | Caught by |
  |---|---|
  | `size_count` check removed | `compose_size_repeat` |
  | `comparison_count` check removed | `compose_size_count` |
  | bound 1e-5 | `compose_bump_over` |
  | compare failure not recorded | `compose_interp` |
  | distinct-size count without `sort -u` | `compose_control` |
  | example's domain check removed | `compose_domain` |
  | bump fault ignored | `compose_bump_over` |

- Survivors:
  - (a) A pair list with row 5 replaced by a repeat of row 1 passes the full run: `COMPOSE pairs=11 pass=11`, exit 0. `EXPECTED_PAIRS` pins the count, not the content.
  - (b) A domain check that reads a `Shaped` first's 3D-table domain passes the self-test. It cannot pass silently: a wide-shaper first then fails at `reason=compare` with e = 1. This is accepted residue.
  - (c) Rejecting size 256 survives everything (T2 tests 257 and up; the fuzz target never picks 256). It changes output on a real call, but no such check exists today. Listed as a follow-up.

**Numerics:** the rule matches DEC-006 (`bake` node formula, exact at nodes via T1). `bake` checks the size before it evaluates anything: T2 includes the T3 pair, so a late check would return `NonFinite` under tetrahedral. The domain is picked per body. `interp` is passed to both evals. T3 is index 13, channel 0. Loss figures, checked against T4's pins and my own sampling:
- Affine pairs on the T4 sample: at most 2.38e-7, so "under 4e-7" holds. `invert_17` then `gamma2_17` is not strictly affine, but its composite is representable.
- A denser probe (101^3 grid plus 300,000 points) found 1.22 times the pinned 65 figures, and 0.329 at size 17 trilinear for case 4. That is consistent with the stated "up to 1.27 times, a lower bound".
- ACEScg range: the lowest pinned figure is 0.0603, so "0.06 to 0.32" (CHANGELOG) is right and "0.07 to 0.32" (rustdoc) is not.

**Deviations judged:**
- `comparison_count` before `size_count` is correct. With the spec's order, `COMPOSE_SIZES=2,9,33` would give `size_count`, which contradicts the spec's own case.
- `src/compose.rs` in `ci/package-files.txt` is required by the `package` gate.
- FINDINGS giving aarch64 only is punch item 3.

**Punch list:**
1. **text**, `src/compose.rs` rustdoc: "0.07 to 0.32 on the corpus's ACEScg pairs". The input is T4 case 4 (`gyroflow_legal_to_full` then `resolve_3d_acescg_to_srgb_17`), size 65 tetrahedral, pinned `0x3d76de3c` = 0.060270533. Make it 0.06, as the CHANGELOG says.
2. **text**, `docs/api-contract.md` shaped-first paragraph: "loses 0.83 to 0.97 over the inputs in [lo, 1]". The input is T4 case 6 (box `[lo, 1]`), pinned 0.8291705 to 0.9572926. Make it 0.83 to 0.96; 0.97 is case 5's whole-domain figure (0.96627).
3. **text**, `oracle/FINDINGS.md` compose section: the Output asks for the worst per platform run, quoted as the maximum over every run. Only macOS arm64 is given. Add the CI run 50899912900 figures (ubuntu-24.04 7.15256e-7, ubuntu-24.04-arm 6.55651e-7, macos-15 7.15256e-7, container 7.15256e-7) and state that the maximum over every run is 7.15256e-7.

### Cost self-report

- **Tokens (total):** 11,074,370, re-summed by the orchestrator from the transcript (basis `transcript`), $4.97, 46 minutes.
- **Estimated USD:** null (follows the re-sum)
- **Duration (minutes):** about 60
- **Source of the number:** none available inside the session; the transcript re-sum by the orchestrator.

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none by the verifier. The builder's two deviations are accepted (above).
- **Follow-up work identified:**
  - Pin the pair list's content, not only its count: a duplicate-row check, or a checksum of the rows, in `oracle/compose.sh` (survivor a).
  - A `compose` test at size 256, the largest valid size (survivor c), in release and native only, given the cost.
  - OCIO coverage of `Shaped` as `then` (for example `tier1/shaper_3d.cube`, unit shaper) and of `D1` then `D1`. Neither is in the 11 pairs.
  - The "under 4e-7" affine figure is stated but not pinned by any test. DEC-006's bullet gives "to 0.32" without saying it is a sampled lower bound (api-contract does). The design timeline line says "0.07 to 0.32".
  - Oracle job time: container and macos-15 took about 18.5 of their 30 minutes, and compose adds about 2.3.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's Outputs give the two oracle count checks in an order its own self-test cases contradict, so I had to work out which was meant. Otherwise the contract was precise and mechanical to check.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — The `package` gate's file list (`ci/package-files.txt`) for any new `src/` file. The builder found it too.

3. **If you did this task again, what would you do differently?**
   — Grep every loss figure in the docs against the T4 pin table first: that is where all three findings came from. And start the 44-minute gate self-test before reading anything, which I did.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — fidelity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
