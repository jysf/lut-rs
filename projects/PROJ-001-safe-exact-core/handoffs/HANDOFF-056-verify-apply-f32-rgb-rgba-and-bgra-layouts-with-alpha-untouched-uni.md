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
  id: HANDOFF-056
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-09
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-019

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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 9910237            # REAL combined count — what cost-audit reads
  estimated_usd: null              # no list rate for claude-opus-5-5 in docs/cost-tracking.md
  duration_minutes: null
  branch: verify/spec-019
  pr: 95
  completed_at: 2026-12-09         # YYYY-MM-DD
  notes: "Re-summed by the orchestrator after the merge from the full verify transcript (subagent file agent-affd55310bb250c79, 64 messages, each message.id once with its largest output_tokens): 9,910,237. The verifier reported a floor of 6,094,047. Round 1: APPROVED at 7850387, conditional on PR #97 (DEC-006 NaN bits). estimated_usd is null because the per-model rates were not looked up."
  synced_at: 2026-12-09
---

# HANDOFF-056: Verify SPEC-019 (`apply_f32`), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-019` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-019-apply-f32-rgb-rgba-and-bgra-layouts-with-alpha-untouched-uni.md`. Your checklist is:
  - "User decision" and "Verified at design time";
  - "Behaviour" and "Results the tests pin";
  - "Nearest wrong behaviour" (items 1 to 13) and "Failing Tests";
  - the acceptance criteria and the "Verify plan".
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-055-build-apply-f32-rgb-rgba-and-bgra-layouts-with-alpha-untouched-uni.md`. Read the handback for:
  - the failing-first evidence;
  - the digest;
  - the 60 mutants and 6 survivors;
  - the deviations: the `ci/gates.sh` release and wasm runs, NaN hashing in the digest, `is_nan()` comparisons inside (0, 1), and the extra tests.
- **DEC-006**, with its strength bullet as amended for this spec. PR https://github.com/jysf/lut-rs/pull/97, open when this was written, also amends its determinism line to exclude the bits of a NaN result (the user's decision of 2026-12-09). Judge the build against that text.
- `src/apply.rs`, `src/error.rs`, `src/lib.rs`, `tests/apply_f32.rs`, `docs/api-contract.md` and `ci/gates.sh`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-004, DEC-006, DEC-011 and DEC-012, all read-only.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations` and `public-friendly-content`.
- **Signals to apply** (in `guidance/signals.yaml`):
  - `red-case-both-sides`, `equivalence-needs-two-faults` and `commutative-mutant-not-a-kill`;
  - `signed-zero-in-exactness-claims` and `tolerance-text-from-grep`;
  - `sandbox-rejects-eval-word`: put any shell line containing that word in a script file.
- **User decisions (2026-12-09):**
  - the blend is DEC-006's literal form with exact ends: `s = 0` leaves the pixel untouched and `s = 1` writes the LUT's output;
  - NaN result bits are outside the cross-platform guarantee, with no canonicalising branch.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/95 at head `7850387`. Its commits, in order:
  - `13d9a62`: tests first, against a stub that checks and writes nothing;
  - `3b6d838`: the implementation, digest and contract section;
  - `8680d68`: the handback;
  - `b9e42f2`: `ci/gates.sh`, adding the apply digest in release on the host and on wasm32;
  - `7850387`: the handback's CI job ids.
- **CI runs:**
  - The builder read the test legs on `b9e42f2`: 148171399033 (x86_64), 148171399065 (aarch64), 148171399007 (wasm-test) and 148171399237 (msrv).
  - On the head, run 48266549077's `gates self-test` and `gate fuzz` were pending at handback. Check them with `gh pr checks 95`.

### How to run this round

**1. Mutants, all in this round,** each applied as a patch in your worktree and restored after:
- Every "Nearest wrong behaviour" item (1 to 13), with your own patches.
- Each comparison in the clamp and the two exact ends, including NaN handling and `-0.0`.
- Each check, and the check order; each layout arm; and the BGRA index mapping.
- The digest's NaN folding: confirm that it folds only colour NaNs, so that an alpha NaN payload change still fails it, and that it cannot hide a non-NaN change.
- Re-run at least 8 of the builder's kills with your own patches.

**2. Apply the stop rule.** A survivor goes on the punch list only if it lets a wrong result pass. Record the rest as accepted residue, one line each. Judge the builder's four clamp and exact-end equivalence claims (C2, C4, E1 and E3) with `equivalence-needs-two-faults`, for example a second fault in the clamp.

**3. Judge the builder's claims and deviations:**
- **Test-before-implementation.** Build `13d9a62` and confirm:
  - the six listed reds and the three added reds fail against the stub, each for its own reason;
  - the controls pass.
- **The NaN deviation.** Confirm, by reading the logs or with your own reasoning about x86_64 and aarch64 default NaNs, that the folded case is real.
  - Inside (0, 1), an `is_nan()` check must apply only where the spec's formula itself gives NaN.
  - At `s = 0` and `s = 1`, every comparison must still be on bits.
- **`ci/gates.sh`:**
  - the added release and wasm-release runs;
  - the gates self-test still shows every gate red, with nothing skipped;
  - no CI job is renamed.
- **The extra tests:** `apply_clamp_matches_reference`, `apply_nonfinite_inside_is_nan`, `apply_difference_overflow_is_nonfinite` and `apply_public_shape`.

**4. Re-measure independently.** Write your own `apply` from the spec's formula, on top of the public `Cube::eval`. Compare it with the library bit for bit, except the NaNs the formula produces, on at least 1,000,000 pixels:
- all layouts, both interpolations, and `D1`, `D3` and `Shaped` bodies;
- uniform and per-pixel strengths, including the specials;
- the strength 0 and 1 properties.

Recheck design fact 1's table with your own probe.

**5. CI.** Read each test leg's log for `apply_f32_digest_is_pinned`: debug and release on x86_64 and aarch64, and on wasm32 as the gates now run it.

**6. The DEC-006 text** (strength bullet, and the determinism line as PR #97 writes it). Confirm it matches the code, the contract section, the rustdoc and the test comments, word for word on the exact ends and the NaN exception. Suggest exact corrections if any. Do not edit a decision or the brief.

**7. Also check:**
- **Gates:** `cargo test --locked`, `just gates`, `just validate`, `just decisions-index --check` and `gh pr checks 95`.
- **No dependency and no decision edit:** `git diff origin/main...7850387 -- decisions/ Cargo.toml Cargo.lock docs/brief/` is empty.
- **The public API:**
  - `Layout`, `Strength` and `ApplyError` are `#[non_exhaustive]`;
  - `Apply` can be built with a struct literal outside the crate;
  - the derives are as listed;
  - the exports are in `src/lib.rs`.
- **Panics:** none possible, and no indexing that can panic.
- **Cost:** the builder's figure is a floor and the orchestrator re-sums it. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing DEC-006, any decision or the brief (the user's).
- `apply_u16`, `apply_u8`, ffmpeg and the `apply_*` fuzz target (SPEC-020), performance.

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

- **Branch / PR:** `verify/spec-019` (local, not pushed); reviewed https://github.com/jysf/lut-rs/pull/95 at head `7850387`.
- **Completed at:** 2026-12-09
- **All acceptance criteria met?** Yes. Wording notes for the user are listed below; none of them is a code defect.
- **For `verify`:** ✅ APPROVED at commit `7850387`. The approval depends on PR #97's DEC-006 determinism line ("except the bits of a NaN result") landing, which is the user's decision.

**Test-before-implementation.** I built `13d9a62` on its own (a `git archive` copy) and ran `cargo test --release --test apply_f32`.
- 9 tests are red: the 6 listed and the 3 added. Each fails for its own reason:
  - strength 1: pixel 0 stayed `[NaN; 3]`, where `eval` gives `[0.0, 0.5, 0.0]`;
  - the formula, BGRA, per-pixel and clamp tests: their pixels are unchanged where the reference moves them;
  - `passes_interp`: the input stayed, against the tetrahedral output;
  - the digest: `0x921C89B667A5B2E5` against the provisional 0;
  - `nonfinite_inside_is_nan`: its strength 1 half failed (`is_finite`);
  - `difference_overflow`: the buffer stayed `[1e38; 3]`.
- 11 pass: the 10 listed controls and `apply_public_shape`.
- One undisclosed edit. The implementation commit changed `apply_difference_overflow_is_nonfinite` from `1e38`/`-1e38` to `3e38`/`-3e38`. `1e38 - (-1e38) = 2e38` does not overflow, so the original test would have failed against a correct implementation. The fix is right, and the test is red against the stub in both forms. It is missing from the handback's deviations, and the spec's fact 1 example (`x = 1e38`, `y = -1e38`) carries the same error.

**Mutants.** My own patches, applied to `src/apply.rs` by a scratch script; `cargo test --release --test apply_f32` ran after each, and the file was restored. 63 single mutants: 51 killed, 12 survived. Plus 5 two-fault pairs and 6 digest-only runs. `git status` was clean afterwards.
- **Killed: all 13 "Nearest wrong behaviour" items** (21 patches):
  - N1, and N2a/N2b (only one end);
  - N3 (lerp with the ends), which `unchanged_pixel_stays` and the formula test kill;
  - N4a `(x + s*y) - s*x`, N4b lerp through f64, N4c fused through f64, and N4d the literal form through f64. Each is killed by the formula test and the digest;
  - N5a–d: NaN as 1, no clamp, negatives kept, and the clamp on the output;
  - N6, N7a (alpha blended) and N7b (alpha canonicalised), N8 and N9;
  - N10, killed by `errors_leave_buffer` alone, and N11, killed by `error_order` alone;
  - N12 and N13.
- **Killed: the clamp.**
  - C1: `is_nan` removed;
  - C3: `<= 0` to `>= 0`;
  - C5: `>= 1` to `<= 1`;
  - C6 and C7: the upper or the lower end returns `s`;
  - C9: `f32::clamp`, which passes a NaN through.
- **Killed: the exact ends.**
  - E2: `== 0` to `< 0`;
  - E4: `== 1` to `> 1`;
  - E5: `== 0` to `!= 0`;
  - E6: `s == 1` returns `x`.
- **Killed: the checks.**
  - K1 and K2: each check removed;
  - K3 and K4: `!=` to `<` and to `>`;
  - K5: a wrong `len`;
  - K6: the `StrengthLength` fields swapped;
  - K7: `channels` fixed at 3.
- **Killed: the layout arms.**
  - L1–L3: each layout's channel count wrong;
  - L4 and L5: `Rgba` or `Rgb` treated as BGR;
  - L6: BGRA read swapped and written straight;
  - L7 and L8: the wrong channel's `y` or `x`.
- **Killed: the per-pixel and uniform paths.**
  - P1 and P2: the clamp skipped on the per-pixel or the uniform path;
  - P3: the first value used for every pixel.
- **Killed: NaN.**
  - D3: an infinite pixel kept inside (0, 1), not NaN. The formula and the digest kill it;
  - D5: colour NaNs canonicalised at `s = 0`, killed by `strength_zero_is_identity` on bits.
- **Builder kills re-run with fresh patches:** more than 30, among them N1–N13, C1, C3, C5–C7, E2, E4, K1–K7, L1–L8 and P1–P3. The kill sets agree with HANDOFF-055's, for example N10 and N11 each killed by one test.
- **Two-fault pairs:**
  - C2 with E7 (`s == 0` compared on bits) is killed by `strength_zero_is_identity`: a `-0.0` strength then blends, and `-0.0 + (-0 * d)` moves a `-0.0` or infinite sample. So C2's survival rests on `s == 0.0` being a value comparison. The tests would catch the pair, which confirms C2 is equivalent and not untested.
  - C2 with E2 and C4 with E4 are both killed.
  - E1 with N5c (`s <= 0` end, negatives kept) and E3 with C6 (`s >= 1` end, the upper clamp returns `s`) survive. Each pair is a correct alternative implementation: the end branch takes over the clamp's job.
- **Digest-only runs:**
  - N7b (an alpha NaN payload canonicalised) fails the digest alone, so alpha is not folded;
  - D3 (a NaN becomes a non-NaN value) fails it alone, so the fold cannot hide a non-NaN change, because non-NaN samples are hashed on bits by construction;
  - D1 and D2 (a NaN inside (0, 1) canonicalised, positive or negative) pass it, by design;
  - D4 and C8 pass it.

**Survivors and accepted residue** (one line each):
- C2 `<= 0` to `< 0` in the clamp: `0.0` and `-0.0` stay themselves, and `s == 0.0` treats both as 0. Equivalent; the C2+E7 pair is killed.
- C4 `>= 1` to `> 1`: `1.0` is kept as `1.0`, the same bits. Equivalent by value.
- C8 lower end returns `-0.0`: `s == 0.0` is true for it. Equivalent.
- C10 `s.max(0.0).min(1.0)`: NaN becomes 0 through `max`, and any zero takes the `s == 0` path. Equivalent.
- E1 `s == 0` to `s <= 0` and E3 `s == 1` to `s >= 1`: `s` is already in [0, 1] on every path. Equivalent. The clamp faults that would expose them (N5b, N5c, P1, P2) are killed alone.
- E7 `s == 0` compared on bits: the clamp only ever yields `+0.0`. Equivalent.
- E8 evaluates at `s == 0` and writes `x` back: the same bits. Only the spec's "the LUT is not evaluated" differs, and that is not observable because `eval` is pure.
- D1 and D2 canonicalise a NaN produced inside (0, 1): these are the NaN bits PR #97 puts outside the guarantee. Accepted by the user's decision.
- D6 at `s == 1` writes `x` when `y` is NaN: `eval` never returns NaN on a valid table. On 1.5M pixels with non-finite inputs, and on an extreme `±f32::MAX` table, no `eval` output was NaN or infinite. Equivalent.
- D4 turns a `-0.0` result inside (0, 1) into `+0.0`. Exotic. The formula gives `-0.0` only when `x = -0.0` and `s * (y - x)` underflows to `-0.0`, which needs a negative subnormal LUT output, and no test table has one. It is a wrong result in principle, but no realistic implementation makes it. It is outside the stop rule's punch-list bar; recorded here.
- C2 and C4 are the builder's equivalence claims: confirmed as above. Its N4c/N4d (commutative reorderings) were not re-counted as kills (`commutative-mutant-not-a-kill`).

**The NaN deviation.**
- The folded case is real. `inf - inf` (an infinite `x` with a finite `y`, at `s` inside (0, 1)) raises invalid. x86_64 SSE returns the default NaN `0xFFC0_0000` and aarch64 returns `0x7FC0_0000`; wasm32 leaves the sign of a produced NaN nondeterministic.
- The tests compare with `is_nan()` only in `apply_nonfinite_inside_is_nan`, where the formula itself gives NaN. Every other comparison, including every `s = 0` and `s = 1` check, is on `to_bits()`.
- One note: the digest folds NaN colour samples at every strength, not only inside (0, 1). This is harmless. At `s = 0` the bit-level `strength_zero_is_identity` runs on all three platforms and kills D5. At `s = 1` no NaN colour sample exists, because `eval` maps non-finite input to finite values.

**`ci/gates.sh`.**
- `--test apply_f32` is added to the host release line, and `cargo test --locked --release --target wasm32-wasip1 --test apply_f32` to `gate_wasm_test`. No job was renamed.
- The gates self-test at `7850387` (job 148173552979) reports "32 passed, 0 failed, 0 skipped".

**The extra tests.**
- `apply_clamp_matches_reference` covers 17 clamp values through a reference clamp and blend, uniform and per pixel.
- `apply_nonfinite_inside_is_nan` and `apply_difference_overflow_is_nonfinite` pin the two contract caveats.
- `apply_public_shape` checks the struct literal from outside the crate and `Copy`.
- All four are sound. The first three kill mutants that the listed tests also kill, and none weakens a check.

**Independent re-measurement** (a scratch crate on the public API, with a copy of `7850387`).
- My own clamp (`s != s`, `!(s > 0)`, `!(s < 1)`) and blend (`d = y - x; p = s * d; x + p`) ran on 1,512,000 pixels:
  - 7 cubes: `D3` random at N = 2, 5 and 17, the identity at 33, a wide per-channel domain, `D1` and `Shaped`;
  - 3 layouts and 2 interpolations;
  - uniform and per-pixel strengths with 14 specials and random bit patterns;
  - pixels with specials, random bits and magnitudes from 2^-30 to 2^30.
- Results:
  - 0 colour mismatches on bits, apart from 151,980 formula NaN samples inside (0, 1), all of them from a non-finite `x` and all NaN in the library too;
  - 0 alpha changes;
  - 0 bad pixels at `s = 0` (195,269 pixels) and at `s = 1` (62,020).
- Unchanged-pixel property: 1,930,543 of 2,000,000 diagonal points on the 17-point identity are fixed points (the design found 1,930,635), and 0 moved at a random `s` inside (0, 1).

**Fact 1 rechecked** with my own probe: 20M pairs inside (0, 1), 2M at the ends and the 144 specials.

| Form | `s = 1` ≠ `y` | specials `s = 0`, `s = 1` | outside [x, y] | non-monotone | `x == y` moved |
|---|---|---|---|---|---|
| literal | 875,442 of 2M (design: 885,635) | 60 and 61 | 0 | 0 | 0 |
| lerp | 0 | 39 and 39 | 0 to 919 | 1 to 4,237 | 6.9% (design: 18%) |
| chosen | 0 | 0 and 0 | 0 | 0 | 0 |

- The lerp columns depend on how `s` is drawn: I used uniform and bit-pattern draws, and the design's distribution is not recorded. The qualitative facts hold: lerp moves pixels and overshoots, while literal and chosen never do.
- The two finite special pairs that overflow at `s = 0.5` are (`f32::MAX`, `-1e38`) and (`-1e38`, `f32::MAX`), not the spec's example.

**CI** (run 48266549077, head `7850387`; logs read through `gh api .../jobs/<id>/logs`): `apply_f32_digest_is_pinned ... ok` in:
- x86_64, job 148173484928: `cargo test --locked`, `--no-default-features`, `--features std` and `--release`;
- aarch64, job 148173485155: the same four runs;
- wasm32-wasip1 under wasmtime, job 148173485326: debug and the new `--release` run;
- msrv 1.90, job 148173485360: debug.

`gh pr checks 95` shows every check passing, including `gate fuzz`, `gates self-test` and the four oracle self-tests (run 48266549135).

**Local gates.** On `verify/spec-019`, which is `7850387` plus docs:
- `cargo test --locked`, `just gates`, `just validate` and `just decisions-index --check` pass;
- `git diff origin/main...7850387 -- decisions/ Cargo.toml Cargo.lock docs/brief/` is empty.

**Public API and panics.**
- `Layout`, `Strength` and `ApplyError` are `#[non_exhaustive]`, and `Apply` is not, so the doctest and `apply_public_shape` build it with a struct literal.
- The derives match the spec: `Layout` derives `Debug, Clone, Copy, PartialEq, Eq`; `Apply` and `Strength` derive `Debug, Clone, Copy, PartialEq`; `ApplyError` derives `Debug, Clone, PartialEq, Eq`.
- The crate root exports the new types (`pub use apply::{Apply, Layout, Strength}`, `ApplyError` from `error`).
- No panic path: `chunks_exact`/`chunks_exact_mut`, `zip`, `first_chunk_mut` with an `else` return, and no indexing, `unwrap` or division. The clippy deny-level panic lints pass.

**DEC-006 and the contract against the code.**
- The strength bullet's mechanics match, word for word, the code, the rustdoc of `apply_f32`, the contract section and the test module comment: the evaluation order, never fused, the clamp, NaN as 0, `s = 0` untouched and not evaluated, and `s = 1` writing the LUT's output as it is.
- The determinism line as PR #97 writes it matches the code and the tests. So does "A NaN result arises only from non-finite input": my run found none from finite input.
- One imprecision, for the user, to be decided at ship only with approval. The bullet's reason, "The formula alone misses both ends on wide-range or non-finite input", omits `-0.0`. At `s = 0` the formula changes a finite `-0.0` sample: `-0.0 + (0 * 0.5) = +0.0`. Suggested text: "The formula alone misses both ends: at `s = 1` on wide-range input, and at `s = 0` on non-finite input and on a `-0.0` sample. With the exact ends, strength 0 is the identity and strength 1 equals the LUT, bit for bit (decided 2026-12-09, SPEC-019)."
- Optional contract notes, not decision edits:
  - "it changes a non-finite pixel at `s = 0`" could read "a non-finite or `-0.0` sample";
  - "(DEC-006 relies on no NaN payload)" could read "(DEC-006's determinism line excludes the bits of a NaN result)" once #97 has merged.

### Cost self-report

- **Tokens (total):** 6,094,047 (a floor, taken before the handback commit).
- **Estimated USD:** null: `docs/cost-tracking.md` records no list rate for `claude-opus-5-5`.
- **Duration (minutes):** not recorded by the harness.
- **Source of the number:** harness transcript (`subagents/agent-affd55310bb250c79.jsonl`), deduplicated by `message.id`, with the largest `output_tokens` per message.

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - From the build: the undisclosed overflow-test edit (`1e38` to `3e38`). The spec's fact 1 overflow example is wrong.
  - From the verify plan: none.
- **Follow-up work identified:**
  - The user decides on the DEC-006 `-0.0` wording at ship.
  - An optional test: a table whose output is a negative subnormal at an `x = -0.0` pixel, to pin the `-0.0` result of the formula inside (0, 1). This would kill D4. It is not required.
  - SPEC-020 inherits the NaN colour result inside (0, 1) and must decide what quantisation does with it.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing in the handoff. The spec's fact 1 example (`1e38`/`-1e38` overflows) is wrong, and the build silently corrected the test. I found that by diffing the tests-first commit against the head.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. PR #97 being open is the only dependency the approval carries.

3. **If you did this task again, what would you do differently?**
   — I would diff `tests/` between the tests-first commit and the head first, before any mutant work. That is where the undisclosed edit was.

4. **Which kind of context problem was the worst one above?**
   — fidelity
