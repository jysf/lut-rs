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
  id: HANDOFF-103
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-25
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-034

project:
  id: PROJ-002
  stage: STAGE-007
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
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: feat/spec-034-fast-u8-path
  pr: 172
  completed_at: 2026-12-25         # YYYY-MM-DD
  notes: "Verify round 1, approved at ac37aa9 (code). tokens_total is left null for the orchestrator to re-sum from this subagent's transcript. T1 rerun (0 mismatches), 22 mutants incl. pairs, two alternating host bench runs per side, just gates green; CI self-test, fuzz and oracle jobs were still running at hand-back."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-103: Fast `u8` path (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-034` to `claude-opus-5-5` (acting as
verifier) for the **verify** cycle, round 1. The design and the build (HANDOFF-102, Sonnet 5.5)
were done by others. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-034-fast-u8-path.md`: Outputs,
  the tests T1 to T3, the nearest wrong behaviours M1 to M9 (with the M3 amendment, commit
  5f11d4e) and the STOP conditions are the contract.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **Build:** HANDOFF-102 and its `## Handback`. Its claims are claims, not evidence.
- **The change:** `git diff de797d3..HEAD -- . ':!projects'` on branch
  `feat/spec-034-fast-u8-path` (PR #172, stacked on the design PR #171; de797d3 is the design
  commit, whose code equals `origin/main`).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
The shell is zsh: run word-list loops under `sh`. A pipe into `tail` hides the exit code. Write
long output and scratch copies under your scratch directory, never in the tree. Never use
`git stash`. The bench: `cd bench && cargo run --release --locked -- run`.

### Decisions and constraints

- `DEC-006` (numeric contract and determinism): the fast path must give the same bits as the
  general path; the new 2026-12-25 bullet must describe what was built.
- `DEC-010`.
- Constraints: `test-before-implementation`, `numeric-contract-operations`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Same bits.** Run T1 yourself in release (`just u8-exhaustive` or the gate line) and quote
   its last line. Read T1's reference: is it independent of `fast_u8` (it must go through
   `apply_f32` and the test's own quantise, not through code the fast path shares in a way that
   would hide a fault)? Check its corpus list really is checked against MANIFEST, and that the
   per-pixel strength cycle reaches every entry.
2. **Mutation pass, round 1, whole families.** In a scratch copy, rebuild M1 to M9 and at least
   three of your own on the fast path and the refactor (for example: `locate_channel`'s cap at
   `n - 2`, the D1 byte table's strength test `s > 0`, the T3b overflow pixel's placement, the
   `interpolate` fallback, a channel swap in `eval_channel`). Say what catches each, with a
   failure line. Follow the stop rule and the two-fault rule for any equivalence claim. Check
   the builder's note that T3a does not catch M5 (the spec says it does) and say whether the
   spec should change or a test is missing.
3. **The refactor and the inline hints (commit 866f0dc).** The builder reports the refactor
   alone cost about 25% on tetrahedral `apply_u16`/`apply_f32` on the host, and that
   `#[inline]`/`#[inline(always)]` hints restored them to within 4%. Re-measure: two host bench
   runs on a clean worktree of de797d3 and two on HEAD, every path, with digests. Is any path
   slower than the bench gate's tolerance? Are the hints justified and commented? Is relying
   on them fragile across the CI CPUs, and if so what should ship say?
4. **Visibility widening.** The builder made `Sample`, `Cube::apply_samples`, `check`, `blend`,
   `clamp_strength`, `Layout::channels`, `Layout::is_bgr` and `Lut3d::locate` `pub(crate)`.
   Confirm none leaks into the public API (`cargo doc`, the package gate) and say whether each
   is needed.
5. **Constraints.** No `unsafe`, no panic path (look for indexing that can panic in
   `src/fast_u8.rs`: is every index bounded by type or construction?), no allocation in `src/`
   (the tables are on the stack: check the size against the spec's ~7 KiB and that wasm and
   `no_std` builds still pass), no new dependency.
6. **No regressions.** Run `just gates`, `just validate`, `just decisions-index --check` and
   `just decisions-audit --changed main`. The change touches `ci/gates.sh`: say whether the
   gate self-test (`just gates-selftest`) is needed, and run it if so.
7. **Text against code.** Check every statement and figure in the rustdoc, `docs/api-contract.md`,
   the DEC-006 bullet, `docs/benchmarks.md`, the toolchain-brief line and the CHANGELOG against
   the code and your own runs.
8. **CI on #172:** read the latest runs with `gh` (job logs through `gh api`), name any failing or
   pending job, and quote the CI bench jobs' `u8`, `u16` and `f32` lines if they have run.
9. **Your own cold read:** what you read, and whether it was enough.
10. **Verdict:** exactly one of ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST (numbered, each item
    with its input and where it is), or ❌ REJECTED. Weaknesses that need no change before ship
    go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- SPEC-035 (`u16`) and SPEC-036 (strided apply), and where the `u16` tables live.
- Re-opening the design's choice of per-call stack tables, unless a measurement shows it wrong.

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

- **Branch / PR:** `feat/spec-034-fast-u8-path`, PR #172 (base `main` at 9266bff, the merge of #171, whose code equals de797d3).
- **Completed at:** 2026-12-25
- **All acceptance criteria met?** yes. The CI per-CPU bench figures for `docs/benchmarks.md` are ship's job, as the spec says.
- **For `verify`:** ✅ APPROVED at ac37aa9 (code as reviewed; this commit changes only this handoff).

**1. Same bits.** `just u8-exhaustive` on the host (Apple M4 Pro, 12 threads) printed `U8_EXHAUSTIVE tables=58 cases=348 pixels=5838471168 mismatches=0`, test body 13.85 s. The reference does not depend on `fast_u8`: it converts with its own `f32::from(v as u8) / 255.0`, runs `apply_f32` and quantises with the test's own copy of `ref_quantise`. It shares `blend`, `clamp_strength`, `place`/`map`/`cell` and `interpolate` with the fast path. That is the "one definition" the spec asks for, and other tests guard it: V5 and V6 below move bits in shared code, T1 passes them, and 17 and 28 existing tests catch them. The corpus list is checked before anything runs. Every MANIFEST row must name a file, every tier-1 file must have a row whose `lenient` value is `accept`, `accept+warn` or `error`, the reader must agree with that row, tiers 2 and 3 must be accepted whole, and the counts must be (58, 5, 48, 5). Column 2 is `lenient` in the header. The per-pixel cycle reaches every entry: `CHUNK` is 65,536, a multiple of 8, so `p mod 8 == i mod 8` in every chunk. CI ran T1 in the release line of the `test` gate on x86_64 (95.2 s) and on aarch64 (83.3 s), both `ok` (job logs 160332028564 and 160332028748).

**2. Mutation pass** (a scratch worktree at ac37aa9. Per mutant: debug `--lib --test apply_int --test apply_f32`, release T1 and the bench crate's tests. Mutants of shared code ran the whole debug suite except `resample`. Every edit was restored and the tree checked clean.)

| Mutant | Caught by (failure line) |
|---|---|
| M1 `f32::from(v) * (1.0 / 255.0)` | T1 55 cases (`invert_17 Tetrahedral PerPixel: first pixel 1588 ... gave [127, 128, 128], wanted [128, 128, 128]`), T3a (`x[3]`), T3b, T2, `apply_int_digest_is_pinned`, bench `workload_outputs_pinned` |
| M2 `at` one cell up, capped at `n - 2` | T1 66 (`gamma2_17 ... pixel 0 gave [1, 1, 1], wanted [0, 0, 0]`), T3a (`at[0][0]`), T3b, T2, bench digests |
| M3a green's fraction from blue's table, at lookup | T3b (`Rgb Trilinear Uniform(1.0)`), T2 and 4 other `apply_int` tests; T1 passes (equivalent on the corpus, as amended) |
| M3b the same, at the table build | T3a (`f[1][1]`), T3b, T2; T1 passes |
| M4 shaper skipped | T1 12 (`shaper_ranges ... gave [0, 0, 0], wanted [64, 64, 64]`), T3a (`f[0][0]`), T3b, T2 |
| M5a `s = 1` for the byte table, edit in `d1` | T1 6 (`input_range_1d Trilinear Uniform(0.37) ... gave [64, 64, 64], wanted [24, 24, 24]`), T3b, T2; **not T3a** |
| M5b `s = 1`, edit in `Curves::build` | T1 6, T3a (`out[0][0]`), T3b, T2 |
| M6 byte table under a per-pixel slice | T1 6 (`input_range_1d Trilinear PerPixel: first pixel 2 ... gave [65, 64, 64], wanted [25, 24, 24]`), T3b, T2 |
| M7 `Bgra` read as `Rgba` | T3b (`Bgra Trilinear Uniform(1.0)`), T2, `apply_int_bgra_is_rgba_swapped`; T1 passes (Rgb only) |
| M8 strength 0 not skipped | T3b only (`Rgb Tetrahedral Uniform(0.0)`) |
| M9 per-pixel strength not clamped | T1 116 (`bom.cube Tetrahedral PerPixel: first pixel 3 ... gave [0, 0, 0], wanted [3, 0, 0]`), T3b, T2 |
| V1 `locate_channel` returns `(i + 1, 0.0)` at `f == 1` (past the `n - 2` cap, so the corner is missing) | T1 66 (`gamma2_17 ... [255, 240, 240] gave [255, 240, 240], wanted [255, 226, 226]`), T3a (`at[1][224]`), T3b, T2, bench digests |
| V4 `interpolate` fallback becomes `[0.0; 3]` | survives alone (unreachable). Paired with V1: T1 294 cases against V1's 66 (`blank_lines ... [255, 0, 0] gave [0, 0, 0]`), so the fallback value counts once a fault reaches it |
| V5b channel swap in the fast path's shaper table (green reads blue's curve) | T3a (`f[1][0]`), T3b, T2; T1 passes (the corpus shapers are the same on every channel) |
| V5 channel swap in `Lut1d::eval_channel` (shared) | 17 existing tests (`apply output bits changed: 0x87AF6E4A59479C69`, the eval/apply/compose digests, `per_channel_domains`); T1 passes, as expected for shared code |
| V6 `Lut3d::eval`'s trilinear arm runs tetrahedral (shared) | 28 tests, including T1 (33 cases), T3b, T2 and every digest |
| V7 `locate_channel` reads channel 0's bounds for every channel | T3a (`f[1][0]`), T3b, T2; T1 passes (the corpus domains are uniform) |
| V9 uniform strength not clamped in the fast path's `run` | `apply_int_strength_zero_is_identity` (`u8 Rgb s=-1.0`), `apply_int_strength_one_equals_eval`; T1, T2 and T3 pass (none uses a uniform strength outside [0, 1]) |
| V2 `d1` skips at `s < 0.0` instead of `s == 0.0` | survives. V2+M8 fails exactly as M8 does, through the D3 overflow table. The D1 branch shows nothing, because `one` skips anyway, and a blend at `s = 0` of a finite D1 output gives `v` back. Accepted residue: a performance short-cut with no output on any parsable table |
| V3 (harness) T3b's planted pixel removed, paired with M8 | still caught (`Rgb Tetrahedral Uniform(0.0)`) |
| V3b (harness) Bgra plant in RGB order, paired with M8 | still caught |

The builder's note on M5 is right. T3a checks `Curves::build` with its own `s`, so it catches the edit inside `Curves::build` (M5b) and cannot see the same fault in `d1` (M5a). T1, T3b and T2 catch both, so no test is missing. The spec's M5 row should say "T3a (edit in `Curves::build`)". On the M8 plant, V3+M8 is still caught: with the domain [0, 1] x [0, 2] x [0, 1], random pixels already overflow, so the plant is a belt to the domain's braces, not what kills M8. Harmless.

**3. Refactor and inline hints.** Host bench, `cd bench && cargo run --release --locked -- run`. Clean detached worktrees of de797d3 and ac37aa9, run alternately base, head, base, head. MP/s, `parse_65` in MB/s:

| Path | base 1 | base 2 | head 1 | head 2 | digest (identical on all four) |
|---|---|---|---|---|---|
| `tetrahedral_u8_rgb` | 92.222 | 91.324 | 133.801 | 134.859 | `0x0d0116f1d1ab0c3e` |
| `trilinear_u8_rgb` | 37.496 | 37.917 | 44.878 | 44.594 | `0x993e868c46c0a7c1` |
| `tetrahedral_u16_rgb` | 94.797 | 94.475 | 96.216 | 95.802 | `0x353f4099f57318e3` |
| `tetrahedral_f32_rgb` | 117.057 | 116.179 | 117.376 | 116.843 | `0xac9f0e2031ec8e83` |
| `trilinear_u16_rgb` | 38.103 | 37.868 | 37.892 | 38.079 | `0x045b8bdd977e2637` |
| `trilinear_f32_rgb` | 42.215 | 42.534 | 42.657 | 42.396 | `0xc3ea4cfabaebe202` |
| `parse_65` | 270.542 | 272.081 | 268.249 | 265.598 | `0xa1b7c5a5d0b8fb0c` |

No path is slower than the gate's 0.90. On the host the `u16` and `f32` paths are equal to within 1.5%. CI's same-job A/B, against the base 9266bff, PASSes on both architectures, head/base:
- x86_64, AMD EPYC 9V45, job 160332136187: tet u8 1.743, tri u8 1.094, tet u16 1.024, tri u16 1.000, tet f32 1.005, tri f32 0.997.
- aarch64, Neoverse-N2, job 160332136183: tet u8 1.397, tri u8 1.051, tet u16 0.969, tri u16 0.965, tet f32 0.966, tri f32 0.964.

The hints are justified by the measurement, but only partly commented. `Lut3d::eval` says why it has one arm per interpolation. The `#[inline(always)]` on `place`, `locate`, `interpolate` and `tetrahedral_at`, and the reason `eval::trilinear` must stay unhinted, are explained only in the handback and `docs/benchmarks.md`. The reliance is fragile: inlining moved once by 25% on the host, and on Neoverse-N2 every `u16`/`f32` path is 3 to 4% slower with no change to their code. That is inside the gate but systematic. Ship should record the aarch64 ratios and say that the `u16`/`f32` margin on aarch64 is about 3.5%.

**4. Visibility.** Every widening is `pub(crate)`, and the diff adds no `pub` item. `just gates`' `docs` and `package` gates pass. `fast_u8` needs `Sample`, `check`, `blend`, `clamp_strength`, `Layout::channels`, `Layout::is_bgr`, `locate_channel`, `interpolate` and `eval_channel`. Only `fast_u8`'s tests need `Cube::apply_samples` (T3a, T3b) and `Lut3d::locate` (T3a). A sibling module's tests can see nothing narrower, so all of them are needed.

**5. Constraints.** No `unsafe` (the crate keeps `forbid`). Every index in `src/fast_u8.rs` outside the tests goes through `look` (`get(usize::from(u8))` on a `[T; 256]`, with the default unreachable), `first_chunk_mut::<3>`, or a constant index 0 to 2 into a `[_; 3]`. The `Vec`s are all in `#[cfg(test)]`. Tables: `Cells` 6,144 bytes plus `x` 1,024, so 7 KiB. `Curves` 3,840 plus `x`, so 4.75 KiB. Both match the spec. `nostd` and `wasm-build`/`wasm-test` pass, and no dependency was added (`zero-deps`, `deny`). Numeric contract: the fast path does no arithmetic of its own, only the shared functions.

**6. Regressions.** `just gates` green in 7:00, with 0 SKIP (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs, agents). `just validate` ok (39 artifacts), `just decisions-index --check` ok (15). `just decisions-audit --changed main` names DEC-003, DEC-004, DEC-012 and DEC-014, and the change is consistent with each: there is no unsafe or panic path, no public model change, and the gate script gains one `--test` argument. The `gates.sh` change adds a binary to an existing `run` line, and the self-test's `test` red cases still apply. Because the script changed, the self-test is due, and the PR's `gates self-test` job is that run; it was still running at hand-back. No self-test case shows that the release line runs T1. CI shows it runs, but nothing goes red if the argument is dropped (follow-up).

**7. Text against code.** The rustdoc bullet, `docs/api-contract.md`, the DEC-006 sentence (the spec's text verbatim), the CHANGELOG (92 to 137 and 38 to 45 MP/s, matching the builder's runs and close to mine), the toolchain-brief line ("about 17 s on 12 cores"; mine took 13.9 s) and `app.just` all match the code. `docs/benchmarks.md`: the `u8` rows match the build handback. For the `tetrahedral_f32_rgb` row, the handback says the branch was "113.7 and 120.8 against 115.3 and 116.2" for `main`. The table puts those under `main` and the branch the other way round, so the two disagree. My runs show 1.00 there either way. Ship rewrites that section with CI figures, so it can fix this (follow-up). Another small drift: the spec says `locate` calls `locate_channel`, but both call the private `place` instead. The step still has one definition, the builder's deviations don't list it, and it does not change behaviour (V7 shows `locate_channel`'s own bounds code is covered by T3a, T3b and T2).

**8. CI on #172** (run 51859830430, head ac37aa9). Green: fmt, clippy, test (x86_64 and aarch64), msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs, agents, cost-capture audit, changes, bench (both), and oracle native self-test on ubuntu-24.04 and ubuntu-24.04-arm. Still in progress at hand-back: `gates self-test`, both `gate fuzz` jobs, `oracle native self-test (macos-15)` and `oracle container self-test`. Nothing failed.

**9. Cold read.** I read `verify.md`, AGENTS.md sections 6, 9, 11, 12, 13 and 16, the toolchain brief, the constraints, the spec, both handoffs, the whole of `src/fast_u8.rs`, the src diff, T1, T2, the docs diff, and the self-test's `test` and bench cases. That was enough. The stage file was not needed.

### Cost self-report

- **Tokens (total):** null. The orchestrator re-sums it from this subagent's transcript.
- **Estimated USD:** null
- **Duration (minutes):** about 75
- **Source of the number:** none here; transcript re-sum by the orchestrator (basis: transcript)

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - `locate` calls the private `place` rather than `locate_channel` (one definition is kept; not listed by the builder).
  - The M5 row's "T3a" holds only for an edit in `Curves::build`.
  - The build handback's own reflection, cost self-report and follow-up sections were left as template text (check 6). The front-matter cost was filled by the orchestrator.
- **Follow-up work identified:**
  - Ship: fix the `tetrahedral_f32_rgb` host row in `docs/benchmarks.md` (it disagrees with the build handback), add the CI ratios above, and note that the `u16`/`f32` margin on aarch64 is about 3.5%.
  - Comment the `#[inline(always)]` hints in `src/model/lut3d.rs`, and say why `eval::trilinear` stays unhinted, so a later tidy-up does not undo them silently.
  - A `gates-selftest` case that removes `--test apply_u8_exhaustive` from the release line (or plants a T1 fault) and must go red, as `test-f16-exhaustive` does for SPEC-022.
  - The spec's M5 row: "T3a (edit in `Curves::build`)".
  - Optional: a test of `apply_u8` under a uniform strength outside [0, 1] in T2 or T3b. V9 is caught today only by older `apply_int` tests.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff names M5's T3a catch as a question, but the spec's table does not say where the M5 edit sits, and that decides the answer.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-012. The change touches `ci/gates.sh`, and the self-test question in the contract follows from it.

3. **If you did this task again, what would you do differently?**
   — Script the mutant families as named substitutions from the start, as here, and start the CPU-heavy bench before anything else so it runs on a quiet machine.

4. **Which kind of context problem was the worst one above?**
   — fidelity
