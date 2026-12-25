---
# A PATCH is a lightweight fix to ALREADY-SHIPPED behavior (a bug or UX
# papercut) that adds NO new feature/command and doesn't warrant a full
# spec + stage. See AGENTS.md "Patch lane" and docs/decisions/DEC-003.
#
# Collapsed cycle: patch -> verify -> ship (design+build fused into one
# test-first pass; the INDEPENDENT verify is KEPT). It uses the same task.*
# schema as a spec, so `just validate`, `just cost-audit`, and `just status`
# treat a patch as first-class.

task:
  id: PATCH-004
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: ship  # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false                   # the fuzz half of item 4 dropped (user decision 2026-12-24)
  priority: medium
  verify_verdict: approved  # two text items, fixed at ship (user decision 2026-12-24), no second round
  verify_rounds: [punch-list, approved]
  complexity: M                    # S | M  (an L fix is probably a spec, not a patch)

project:
  id: PROJ-002
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: lut-rs

agents:
  implementer: claude-sonnet-5-5  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5-5        # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-24

references:
  decisions: [DEC-006, DEC-009]   # DEC-006: no evaluation change; DEC-009: the oracle. No new DEC.

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      handoff: HANDOFF-100
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 24830348
      estimated_usd: 4.13
      duration_minutes: 37
      recorded_at: 2026-12-24
      notes: "re-summed by the orchestrator from the builder transcript (113 message ids, largest output_tokens each: input 226, cache creation 289,955 (all 5m), cache read 24,444,008, output 96,159) at claude-sonnet-5-5 list rates; duration from the harness (2,228,089 ms). Handed back blocked on the fuzz half of item 4; the user dropped it 2026-12-24. Pushed at 31eccb2."
    - cycle: verify
      handoff: HANDOFF-101
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 13491466
      estimated_usd: 4.85
      duration_minutes: 30
      recorded_at: 2026-12-24
      notes: "re-summed by the orchestrator from the verifier transcript (81 message ids: input 162, cache creation 222,921 (all 5m), cache read 13,213,819, output 54,564) at claude-opus-5-5 list rates; duration from the harness (1,827,787 ms). Verdict PUNCH LIST at f68274d (code at 31eccb2), two text items; 14 mutants, none survived."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-24
      notes: "orchestrator ship session, main-loop, not separately metered. Includes the HANDOFF-101 punch-list fixes (user decision 2026-12-24, fixed at ship, no second round): FINDINGS Hald self-test split 16 cases and 7 controls; hald.sh exit-code list names list_pin and level_set; the advisory hook wording in hald.sh."
  totals:
    tokens_total: 38321814
    estimated_usd: 8.98
    session_count: 3
---

# PATCH-004: Oracle lists pinned by content, tetrahedral overflow documented, CI stable uninstall

## Problem

Gaps in shipped code and checks, carried from the STAGE-006 close (2026-12-24). The signals are `resample-oracle-size-pin`, `compose-oracle-coverage`, `hald-oracle-coverage`, `runner-stable-half-updated` and `tetra-eval-overflow-near-max`, all scheduled for this patch. AGENTS.md §15 design checklist line 5 now says *a count is not a pin*; this patch applies it to the three STAGE-006 oracles.

1. **The oracles pin their lists by count, not content.**
   - `oracle/resample.sh` checks 39 files and files × 4 comparisons, but not which sizes ran. `RESAMPLE_SIZES=2,9,33,33` passes the main run and the self-test (SPEC-031 verify round 2, mutant M7). It also does not check which 39 files ran.
   - `oracle/compose.sh` checks 11 pairs, 44 comparisons and 4 distinct sizes. `compose_pairs.tsv` with row 5 replaced by row 1 passes the full run (SPEC-032 verify, HANDOFF-095). A different fourth size (`2 9 33 64`) passes too, since only the number of distinct sizes is checked.
   - `oracle/hald.sh` checks 10 looks, no repeat, 120 comparisons and 6 distinct levels. `number_1e37` in place of row 10 of `hald_looks.tsv` passes natively on aarch64 (SPEC-033 verify, HANDOFF-097 and HANDOFF-099); only the x86_64 CI job failed it, by chance. A level list `2 3 4 6 8 15` passes.
2. **The ffmpeg-side fault hook is checked only in the container.** `HALD_FFMPEG_FAULT` is a driver hook read in `oracle/hald.sh`. If it is read in `oracle.py` instead, the container never sees it, so `hald_ffmpeg_interp` fails there, as it should. In host and native mode `run.sh` passes the whole environment through to `oracle.py`, so the misplaced hook still works and the self-test passes 21 of 21 (HANDOFF-099).
3. **An unreachable wildcard arm in `src/hald.rs`.** `lut_from_hald` maps `Lut3d::from_table`'s error with `_ => HaldError::Level { .. }`. `TableError` is `#[non_exhaustive]`, but a match inside the crate can still name every variant. With the wildcard, a new `TableError` variant would be reported as a level error without a compile error.
4. **`compose` at size 256 is never run.** No test and no fuzz input composes to size 256, the largest size accepted. A `compose` that rejects 256 passes every test and the fuzz target (HANDOFF-095).
5. **ci.yml's stable installs can fail on a half-updated runner.** After the 1.101.0 stable release, `rustup toolchain install stable` stopped on a file conflict on the ubuntu-24.04-arm and macos-15 images (oracle runs 51642972917, 51648618561, 51655454129). `oracle.yml` uninstalls stable first since 0e617dd. `ci.yml` has 16 `rustup toolchain install stable` lines and none does.
6. **Tetrahedral `Lut3d::eval` can overflow, and the eval fuzz target asserts that it cannot.** A size-2 table with every entry `f32::MAX` gives `inf` at about 10% of points under tetrahedral interpolation (SPEC-031 design probe, 2026-12-20). Trilinear gave none in that probe. `fuzz/fuzz_targets/eval.rs` asserts that a finite table always gives a finite output, and `docs/api-contract.md` does not mention the overflow. Parsed tables cannot reach it: the reader rejects magnitudes above `1e37`. Built tables (`from_table`, `bake`) can.

## Decision

**No evaluation change.** Changing the evaluation to avoid the overflow would move output bits and change a DEC-006 rule, which PROJ-002 does not do (stage-close decision, 2026-12-24). The fix documents the limit and narrows the fuzz assertion to tables that every parse can produce.

**List pins live in a new sidecar, `oracle/LIST_PINS`**, in the same `KEY=value` form as `oracle/PINS`, sourced by each driver. They do not go in `PINS`, whose header says a change means rebuilding the tool image. They do not go in the drivers either, because line 5 says a pin in the same file as its list does not catch a consistent edit of both. Every list default stays where it is, in its driver or its `.tsv`, so an edit to one file alone fails.

No new DEC: the pins belong to the oracle (DEC-009), and the overflow is documentation of an existing rule.

## Fix

The change adds no recipe, gate, flag, public API or new environment variable. The new sidecar is data.

### 1. Lists pinned by content (`oracle/LIST_PINS`, the three drivers, their self-tests)

**`oracle/LIST_PINS`** holds, each with a comment on what it pins and how to recompute it:

| Key | Value |
|---|---|
| `RESAMPLE_SIZES` | `"2 9 33 65"` |
| `RESAMPLE_FILES_SHA256` | sha256 of the 39 checked file names, one per line, sorted with `LC_ALL=C sort` |
| `COMPOSE_SIZES` | `"2 9 33 65"` |
| `COMPOSE_PAIRS_SHA256` | sha256 of the pair rows the driver reads (comments and header removed, in file order, one per line) |
| `HALD_LEVELS` | `"2 3 4 6 8 16"` |
| `HALD_LOOKS_SHA256` | sha256 of the look rows the driver reads (comments and header removed, in file order, one per line) |

Compute each hash from the current lists. Use one `sha256_of`-style helper (`sha256sum`, else `shasum -a 256`, as `oracle/native.sh` does). Reuse it if it can be sourced, else copy it with a comment naming the original.

**Each driver adds two checks:**
- **The list pin.**
  - What it hashes: the whole list, before `*_ONLY` narrows it. That is `checked` for resample, and the read rows for compose and hald.
  - When it runs: after the existing count and repeat checks, so each existing self-test case keeps its reason.
  - On a mismatch, exit 1 with `reason=list_pin got <sha> wanted <sha>`.
- **The size or level set.**
  - What it compares: the sizes or levels that actually ran, taken from the results file, sorted numerically and deduplicated, against the pin.
  - When it runs: after the existing comparison, identity and distinct-count checks.
  - On a mismatch, exit 1:
    - resample and compose: `reason=size_set got "<sizes>" wanted "<pin>"`;
    - hald: `reason=level_set got "<levels>" wanted "<pin>"`.

Update each driver's header comment, its exit-code list and its list of reasons. In `oracle/FINDINGS.md`, add one line per oracle saying its lists are pinned by content in `oracle/LIST_PINS`.

**New self-test cases, written first.** Each failing case runs narrowed by `*_ONLY` to the fewest comparisons that still reach the check. Each sits next to a control that passes.

| Case | Setup | Must fail with |
|---|---|---|
| `resample_size_repeat` | `RESAMPLE_SIZES=2,9,33,33` | `size_set` |
| `resample_size_other` | `RESAMPLE_SIZES=2,9,33,64` | `size_set` |
| `resample_file_swap` | a copy of the tier-1 manifest (`RESAMPLE_MANIFEST`) with one checked file made not checked and one file the example would check made checked, so 39 files still run | `list_pin` |
| `compose_pair_substitute` | a copy of `compose_pairs.tsv` with row 5 replaced by row 1 (`COMPOSE_PAIRS`) | `list_pin` |
| `compose_size_other` | `COMPOSE_SIZES=2,9,33,64` | `size_set` |
| `hald_look_substitute` | a copy of `hald_looks.tsv` with row 10 replaced by the `number_1e37` row from git history (`git show e812e87^:oracle/hald_looks.tsv`) (`HALD_LOOKS`) | `list_pin` |
| `hald_level_other` | `HALD_LEVELS=2,3,4,6,8,15` | `level_set` |

`resample_file_swap` only works if the manifest has such a pair; find one by probing. If none exists, use the closest fixture that keeps the count at 39 with different content, and say which in the handback.

### 2. Fault hooks stay with the driver (`oracle/run.sh`)

In host and native mode, `run.sh` removes `HALD_FFMPEG_FAULT` from the environment before it runs `oracle.py` or an `exec` tool (for example `env -u HALD_FFMPEG_FAULT`). That matches the container, which never receives it. Say so in the `run.sh` header. Then the existing `hald_ffmpeg_interp` case catches a hook read in `oracle.py` on a native run.

No new case is needed. The red result is a scratch mutant (see Failing Tests).

### 3. `src/hald.rs`

Replace `_ =>` with the remaining `TableError` variant or variants by name, mapped as the wildcard maps them today. Keep the comment that says each arm is unreachable. A new `TableError` variant is then a compile error here. No behaviour change: `tests/hald.rs` passes unchanged.

### 4. `compose` at size 256

- **`tests/compose.rs` T2 (`compose_size_out_of_range`, or a new `Ok` test beside it):** compose the cheapest pair to size 256 under each interpolation. Assert `Ok`, `size() == 256`, `table().len() == 256³` and every entry finite. Use the identity `Lut1d` of size 2 then a size-2 3D table, or similar. Record the debug test time. If it is over 10 s, keep one interpolation and say so.
- **`fuzz/fuzz_targets/compose.rs`: dropped (user decision 2026-12-24).** A size-256 table is one 201,326,592-byte allocation, and the gate runs every fuzz target under DEC-014's 2 MiB single-allocation limit (`FUZZ_MALLOC_LIMIT_MB=2` in `ci/gates.sh`), so the target can never reach sizes above 55. The patch pass measured it: libFuzzer stops with out-of-memory, exit 71, under the gate's flags. Size 256 is covered by the T2 test alone, and the fuzz target is unchanged.

### 5. `ci.yml` stable installs

Before each of the 16 `rustup toolchain install stable …` commands, add `rustup toolchain uninstall stable || true`, as `oracle.yml` has since 0e617dd. Add the same comment once, at the first one. The `1.90.0` and `nightly-2026-07-11` installs are unchanged: the conflict was seen only with the runner's own stable. `actionlint` passes.

### 6. The tetrahedral overflow

- **`docs/api-contract.md`,** where evaluation is described, and **the rustdoc of `Lut3d::eval`** (and `Cube::eval` if it states finiteness): an evaluation of a table whose entries are all at most `1e37` in magnitude is finite for every finite input. That includes every table the reader can produce. A built table with larger entries can give `±inf` under tetrahedral interpolation (found at `f32::MAX`). Derive the bound from the interpolation arithmetic and state the argument in one sentence. For example, each output is a sum of at most a few terms, each bounded by a corner difference of at most `2e37`, far under `f32::MAX`. If the arithmetic does not support `1e37` for some cube kind or interpolation, use the largest bound it does support and say so.
- **`fuzz/fuzz_targets/eval.rs`:** assert finite output only when every entry of the cube (table and shaper) is at most `1e37` in magnitude. The determinism assertion stays unconditional. Update the module comment.
- **Tests (in the eval test file the build finds right, or a new `tests/eval_overflow.rs`):**
  - `eval_finite_at_reader_limit`: tables of sizes 2 to 5 with entries drawn from ±`1e37`, including all `+1e37` and alternating signs, plus a `Lut1d` and a shaped cube. Every interpolation, on the fuzz target's specials and on 1,000 seeded random inputs. Every output is finite.
  - `eval_tetrahedral_overflow_documented`: the size-2 all-`f32::MAX` table under tetrahedral gives a non-finite output at one fixed input found by a probe. Pin the input's bits. This pins the documented limit, so a change that removes the overflow fails it and must update the contract.
- Grep every live claim that evaluation output is always finite (rustdoc, `docs/`, `FINDINGS.md`, test comments) and narrow each one to match. List them in the handback (design checklist line 9).

## Failing Tests

Write the tests and self-test cases first, then show each red before the fix:

- **The seven oracle cases** pass against today's drivers, which is the gap. Each must fail for its named reason once fixed. Record before and after, from native runs (`ORACLE_MODE` unset on this Mac), narrowed as the table says.
- **`hald_ffmpeg_interp`, natively:** in a scratch copy, move the hook's read from `oracle/hald.sh` into `oracle.py`'s hald-apply path. The case passes against today's `run.sh` and fails once `run.sh` drops the variable.
- **`eval_finite_at_reader_limit`** passes today. It is a regression guard for the bound, not a red test. Show it red against a scratch eval that adds an `f32::MAX`-scale term. If you cannot write such a mutant cleanly, say so.
- **`eval_tetrahedral_overflow_documented`** passes today. It pins existing behaviour. Show it red against a scratch eval that clamps to finite.
- **Compose 256:** show the T2 case red against a scratch `compose` whose size range is 2 to 255.
- **`src/hald.rs`:** show that a scratch extra `TableError` variant fails to compile `lut_from_hald` with the wildcard removed, and compiles with it.

**Margins to pin**, each a scratch mutant the named case must catch:

| Mutant | Must be caught by |
|---|---|
| a size check that compares only the count of distinct sizes | `resample_size_other`, `compose_size_other` |
| a level check that compares only the count of distinct levels | `hald_level_other` |
| a list pin that hashes only the first nine rows | `hald_look_substitute` |
| a list pin that hashes the rows after `*_ONLY` narrows them | each `*_substitute` case, if it narrows; otherwise say why it cannot |
| a fuzz assertion bound of `f32::MAX` in place of `1e37` | a short fuzz run, or `eval_tetrahedral_overflow_documented`'s table fed to the target's check function; say which |

List every existing test or self-test case you edit, and why (signal `disclose-test-edits`).

## Out of Scope

- **The shaped-then and 1D-then-1D OCIO pairs and the affine "under 4e-7" pin** (`compose-oracle-coverage`). Line 12 needs a design probe on every oracle platform before a figure is pinned, so they need their own spec or patch. Record them as not checked.
- Any change to evaluation arithmetic, output bits or a DEC-006 rule.
- The fuzz target list duplicated across `ci.yml` and `fuzz-long.yml`, and the T3 table near N 37 to 43 (`resample-oracle-size-pin` notes): both stay open.
- Repository settings, including required checks.

## Verification (independent — KEPT)

Run in a separate session from the patch pass.

- `just gates` passes.
- `cargo test --all-features` passes. Record the new test count and the 256 case's time.
- Oracle self-tests pass natively, each logged with its count:
  - `oracle/resample.sh --selftest`;
  - `oracle/compose.sh --selftest`;
  - `oracle/hald.sh --selftest`.
- The full native runs give the same summary lines as before:
  - `RESAMPLE files=39 pass=39 …`;
  - `COMPOSE …`;
  - `HALD looks=10 levels=6 comparisons=120 pass=120 …`.

  Pull the "before" lines from `oracle/FINDINGS.md`, or from CI run 51674815517 for Hald.
- `actionlint` passes. The oracle and CI workflows run green on the PR, including the arm and macOS jobs.
- **Adversarial:** rebuild at least five of the wrong behaviours above in a copy, including the misplaced hook and the count-only size check, and show the named case catches each one.
- **Find another way through.** Look for a list edit that still passes: a reordered list, a whitespace change, a row that differs only in a column the driver does not read. Say for each whether it should fail.
- **Text against code:** read every changed finiteness claim, every reason list and the LIST_PINS comments against the code.
- **Output:** ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

*Filled at the end of the patch pass, before verify.*

- **Branch / PR:** `patch/patch-004`; no PR (the patch pass does not open one).
- **Fix summary:** Items 1, 2, 3, 5 and 6 and the test half of item 4 are done: `oracle/LIST_PINS` and the
  two checks in each driver, `run.sh` dropping `HALD_FFMPEG_FAULT`, named `TableError` arms in
  `src/hald.rs`, the compose size-256 test (tetrahedral only), `ci.yml` uninstalling stable first, and the
  `1e37` finiteness bound in the contract, the rustdoc and the eval fuzz target, with two eval tests. The
  fuzz half of item 4 is **not done**: a size-256 compose is one 201 MB allocation and the gate's
  `-malloc_limit_mb=2` stops it (question `fuzz-compose-256-malloc-limit`); the compose fuzz target is
  unchanged. The user dropped that half on 2026-12-24, so the patch is no longer blocked.
- **New decision emitted:** none
- **Reflection (1 line):** A fuzz target's size choice has to be checked against the gate's single-allocation
  ceiling at design time; the patch's own "at most 1 in 256" rate could never have run.
- **Defect-catch-stage:** verify (each gap was found by a STAGE-006 verify)

## Verify punch list, fixed at ship

HANDOFF-101 (verify at `f68274d`, code at `31eccb2`) returned two text items; code and tests were right, and none of 14 mutants survived. User decision, 2026-12-24: fix at ship, with no second verify round.
- `oracle/FINDINGS.md`: the Hald self-test is 23 lines, 16 cases and 7 controls (it said 17 and 6; the pre-patch "15 and 6" was already wrong, 14 and 7).
- `oracle/hald.sh`: the exit-code list now names `reason=list_pin` and `reason=level_set`.
- Advisory, also fixed: `hald.sh` said `run.sh` removes `HALD_FFMPEG_FAULT` "in every mode"; it now says host and native mode, and that the container never receives it.

**Residue, accepted:** a deleted `LIST_PINS` key plus an exported variable of the same name is read from the environment (two coordinated edits); a corpus file with new content under the same name passes the resample pin (names are pinned, not content); `docs/fuzzing.md` does not mention size 256 (nothing in it is false).

## Ship

- **CHANGELOG** `[Unreleased] → Fixed`: the resample, compose and Hald oracles check their lists by content; the ffmpeg fault hook is checked on native runs; compose is tested at size 256 (by a test; the fuzz target cannot allocate it under DEC-014's limit); CI uninstalls a half-updated stable first; the tetrahedral overflow above `1e37` is documented and the eval fuzz target no longer asserts against it.
- **Signals:**
  - These move to `done` with this patch's ID: `resample-oracle-size-pin`, `hald-oracle-coverage`, `runner-stable-half-updated`, `tetra-eval-overflow-near-max`.
  - `compose-oracle-coverage` moves to `done` for its list and size items. Its OCIO pairs and affine pin are split into a new open signal.
- **Cost:** append the cost sessions (patch and verify metered; ship null-with-note), compute `cost.totals`, run `just cost-audit`.
- **Advance and archive:** `just advance-cycle PATCH-004 ship`, then `just archive-patch PATCH-004`.
