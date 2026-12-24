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
  id: HANDOFF-099
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-24
  status: completed                  # pending | accepted | completed | rejected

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
  status: completed                     # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 10333186              # REAL combined count — what cost-audit reads
  estimated_usd: 3.77              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 22
  branch: feat/spec-033-lut-from-hald
  pr: 165
  completed_at: 2026-12-24               # YYYY-MM-DD
  notes: "Cost re-summed by the orchestrator from the verifier transcript (claude-opus-5-5, 69 messages: 138 input, 196,192 cache-write, 10,098,263 cache-read, 38,593 output); 22 min from the harness. Verify round 2 at 6869e1a: PUNCH LIST of 1 (FINDINGS text on platform variation). All three round-1 items closed; oracle native 120 of 120, self-test 21 of 21, gates 12 of 12. Tokens measured mid-session from the verifier transcript (61 messages: 122 input, 184,670 cache-write, 8,588,437 cache-read, 27,364 output), before the final handback edits; the orchestrator may re-sum. USD at the component rates implied by HANDOFF-097's figures."
  synced_at: 2026-12-24
---

# HANDOFF-099: `lut_from_hald` (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-033` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-097) returned a three-item punch list, all in
the oracle. The user chose to drop `number_1e37` from the Hald look list rather than widen the
floor. The round-2 build (HANDOFF-098, Sonnet 5.5) made the fixes. The orchestrator then fixed a
runner rustup conflict in `oracle.yml`. You did none of the design, the builds or round 1. Review
cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald.md`. Read the
  "Round 2" note under probe 2 first, then the look list, AC and oracle self-test cases as the
  contract.
- **Round 1 verdict and its inputs:** HANDOFF-097's `## Handback`.
- **Round 2 build:** HANDOFF-098 and its handback. Its claims are claims, not evidence. It
  handed back blocked: the `ubuntu-24.04-arm` oracle job failed in `Install Rust`, before any
  Hald step.
- **The change since round 1:** `git diff 6be7f9f..HEAD -- . ':!projects'`. The pieces:
  - `9ce2703`: self-test cases, red first.
  - `e812e87`: the fixes.
  - `0e617dd`: the orchestrator's `oracle.yml` change, `rustup toolchain uninstall stable ||
    true` before the install.
  - The FINDINGS per-platform sentence, from the orchestrator.

  The PR is #165.
- **CI evidence:** oracle run 51674815517 at 0e617dd. All four oracle jobs (ubuntu-24.04,
  ubuntu-24.04-arm, macos-15, container) print the same line:
  `HALD looks=10 levels=6 comparisons=120 pass=120 identity=6 ... worst_low=-0.015084
  worst_high=1.020335`. Read it yourself with `gh`.

### Toolchain

Run **every** cargo, `just`, `sh ci/...` and `oracle/...` command with
`export PATH=$HOME/.cargo/bin:$PATH`. The oracle runs natively:
- `sh oracle/native.sh` (the script is not executable).
- `eval "$(sh oracle/native.sh paths)"` gives `FFMPEG` (9.0.2) and `ORACLE_PYTHON` (no numpy).

Always pass `-y` to a hand-run ffmpeg. The shell is zsh: run word-list loops under `sh`. A pipe
into `tail` hides the exit code. Write long output to your scratch directory.

### Decisions and constraints

- Decisions: `DEC-006`, `DEC-009` (oracles shown red).
- Constraints: `oracles-shown-red`, `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Each round-1 item closed,** shown from the tree and your own runs:
   - **Item 1.** The look list has 10 rows and no `number_1e37`. Every count and row number
     follows the change: `EXPECTED_LOOKS=10`, `HALD_ONLY=1,7` with row 7 the ACEScg look, `got 9
     wanted 10`, the repeat case's row, and 120 comparisons. FINDINGS gives the reason and the
     per-platform result.
   - **Item 2.** `hald_ffmpeg_interp` is driven from `hald.sh` (`--interp trilinear`), so it goes
     red in container mode too. Check this from the code and from the CI container job's
     self-test log.
   - **Item 3.** `hald_codes_up` reaches only the code check. Rebuild the driver mutant that
     ignores the `compare --kind u16` exit status, and show the self-test fail on it.
2. **Adversarial, round 2 only.** In a scratch copy, rebuild at least three wrong versions of
   the round-2 changes and say what catches each:
   - a look list with `number_1e37` put back, or with a different row 7;
   - a `HALD_FFMPEG_FAULT` read in `oracle.py` again;
   - a `hald-codes-up` that also moves the floor.

   Say plainly if nothing catches one.
3. **The `oracle.yml` change.** Is uninstalling stable first safe? Look at what the later steps
   need (rustfmt, clippy, wasm32), and at whether `rust-toolchain.toml` still pins the same
   toolchain. Is the comment accurate? Run `actionlint` if it is installed. Should ci.yml get the
   same change, or is that a follow-up?
4. **No regressions.**
   - Run `./oracle/hald.sh` and `./oracle/hald.sh --selftest` natively (21 lines: 15 cases, 6
     controls).
   - Run `just gates`, `just validate` and `just decisions-index --check`.
   - Round 2 changed nothing under `ci/`, `src/`, `tests/` or `fuzz/`, so the gate self-test is
     not required. Say whether you agree.
5. **Text against code.** Grep the round-2 figures (`10`, `120`, `21`, `15`, `-0.015084`,
   `1.020335`, `row 7`, `number_1e37`). Check each statement in the spec, FINDINGS,
   `docs/api-contract.md`, the CHANGELOG and the `oracle.yml` comments.
6. **CI on #165:** read the latest runs with `gh`, and name any failing or pending job.
7. **Your own cold read:** what you read, and whether it was enough.
8. **Verdict:** exactly one of these:
   - ✅ APPROVED, at a commit SHA.
   - ⚠ PUNCH LIST, numbered, each item with its input and where it is.
   - ❌ REJECTED.

   Weaknesses that need no change before ship go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- Re-opening round 1's approved areas (library, tests, fuzz target, CI fuzz lists), unless round
  2 changed them.
- Round 1's follow-ups, which are already recorded for ship:
  - look rows checked against the rows read, not by content;
  - levels pinned by count;
  - the unreachable `_ =>` arm;
  - `--input` against `--in`;
  - the fuzz-derived required check;
  - a look dropped after the count check.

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

- **Branch / PR:** `feat/spec-033-lut-from-hald` at `6869e1a`, PR #165 (not changed).
- **Completed at:** 2026-12-24
- **All acceptance criteria met?** yes, by code and runs. One statement in `oracle/FINDINGS.md` is
  wrong (punch item 1); the measurements under it hold.
- **For `verify`:** ⚠ PUNCH LIST (1 item).

### Verdict: ⚠ PUNCH LIST

1. **FINDINGS says the Hald comparison does not vary by platform. It does (oracle/FINDINGS.md,
   Hald section, two sentences).** Input: the per-comparison lines of the Hald check step in
   run 51674815517 (at 0e617dd), jobs 159735682814 (ubuntu-24.04), 159735682886
   (ubuntu-24.04-arm), 159735682502 (container) and 159735683091 (macos-15), and my native run
   here (macOS arm64). With `ffmpeg-graph=` and `exact=` removed:
   - The three Linux jobs (x86_64, aarch64 and the container) print the same 126 lines (120
     comparisons and 6 IDENTITY lines).
   - macOS differs from them on 74 of the 126 lines, in `min_d`/`max_d`. Example:
     `gamma2_17` level 2 tetrahedral is `min_d=-0.002797 max_d=1.004558` on Linux and
     `-0.005750 1.004611` on macOS.
   - My native run matches macos-15 line for line.
   - All four print the same `HALD` summary line, because the worst row (`out_of_range`, clipped)
     is the same everywhere.

   Two sentences need fixing:
   - "Without `number_1e37` the comparison does not vary by platform" is false. True version:
     the summary maxima do not vary; the per-comparison figures differ between macOS and Linux,
     all within the bound.
   - "(125 of the 132 comparison lines differed)" sits in a sentence about x86_64 against aarch64.
     In round-1 run 51515811635, x86_64 Linux (159207742050) and aarch64 Linux (159207741585)
     differ on 12 of 138 lines, the 12 `number_1e37` lines. The 125 is x86_64 Linux against
     **macOS** (159207742536); aarch64 Linux against macOS is 124. So the `number_1e37` effect is
     x86_64 against aarch64. The broad difference is macOS against Linux, and it is a separate
     effect.

   The same short phrase in the spec's probe-2 round-2 note ("ffmpeg makes different Hald images"
   on x86_64) could also say this effect is `number_1e37` only. The `hald_looks.tsv` header is
   accurate. This is text only: no figure, bound or count changes.

### Round-1 items, closed (from the tree and my runs)

- **Item 1 (look list).** `oracle/hald_looks.tsv` has 10 rows and no `number_1e37`; row 7 is
  `tier2/iridas_acescg_to_srgb_17.cube`. `EXPECTED_LOOKS=10`, `ROW_ACESCG=7`,
  `HALD_ONLY=1,7`, `got 9 wanted 10`. The repeat case replaces the last row (row 10) by row 1.
  Native run (75 s): `HALD looks=10 levels=6 comparisons=120 pass=120 identity=6
  identity_worst=1.0000 worst_low=-0.015084 worst_high=1.020335 worst_look=tier1/out_of_range.cube
  worst_level=16 worst_interp=tetrahedral`, exit 0, every comparison `max=1`. FINDINGS gives the
  reason and the per-platform line (with the wording fault in punch item 1).
- **Item 2 (`hald_ffmpeg_interp` in container mode).** `oracle.py` no longer reads
  `HALD_FFMPEG_FAULT`, and `hald.sh` passes `--interp "$ff_interp"`. The CI container job's
  self-test at 0e617dd prints `ok   hald_ffmpeg_interp` and all 21 lines. In round 1's container
  job (159207741935) the same case printed `FAIL hald_ffmpeg_interp: exit 0, wanted 1`.
- **Item 3 (`hald_codes_up`).** Mutant: `|| rc_codes=$?` changed to `|| rc_codes=0`. Result:
  `FAIL hald_codes_up: exit 0, wanted 1`. The ORACLE line shows `max=3 ... reason=max_codes` with
  the floor passing and the summary `pass=12`. Every case before it passed, so this case is the
  only thing that catches the mutant.

### Adversarial, round 2 (scratch copy, separate target dir; the worktree was never edited)

| Mutant | Caught by |
|---|---|
| `number_1e37` put back as row 7 (11 rows) | `FAIL hald_control: reason=look_count got 11 wanted 10` |
| the same, with `EXPECTED_LOOKS=11` | `FAIL hald_look_count: ... got 10 wanted 11`. Only the message grep catches it: the layout cases still pass with `number_1e37` as row 7. If that string is also updated, nothing on aarch64 catches it; x86_64 CI fails it (round 1). |
| `number_1e37` in place of row 10 (still 10 rows), driver run | **nothing locally**: exit 0, `pass=120`. x86_64 CI would fail it at level 8. This is round 1's recorded follow-up (rows are not pinned by content). |
| a different row 7 (rows 7 and 8 swapped, `iridas_srgb_to_g22_17` at row 7) | `FAIL hald_interp: no reason=max_codes` (it fails the floor instead) |
| `HALD_FFMPEG_FAULT` read in `oracle.py` again, not in the driver | **nothing natively**: 21 of 21 pass, because native `oracle.py` inherits the environment. The CI container job catches it, as round 1's container log shows. |
| driver computes `ff_interp` but passes `$interp` | `FAIL hald_ffmpeg_interp: exit 0, wanted 1` |
| `hald-codes-up` also adds 2 codes to `apply_f32` | `FAIL hald_codes_up: a floor line is not ok` |
| `hald-codes-up` also adds 0.02 code to `apply_f32` (inside the bound) | survives. This is residue: the floor result is unchanged, so the case still isolates the code check. |

### The `oracle.yml` change

Uninstalling first is safe:
- The install line that follows is unchanged (`--profile minimal -c rustfmt -c clippy -t
  wasm32-unknown-unknown`).
- `rust-toolchain.toml` still pins `stable` with `rustfmt`, `clippy` and `wasm32-unknown-unknown`.
- Later steps reach cargo through the `rust-toolchain.toml` override in the repository root.

The logs at 0e617dd show what it does on all four jobs. rustup warns "removing the default
toolchain", uninstalls, then installs 1.101.0. The round-2 failing log (159646844741) shows the
conflict this avoids: "recovering from a partially installed toolchain", "detected conflict:
'bin/cargo-clippy'", and the same error on every later cargo step. So the comment is accurate.

The `|| true` means a failed uninstall falls through to the install, which then fails visibly.
`actionlint` on `oracle.yml`, `ci.yml` and `fuzz-long.yml` is clean.

`ci.yml`'s 20 install lines do not have the change. Its arm jobs passed at 7ba1d83 and at 6869e1a,
so adding it there is a follow-up, not part of this PR (one-spec-per-PR).

### No regressions

- `./oracle/hald.sh`: exit 0, as above.
- `./oracle/hald.sh --selftest`: 21 `ok` lines (15 cases and 6 controls, counted against the
  spec's case list), then `all cases passed`, in 2 min 44 s.
- `just gates`: 12 of 12, exit 0.
- `just validate`: 35 artifacts.
- `just decisions-index --check`: 15 decisions.
- `just decisions-audit --changed main` flags DEC-013 for `oracle.yml`. The change is consistent
  with it: the tools still run natively or in the container, and the self-test hook is now read
  on the host, which is DEC-013's intent.
- I agree the gate self-test is not needed. Round 2 touches nothing under `ci/`, `src/`, `tests/`
  or `fuzz/`; no gate reads `oracle/`, `examples/oracle_hald.rs` or `oracle.yml`; and
  `docs`/`package` passed in `just gates`.

### Text against code

Correct: `10`, `120`, `21`, `15`, `-0.015084`, `1.020335`, `row 7` and `number_1e37`, in the spec,
FINDINGS, `docs/api-contract.md`, the CHANGELOG, the `oracle.yml` comments, the `hald.sh` header
and `hald_looks.tsv`. The header's -0.1738 and -0.1607 are round 1's -0.173768 and -0.160677,
rounded. Stale on purpose: round-1 history (the spec's probe-2 "132 of 132", the timeline's design
and build lines, the earlier handoffs). Wrong: the FINDINGS sentences in item 1.

### CI on #165

- Run 51674815517 (oracle, at 0e617dd): all four jobs succeed, each with the same `HALD` line and
  21 `ok   hald` lines (read with `gh api .../jobs/<id>/logs`).
- At 6869e1a (CI 51678920895, oracle 51678920911) when I read them: every `gate` job, `cost-capture
  audit`, both bench jobs and the ubuntu-24.04 and ubuntu-24.04-arm oracle jobs passed. Still
  pending: `oracle native self-test (macos-15)`, `oracle container self-test`, both `gate fuzz`
  jobs and `gates self-test`. None had failed.

### Cold read

What I read:
- `guidance/cycles/verify.md`, the AGENTS.md sections it names, the toolchain brief and the
  constraints;
- the spec whole, HANDOFF-097's handback and HANDOFF-098's handback;
- the whole non-project diff `6be7f9f..HEAD`, and `hald.sh` whole;
- the four 0e617dd oracle logs, round 1's three native logs and its container log, and the
  failing arm log.

It was enough. The platform finding came only from diffing the per-comparison lines across job
logs; the summary lines alone hide it.

### Cost self-report

- **Tokens (total):** 10,333,186 (69 messages: 138 input, 196,192 cache-write, 10,098,263 cache-read, 38,593 output), re-summed by the orchestrator from the whole transcript
- **Estimated USD:** 3.00 (at the per-component rates implied by HANDOFF-097's figures)
- **Duration (minutes):** about 55
- **Source of the number:** transcript (each message.id once, largest usage)

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none by the verifier. The timeline has no verify-round lines; I left
  it for the orchestrator.
- **Follow-up work identified:**
  - Pin the look rows by content, not only by count. Round 1's follow-up, restated: `number_1e37`
    in place of row 10 passes on aarch64.
  - The `number_1e37`-back-with-count-11 mutant is caught only by the `got 9 wanted 10` message
    grep. A content pin would also cover it.
  - The ffmpeg-side hook's container-only failure (oracle.py reading the environment) is caught
    only by the container job, not natively. That is fine while the container job runs the
    self-test.
  - `ci.yml`: the same `rustup toolchain uninstall stable || true` before each stable install, in
    case the runner's half-updated stable reaches those jobs.
  - FINDINGS could record that macOS and Linux ffmpeg 9.0.2, built from the same pinned tarball,
    give different per-comparison floor figures (about 0.003 apart), so future per-platform
    claims are checked line by line.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing was unclear. The handoff's "all four print the same line" was true of the summary,
   and FINDINGS stretched it to every comparison.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-013, for the `oracle.yml` and container-mode points; `decisions-audit` found it.

3. **If you did this task again, what would you do differently?**
   — Diff the per-comparison lines across platforms first; it took two commands and found the
   only defect.

4. **Which kind of context problem was the worst one above?**
   — fidelity
