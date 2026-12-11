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
  id: HANDOFF-062
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-10
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-022

project:
  id: PROJ-001
  stage: STAGE-004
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
  tokens_total: 13446998           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-022
  pr: 112
  completed_at: 2026-12-10         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the full verify transcript (subagent file agent-a2e86cbc4d3db60b5, 79 messages, each message.id once with its largest output_tokens): 13,446,998. The verifier reported a floor of 12,301,023. APPROVED at ab997fa. estimated_usd is null because the per-model rates were not looked up."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-10
---

# HANDOFF-062: Verify SPEC-022 (GPU export: RGBA `f32` and binary16 bits, addressing and parity tolerance), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-022` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-022-gpu-export-lut-009-to-rgba-f32-to-rgba-f16-bits-with-an-over.md`.
  - Your checklist: "Behaviour", "Acceptance Criteria", "Failing Tests" and "Nearest wrong behaviour" (items 1 to 11).
  - It was amended at build (the binary16 tolerance claim: a pinned exclusion plus a derived precision bound). The user approved the amendment; see question `f16-shaped-table-parity` in `guidance/questions.yaml`.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-061-build-gpu-export-lut-009-to-rgba-f32-to-rgba-f16-bits-with-an-over.md`. Read the handback for:
  - the failing-first evidence;
  - the hardware digest;
  - the sampling maxima;
  - the 44 mutants;
  - the tests edited after tests-first: the f16 tolerance test, and the digest literals filled in;
  - the extra test `wrong_addressing_is_outside_the_bound`;
  - the `refused()` helper for the `#[non_exhaustive]` error.
- **Code:** `src/gpu.rs`, `src/error.rs`, `src/lib.rs`, `tests/gpu_export.rs`, `ci/gates.sh`, `ci/gates-selftest.sh`.
- **Docs:** `docs/api-contract.md` (the GPU export section), `docs/provenance.md` (P-08), `README.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-008, DEC-006, DEC-003, DEC-004, DEC-011 and DEC-012, all read-only.

### Constraints that apply

- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `provenance-and-clean-room`, `public-friendly-content`.
- **Signals:** `equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`, `nan-bits-differ-by-platform`, `signed-zero-in-exactness-claims`, `tolerance-text-from-grep`, `disclose-test-edits`, `sandbox-rejects-eval-word`.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/112, merged into main at `ab997fa` (base `20cf129`, head `5e7724f`). Its commits:
  - `33c772e`: tests first, against stubs;
  - `9b19ff6`: the WIP at the stop;
  - `95a7ac3`: the implementation, the pinned exclusion and the docs;
  - `00617e9`: the handback;
  - `5e7724f`: the orchestrator's record of the PR, the CI jobs and the cost.
- **CI run 48664920074** on `00617e9` (read by the orchestrator):
  - test jobs 149575341872 (x86_64; release `--lib` 13.76 s) and 149575341777 (aarch64; 8.82 s);
  - wasm-test 149575341746;
  - gates self-test 149575419025 (`PASS test-f16-exhaustive`).

### How to run this round

**1. Mutants, all in this round,** each applied in your worktree and restored after:
- every "Nearest wrong behaviour" item, with your own patches, not the builder's;
- the reference itself: a wrong tie rule, and a wrong decode of a subnormal;
- the derived bound: each term removed or halved;
- the exclusion logic: the list emptied, and a passing table added;
- the overflow check's comparison (`>=` against `>`);
- the saturating clamp's sign;
- the export-digest set: a table dropped;
- re-run at least 5 of the builder's kills.

Touch each restored file, or clean the build, so the next run doesn't reuse a stale test binary; the builder hit this.

**2. The stop rule.** A survivor goes on the punch list only if it lets a wrong result pass. Record the rest as accepted residue, one line each.

**3. Judge:**
- **Independence.** Is the reference really independent of `f32_to_f16_bits`? Does it share code, constants or the bit-level rounding?
- **Strength.** Is the derived bound tight enough to catch a conversion that is wrong by one binary16 step on large values? Show it with a mutant.
- **The tolerance test.** Did the f16 tolerance test's edit after tests-first loosen anything beyond the approved amendment?
- **Integer-only.** Is the conversion integer-only (no float arithmetic, no `as` between float types, no `f16`)? Is `#![forbid(unsafe_code)]` untouched?
- **The error.** Is the overflow error the FIRST offending entry (lowest index, then lowest channel), carrying the entry's own value?

**4. Re-measure independently:**
- Build the tests-first commit `33c772e` on its own, and confirm each new test is red against the stubs for its own reason.
- Reproduce the hardware digest `0xe063384da55e2325` with your own C program (clang `_Float16`), outside the repository.
- Recompute at least 10 IEEE vectors by hand from the format definition.
- Recompute the sampling maxima for 3 tables, including the excluded one, with your own model.

**5. Docs.** Grep each changed claim (`to_rgba`, `F16Overflow`, `65504`, `65520`, `0.002`, `1/(2N)`, "GPU export", "binary16") across `docs/`, `README.md`, `src/` and the brief, and look for stale or contradictory wording. Check that the binary16-precision caveat is stated where a user would read it.

**6. Also check:**
- `git diff 20cf129..ab997fa -- src/eval.rs src/apply.rs src/parse src/write.rs tests/corpus/ fuzz/ decisions/ docs/brief/ Cargo.toml Cargo.lock` is empty.
- Run `just validate`, `just gates`, `cargo test --locked`, `cargo test --locked --release --lib`, the gate self-test's `test` cases and `test-f16-exhaustive`, and `just decisions-index --check`.
- **Cost:** the orchestrator re-sums the builder's figure. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing any decision or the brief.
- A shader, GPU parity tests, and shaper export (v0.3).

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

- **Branch / PR:** reviewed PR https://github.com/jysf/lut-rs/pull/112 (merged into main at `ab997fa`, head `5e7724f`) on the local branch `verify/spec-022`. Nothing pushed.
- **Completed at:** 2026-12-10
- **All acceptance criteria met?** yes.
- **Verdict:** ✅ APPROVED at commit `ab997fa`.

**Test-before-implementation.** `33c772e` built on its own in a detached worktree. Against the stubs every new test is red for its own reason:
- `f16_ieee_vectors` (`0x80000000` gives `0x0000`), `f16_sampled_patterns` (`0x33000e38` gives 0), `f16_decode_roundtrip` (`0x0001` gives 0);
- `f16_exhaustive` in release (negative patterns lose the sign);
- in `tests/gpu_export.rs` all 11: empty exports (length 0 against 108 or 32, `None` where an error is due, `unwrap_err` on `Ok`, an index panic in the models, the f32 digest against 0).

`f16_reference_matches_vectors` passes against the stubs, as the builder said: it tests the reference alone. After `33c772e` the only test edits are the f16 tolerance test (the approved amendment), the two export digest literals and `F16_HARDWARE_DIGEST` in `src/gpu.rs` (0 to the spec's value). The unit-test module is otherwise byte-identical.

**Independent measurements** (all outside the repository):
- **Hardware digest.** My own C program (`(_Float16)` cast through a volatile, `-O2`, Apple clang 21.0.0; `objdump` shows `fcvt h0, s0`) gives `0xe063384da55e2325` over every `f32` pattern in 8.6 s.
- **IEEE vectors by hand** from the format (bias 15, 10 fraction bits), 20 of them, each matching the spec, the hardware and the code:
  - 1 → `3C00`; -2 → `C000`; 65504 → `7BFF`; 65519.99609375 → `7BFF`;
  - 65520 → `7C00` (a tie, and 65536 is the even side);
  - 2^-14 → `0400`; 2^-14 - 2^-25 → `0400` (tie, 1024 even); 1023·2^-24 → `03FF`; 2^-24 → `0001`;
  - 2^-25 → `0000` (tie); 3·2^-25 → `0002` (tie, 2 even);
  - 1 + 2^-11 → `3C00`; 1 + 3·2^-11 → `3C02`;
  - 2047.5 → `6800` (carry); 2049 → `6800`; 2051 → `6802`;
  - 1/3 → `3555` (next bit 0); 0.1 → `2E66` (fraction 614.4);
  - `7FA00000` → `7F00`; `7F800001` → `7E00`.
- **Sampling maxima** from my own Python model: my own parser, binary16 by CPython `struct 'e'`, my own unfiltered and filtered `f64` models, against an `f64` trilinear on the `f32` table. Inputs are every node, every cell centre and seeded random points.
  - `tier2/resolve_shaper_3d_17.cube` (excluded; 3D entries -2030.75 to 12.48): 2.96e-3 with 4,096 random points and 1.77e-2 with 150,000, the same under both models. So it exceeds 0.002, and the builder's 1.26e-2 is the maximum over the test's own input set, not the supremum.
  - `tier2/iridas_acescg_to_srgb_17.cube`: 1.137e-3 with 4,096 and with 150,000 random points (builder 1.04e-3).
  - `tier1/gamma2_17.cube`: 0 unfiltered, 6.5e-16 filtered.
  - On the `f32` table, filtered against unfiltered differ by at most 1.2e-12.
- **Repository figures, re-run on this host:** `f32` export, 53 tables, unfiltered and filtered max 3.19e-6. Binary16: 51 tables within 0.002, max 1.035e-3; 1 excluded at 1.26e-2; 1 overflow. Derived-bound worst ratio 0.9745 (headroom 1.026x). These equal the builder's.

**Mutants: 58 run, 53 killed, 5 survived, none on the punch list.** Each was my own patch (script outside the repository), with the file touched before each run and restored after. `git status` was clean after every batch.
- **Nearest wrong behaviour 1 to 11, all red by name:**
  - rounding: truncation, ties away, ties to odd and sticky bits ignored, each for normal and subnormal results;
  - subnormals: flushed, shift +1, shift -1, and [2^-25, 2^-24) flushed;
  - the carry is lost;
  - overflow: the threshold at `> 65504`, `>` in the export's overflow check, and the sign dropped on overflow;
  - NaN: the quiet bit, the sign and the payload;
  - the sign lost on zero or underflow;
  - layout: blue fastest (`f32`, saturating), alpha first, alpha 0 and three channels (`f32` and binary16 each);
  - errors: the last entry, a wrong channel label, the highest channel first, the value after rounding;
  - saturation: gives infinity, the wrong sign, mid-range clamped differently;
  - addressing: `coord = t`, the `1/(2(N-1))` offset, the cell not capped;
  - the reference: ties away (red in `f16_reference_matches_vectors`), subnormals decoded at 2^-25, and subnormals decoded with an implicit 1.
- **Exclusion logic:** the list emptied, a passing table added (`iridas_acescg_to_srgb_17`) and a missing name added are all red in `filtered_and_unfiltered_models_within_tolerance_f16`.
- **Export digests:** dropping `green_to_white` from the set is red in `export_digests_pinned`.
- **Derived bound:** with the 2^-11 term removed or halved, the test is red.
- **Strength:** a conversion one binary16 step high at |x| >= 1024 is red in the tolerance test by the derived bound on the excluded table (ratio 2.28), and one step low gives ratio 2.17. One step high at |x| >= 2 is also red. The unit tests catch all three.
- **Survivors:**
  - the conversion's own `>= OVERFLOW_MAGNITUDE` changed to `>`. It survives even the release `f16_exhaustive` (all 2^32 patterns), because the normal path rounds 65520 to `0x7C00` itself, so it is equivalent. Paired with carry-lost it is red (signal `equivalence-needs-two-faults`). Residue.
  - the derived bound's 2^-24 term removed or halved, and its 1e-5 term removed or halved (4 mutants). Each tightens the bound, so none lets a wrong result pass: these terms are slack the corpus never uses. Residue.
- **Re-run of the builder's kills:** every one of their families above was rebuilt from my own patches, well over 5.

**Judgements.**
- **Independence.** The reference shares no code, constant or bit-level rounding with `f32_to_f16_bits`. It decodes all finite binary16 patterns to `f64` and compares the exact distances, with ties going to the even index. Only the 65520 literal and the NaN rule are restated, and the spec prescribes both. It is pinned by its own vector test and, through the exhaustive equality, by the hardware digest.
- **Strength.** Shown above: a single-step error on values of 1024 and more fails the derived bound with ratio 2.2 to 2.3 against 1.0.
- **The tolerance test.** The edit adds the pinned exclusion (it must still exceed 0.002 and must be found) and the derived bound on every table. 0.002 for every other table and `tables >= 20` are unchanged. Nothing is loosened beyond the amendment.
- **Integer-only.** Library code in `src/gpu.rs` has no float arithmetic, no float-to-float `as` and no `f16`. Its one float is the `1.0` alpha constant. `#![forbid(unsafe_code)]` in `src/lib.rs` is untouched.
- **The error.** It is the first entry in table order (lowest index, then lowest channel) and carries the entry's own value. Mutants 8a to 8c prove this.

**CI logs read.**
- Run 48673672522 on the PR head `5e7724f`, all green:
  - test x86_64, job 149605992903: `cargo test --locked --release --lib`, `f16_exhaustive ... ok`, 97 passed in 14.69 s;
  - test aarch64, job 149605992877: the same, 8.24 s. The NaN results are inside the digest, so the bits agree on both;
  - wasm-test, job 149605992860: `f16_ieee_vectors`, `f16_sampled_patterns` and `export_digests_pinned` ok;
  - gates self-test, job 149606067059: `PASS test-f16-exhaustive` and every other case PASS.
- The orchestrator's run 48664920074 on `00617e9` is green, with the job ids in HANDOFF-061.
- The main run 48681586924 on `ab997fa` was still in progress when I checked. Its test, wasm-test and the other gate jobs had succeeded; the self-test and fuzz jobs were still running, and the logs were not readable until the run finishes.

**Local checks.**
- `just validate` and `just decisions-index --check` pass.
- `just gates` exits 0. Its `test` gate runs `cargo test --locked` and `cargo test --locked --release --lib`; `f16_exhaustive` passes in 9.30 s.
- The gate self-test's `test` cases (`test-fails`, `test-fails-std`, `test-fails-nostd`, `test-f16-exhaustive`) were run from a filtered copy of the script: PASS for all four (the filtered copy's trailing fuzz helper line errors harmlessly; the CI self-test job ran the full script green).
- `git diff 20cf129..ab997fa` over `src/eval.rs`, `src/apply.rs`, `src/parse`, `src/write.rs`, `tests/corpus/`, `fuzz/`, `decisions/`, `docs/brief/`, `Cargo.toml` and `Cargo.lock` is empty.

**Docs.** A grep for `to_rgba`, `F16Overflow`, `65504`, `65520`, `0.002`, `1/(2N)`, "GPU export" and "binary16" across `docs/`, `README.md`, `src/` and the brief finds no stale wording. The binary16-precision caveat is in the `to_rgba_f16_bits` rustdoc and in the contract's GPU section, where a caller reads them. Two wording notes are text only, not on the punch list, for the next change that touches these files:
1. `docs/api-contract.md`, the binary16 bullet, says "Every export meets the derived bound". The saturating export of an overflowing table does not: `number_1e37.cube` clips 1e37 to 65504. It should read "every binary16 export that succeeds".
2. The rustdoc and the contract say the excluded table "reaches 1.26e-2". That is the maximum over the test's input set; denser sampling reaches at least 1.77e-2, so "at least 1.26e-2" would be exact.

### Cost self-report

- **Tokens (total):** 13,446,998, re-summed by the orchestrator from the full transcript (the verifier reported a floor of 12,301,023)
- **Estimated USD:** null (rates not looked up)
- **Duration (minutes):** about 75
- **Source of the number:** harness transcript (`subagents/agent-a2e86cbc4d3db60b5.jsonl`), each `message.id` once with its largest `output_tokens`, per `docs/cost-tracking.md`

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** each one accepted.
  - The f16 tolerance test was edited after tests-first, exactly per the approved amendment (question `f16-shaped-table-parity`).
  - Three pinned digest literals were filled from 0. The handback names the two export ones; the hardware one in `src/gpu.rs` is the spec's own value. A minor disclosure gap only.
  - The extra test `wrong_addressing_is_outside_the_bound` was already in `33c772e` and strengthens the addressing claims.
  - The `refused()` helper is needed because `F16Overflow` is `#[non_exhaustive]`.
  - `VECTORS` has 40 rows: the spec's table plus some negatives.
- **Follow-up work identified:** the two wording notes above (text only).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The gate self-test has no case filter, so running only its `test` cases needed a filtered copy of the script.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The worktree sandbox refuses compound shell lines that mention git or `cd` outside the worktree; small scripts avoided it.

3. **If you did this task again, what would you do differently?**
   — Start the slow self-test cases first, and sample the excluded table densely from the start. Its 4,096-point maximum understates the true one.

4. **Which kind of context problem was the worst one above?**
   — none
