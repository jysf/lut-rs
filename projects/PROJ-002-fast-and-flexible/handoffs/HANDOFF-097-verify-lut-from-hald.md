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
  id: HANDOFF-097
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-23
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-033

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
  tokens_total: 22338439           # REAL combined count — what cost-audit reads
  estimated_usd: 6.91              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: feat/spec-033-lut-from-hald
  pr: 165
  completed_at: 2026-12-23         # YYYY-MM-DD
  notes: "Cost re-summed by the orchestrator from the verifier transcript (claude-opus-5-5, 114 messages: 228 input, 256,994 cache-write, 22,020,109 cache-read, 61,108 output); 75 min from the harness. Verify at 6b3e752: PUNCH LIST of 3. The library, tests, fuzz target and docs hold; the ffmpeg oracle fails in both oracle jobs on x86_64 (number_1e37 level 8, floor_low, 130 of 132) and hald_ffmpeg_interp cannot go red in container mode. tokens_total left null for the orchestrator to re-sum from the transcript; duration from the session clock (about 75 min, 46 of them the gates self-test)."
  synced_at: 2026-12-23
---

# HANDOFF-097: `lut_from_hald` (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-033` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. A Sonnet 5.5 builder did the build (HANDOFF-096). You
did neither the design nor the build. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald.md`. Its rule,
  probe findings, Outputs, Acceptance Criteria, Failing Tests (T1–T6 and T1b), oracle self-test
  cases, fuzz target and checklist walk are the contract.
- **Build:** HANDOFF-096 and its handback, including the deviations. Treat its claims as claims,
  not evidence. Deviations to judge: the fuzz decoder's fall-through for an exact or off-by-one
  count outside levels 2 to 7 (and the flag as its own byte); `oracle_hald identity` allowing
  1e-9 above one code; `hald.sh` not asserting the interpolation in ffmpeg's printed graph;
  `docs/fuzzing.md`'s target count changed to eight; FINDINGS quoting aarch64 figures only.
- **The change:** `git diff f8893be..b09faf1` (f8893be is main with the design merged;
  `6aca51f`, `6c7662d` and `95b1521` are cycle, handback and cost bookkeeping). The PR is #165.
- **Code:** `src/hald.rs`, `src/error.rs`, `src/lib.rs`, `tests/hald.rs`,
  `fuzz/fuzz_targets/lut_from_hald.rs`, `fuzz/Cargo.toml`, `oracle/hald.sh`,
  `oracle/hald_looks.tsv`, `oracle/oracle.py` (`hald-make`, `hald-apply`),
  `examples/oracle_hald.rs`, `.github/workflows/ci.yml` (`fuzz-derived`), `oracle.yml`,
  `fuzz-long.yml`, `ci/gates.sh`, `ci/package-files.txt`.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively: `sh oracle/native.sh` (not
executable) and `eval "$(sh oracle/native.sh paths)"` give `FFMPEG` (9.0.2, pinned) and
`ORACLE_PYTHON` (no numpy). Always pass `-y` to a hand-run ffmpeg. The shell is zsh: run
word-list loops under `sh`. A pipe into `tail` hides the exit code. Write long output to your
scratch directory.

### Decisions and constraints

- `DEC-006` (the new Hald bullet), `DEC-009` (oracles shown red), `DEC-010`, `DEC-014` (fuzz
  crate, the malloc limit).
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each acceptance line** checked from the tree and your own runs, not the handback.
2. **Adversarial.** Rebuild at least five wrong behaviours in a scratch copy and show which check
   catches each, including at least one in the fuzz target's own assertions (for example, a
   target that accepts the wrong error variant or skips the bit-for-bit check) and one in the
   oracle (for example, a look list with a repeated or dropped row, a repeated level, or a
   comparison that skips the floor check). Say plainly any wrong behaviour nothing catches.
3. **Rule and numerics.** Check the order of the three checks (level before length before
   non-finite, the first two before any allocation), the bounds 2 and 16, `expected` as
   `level^6` without overflow at `u16::MAX`, the pixel-then-channel scan (T4 (c) `{500,1}`,
   (d) `{499,2}`), the bit-for-bit copy (`-0.0`, out-of-range values, no clamp or scale), the
   size `level^2`, `Domain::UNIT`, red fastest, and the 2D formula `x = r + N*(g % L)`,
   `y = g/L + L*b`. Is the T6 digest computed the way the spec says, and is it plausibly
   platform-independent (CI runs it on x86_64 and wasm32)?
4. **Oracle.** Run `./oracle/hald.sh` and `./oracle/hald.sh --selftest` natively. Judge whether
   11 looks at 6 levels and both interpolations prove what the spec claims; whether the 16-bit
   identity image, the 1-code check and the floor bound [-0.05, 1.05] are each needed; whether
   the counts (11, 6, 132, 6) are pinned against independent sources; and whether the [0, 1]
   limit of a 16-bit Hald image is stated where it matters.
5. **Fuzz and CI.** Run the target for 60 s (`FUZZ_TARGETS=lut_from_hald FUZZ_SECONDS=60 sh
   ci/gates.sh fuzz`) and rebuild the allocate-first fault to confirm it crashes. `fuzz-derived`
   runs `resample compose lut_from_hald` and fits its time limit (about 32 of 60 minutes); the
   24-hour workflow's five matrices and its summary cover the target; `gate_wasm_test` runs
   `--test hald`; `oracle.yml` runs the new steps and its `paths` cover the new files; the
   package list has `src/hald.rs`. Run `actionlint` on the changed workflows if it is installed.
6. **No regressions.** `just gates`; `REQUIRE_ALL=1 just gates-selftest` (86 expected), once,
   logged to your scratch directory, no tree edits while it runs; `just validate`;
   `just decisions-index --check`.
7. **Text against code.** DEC-006, `docs/api-contract.md`, `oracle/FINDINGS.md`,
   `docs/fuzzing.md`, CHANGELOG, the technical brief line (`HaldError`), STAGE-006's scope line
   and the rustdoc match the code and the measured figures (grep every figure: 2, 16, 132, 11,
   -0.015084, 1.020335, 548, 65535, the three messages).
8. **Your own cold read:** what you read, and whether it was enough.
9. **Verdict:** exactly one of ✅ APPROVED (at commit SHA), ⚠ PUNCH LIST (numbered, each with its
   input, and whether it is in code, tests or text), ❌ REJECTED. Weaknesses that need no change
   before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- Writing Hald images (an exporter), reading image files, or levels above 16.
- The open signals from SPEC-031 and SPEC-032, except as they bear on this change.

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

- **Branch / PR:** `feat/spec-033-lut-from-hald` at `6b3e752`, PR #165 (not changed).
- **Completed at:** 2026-12-23
- **All acceptance criteria met?** no. The "ffmpeg agreement" line fails in CI: `oracle/hald.sh` gives
  `pass=130` of 132 on x86_64, in both the `ubuntu-24.04` native job and the container job. Every other
  line holds (below).
- **For `verify`:** ⚠ PUNCH LIST (3 items, below).

### Verdict: ⚠ PUNCH LIST

1. **The oracle fails on x86_64 (oracle: look list or bound, then FINDINGS text).** Input:
   `tier1/number_1e37.cube` at level 8, both interpolations, ffmpeg 9.0.2 on x86_64 (job
   `oracle native self-test (ubuntu-24.04)` 159207742050, and `oracle container self-test` 159207741935).
   `compare-floor` gives `min_d=-0.173768 outside=1` (tetrahedral) and `min_d=-0.160677 outside=1`
   (trilinear), `reason=floor_low`; the code check passes (`max=1`). The summary is
   `HALD looks=11 levels=6 comparisons=132 pass=130 ... worst_low=-0.173768 worst_high=1.026538
   worst_look=tier1/number_1e37.cube worst_level=8`, exit 1. On aarch64 (this host, `ubuntu-24.04-arm`,
   `macos-15`) the run is 132 of 132 with the spec's figures to the digit. ffmpeg's `lut3d` makes a
   different Hald image on x86_64 (125 of the 132 comparison lines differ from aarch64's), so the
   probe's single-host figures did not carry over. lut-rs is not implicated (it reads the image ffmpeg
   made and is bit-identical across platforms, T6), but the acceptance line needs a decision: drop or
   restate the clipped `number_1e37` row (the look list's own header says its Hald image is degenerate),
   or widen the floor bound with a stated reason; then quote the per-platform maxima in FINDINGS, as the
   spec asked.
2. **`hald_ffmpeg_interp` cannot go red in container mode (oracle code).** `HALD_FFMPEG_FAULT` is read
   by `oracle.py hald-apply` (`os.environ`), which in container mode runs inside the container, where the
   variable is not passed. CI container job, step "Show the Hald check red against its faults":
   `FAIL hald_ffmpeg_interp: exit 0, wanted 1`, and the self-test stops there, so the 12 cases after it
   did not run in that job. `per_image.sh` reads its ffmpeg-side hook (`PERIMAGE_FFMPEG_INTERP`) in the
   driver and passes an argument; doing the same here (the driver passes `--interp trilinear` when the
   fault asks for it) fixes it in both modes.
3. **The driver's handling of the code check is never shown red (self-test).** Mutant: `hald.sh` ignores
   the `compare --kind u16` exit status (`|| true`). The whole `--selftest` still passes, because every
   fault that trips `max_codes` (swap, transpose, interp, ffmpeg interp) also trips the floor, and the
   case only greps the compare tool's `reason=max_codes` text. Paired with a real fault that only this
   check reaches (the example's `apply_u16` output 2 codes high, row 1): the real driver exits 1
   `reason=max_codes`, the mutated driver exits 0 with `pass=12`. `per_image.sh` has the precedent
   (`codes_up`, `codes_up:0`, `codes_up:1`). Add a `hald-codes-up=<n>` fault and a case with its
   control.

### Acceptance lines, from the tree and my own runs

- **Pixels become entries (T1, T1b):** pass; mutants below.
- **Level errors first (T2), count before non-finite (T3), first non-finite (T4), messages:** pass; the
  three `Display` strings match the spec and `docs/api-contract.md` byte for byte.
- **Round trip (T5):** pass.
- **Cross-platform (T6):** `HALD_DIGEST = 0x5E3F_0834_D926_2A45` passes on this host (aarch64 macOS),
  in CI `test` on x86_64 (all three feature sets, job 159207741783) and aarch64 (159207741931), and in
  `wasm-test` in debug and release (159207742200, `--test hald` on the release line). The digest uses
  only `>>`, an exact `u64 -> f32` of 24 bits, a division by 2^24, `* 1.5 - 0.25` (Rust never fuses) and
  a copy, so it is platform-independent by construction.
- **ffmpeg agreement:** fails on x86_64 (item 1). Natively here: `./oracle/hald.sh` exit 0 in 1 min 32 s,
  `HALD looks=11 levels=6 comparisons=132 pass=132 identity=6 identity_worst=1.0000 worst_low=-0.015084
  worst_high=1.020335 worst_look=tier1/out_of_range.cube worst_level=16 worst_interp=tetrahedral`, every
  comparison `max=1`; `--selftest` 19 of 19 in 2 min 45 s. Native CI: arm and macOS green with the same
  line; x86 red.
- **Fuzz:** `FUZZ_TARGETS=lut_from_hald FUZZ_SECONDS=60 sh ci/gates.sh fuzz`: `Done 274384 runs in 61
  second(s)`, memory bound and lock check clean, rc 0. CI `fuzz-derived` (159207861242): `lut_from_hald`
  `Done 564159 runs in 601 second(s)`, job 31.3 of 60 minutes. `fuzz-long.yml`: all five matrices and the
  summary list it.
- **Docs and DEC:** written; `just decisions-index --check` passes (15 decisions).
- **Safety:** no `unsafe`, no panic path (clippy deny lints pass), `[dependencies]` empty.
- **Regressions:** `just gates` 12 of 12 (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny,
  zero-deps, package, docs, agents); `REQUIRE_ALL=1 just gates-selftest` once, 86 passed, 0 failed, 0
  skipped (46 min, no tree edits meanwhile); `just validate` (35 artifacts) passes; `actionlint` on
  `ci.yml`, `oracle.yml`, `fuzz-long.yml` clean.

### Rule and numerics (item 3)

`src/hald.rs` checks the level (2 to 16, `contains`), then `rgb.len()` against
`usize::from(level).saturating_pow(6)` (computed only after the level check, so never past 2^24, and on
wasm32 too), then scans pixel then channel; the only allocation is `rgb.into()` after all three. Size is
`level^2` as `u16`, `Domain::UNIT`, and the slice is copied unchanged, so the table order is the pixel
order (red fastest). I checked the 2D formula by hand: `(g/L + L*b) * L^3 + r + L^2 (g%L)` equals
`r + L^2 g + L^4 b`. The `from_table` error mapping is unreachable after the checks; its `_ => Level` arm
would report a `Size` error as a `Level` one, which is harmless only because it cannot happen.

### Adversarial (scratch copy of `6b3e752`, every file restored, `git status` clean)

Library (`cargo test --release --test hald`):

| Mutant | Caught by |
|---|---|
| count checked before the level | T2 |
| `MAX_LEVEL = 15` | T1b, T2, T3 |
| level 1 accepted (its `from_table` `Size` error is mapped to `Level`, so only `(1, 0)` shows it) | T2 |
| `expected = L^5` | T1, T1b, T3, T4, T5, T6 |
| channel order reversed in the scan | T4 |
| `-0.0` normalised (`v + 0.0`) | T1, T5 |
| `abs` of every value | T1, T5, T6 |
| green and blue axes swapped | T1, T1b, T5, T6 |
| red and blue axes and red and blue channels swapped (maps the identity to itself) | T1, T1b, T5, T6 |
| Hald's own scan skips the last pixel, or is deleted | **survives, equivalent**: `from_table` rescans in the same order and its error maps to the same `NonFinite`. Paired with a second fault (scan deleted and the mapped `index` in floats): T4 catches it. Residue: the Hald scan only moves the check before the allocation, which the spec does not require. |

Fuzz target (`sh ci/gates.sh fuzz`, 60 s each, pairs):

| Change | Result |
|---|---|
| library allocates `level^6` pixels before the count check | crash, `out-of-memory (malloc(57921708))` |
| library clamps to [0, 1] | crash, `entry 0` bit assertion |
| same clamp, target's bit check removed | clean, 306,650 runs |
| library reports `index` in floats | crash, `NonFinite` assertion |
| same, target accepts any error on the non-finite branch | clean, 204,950 runs |

So the target's bit-for-bit and exact-error assertions are each what catches its fault.

Oracle (`--selftest` unless noted):

| Mutant | Caught by |
|---|---|
| driver ignores the floor result | `FAIL hald_scale` |
| driver ignores the code result | **survives** (punch item 3); paired with a 2-code `apply_u16` fault: real driver exit 1, mutant exit 0 |
| look repeat check removed | `FAIL hald_look_repeat` |
| `FLOOR_HIGH=1.10` | `FAIL hald_bump_over` |
| distinct-level check removed | `FAIL hald_level_repeat` |
| identity failures not counted | `FAIL hald_identity_swap` |
| `hald-make` without `format=rgb48le` after `haldclutsrc` (driver run) | `reason=identity` at all six levels (289 to 548 codes), while the 12 look comparisons still pass |
| one level's trilinear comparison skipped (driver run) | `reason=comparison_count got 11 wanted 12` |
| last look dropped after the look-count check (driver run) | **survives**: `looks=10 comparisons=120 pass=120`, exit 0 (follow-up) |

### Oracle design (item 4)

The 16-bit identity image is needed: without `format=rgb48le` inside the graph the identity is 289 to 548
codes off (measured here at all six levels: 289, 291.4, 290, 482.3, 548, 294) and every look comparison
still passes, because both sides read the same wrong image; only the identity check sees it. The 1-code
check and the floor are both needed: `hald_scale` fails only the floor, and the code check is the only one
that reads `apply_u16` (item 3 shows it). The bound [-0.05, 1.05] is per_image.sh's and holds on aarch64
with room (worst -0.015, 1.020); it does not hold on x86_64 for one look (item 1). The counts are pinned in
the script (11 looks, 6 distinct levels, looks x 6 x 2 comparisons, 6 identity checks), against the spec
and FINDINGS; the comparison count uses the rows the loop read, not the rows selected (follow-up). The
[0, 1] limit of a 16-bit Hald image is stated in the look list's header, the api-contract section, FINDINGS
and CHANGELOG.

### Text against code (item 7)

DEC-006's bullet is the spec's wording verbatim. api-contract, rustdoc, `HaldError` docs, CHANGELOG,
fuzzing.md (eight targets, eight rows, the derived list) and the brief line (`HaldError`, SPEC-033) match
the code. Grepped figures: 2 and 16, 132, 11, -0.015084 and 1.020335 (FINDINGS, matched by my run), 548
(reproduced), 65535, 1.0085 (gamma2_17 worst `max_d` 1.008462 here), the three messages. FINDINGS quotes
aarch64 only and says CI maxima are to follow; after item 1 they must. Small text drift: the spec writes
`hald-apply ... --input X`, the code and the driver use `--in` (follow-up).

### Build deviations, judged

- Fuzz count mode falling through to a zero count for levels outside 2 to 7, and the flag as its own
  byte: acceptable; levels 8 to 16 still get random wrong counts (mode 4), and the allocate-first fault
  crashes within the minute.
- `oracle_hald identity` allows 1e-9 above one code: harmless; at level 8 the worst is exactly 1.0
  (k = 21, 42, 63 give integer targets), and a layout fault is hundreds of codes.
- `hald.sh` does not assert the interpolation in the printed graph: acceptable, the argument is required
  and validated; but see item 2 for where the ffmpeg-side fault is read.
- `docs/fuzzing.md` "eight": correct (eight files under `fuzz/fuzz_targets/`).
- FINDINGS aarch64 only: now a punch item (1), because CI disagrees.

### Cold read (item 8)

I read `guidance/cycles/verify.md`, the AGENTS.md sections it names, the toolchain brief, the constraints,
the spec whole, HANDOFF-096's handback, the whole diff `f8893be..b09faf1` (code, tests, fuzz target,
oracle script, example, `oracle.py`, workflows, gates, docs), `from_table` and `first_non_finite`, and
`per_image.sh` and `compose.sh` for precedent. It was enough to judge the code; item 1 was found only by
reading the CI job logs, which the handoff did not ask for and the build could not yet have.

### Cost self-report

- **Tokens (total):** 22,338,439 (basis `transcript`, re-summed by the orchestrator), about $6.91, 75 minutes.
- **Estimated USD:** 6.91
- **Duration (minutes):** about 75 (46 of them the gates self-test)
- **Source of the number:** none inside the session; the transcript, re-summed by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by the verifier. The build's `--in` for the spec's `--input` (text
  only).
- **Follow-up work identified:**
  - `hald.sh` (and `compose.sh`, the same pattern) should compare the rows read against the rows selected,
    and CI could assert the summary's `looks=11 comparisons=132` rather than only the exit code: a row lost
    after the count check passes today.
  - The levels are pinned by count, not by value: `LEVELS="2 3 4 5 6 7"` would pass. Pin the list.
  - `src/hald.rs`: the unreachable `_ => HaldError::Level` arm of the `from_table` mapping would mislabel
    a `Size` error; a comment or a closer variant would be clearer.
  - Spec text `--input` against code `--in` for `hald-apply`.
  - The `fuzz-derived` name is to be added to the `main` ruleset (already noted in `docs/fuzzing.md`).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing was unclear. The figures it fixed were true on one host only: the probes ran on aarch64, and
   the x86_64 ffmpeg makes different Hald images.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-013 (native oracle mode, container option): it governs how a test-only hook reaches ffmpeg in
   container mode, which is item 2.

3. **If you did this task again, what would you do differently?**
   — Read the PR's CI job logs first: the two oracle failures were there before any local run finished.

4. **Which kind of context problem was the worst one above?**
   — fidelity
