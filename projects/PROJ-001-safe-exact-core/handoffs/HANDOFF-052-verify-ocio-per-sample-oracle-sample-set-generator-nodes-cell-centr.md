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
  id: HANDOFF-052
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-08
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-017

project:
  id: PROJ-001
  stage: STAGE-003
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
  agent: claude-opus-5-5          # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 16501700           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 100
  branch: verify/spec-017
  pr: 85
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator after the merge from the full verify transcript (subagent file agent-a11d5c9397e9168ac, 95 messages, each message.id once with its largest output_tokens): 16,501,700. The verifier reported a floor of 14,584,923 before its final commit. estimated_usd is null because the per-model rates were not looked up."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-08
---

# HANDOFF-052: Verify SPEC-017 (OCIO per-sample oracle), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-017` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-017-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr.md`. Your checklist is "Verified at design time" (facts 1 to 11), "Behaviour", "The tolerance" with its STOP rules, "Nearest wrong behaviour" (items 1 to 10), "Failing Tests", the acceptance criteria and "Verify plan".
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-051-build-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr.md`. Read the handback: the per-file results, the self-test cases (including those the builder added), the mutants and survivors, the deviations, and the proposed DEC-009 and brief wording.
- **DEC-009** (oracles, provenance, corpus; its tolerance clause is line 44) and **DEC-006** (numeric contract).
- `oracle/FINDINGS.md`, `oracle/oracle.py`, `oracle/run.sh`, `oracle/selftest.sh`, `.github/workflows/oracle.yml`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-006, DEC-009, DEC-011, DEC-012. All read-only.
- **Constraints:** `oracles-shown-red`, `zero-runtime-dependencies`, `test-before-implementation`, `public-friendly-content`, `provenance-and-clean-room` (OCIO is run, never read).
- **Signals to apply** (in `guidance/signals.yaml`): `red-case-both-sides`, `harness-red-end-to-end`, `harness-mutant-needs-pair`, `equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`, `sandbox-rejects-eval-word` (put any shell line containing that word in a script file).
- **User decision (2026-12-08):** the metric is relative above magnitude 1, `e = |a - o| / max(1, |o|) <= 1e-6`, plus, for `Body::Shaped` only, the slope slack `|a - o| <= slack + 2 ulp(o)`.

### Prior related work

- PR https://github.com/jysf/lut-rs/pull/85 at head `56f9d1a`. Commits, in order: `7455b36` feature (driver, example, compare options), `ee551e4`, `bad47da`, `d4320dc`, `b822c49`, `f03489d` (tests added for mutants that survived), `56f9d1a` FINDINGS, handback and the advance to verify.
- Oracle CI run 48178412483 at code SHA `f03489d`: container job 147874521102, macos-15 147874521658, ubuntu-24.04 147874521755, ubuntu-24.04-arm 147874521777. Runs at `56f9d1a` (CI 48180456744, oracle 48180456763) were in progress when this handoff was written; check them with `gh pr checks 85`.
- Builder's summary line: `PERSAMPLE files=50 pass=50 worst=8.55112e-05 worst_file=tier2/resolve_shaper_3d_17.cube slack_used=71`.

### How to run this round

**1. Mutant families, all in this round:**
- Every "Nearest wrong behaviour" item (1 to 10), with your own patches.
- Each comparison in `compare`'s new path: `<=` against `<` for both rules, the floor `max(1, |o|)` (including `max(1, |a|)` and no floor), the `2 * ulp(o)` term (0, 1 and 4 ULP; `ulp(a)` instead of `ulp(o)`), and the non-finite rules (NaN/NaN, same infinity, different infinities).
- Each class count and the class order; the seed constant and the FNV-1a hash (base name, not the path); the 50-file constant; the manifest filter (`lenient` in {`accept`, `accept+warn`}, `ocio` = `accept`).
- The slack: each ULP step (-2, -1, +1, +2), each axis, the step direction across zero, and the bit-for-bit assertion that `base == cube.eval(point)`.
- The driver's `--slack` gating to shaped files only (it now comes from the example's `body=` line).
- Both halves of the header-reader fix.
- Re-run at least 8 of the builder's kills with your own patches.

**2. Inject at least two real faults** that the oracle exists to catch, in a scratch copy of `src/` that you restore afterwards. For example: green before red in the trilinear order; a cell index off by one at the top cell; the shaper skipped in `Cube::eval`. Each must turn `oracle/per_sample.sh` red on real files. This is the end-to-end red (`harness-red-end-to-end`): the oracle must catch a lut-rs bug, not only its own fault hooks.

**3. Apply the stop rule.** A survivor goes on the punch list only if it lets a wrong result pass, or lets two runners differ without failing. Record the rest as accepted residue, one line each.

**4. Judge the builder's claims and deviations:**
- **Test-before-implementation.** The feature and its first tests landed together in `7455b36`; the builder says the new `compare` cases first failed with `exit 2, wanted 0` (`--max-rel` unknown), and that each `persample_*` case failed alone against a stub driver that exited 2. There is no separate tests-first commit. Decide whether the evidence in the handback satisfies the constraint, and say so plainly.
- **The six survivors** (`header_input_range_branch`, `drv_slack_always`, `ex_coord_formula`, `ex_bump_first_any`, `ex_assert_removed`, `ex_step_sign`). Apply `equivalence-needs-two-faults` to each equivalence claim. `ex_step_sign` survives because no shaper output in the corpus is negative: decide whether a crafted shaped file with negative shaper output would be a cheap kill, and whether its absence lets a wrong result pass.
- **The four self-test-only environment variables** (`PERSAMPLE_MANIFEST`, `PERSAMPLE_ONLY`, `PERSAMPLE_OCIO_INTERP`, `PERSAMPLE_NO_SLACK`). Confirm none of them can be set by accident in the normal CI path, and that the default run ignores them.
- **The slack is tight:** the builder says `shaper-ulp:1` already fails on the shaper file. Check that, since the spec's design probe said the slack covers a 2 ULP difference.
- **`slack_used` differs by runner:** 71 in the container and on ubuntu-24.04, 70 on macos-15 and arm. The STOP rule bans a different bound per runner, not a different count. Confirm the bound and verdict are the same on every runner, and that FINDINGS records the difference.
- **The summary's `worst`** is the shaper file's raw `e` (8.55e-5), which is above the 1e-6 bound although the file passes. Decide whether the line misleads a reader, and whether FINDINGS explains it.
- **`oracle.yml`** gained an "Install Rust" step and new trigger paths (`src/**`, `examples/oracle_samples.rs`, `Cargo.toml`). Confirm no job was renamed (byte-identical names to `main`), and that the slow-gate skip from DEC-010 (`ci/slow-gates-needed.sh`) is unaffected.
- **Fact 11 correction:** the brief lines are in `docs/brief/lut-rs-technical-brief.md`. Confirm lines 435 and 492 hold the tolerance text there.

**5. Re-measure independently.** For at least five files, including `tier2/resolve_shaper_3d_17`, `tier1/number_1e37`, `tier1/out_of_range` and `tier2/iridas_acescg_to_srgb_17`, compute `e`, p99, the exact fraction and `slack_used` with your own script from the raw `.f32` files. Write your own slack computation from the spec's definition, without calling the example's. Compare with the `ORACLE` lines and the FINDINGS table.

**6. CI.** Read each oracle job's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. Confirm `PERSAMPLE files=50 pass=50` and `per_sample selftest: all cases passed` in all four, that the arm job ran on aarch64, and that the container job ran OCIO in the image with the example on the host.

**7. The proposed DEC-009 and brief wording** (in HANDOFF-051's handback). It must state the metric, the bound, the slack rule and the sample, and must not claim more than was measured. Check every figure it quotes against FINDINGS and your own measurement. Suggest exact corrections if any; do not edit DEC-009 or the brief.

**8. Also check:**
- **Gates:** `cargo test --locked`; `just gates`; `just validate`; `just decisions-index --check`; `oracle/run.sh selftest`; `oracle/per_sample.sh --selftest`; `oracle/per_sample.sh` in native mode; `gh pr checks 85`.
- **The example** is std-only, is not built for `thumbv7m`, compiles under the crate's lints, and each `#[allow]` has a reason.
- **No decision edit, no dependency, nothing under `src/`:** `git diff origin/main...56f9d1a -- decisions/ src/ Cargo.toml Cargo.lock docs/brief/` is empty.
- **Cost:** the builder's figure (30.5M) is a floor. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing DEC-009, the brief or any decision (the user's, at ship).
- Tetrahedral (SPEC-018), the ffmpeg per-sample check, `apply_*` and integer paths, and making the oracle jobs required checks.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Return your verdict.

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

- **Branch / PR:** `verify/spec-017` (local) / PR #85, reviewed at head `56f9d1a`.
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** Yes. The proposed wording needs the corrections below before ship. They include brief line 488, which neither the spec nor the handback lists.
- **For `verify`:** round 1, reviewed cold. I mutated the oracle files in place in the worktree. I injected the `src/` faults the same way. I restored every file after each run (`git checkout`), and `git status` was clean apart from the timeline and this handoff. The Docker daemon was not running locally, so the CI container job is the container evidence.

### Verdict

APPROVED: merge at commit `56f9d1a`.

### Mutant families

I wrote 79 mutants of my own (`oracle.py`, `per_sample.sh`, `oracle_samples.rs`). Each was applied as an exact text edit, then I ran `oracle/per_sample.sh --selftest` and `oracle/run.sh selftest`, and restored the file. Two more were run against a crafted file (below). 66 were killed and 12 survived. One of the 12 (`drv_only_before_count`) was my own error: the edit landed after the count check, so it changed nothing.

- **compare's new path (19, all killed):**
  - `<` for `<=`, on e (`compare_rel_at_bound`) and on the slack rule (`compare_slack_at_bound`).
  - The floor: `max(1, |a|)` (`compare_rel_just_over`); no floor and fully absolute (`persample_control`: a real file fails).
  - The ULP term: `0`, `1` and `4 * ulp(o)`; `ulp(a)` (`compare_slack_ulp_of_o`); `f32_ulp` stepping 2.
  - The non-finite rules: NaN/NaN failing; NaN on either side passing (`persample_nonfinite`); the same infinity failing; any infinity pair passing (`compare_inf_opposite`); the reason precedence.
  - The p99 index off by one; `--max-rel` with `--max-abs` allowed; the slack length unchecked; `slack_used` never counted.
- **Header reader (4):**
  - ASCII decoding and the case-sensitive match are killed by `persample_control`, exit 2.
  - `splitlines` is killed by `header_reader`.
  - `hdr_input_range_branch` survives. It is equivalent by construction: the `continue` is the last `elif` of the loop body, so it is dead code whatever the other branches do.
- **Driver (22):**
  - Killed:
    - the file count at 49 and 51;
    - the manifest filters: no `accept+warn` (38 files), any lenient value (59), no `ocio` filter (58), no tier 3 (48);
    - the bound at 1e-5, 1.5e-6 and 7e-7 (`bump_over`, `bump_just_over`, `bump_just_under`);
    - the slack never given, and the `PERSAMPLE_NO_SLACK` default inverted;
    - a class count and the class order in the driver's table;
    - OCIO's default switched to tetrahedral;
    - failures counted as passes, and compare's exit ignored;
    - the summary's worst taken as a minimum, and `slack_used` not summed.
  - Survived: `drv_slack_always`, `drv_slack_by_name`, `drv_no_ocio_said_check`, and my no-op `drv_only_before_count`.
- **Example, sample set (12):**
  - Killed by `persample_points_golden`: each class count, the class order, the seed's XOR constant, the seed from the path, the FNV prime and basis, the centre offset, the out-of-domain range, the `-1e30` special, and a shaped file sampled on the 3D table's domain.
  - Survived: `ex_coord_formula`.
- **Example, slack (17 plus 2 crafted runs):**
  - Killed by `persample_run_golden`, `persample_slack_zero` or the run step's assertion:
    - no −2 ULP and no +2 ULP step;
    - ±3 ULP;
    - axes 0–1 only, axes 1–2 only, red only;
    - the shaper's input moved instead of its output (NWB 5);
    - no `abs`;
    - the slack ×1e6;
    - a nonzero slack for non-shaped bodies;
    - a base that skips the shaper (the assertion fires);
    - the assertion removed together with that base, or together with the wrong-stage slack (two-fault).
  - Survived: no −1 ULP step, no +1 ULP step, `ex_step_sign`, `ex_step_neg_rebuild`, `ex_assert_removed` alone.
- **Fault hooks (7):**
  - Killed:
    - the bump without the floor;
    - shaper-ulp on green;
    - nan-out on point 1;
    - drop-class not dropping;
    - an unknown fault accepted;
    - shaper-ulp also moving the slack.
  - Survived: `ex_bump_first_any`.
- **Re-runs of the builder's kills, with my own patches (more than 8):**
  - `slack_ulp_of_a`, `header_splitlines`, `ex_bump_floor`, `ex_nan_out_point1`, `ex_shaper_ulp_green`, `ex_slack_no_minus2`, `ex_slack_no_abs` and `ex_drop_class_unknown_ok` (as `ex_unknown_fault_ok`);
  - the slack-input-stage and assertion two-fault pairs.
  - All were killed again.

**Accepted residue (stop rule: none lets a wrong result pass or lets two runners differ without failing):**

- `hdr_input_range_branch`: dead code, as above.
- `drv_slack_always` and `drv_slack_by_name`: equivalent. The example writes an all-zero slack for D1 and D3, and a zero slack adds at most `2 ulp(o)`, below 1e-6 relative. The two-fault partner (a nonzero slack for non-shaped bodies) is killed by `persample_slack_zero`.
- `drv_no_ocio_said_check`: defensive only. OCIO 2.6.0's default gives the same numbers as linear. A tetrahedral OCIO is caught by the numbers (`drv_ocio_default_tet`, `persample_wrong_interp`).
- `ex_coord_formula`: the points are still valid, fixed and identical on the five pinned files. The comparison uses the same points on both sides.
- No −1 or no +1 ULP step: these can only shrink the slack (stricter). Inside a cell the ±2 steps dominate.
- `ex_bump_first_any`: lut-rs gives no non-finite output on the corpus, so the two coincide.
- `ex_assert_removed` alone: equivalent, since shaper-then-table is `Cube::eval`. Both two-fault pairs are killed, and the wrong base alone is killed by the assertion, so the assertion is live.
- `ex_step_sign` and `ex_step_neg_rebuild`:
  - On the corpus, no shaper output is negative (my independent tool counted 0 points with a negative `m` on all four shaped files). So the negative branch is never reached and the slack is identical.
  - On a crafted shaped file with shaper outputs in [-1, 1] and a ×1000 table, the shipped code's slack matches my independent `next_up`/`next_down` slack bit for bit (max 1.2e-4). Either mutant raises it to 1000, which would hide any fault.
  - So the shipped code is right and no corpus file is affected. The kill is cheap: one crafted file's slack checksum in `persample_run_golden`, without OCIO. I recommend it as a follow-up, not as a punch item.

### Real faults injected, and what found each

Each fault was injected into `src/` in place and the full `oracle/per_sample.sh` (native) was run; `src/` was restored after each one.

1. **The top cell off by one** (`i = min(floor, n - 1)`): red, exit 2.
   - 13 files failed before the driver stopped: `identity_2` and `identity_1d_2` `nonfinite`; `identity_17` 0.449 and `identity_33` 0.380 `max_rel`.
   - Then `compare` exited 2 on `tier1/shaper_3d` (the slack became non-finite, `badfile`).
2. **NaN mapped to the domain's top instead of its bottom:** red, exit 1, `pass=0`. Every file fails with `max_rel` through the special class.
3. **No clamp above 1** (extrapolation): red, exit 1, `pass=0`. The out-of-domain and `1e30` points.
4. **The lerp weights swapped:** red, exit 1, `pass=3`.
5. **The textbook lerp `a + f * (b - a)`:** red, exit 1, on `number_1e37` alone (e = 1, overflow in `b - a`). OCIO catches a numeric-contract change that no plain file shows.
6. **The shaper skipped in `Cube::eval`:** red, exit 2, at the first shaped file (`tier1/shaper_ranges`). The example's `base == Cube::eval` assertion stops the run, so its slack is never tied to a path that was not compared.
7. **Green before red in the trilinear order:** NOT caught (`PERSAMPLE files=50 pass=50`). This is expected (`commutative-mutant-not-a-kill`): the reorder changes only rounding, far below 1e-6. The order is pinned by SPEC-016's unit tests and digests, not by this oracle. Worth stating so nobody reads the OCIO row as covering the operation order.

### Independent re-measurement

My own tools, both run on the raw `.f32` files:

- A Rust slack written from the spec's definition, using `f32::next_up`/`next_down` and the public `Lut1d::eval`/`Lut3d::eval`. It does not call the example's code.
- A Python script that computes e, nearest-rank p99, the bit-exact fraction and `slack_used`.

Native macOS arm64:

| File | max e | p99 e | exact | slack_used | my slack = example's |
|---|---|---|---|---|---|
| `tier2/resolve_shaper_3d_17` | 8.55112e-05 | 4.55943e-06 | 0.39974 | 70 | bit-identical |
| `tier1/number_1e37` | 1.68677e-07 | 1.12491e-07 | 0.865234 | 0 | yes (zeros) |
| `tier1/out_of_range` | 2.10271e-07 | 1.37566e-07 | 0.778646 | 0 | yes |
| `tier2/iridas_acescg_to_srgb_17` | 2.36437e-07 | 1.19209e-07 | 0.671224 | 0 | yes |
| `tier1/shaper_3d` | 1.19209e-07 | 5.96046e-08 | 0.889974 | 0 | bit-identical |
| `tier1/shaper_ranges` | 1.19209e-07 | 5.96046e-08 | 0.837891 | 0 | bit-identical |
| `tier1/shaper_3d_reversed` | 1.19209e-07 | 5.96046e-08 | 0.902344 | 0 | bit-identical |
| `tier1/identity_1d_17` | 0 | 0 | 1 | 0 | yes |

- **Against the CI lines and FINDINGS.** Every figure equals the macos-15 CI line. They also equal the container line and the FINDINGS row, except the shaper file's exact fraction and `slack_used` (0.401693 and 71 in the container, as FINDINGS records for macOS).
- **The assertion.** `lut.eval(shaper.eval(p)) == Cube::eval(p)` held bit for bit on every point of the four shaped files.
- **Specials.** The special class (NaN, ±inf, -0.0, ±1e30, the domain minimum) is bit-identical between lut-rs and OCIO on 7 of the 8 files. On the shaper file, 5 special components differ, all finite and inside the rule.
- **The FINDINGS table.** All 50 rows equal the container job's ORACLE lines at `56f9d1a` (scripted comparison, 0 mismatches).

### The oracle jobs on CI

Oracle run 48180456763 at `56f9d1a`, all four green. Each prints 50 per-file ORACLE lines (n=1536), `per_sample selftest: all cases passed` and `oracle selftest: all cases passed`.

- **Container 147881706019:** `PERSAMPLE files=50 pass=50 worst=8.55112e-05 worst_file=tier2/resolve_shaper_3d_17.cube slack_used=71`. `ORACLE_MODE: container` is in the step's env. OCIO ran in the `lut-rs-oracle:9.0.2-2.6.0` image (built per call from the cache). The example was built by cargo on the ubuntu-24.04 host, after the "Install Rust" step.
- **ubuntu-24.04 147881706639** (`uname=Linux x86_64`): `PERSAMPLE files=50 pass=50 worst=8.55112e-05 worst_file=tier2/resolve_shaper_3d_17.cube slack_used=71`. It is identical to the container, line for line.
- **macos-15 147881706676** (`uname=Darwin arm64`): `PERSAMPLE files=50 pass=50 worst=8.55112e-05 worst_file=tier2/resolve_shaper_3d_17.cube slack_used=70`. Only 3 exact fractions differ from the container, plus `slack_used` 70; every max and p99 is the same.
- **ubuntu-24.04-arm 147881706534** (`uname=Linux aarch64`, `stable-aarch64-unknown-linux-gnu`): `PERSAMPLE files=50 pass=50 worst=8.52942e-05 worst_file=tier2/resolve_shaper_3d_17.cube slack_used=70`.
  - 47 rows differ from the container in the last bit. The worst non-shaped file is `out_of_range` at 4.17e-7.
  - Same bound, same verdicts.

The bound is the same everywhere. Only the counts and last-bit figures differ, and FINDINGS records each difference. CI run 48180456744 (gates) at `56f9d1a`: every job green except `gate fuzz`, which was still pending when I finished. `gates self-test` passed.

### Builder's claims and deviations, judged

- **Test-before-implementation: satisfied in substance, with no tests-first commit.**
  - The tests were specified in the spec at design.
  - I reproduced the `selftest.sh` half from history: `7455b36`'s `oracle/selftest.sh` against `main`'s `oracle.py` fails at `FAIL compare_rel_floor: exit 2, wanted 0`. That is the stated reason.
  - `main`'s header reader exits 2 on `keyword_case` and `comment_non_ascii` (fact 2).
  - The driver half (each case red against a stub driver) cannot be reproduced from history, because the stub was never committed. I accept the builder's account. For next time: a separate tests-first commit, as SPEC-015 and SPEC-016 had, makes this checkable.
- **The six survivors:**
  - `header_input_range_branch`: equivalent (dead code).
  - `drv_slack_always`: equivalent; its two-fault partner is killed.
  - `ex_coord_formula`: harmless.
  - `ex_bump_first_any`: equivalent on the corpus.
  - `ex_assert_removed`: equivalent alone; both two-fault pairs are killed and the assertion is shown live.
  - `ex_step_sign`: correct code, unreachable on the corpus. The cheap kill (a crafted negative-shaper file in `run_golden`) is a follow-up. Its absence lets no wrong result pass today.
  - I add two survivors the builder did not list: `ex_step_neg_rebuild` (the same class) and the no ±1 ULP steps (stricter only).
- **The four self-test-only environment variables:**
  - None is named in `.github/` or `ci/`. The default run reads them only when set.
  - Three fail safe if set by accident: `PERSAMPLE_NO_SLACK` and `PERSAMPLE_OCIO_INTERP=tetrahedral` fail, and `PERSAMPLE_MANIFEST` is guarded by the file count.
  - `PERSAMPLE_ONLY` would shrink the run silently except for `files=<n>` in the summary. The workflow does not assert `files=50`. That is acceptable because nothing sets it, but noted.
- **The slack is tight:** confirmed. `persample_shaper_ulp_1` (expects a fail) passes, and the spec's probe wording ("covers a 2 ULP difference") is consistent: the slack spends its 2 ULP on the existing OCIO difference, so one more ULP of fault exceeds it.
- **`slack_used` by runner (71, 71, 70, 70):** the same bound and verdict on every runner, and recorded in FINDINGS. It is not a STOP condition.
- **The summary's `worst`:**
  - Its value is 8.55e-5, which is above 1e-6 on a passing run. It is correct as defined (max raw e; the slack does not lower e), and FINDINGS explains that the shaper file passes only through the slack.
  - A reader who sees only the PERSAMPLE line could still misread it. One FINDINGS sentence, or a `worst_unslacked=` field, would fix that. It is not a punch item: it lets no wrong result pass.
- **`oracle.yml`:**
  - Job names are byte-identical to `main`'s.
  - The "Install Rust" step and the trigger paths `src/**`, `examples/oracle_samples.rs` and `Cargo.toml` were added.
  - `ci/` is unchanged. `ci/slow-gates-needed.sh` gives `true` for this PR (`examples/`, `oracle/`), so the slow gates run as before.
- **Fact 11:** confirmed. `docs/brief/lut-rs-technical-brief.md` line 435 is the table row and line 492 is the LUT-005 row. Line 488 (LUT-002, Resolve dialect and shaper) also says "OCIO per-sample agreement ≤ 1×10⁻⁵", and the spec missed it.
- **Other deviations:** `body=` on stdout, the read-back of `ocio-interp`, the extra example and `compare` checks, the extra cases and the fault-size windows. All are sound; each one tightens the check.

### The proposed DEC-009 and brief wording, judged

Accept with these corrections. Every figure checks against FINDINGS and my run: 2.4e-7 (2.36e-7), 4.2e-7 on arm (4.17e-7), 8.6e-5 (8.55e-5) and 4.6% (71/1536 = 4.62%, 70/1536 = 4.56%).

1. **DEC-009 line 44.** Replace the slack sentence. It says the slack "covers a 1 ULP difference in the shaper's output", but the cause was not measured (OCIO's shaper output was never observed), and "up to 2 ULP on any axis" reads as all axes at once. Use:

   > For a file with a 1D shaper, a component also passes if `|a - o| <= s + 2 ulp(o)`, where `s` is the largest change in lut-rs's 3D-table output when the shaper's output is moved by 1 or 2 ULP up or down on one axis at a time; it allows for the two implementations' shaper outputs differing in the last bits, which a steep 3D table magnifies.

   Also name the runner: "(4.2e-7 on `ubuntu-24.04-arm`)" instead of "(4.2e-7 on one runner)". And add "against OpenColorIO 2.6.0" after "checked per sample", so the bound is tied to the version measured.
2. **Brief line 435:** accept as proposed.
3. **Brief line 492:** accept as proposed.
4. **Brief line 488 (missing from the proposal).** Change `OCIO per-sample agreement ≤ 1×10⁻⁵` to:

   > OCIO per-sample agreement ≤ 1×10⁻⁶ relative above magnitude 1 (absolute below), with the 2 ULP shaper slack (DEC-009); measured on the 4 accepted shaped files

   That row is the shaper requirement, and it is the one place where the slack matters.

### Other checks run

- **Gates:** `cargo test --locked` passes. `just gates` passes all nine (fmt, clippy `--all-targets`, test, msrv 1.90, nostd, wasm-build, wasm-test, deny, zero-deps). `just validate` and `just decisions-index --check` pass.
- **Self-tests:** `oracle/run.sh selftest` passes.
- **The driver (native):** `oracle/per_sample.sh` gives `PERSAMPLE files=50 pass=50 worst=8.55112e-05 worst_file=tier2/resolve_shaper_3d_17.cube slack_used=70`. `oracle/per_sample.sh --selftest` passes all 31 cases.
- **`gh pr checks 85`:** everything green except `gate fuzz`, still pending.
- **The example:**
  - It is std-only, with one crate-level `#[allow]` carrying a reason, as in `write_samples.rs`.
  - It is not built for `thumbv7m`: the nostd gate is `cargo check` without examples.
  - It builds under the MSRV and wasm-test gates.
- **Scope:** `git diff origin/main...56f9d1a -- decisions/ src/ Cargo.toml Cargo.lock docs/brief/` is empty.

### Cost self-report

- **Tokens (total):** 14584923 (a floor, summed before the final commit)
- **Estimated USD:** null
- **Duration (minutes):** about 100
- **Source of the number:** transcript `subagents/agent-a11d5c9397e9168ac.jsonl`. Each message.id was counted once with its largest output_tokens, per docs/cost-tracking.md.

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by the verifier.
- **Follow-up work identified:**
  1. A crafted shaped file with negative shaper output, its slack pinned in `persample_run_golden` (kills `ex_step_sign` and `ex_step_neg_rebuild`).
  2. Optionally, make the summary's `worst` unambiguous (a FINDINGS sentence or a separate field).
  3. Optionally, have the workflow assert `files=50` on the PERSAMPLE line.
  4. Brief line 488 at ship.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. Fact 11 named two brief lines when there are three; I found the third only by grepping.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `commutative-mutant-not-a-kill` turned out to apply to an end-to-end fault (green before red), not only to mutants.
3. **If you did this task again, what would you do differently?**
   — Order the self-tests per mutant so the 10-second `run.sh selftest` runs before the 50-second per-sample one for `oracle.py` mutants. That would have halved the mutant wall time.
4. **Which kind of context problem was the worst one above?**
   — fidelity
