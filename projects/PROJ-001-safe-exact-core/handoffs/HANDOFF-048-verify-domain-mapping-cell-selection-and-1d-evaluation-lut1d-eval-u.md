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
  id: HANDOFF-048
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-07
  status: completed              # pending | accepted | completed | rejected

task:
  spec_id: SPEC-015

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
  status: completed              # completed | blocked | rejected
  agent: claude-opus-5-5                # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 10995148            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 45
  branch: verify/spec-015
  pr: 75
  completed_at: 2026-12-07           # YYYY-MM-DD
  notes: "Re-summed by the orchestrator from the verify subagent's full transcript (73 messages, each message.id once at its largest output_tokens)."                # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-07
---

# HANDOFF-048: Verify SPEC-015 (domain mapping, cell selection and 1D evaluation), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-015` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-015-domain-mapping-cell-selection-and-1d-evaluation-lut1d-eval-u.md`. "Results the tests pin exactly", "Nearest wrong behaviour", the acceptance criteria and "Verify plan" are your checklist.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-047-build-domain-mapping-cell-selection-and-1d-evaluation-lut1d-eval-u.md`. Read the handback: the measured bound, the digest, the 40 mutants and 4 claimed equivalents, and the deviations.
- **DEC-006** (numeric contract, including the lerp sentence added in the design PR) and `docs/api-contract.md`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

- **Decisions:** DEC-004, DEC-006, DEC-008, DEC-012. All read-only.
- **Constraints:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `public-friendly-content`.
- **Signals to apply:** `red-case-both-sides` (one red case per side of each comparison and per branch) and `equivalence-needs-two-faults` (every equivalence claim, including the builder's four).

### Prior related work

- PR https://github.com/jysf/lut-rs/pull/75 at head `d991e1a`. The builder reports every CI job green except `gate fuzz` and `gates self-test`, which were still running when it stopped. Check them yourself.

### How to run this round

**1. Mutant families, all in this round:**
- Every "Nearest wrong behaviour" item (1 to 6), with your own patches.
- Each side of each comparison in `map` (`<` against `<=`, `>` against `>=`, the NaN test), each operand order in `lerp`, and the `N - 2` cap and the `i + 1` arithmetic in `cell`.
- Re-run at least 8 of the builder's kills with your own patches, across `map`, `cell`, `lerp`, the bound and the digest.

**2. Inject at least two real faults** a test is meant to catch. For example: a lerp in the other form (`a + f * (b - a)`); a missing `N - 2` cap; a hash folded over `f32` values instead of bits; a bound constant changed by one ULP.

**3. Apply the stop rule.** A survivor goes on the punch list only if it lets a wrong result pass a test, or lets two platforms differ without failing. Record the rest as accepted residue, one line each.

**4. Judge the builder's claims and deviations:**
- **The four equivalent survivors:** `t > 1` against `t >= 1`; the two clamp branches swapped; the lerp terms added in the other order; and `a*(1-f) - b*(-f)`. Test each with a second fault.
- **The spec's own claim** that the reordered-terms lerp fails the digest. The builder says it cannot, because finite IEEE addition is commutative bit for bit. If the builder is right, record that the spec's claim was wrong. That is a finding for the ship reflection, not a punch item.
- **The `lerp-plus-zero` mutant and the re-pinned digest:** confirm the digest table now has adjacent `-0.0` entries and that a sign-of-zero fault turns it red.
- **`map`'s merged NaN-or-below branch** (`t.is_nan() || t < 0.0`) instead of the spec's `t != t`.
- **The `__test_support` `map` and `cell` wrappers:** do they expose anything beyond tests? Is the shared step still `pub(crate)`?
- **Per-domain bound pinning** instead of one constant.
- **Fused-form mutants via an f64 emulation** because `f32::mul_add` is not in `core` at MSRV.
- **The new required-check name** `gate test (default, no default features, std) on aarch64`. Record it for the user, who manages branch protection.

**5. The bound.** Recompute it independently, with your own code and not the test's, for a sample of N (at least: 2, 3, 14, 65, 256, 4097, 65536) on the three domains. Check that the pinned constants, the test, and the `docs/api-contract.md` text all agree.

**6. The digest on CI.** Read each leg's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. The builder's final-head jobs are x86_64 147217919753, aarch64 147217919617 and wasm32 147217919551. Confirm the aarch64 leg ran on aarch64 and ran `eval_digest_is_pinned`, and that no per-platform constant exists.

**7. Also check:**
- **The independent reference** in `tests/eval_1d.rs` is written from DEC-006, does not call the library's steps, and covers at least 100,000 inputs.
- **Test-before-implementation:** commit `6710404` holds the failing tests against a stub.
- **Gates:** `cargo test --locked` on the host and MSRV 1.90 and the wasm strategy; `just gates`; `just validate`; `just decisions-index --check`; `REQUIRE_ALL=1 ./ci/gates-selftest.sh`; `gh pr checks 75`.
- **No decision edit, and no dependency:** `git diff origin/main...d991e1a -- decisions/ Cargo.toml Cargo.lock` is empty.
- **Cost:** the builder's figure (11.87M) is a floor. Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Any decision's wording.
- 3D evaluation (SPEC-016), the OCIO oracle (SPEC-017), and performance.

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

- **Branch / PR:** `verify/spec-015` (local only, not pushed), reviewing https://github.com/jysf/lut-rs/pull/75 at head `d991e1a`.
- **Completed at:** 2026-12-07
- **All acceptance criteria met?** Yes. Every "Results the tests pin exactly" case is present and passes by bits; every "Nearest wrong behaviour" item was rebuilt with my own patches and is killed or is equivalent; the bound and the digest recompute and agree; the CI legs ran on the right architectures.
- **For `verify`:** round 1, reviewed cold. All mutations were made with a script that restores each file after its run; `git status` showed only this handoff and the timeline before the commit.

### Verdict

APPROVED — merge at commit `d991e1a`.

### Mutant families

Run with `cargo test --no-fail-fast --lib --test eval_1d --test table_types --test platform_canary` on the pinned stable toolchain (rustc 1.100.1, macOS arm64), each file restored after its run. 50 single mutants plus 8 paired (two-fault) runs. 43 killed (42 by tests, 1 by the clippy gate), 7 equivalent survivors, all accepted residue.

- **Map (19), 16 killed.** Reciprocal (`map_divides_by_the_span`, specials, reference, digest, node bound); distributed `x/span - lo/span` (reference, digest, node bound); operands negated `(lo - x)/(lo - hi)` (unit, `signed_zero_exception`, reference, digest); the division done in f64 and rounded once, a fused stand-in (reference only); `f32::clamp` (NaN passes); `max(0).min(1)` (`-0.0` bits: unit, reference); `min(1).max(0)` (NaN to 1); `min/max` clamp then the NaN test (NaN to 1); NaN test dropped; NaN test negated; NaN to 1; `<` to `<=` (`-0.0` bits: `map_below_the_domain`, reference); `<` to `>`; `>` to `<`; upper clamp dropped; lower branch returning `-0.0`. Survivors: `>` to `>=`, the two branches swapped, and the NaN test moved after a written-out clamp (NaN fails both comparisons, so it reaches the NaN test and still gives 0).
- **Cell (11), 10 killed.** No cap (`top_of_domain`, `cell_positions`, `exact_nodes`, specials, digest and five more); cap `n - 1`; cap `n - 3` (also `node_bound_holds`); plain `n - 2` and plain `n - 1` (debug overflow in `cell_with_a_degenerate_size_does_not_panic`; unreachable through `Lut1d`, whose sizes start at 2, and the clippy gate rejects them too); `f` from the uncapped floor; `s = t * n`; `f + 0.0` (`cell_positions`, reference); `next = i`; `next = i + 2`. Survivor: `next = i + 1` written as plain addition, the same value for every reachable `i`; the clippy gate (`arithmetic_side_effects`) fails it, so it counts as killed.
- **Lerp (16), 12 killed.** Other form `a + f*(b - a)` (`lerp_bits`, `top_of_domain`, `signed_zero_exception`, specials, reference, digest); roles swapped; two fused forms emulated in f64; output clamp; `+ 0.0` on the result (`lerp_bits`, `signed_zero_exception`, reference, digest); `1 - f` dropped; the one-bit mutant (`+ f32::EPSILON` when `f > 0.5`: digest, `exact_nodes`, `top_of_domain`, specials, `signed_zero_exception`, reference, unit); `-0.0` products made positive when `a` is zero (unit, `signed_zero_exception`, reference, digest); `f = -0.0` turned into `+0.0` (reference only, see the residue note). Survivors: terms added in the other order; `(a*(1 - f)) - (b*-f)`; the multiplication operands swapped; `1 - f` written `-f + 1`.
- **Wiring (3), 3 killed.** `lo` from channel 0; `hi` from channel 0; `b` from channel 0.
- **Bound and digest, test side.** Bound constant +1 ULP and a per-domain constant -1 ULP: `node_bound_holds` fails both. Digest folded over `(c + 0.0).to_bits()` (values, so the zero sign is lost): `eval_digest_is_pinned` fails. The `-0.0`-sign fault `lerp + 0.0` turns the digest red, so the re-pinned table does what the builder says.
- **Test weakenings, each paired with a fault.** The bound asserted with `<=`: alone it passes; with a fault that lowers `d` (snap `f < 0.01` to 0 and `f > 0.99` to 1), the real equality test fails and the `<=` version passes, so equality matters. Other tests (`cell_positions`, reference, digest) still catch that fault. "Any other cell ignored" (the panic replaced by `d = 0`): with the `n - 3` cap fault, `node_bound_holds` still fails on the changed maxima. Unit domain only: with a reciprocal fault applied only to non-unit spans, `node_bound_holds` passes but the reference, the specials and the digest fail.
- **Accepted residue (one line each).**
  - `t > 1` against `t >= 1`: at `t == 1` both give 1.0. I checked every `x` bit pattern over six domains: no difference.
  - Clamp branches swapped: the predicates do not overlap. Every `x` bit pattern over six domains on stable gives no difference. A nightly (rustc 1.99.0-nightly 2026-07-11, `-O`) build of a scratch harness gave `+0.0` for `-0.0` on this swapped form in one loop context, and stable did not. That is a compiler bug in a scratch program, not this crate: the crate's own tests pass under that nightly in release.
  - NaN test after a written-out clamp: equivalent for the same reason (every `x` bit pattern, six domains).
  - Lerp terms reordered, `- (b*-f)`, multiplication operands swapped, `-f + 1`: 400 million random `(a, b, f)` plus a grid of signed zeros, `f32::MAX`, subnormals and `f` in {±0, 2^-25, 2^-26, 1 - ULP, 1}. With finite `a`, `b` and `f` in [0, 1], no bit differs. They differ only when two NaN operands meet (NaN payload choice), and `Lut1d` entries are finite and `f` is in [0, 1].
  - `f = -0.0` turned into `+0.0` inside `lerp`: only `matches_reference` sees it, because no digest table on a `lo = 0` domain has `table[0] = -0.0`. IEEE leaves a platform no freedom here, and every platform runs the reference, so it is not a punch item. It is worth adding to a digest table when SPEC-016 re-pins one.

### Real faults injected, and what found each

1. Lerp in the other form, `a + f * (b - a)`: `top_of_domain`, `signed_zero_exception`, `out_of_domain_and_specials`, `matches_reference`, `eval_digest_is_pinned`, `lerp_bits`.
2. The `N - 2` cap removed: `top_of_domain`, `exact_nodes`, `per_channel_domains`, `out_of_domain_and_specials`, `signed_zero_exception`, `values_are_never_clamped`, `cell_positions`, reference, digest.
3. The node-bound constant changed by one ULP (up, and a per-domain constant down): `node_bound_holds`.
4. The digest hash folded over values (`(c + 0.0).to_bits()`) instead of bits: `eval_digest_is_pinned`.
5. One output bit (`+ f32::EPSILON` when `f > 0.5`): `eval_digest_is_pinned` and six others.

### The bound, recomputed

Written in my own scratch program, not the test's code. Node coordinate from DEC-006/`axis()`; `t` with explicit steps; the cell from `std`'s `floor` capped at `N - 2`; `d = |s - k|` computed in f64 (exact for f32 operands). Every N from 2 to 4,097 plus 65,536, three domains:

| Domain | max `d`, N ≤ 4,097 | max `d`, N = 65,536 | `d != 0` pairs | cell not `k` or `k - 1` |
|---|---|---|---|---|
| `[0, 1]` | `0x39000000` = 1,024 ε at (2052, 1054) | 0 | 633,998 | 0 |
| `[-0.125, 1.25]` | `0x39800000` = 2,048 ε at (2051, 2049) | `0x3B800000` = 32,768 ε at k = 47,744 | 2,057,104 | 0 |
| `[0, 1000]` | `0x39C00000` = 3,072 ε at (3440, 1862) | `0x3B800000` = 32,768 ε at k = 38,016 | 795,913 | 0 |

Overall `0x3B800000` = 2^-8 = 32,768 ε. Sample sizes (unit / [-0.125, 1.25] / [0, 1000]): N = 2, 3, 65, 4097: 0 on all three; N = 14: 4 / 8 / 4 ε (unit matches DEC-006's `s = 7.0000005`); N = 256: 0 / 128 / 128 ε; N = 65,536: 0 / 32,768 / 32,768 ε. Every figure equals the test's `NODE_BOUND_BY_DOMAIN`, `NODE_BOUND_BITS`, the builder's handback and the `docs/api-contract.md` table, counts and worst pairs included.

### The digest on CI

Run 47989430662 at `d991e1a`, logs read with `gh api --allow-escape-sequences .../jobs/<id>/logs`:

- **x86_64**, job 147217919753, `gate test (default, no default features, std)`: image `ubuntu-26.04`, `uname -m` = `x86_64`, `./ci/gates.sh test`, `eval_digest_is_pinned ... ok` three times (one per feature set).
- **aarch64**, job 147217919617, `gate test (default, no default features, std) on aarch64`: image `ubuntu-24.04-arm`, `uname -m` = `aarch64`, the same `./ci/gates.sh test` step, `eval_digest_is_pinned ... ok` three times, and `node_bound_holds` and `matches_reference` ok.
- **wasm32**, job 147217919551, `gate wasm-test (wasm32-wasip1 under wasmtime)`: `cargo test --locked --target wasm32-wasip1`, `eval_digest_is_pinned ... ok`.

There is one literal, `EVAL_DIGEST = 0x6B50_9395_6B5F_A3DD`, and no `cfg` or `target_arch` anywhere in `tests/eval_1d.rs`. CI runs the tests in debug only. I also ran them in release locally (and under nightly), and the literal held.

**CI state of `d991e1a`:** run 47989430662, 13 of 13 checks pass, including `gate fuzz` (31m7s) and `gates self-test` (18m24s), which were still running when the builder stopped.

### Builder's claims and deviations, judged

- **The four equivalent survivors hold.** I tested them with second faults: NaN, `±inf`, `-0.0` input, subnormals, `f32::MAX` entries and `f` at 2^-25. `t > 1` against `>=` and the branch swap hold over every `x` bit pattern on six domains. The reordered terms and `- (b*-f)` hold over 400 million random inputs plus the edge grid, and differ only with two NaN operands, which `Lut1d` cannot produce.
- **The spec's reordered-terms claim was wrong.** The spec says the reordered lerp "fails the digest where it matters". It cannot fail: IEEE addition of non-NaN operands commutes bit for bit, including signed zeros and overflow. The builder is right. This is a finding for the ship reflection, not a punch item.
- **`lerp-plus-zero` and the re-pinned digest: confirmed.** The table has adjacent `-0.0` entries (channel 1, rows 3 and 4; channel 2 has `-1e-30` then `-0.0`), and `+ 0.0` on the result turns the digest red.
- **`map`'s merged branch `t.is_nan() || t < 0.0`: accepted.** It is equivalent to the spec's `t != t` form. Checked over every `x` bit pattern on six domains: 0 differences. The deny-level clippy lints reject the literal form, so the deviation is forced.
- **The `__test_support` wrappers `map` and `cell`: accepted.** They sit in the existing `#[doc(hidden)]` module, which `docs/api-contract.md` already declares unstable and outside the surface. They forward only; `lerp` has no wrapper. `crate::eval::{map, cell, lerp}` stay `pub(crate)` and `mod eval` is private.
- **Per-domain bound pinning: accepted, and stronger than one constant.** Each of the six figures plus the overall maximum is asserted by equality. A fault that changes only one domain or size range fails.
- **Fused-form mutants emulated in f64: accepted.** `f32::mul_add` needs `std` and is not in `core` at MSRV. The f64 product of two f32 values is exact, so the emulation differs from a true FMA only by double rounding in rare cases. Both of my fused lerp mutants and the f64 map were killed.
- **New required-check name: for the user.** `gate test (default, no default features, std) on aarch64` is a new check name. The x86_64 leg keeps its old name. Adding the new one to branch protection is the user's call.

### Other checks run

- `cargo test --locked` on the host passes. A clean `just gates` exits 0: fmt, clippy `-D warnings`, test ×3, msrv on rustc 1.90.0, nostd, wasm-build, wasm-test under wasmtime, deny and zero-deps. `eval_digest_is_pinned` was ok in all five test runs. I ran the gates again after an earlier run overlapped a mutant batch.
- `REQUIRE_ALL=1 ./ci/gates-selftest.sh`: 32 passed, 0 failed, 0 skipped.
- `gh pr checks 75`: 13 of 13 pass.

- `just validate` passes. `just decisions-index --check` passes (15 decisions).
- `git diff origin/main...d991e1a -- decisions/ Cargo.toml Cargo.lock` is empty: no decision edit and no dependency.
- **Test-before-implementation.** At `6710404`, `eval`, `map`, `cell` and `lerp` are stubs. All 10 `eval_1d` tests and all 8 `eval` unit tests fail against them (checked out to a scratch copy and run).
- **The reference** in `tests/eval_1d.rs` is written inline from DEC-006 and calls no library step. It compares 6 domains × 11 sizes × 1,600 = 105,600 inputs, including subnormals, `-0.0`, `lo.next_down()`, `hi.next_up()`, nodes ±1 ULP and random bit patterns. One note: its clamp has the same shape as `map`'s. It is still independent code: it caught every behavioural mutant except the two plain-subtraction cell mutants (sizes below 2 only) and the test-side mutants, and it was the only test to catch the f64 map and the `f = -0.0` normalization.
- **No `unsafe` and no panic path.** `eval` uses `.get()` with a commented, unreachable fallback, and the integer steps saturate.

### Cost self-report

- **Tokens (total):** 9,811,076 (floor: counted before the last commit).
- **Estimated USD:** null (no list rates at hand for the model that ran).
- **Duration (minutes):** about 45.
- **Source of the number:** transcript (`subagents/agent-ae7bef30461e8fecf.jsonl`, each `message.id` once, largest `output_tokens`, input + cache creation + cache read + output).

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The builder's deviations are judged above, and all are accepted.
- **Follow-up work identified:**
  - For SPEC-016's digest: a `lo = 0` table with `table[0] = -0.0` and a positive `table[1]`, so the `x = -0.0` path (`f = -0.0`) is in the cross-platform digest and not only in the reference.
  - For ship's reflection: the spec template's "Nearest wrong behaviour" should not claim that a reordered commutative operation fails a digest.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec's claim that reordered lerp terms fail the digest. The handoff flagged it, so it cost little.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. The clippy lints that shape `map` are in `Cargo.toml`, and the builder named them.
3. **If you did this task again, what would you do differently?**
   — Start the local gates only after the mutant runs finish. One mutant batch overlapped the first `just gates` run, so I ran the gates again on a clean tree.
4. **Which kind of context problem was the worst one above?**
   — accuracy
