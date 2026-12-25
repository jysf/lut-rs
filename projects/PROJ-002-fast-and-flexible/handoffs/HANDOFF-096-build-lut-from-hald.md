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
  id: HANDOFF-096
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 17604367            # REAL combined count — what cost-audit reads
  estimated_usd: 3.14              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 67
  branch: feat/spec-033-lut-from-hald
  pr: null
  completed_at: 2026-12-23         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the builder transcript (claude-sonnet-5-5, 89 messages: 178 input, 255,512 cache-write, 17,271,014 cache-read, 77,663 output); 67 min from the harness. Every stated figure held on this host; no STOP. Gates 12 of 12, gates-selftest 86 passed (0 failed, 0 skipped), oracle 132 of 132."
  synced_at: 2026-12-23
---

# HANDOFF-096: `lut_from_hald` (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-033` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `lut_from_hald` in a new `src/hald.rs` (a few checks on `Lut3d::from_table`), `HaldError` in
  `src/error.rs`, and `tests/hald.rs` (T1 to T6, T1b native only), tests first;
- the `lut_from_hald` fuzz target, added to the `fuzz-derived` job and `fuzz-long.yml`;
- `oracle/hald.sh` with its self-test, `oracle/hald_looks.tsv`, `examples/oracle_hald.rs` and the
  `hald-make` and `hald-apply` subcommands of `oracle/oracle.py`;
- the DEC-006 bullet, api-contract, FINDINGS, fuzzing.md, CHANGELOG and the technical brief line.

Branch: `feat/spec-033-lut-from-hald`, cut from `origin/main` and already checked out.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald.md`. Read "What the
  design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer" twice. The rule,
  the error messages, the DEC-006 wording, the 11 looks, the six levels, the counts (132
  comparisons, 6 identity checks) and the self-test reasons are fixed there; do not change them
  without stopping.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-006-derived-tables.md`.
- **The previous spec, to copy the shape of:** `projects/PROJ-002-fast-and-flexible/specs/done/SPEC-032-compose.md`
  and its code: `src/compose.rs`, `tests/compose.rs`, `fuzz/fuzz_targets/compose.rs`,
  `oracle/compose.sh`, `examples/oracle_compose.rs`, the `fuzz-derived` job in
  `.github/workflows/ci.yml`, the compose steps in `oracle.yml`.
- **The ffmpeg image check, to copy the comparisons from:** `oracle/per_image.sh`,
  `examples/oracle_image.rs`, and `oracle/oracle.py` (`gen-image`, `ffmpeg-apply`, `compare`,
  `compare-floor`).
- **Code the rule uses:** `src/model/lut3d.rs` (`from_table`, table order), `src/error.rs`
  (`TableError`, `SizeError`), `src/lib.rs` (re-exports).

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. Homebrew rustc otherwise comes first and gives false
failures (`guidance/toolchain-brief.md`, last section). The oracle runs natively by default
(`oracle/run.sh`); ffmpeg comes from its cache (`oracle/native.sh paths`). The shell is zsh: run
word-list loops under `sh`. Write long output to a file and read it with the file tool. Pass `-y`
to every ffmpeg command that writes a file, or it waits on an overwrite prompt.

### Decisions and constraints

- `DEC-006` (gains the Hald bullet), `DEC-009` (the ffmpeg row's bounds, oracles shown red),
  `DEC-010` (fuzz targets ship with their code; 10 minutes in CI), `DEC-014` (fuzz crate, the
  2 MB malloc limit).
- `test-before-implementation`, `numeric-contract-operations`, `oracles-shown-red`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables

- **Tests first:** `tests/hald.rs` with T1 to T6 and T1b, failing to compile before
  `lut_from_hald` exists; record that in the first commit's message. The oracle self-test cases
  are written before the script's checks they exercise, and shown red against the unfinished
  script.
- **The function and error:** `lut_from_hald` and `HaldError`, re-exported at the crate root,
  rustdoc with the rule, the layout (both index forms), what the caller decodes, and one example.
- **T6's digest** computed once and pinned.
- **Nearest wrong behaviours:** build each one T1 to T4 name in a scratch edit, show the test that
  catches it, restore. Record each in the handback.
- **Fuzz:** `fuzz/fuzz_targets/lut_from_hald.rs`, its `[[bin]]`, `FUZZ_TARGETS: resample compose
  lut_from_hald` in `fuzz-derived`, the five `fuzz-long.yml` matrices and its summary step, the
  target-list comments; a local run of 60 seconds (`FUZZ_TARGETS=lut_from_hald FUZZ_SECONDS=60 sh
  ci/gates.sh fuzz`) clean. Also show the allocate-first fault crashes it (probe 6), then restore.
- **Oracle:** `oracle/hald.sh`, `oracle/hald_looks.tsv`, `examples/oracle_hald.rs`, the two
  `oracle.py` subcommands, the steps in both `oracle.yml` jobs and its `paths`;
  `./oracle/hald.sh` (last line) and `--selftest` (every case) run natively.
- **Docs:** as the spec's Outputs list; `just decisions-index --check`.
- **Checks:** `just gates`; `just validate`; `REQUIRE_ALL=1 just gates-selftest` once at the end,
  logged to a file.

## Out of Scope

- Any change to `Lut3d`, `eval`, `apply`, existing DEC-006 rules, or the existing fuzz targets.
- Image decoding or encoding in the crate, a public Hald writer, levels above 16, a domain argument.
- A float-image ffmpeg check (probe 4).
- Renaming the `fuzz-derived` job.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback

### Execution notes

- **Branch / PR:** `feat/spec-033-lut-from-hald`, pushed; no PR opened (as asked).
- **Completed at:** 2026-12-23
- **All acceptance criteria met?** yes, except the two that only CI can show: the 10-minute `fuzz-derived` run and the oracle on `ubuntu`, `macos-15` and the container (the figures here are this host's: aarch64 macOS, ffmpeg 9.0.2 native).
- **Commits** (oldest first, over `6aca51f`):
  - `6417d51` test: `tests/hald.rs`, T1 to T6 and T1b, before the function.
  - `9dbb328` feat: `lut_from_hald`, `HaldError`; T6 digest pinned.
  - `53e5c79` feat: fuzz target, `[[bin]]`, CI lists, `gate_wasm_test --test hald`, `ci/package-files.txt`.
  - `c68771c` test: `oracle/hald.sh` self-test cases (stub driver), look list, the two `oracle.py` subcommands, `examples/oracle_hald.rs`.
  - `ae8e6bf` feat: `oracle/hald.sh` driver and the `oracle.yml` steps and paths.
  - `b09faf1` docs: DEC-006 bullet, api-contract, FINDINGS, fuzzing.md, CHANGELOG, brief line.
  - the handback commit after these.

### Red evidence

- **Tests before the function:** `cargo test --test hald` at `6417d51` fails to compile, `E0432: no lut_from_hald in the root` and `no HaldError in the root` (recorded in that commit's message).
- **Oracle cases before the script:** `c68771c` holds the 19 self-test cases and a stub driver that prints `HALD stub` and exits 0. `sh oracle/hald.sh --selftest` stops at the first case: `FAIL hald_control: no reason=ok: HALD stub`, rc=1. With a scratch copy in which a failed case printed and went on, all 19 cases failed (exit code 0 where 1 or 2 was wanted, no `reason=`, no `HALD` summary, no counts in the message). The copy was deleted.

### Nearest wrong behaviours (scratch edits of `src/hald.rs`, each restored; every one caught, none a compile error)

| Edit | Failing tests |
|---|---|
| blue fastest | T1, T1b, T5, T6 |
| image read transposed (`x*W + y`) | T1, T1b, T5, T6 |
| clamp to [0, 1] | T1, T5, T6 |
| scale by 0.5, and by 65535/65536 | T1, T1b, T5, T6 |
| `-0.0` written as `0.0` | T1, T5 |
| domain `[0, 2]` | T1, T1b, T5 |
| size `W`, size `L` | T1, T1b, T5, T6 |
| count checked before the level | T2 |
| non-finite scan before the level | T2, T3 |
| limits 1 to 16, limits 2 to 17 | T2 |
| non-finite scan before the count | T3 |
| `expected` as floats (`3 * L^6`) | T3 |
| `expected` as `L^3`, as `L^4` | T1, T1b, T3, T4, T5, T6 |
| channels scanned before pixels | T4 |
| the last non-finite instead of the first | T4 |
| `index` in floats | T4 |

(The script is `scratchpad/mut.py`; it is not in the repository.)

### Pinned digest and the allocate-first fault

- **T6 digest:** `0x5E3F_0834_D926_2A45` (`HALD_DIGEST`), computed once on aarch64 macOS; CI on x86_64 and wasm32 is still to confirm it. The wasm32 run of `tests/hald.rs` (6 tests, T1b excluded) passes locally in debug and release under `wasmtime`; the digest holds there.
- **Allocate-first fault (probe 6):** with `vec![[0.0; 3]; level^6]` placed before the count check, `FUZZ_TARGETS=lut_from_hald FUZZ_SECONDS=60 sh ci/gates.sh fuzz` crashes within the minute: `ERROR: libFuzzer: out-of-memory (malloc(35831808))` (level 12, a 1-byte input), rc=1. Restored; the crash artifact was deleted.
- **60-second fuzz run:** `FUZZ_TARGETS=lut_from_hald FUZZ_SECONDS=60 sh ci/gates.sh fuzz`: `Done 198684 runs in 61 second(s)`, 3,257 exec/s, peak RSS 385 MB, 335 units added to the corpus, no crash, memory bound and lock check clean, rc=0.

### Oracle (native, macOS arm64, ffmpeg 9.0.2)

- **`./oracle/hald.sh`, last line (rc=0, 1 minute 26 seconds):**
  `HALD looks=11 levels=6 comparisons=132 pass=132 identity=6 identity_worst=1.0000 worst_low=-0.015084 worst_high=1.020335 worst_look=tier1/out_of_range.cube worst_level=16 worst_interp=tetrahedral`
  Every comparison has max 1 code; worst low is `out_of_range` at level 2 and worst high `out_of_range` at level 16, both tetrahedral: the probe's figures to the digit. Identity worst per level: 0, 0.875, 0, 0.857, 1.0, 0 at levels 2, 3, 4, 6, 8, 16.
- **`--selftest`, all 19 cases pass, 18 seconds:**
  - `hald_control` (rows 1 and 8): exit 0, `reason=ok`, `looks=2 levels=6 comparisons=24 pass=24 identity=6`, the summary's worst low and high equal the floor lines' text.
  - `hald_swap`, `hald_transpose`, `hald_interp` (row 8): each exit 1, `reason=max_codes`; control `hald_swap_control` exit 0.
  - `hald_scale`: exit 1, `reason=floor_low`, the u16 line still `reason=ok`, no `max_codes`.
  - `hald_ffmpeg_interp`: exit 1, `reason=max_codes`.
  - `hald_bump_over` (0.06): exit 1, `reason=floor_high`; `hald_bump_under` (0.03): exit 0.
  - `hald_identity_swap`: exit 1, `reason=identity`; control exit 0.
  - `hald_look_count`: exit 1, `reason=look_count`, `got 10 wanted 11`; `hald_look_repeat`: exit 1, `reason=look_repeat`, names `tier1/gamma2_17.cube`; control exit 0.
  - `hald_level_count`: exit 1, `reason=comparison_count`, `got 10 wanted 12`; `hald_level_repeat`: exit 1, `reason=level_count`, `got 5 wanted 6`; control exit 0.
  - `hald_unknown_fault`: exit 2, `reason=harness`; control exit 0.

### Checks

- `just gates`: all 12 gates pass (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs, agents). `tests/hald.rs`: 7 tests native, 6 on wasm32 (debug and release); the rustdoc example passes.
- `just validate` (35 artifacts valid) and `just decisions-index --check` (15 decisions) pass.
- `REQUIRE_ALL=1 just gates-selftest`, once at the end, logged: `gates-selftest: 86 passed, 0 failed, 0 skipped` (about 1 hour 5 minutes).

### Cost self-report

- **Tokens (total):** 17,604,367 (basis `transcript`, re-summed by the orchestrator), about $3.14, 67 minutes.
- **Estimated USD:** null
- **Duration (minutes):** about 150, mostly the 65-minute gates self-test and the full gates run.
- **Source of the number:** none available inside the session.

### Drift and new artifacts

- **New decisions emitted:** none (the DEC-006 Hald bullet is the one the spec names).
- **Deviations from spec:**
  - The fuzz target's count mode for an exact or off-by-one count at a level outside 2 to 7 falls to the next mode repeatedly (so to a zero count), and the flag is its own byte after the count bytes. The spec says "the next mode" and "one flag bit" without fixing these.
  - `oracle_hald identity` allows 1e-9 above one code (the target `k * 65535 / (N - 1)` is an `f64`; level 8's worst is exactly 1.0).
  - `hald-apply` prints the graph it ran but `hald.sh` does not assert the interpolation in it (the `HALD_FFMPEG_FAULT` fault changes it on purpose); the interpolation is a required, validated argument of `hald-apply` instead.
  - `docs/fuzzing.md` said "six targets" above a seven-row table; it now says eight, with the new row.
  - FINDINGS quotes this host's figures; the CI platform maxima are to be added when the oracle jobs have run.
- **Follow-up work identified:** add the `gate fuzz (derived tables ...)` ruleset note already in `docs/fuzzing.md`; fill the CI per-platform Hald worst and the T6 cross-platform confirmation after the first CI run.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The fuzz target's "next mode" and "one flag bit" (which byte), and what `reason` the hald-apply graph check should carry given `HALD_FFMPEG_FAULT`. Nothing blocked.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The shell-sandbox note about `eval` (toolchain brief) did not come up; the self-test log is the only large artifact of the cycle.

3. **If you did this task again, what would you do differently?**
   — Start the 65-minute self-test earlier, in a separate worktree, so docs and the handback could be written while it runs.

4. **Which kind of context problem was the worst one above?**
   — none
