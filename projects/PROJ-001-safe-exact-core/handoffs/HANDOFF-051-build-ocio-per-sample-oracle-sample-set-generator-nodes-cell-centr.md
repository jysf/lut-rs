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
  id: HANDOFF-051
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 33657913           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 80
  branch: feat/spec-017-ocio-per-sample
  pr: 85
  completed_at: 2026-12-08         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator after the merge from the full build transcript (subagent file agent-a1748773e54da43dc, 143 messages, each message.id once with its largest output_tokens): 33,657,913. The builder reported a floor of 30,500,000 before its final commit and push. estimated_usd is null because the per-model rates were not looked up."
  synced_at: 2026-12-08
---

# HANDOFF-051: OCIO per-sample oracle

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-017` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-017-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr.md`. "Verified at design time" gives each fact's file and line as read on `main` at `3b8daa2`, and the figures from the design probe. STOP if one has moved or differs.
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-017-build.md`
- **The oracle harness:** `oracle/oracle.py`, `oracle/run.sh`, `oracle/selftest.sh`, `oracle/FINDINGS.md`, `.github/workflows/oracle.yml`.
- **The corpus:** `tests/corpus/README.md` and `tests/corpus/tier1/MANIFEST.tsv`.
- **Shipped SPEC-016** (`specs/done/`): `Cube::eval`, and the shaper-then-3D order.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-009`: the oracles and their tolerances. Its OCIO clause is what this spec measures. The user chose the new form on 2026-12-08: relative above magnitude 1, plus a slope allowance for shaper files. The decision text is edited at ship, not here.
- `DEC-006`: the numeric contract `Cube::eval` follows.
- `DEC-011`: public-friendly content.
- `DEC-012`: gates and CI structure.

Every decision is read-only here, and so is the brief.

### Constraints that apply

- `oracles-shown-red`: every comparison ships with a fault that must fail and a control that must pass.
- `zero-runtime-dependencies`: the example is std only; no dependency anywhere.
- `test-before-implementation`: the self-test cases come first and fail first.
- `provenance-and-clean-room`: OCIO is run as a tool, never read.
- `public-friendly-content`.

### Prior related work

- SPEC-004 (the oracle harness), SPEC-006 (native mode), SPEC-013 (the tier-2 corpus checks), SPEC-014 (the aarch64 native oracle leg).
- Signals that apply:
  - `red-case-both-sides`;
  - `harness-red-end-to-end`;
  - `equivalence-needs-two-faults`;
  - `sandbox-rejects-eval-word` (put any shell line containing that word in a script file).

## Expected Deliverables

- `examples/oracle_samples.rs`, `oracle/per_sample.sh` with `--selftest`, the `compare` options and the header-reader fix in `oracle/oracle.py`, the new `oracle/selftest.sh` cases, and the `oracle.yml` changes, all as the spec says.
- The per-file table in `oracle/FINDINGS.md`, from the container job.
- In the handback, the proposed replacement text for DEC-009's OCIO clause and the brief's two lines.
- A PR against `main` from branch `feat/spec-017-ocio-per-sample`, with the description from `just pr-body SPEC-017 build`.

## Out of Scope

- Any change under `src/`. A disagreement with OCIO is reported, not fixed.
- Tetrahedral and ffmpeg per-sample checks (SPEC-018, SPEC-020).
- Editing any decision, the brief or a template, and renaming any CI job.
- Making the oracle jobs required checks.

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

- **Branch / PR:** `feat/spec-017-ocio-per-sample`, PR #85 (https://github.com/jysf/lut-rs/pull/85).
- **Completed at:** 2026-12-08
- **All acceptance criteria met?** yes. Every fact in "Verified at design time" held on `main` at `f2e8a91`. The accepted set is 50 files, 512 points each. `oracle/per_sample.sh` passes locally (native, macOS arm64) and in all four oracle jobs. The Docker daemon was not running locally, so `ORACLE_MODE=container` was not run on this machine; the CI container job is its run.
- **Oracle CI jobs** (run 48178412483): container 147874521102, native macos-15 147874521658, native ubuntu-24.04 147874521755, native ubuntu-24.04-arm 147874521777. Each prints `PERSAMPLE files=50 pass=50` and `per_sample selftest: all cases passed`, and the old `oracle/run.sh selftest` still passes.

### Failing-first evidence

- `oracle/selftest.sh` with the new `compare` cases, before the `oracle.py` change: `FAIL compare_rel_floor: exit 2, wanted 0 ()` (`--max-rel` was an unknown argument). After the change all 93 cases (and the later additions) pass.
- `oracle/per_sample.sh --selftest` against a stub driver that exits 2 with `reason=not_implemented`: every case failed for that reason when run on its own (19 case lines, for example `FAIL persample_bump_over: exit 2, wanted 1: ... reason=not_implemented`, `FAIL persample_unknown_interp: no reason=unknown_interp`). The self-test itself stops at the first failure, so each case line was run alone to see them all.
- Then, as each piece landed: `--max-rel` and `--slack` in `compare` (selftest.sh passes), the example (`points` and `run` by hand), the driver (selftest passes).

### Per-file results (from the container job; the full table is in `oracle/FINDINGS.md`)

- Every file passes. 50 files, n = 1536 components each.
- **Worst non-shaped file:** `tier2/iridas_acescg_to_srgb_17.cube`, max e 2.36e-7 (p99 1.19e-7), in the container, native ubuntu-24.04, macos-15 and locally. On `ubuntu-24.04-arm` the worst is `tier1/out_of_range.cube` at 4.17e-7 (2.10e-7 in the container), still 2.4 times inside the bound. Identity, swap, invert, domain and range files: max 1.19e-7 (5.96e-8 on a few); the 1D files: 0 (identity 1D) or 5.96e-8.
- **Shaper file `tier2/resolve_shaper_3d_17.cube`:** max e 8.55e-5, p99 4.56e-6, exact 0.402; `slack_used` 71 of 1,536 components (4.6%) in the container and ubuntu-24.04, 70 on macos-15 and arm (arm max e 8.53e-5). The tier-1 shaper files (`shaper_3d`, `shaper_3d_reversed`, `shaper_ranges`) are at most 1.19e-7 with `slack_used` 0.
- **Summary line (container):** `PERSAMPLE files=50 pass=50 worst=8.55112e-05 worst_file=tier2/resolve_shaper_3d_17.cube slack_used=71`. The `worst` figure is the shaper file's, because the slack does not lower `max`.
- **Native, local macOS arm64:** the same, with `slack_used=70`, worst non-shaped 2.36e-7.
- None of the STOP conditions was met: no non-shaped file is over 1e-6 on any runner; the shaper file needs the slack on 4.6% of its components (limit 10%); every runner uses 1e-6; the set is 50 files; NaN, infinities, -0.0, 1e30 and -1e30 agree with OCIO (they are inside the 50 passing files, NaN against NaN passes).

### Self-test cases

Local (native) and CI, all pass:

- `oracle/selftest.sh` new cases: `compare_rel_floor` (+ abs-red, red, small-o, at-bound, just-over), `compare_rel_floor_side` (+ converse), `compare_rel_p99`, `compare_rel_negative_zero`, `compare_nan_both`, `compare_nan_in_a_only`, `compare_nan_in_o_only`, `compare_inf_same`, `compare_inf_opposite`, `compare_inf_against_finite`, `compare_nan_against_inf`, `compare_slack` (+ red-without, at-bound, just-outside, two-ulp, three-ulp, ulp-of-o, negative, not-for-nonfinite), `compare_nonfinite_wins`, `compare_over_alone`, `compare_rel_and_abs`, `compare_slack_length`, `compare_slack_without_max_rel`, `compare_max_rel_for_u16`, `compare_old_line_unchanged`, and `header_reader` (upper case, lower case, UTF-8 comment, a 0x85 byte in a comment, an input-range keyword). Every existing case keeps its result.
- `oracle/per_sample.sh --selftest`: the spec's 13 cases (`persample_control`, `bump_over`, `bump_under`, `slack_not_global`, `shaper_fault`, `shaper_needs_slack`, `wrong_interp`, `missing_class`, `file_count`, `nonfinite`, `unknown_interp`, `unknown_fault`, `header_reader_*`), each next to a control, plus `bump_just_under/over` (pin the bound near 1e-6), `slack_not_1d`, `shaper_ulp_0/1/4/minus_16`, `points_golden` (checksums of the sample set for 5 files, path independence, name dependence), `slack_zero`, `run_golden` (checksums of outputs, slack and each fault's output), `bad_fault`, and a check that the PERSAMPLE summary equals the figures worked out from the ORACLE lines.

### Mutants

About 120 mutants (sed or text edits applied in place, self-tests run, file restored), in `oracle.py` (compare's new path and the header reader), `per_sample.sh` and `oracle_samples.rs`: each item of "Nearest wrong behaviour", each comparison (`<=` against `<` for e and for the slack, the floor value and side, `2 * ulp` as 0, 1 and 3, the ulp of `a`), each class count (driver and example), the seed (xor constant, FNV basis and prime, xorshift shifts, unit shift, index), the file-count constant, the manifest filters, the bound (1e-5, 5e-7, 1.5e-6, 8e-7), the slack (steps, axes, stage, sign, min), the fault hooks, both halves of the header-reader fix, and the OCIO selector. All killed except these, each reasoned:

- `header_input_range_branch` (the `continue` for `LUT_*_INPUT_RANGE`): equivalent. The keyword never equals a size keyword, so the branch has no effect. It exists only to say that the range is deliberately not read.
- `drv_slack_always` (the driver passes `--slack` for every body): equivalent. The example writes an all-zero slack for `D1` and `D3`, and a zero slack adds only `2 ulp(o)`, at most 2.4e-7 relative, below the 1e-6 bound. Two-fault check: the same mutant together with a nonzero slack for non-shaped bodies in the example (`ex_slack_nonshaped_nonzero`, killed by `persample_slack_zero`) is caught; `persample_slack_zero` checks the zeros directly.
- `ex_coord_formula` (`lo*(1-t) + t*hi` for `lo + t*(hi-lo)`): the sample points are identical after the single rounding to `f32` on the five files pinned by checksum, so no case sees it. Not killed.
- `ex_bump_first_any` (first component instead of first finite): equivalent on this corpus; lut-rs gives no non-finite output, so the two choices coincide.
- `ex_assert_removed` (the base-equals-`Cube::eval` assertion): equivalent alone, since `shaper` then `lut` is `Cube::eval`. Two-fault inputs were run: removing it together with a wrong base (`ex_assert_removed_and_base_skips_shaper`) or a wrong-stage slack (`..._and_slack_input_stage`) is killed (by `persample_run_golden`), and the wrong base alone is killed by the assertion itself (`slack_nonzero: the run step failed`), which shows the assertion is live.
- `ex_step_sign` (`-magnitude` dropped in `ordered`): survives. The shaper outputs on the corpus are never negative, so the negative branch of the ULP step is not reached. A negative-output shaped file would show it.
- `slack_ulp_of_a`, `slack_negative_allowed`, `header_splitlines`, `ex_bump_floor`, `ex_nan_out_point1`, `ex_shaper_ulp_green`, `ex_slack_no_minus2`, `ex_slack_only_plus`, `ex_slack_no_abs` and `ex_drop_class_unknown_ok` first survived and each got a case (named above) that kills it.

### Deviations from the spec

- **Self-test hooks of the driver.** The spec names the cases but not how the driver is told to apply a fault the driver cannot make itself. The driver reads four self-test-only environment variables: `PERSAMPLE_MANIFEST`, `PERSAMPLE_ONLY`, `PERSAMPLE_OCIO_INTERP`, `PERSAMPLE_NO_SLACK`. `PERSAMPLE_ONLY` filters after the file-count check.
- **`run` prints `body=<d1|d3|shaped> points=<n>` on stdout.** The driver uses it to give `--slack` to shaped files only, from the parser, not from a text search.
- **The driver reads back OCIO's selection** (`ocio-interp=INTERP_LINEAR`) and exits 2 if it differs. OCIO's default and linear give the same numbers, so only this line shows `linear` was asked for.
- **Extra checks in the example.** The class table is asserted against the points made, and `compare` rejects a negative or non-finite slack file (exit 2, `badfile`) and `--min-exact` with `--max-rel`.
- **Extra cases beyond the spec's list** (golden checksums, `bump_just_*`, `shaper_ulp_*`, `slack_zero`): added because mutants survived without them. The checksums are of binary files made by plain `f64` arithmetic rounded once to `f32`, so they should hold on every runner; CI confirms it on four.
- **`--max-rel` fault sizes.** `bump:2e-6` measures 2.15e-6 (the output's own rounding adds up to 1.2e-7), so `persample_bump_over` accepts 1.9e-6 to 2.3e-6, and `persample_bump_under` 4.5e-7 to 6.0e-7.
- **Shaper fault sizes.** The slack is tight: `shaper-ulp:1` already fails on this file (the OCIO difference plus 1 ULP exceeds 2 ULP), so the cases use 0 (passes), 1, 4 and -16 (fail), not a pass at 2.
- **Slack count differs by runner** (70 or 71, and arm's max e 8.53e-5 against 8.55e-5): a last-bit difference of the platforms, not a different bound. Noted in `oracle/FINDINGS.md`.
- **Local container run not made:** the Docker daemon is not running on this machine. The container job in CI is its evidence.
- **`oracle.yml` header comment** gained a paragraph; the four jobs gained an "Install Rust" step (the same command as `ci.yml`) and two steps each; no job name changed.

### Follow-up work identified

- `shaper_3d_reversed`-style and negative-output shaped files do not exist in the corpus; a shaped file with a negative shaper output would exercise `ordered`'s negative branch (the `ex_step_sign` survivor).
- SPEC-018 adds tetrahedral: the driver's `--interp` accepts only `trilinear` and the self-test hooks `PERSAMPLE_OCIO_INTERP` already pass `tetrahedral` through to OCIO.

### Proposed wording (made at ship, with the user's approval; nothing under `decisions/` or the briefs is edited here)

DEC-009, line 44, the OCIO clause. Replace `OCIO, same interpolation, `f32` at most 1e-5 absolute;` with:

> OCIO, same interpolation (trilinear, checked per sample at 512 points per accepted corpus file by `oracle/per_sample.sh`), `f32`, with `e = |a - o| / max(1, |o|)` at most 1e-6 per component, where `a` is lut-rs and `o` is OpenColorIO (relative above magnitude 1, absolute below). For a file with a 1D shaper, a component also passes if `|a - o| <= s + 2 ulp(o)`, where `s` is how far the 3D table's output moves when the shaper's output moves by up to 2 ULP on any axis; this covers a 1 ULP difference in the shaper's output that a steep 3D table magnifies. NaN against NaN and a matching infinity pass; any other non-finite pairing fails. Measured on all 50 accepted files: at most 2.4e-7 (4.2e-7 on one runner) for every file without a shaper, and 8.6e-5 raw on the one steep shaped file, which uses the slack on 4.6% of its components;

Brief (`docs/brief/lut-rs-technical-brief.md`):

- Line 435 (table): `| vs OCIO, same interpolation, `f32` | ≤ 1×10⁻⁵ absolute |` becomes `| vs OCIO, same interpolation, `f32` | ≤ 1×10⁻⁶ relative above magnitude 1 (absolute below), per sample; a file with a 1D shaper also gets a 2 ULP slack on the shaper's output (DEC-009) |`.
- Line 492 (LUT-005 row): `OCIO ≤ 1×10⁻⁵ on ~500 samples per file;` becomes `OCIO ≤ 1×10⁻⁶ (relative above magnitude 1, absolute below; shaped files with the 2 ULP shaper slack) on 512 samples per accepted file, measured on 50 files;`.

It states the metric, the bound, the slack rule and the sample, and claims no more than the measurement: one steep shaped file needs the slack, no other file is near the bound, and the tetrahedral and ffmpeg checks are SPEC-018 and SPEC-020.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 30,500,000 (a floor; see `notes`)
- **Estimated USD:** null (rates not looked up)
- **Duration (minutes):** about 80
- **Source of the number:** transcript of the build session, each message.id once with its largest output_tokens (input 268, cache creation 591,370, cache read 29,627,826, output 134,002 at the time of summing)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** see above.
- **Follow-up work identified:** see above.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Two things. How the driver applies faults the driver cannot make (the spec lists the cases but not the hooks). And that a 1 ULP shaper fault already fails, so "shaper-ulp inside the slack" cannot be a passing case.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. `sandbox-rejects-eval-word` mattered once (the old self-test already holds the word in a file) and the worktree guard also rejected long compound shell lines; neither is a constraint.

3. **If you did this task again, what would you do differently?**
   — Pin the sample set and the lut-rs outputs by checksum from the start. Agreement with OCIO cannot see a changed seed, class order or fault arithmetic, and about a third of the first mutant survivors were exactly those. Also set `LC_ALL=C` for `tr` on binary files from the start (it failed under a UTF-8 locale).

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
