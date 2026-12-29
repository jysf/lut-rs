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
  id: PATCH-005
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: ship  # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false
  verify_verdict: approved  # two line-wrap nits, fixed at ship, no second round
  verify_rounds: [approved, approved]
  priority: medium
  complexity: S                    # S | M  (an L fix is probably a spec, not a patch)

project:
  id: PROJ-002
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: lut-rs

agents:
  implementer: claude-sonnet-5-5  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5-5        # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-28

references:
  decisions: [DEC-006]             # DEC-006: no evaluation or output-bit change. No new DEC.

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      handoff: HANDOFF-110
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 2243995
      estimated_usd: 0.59
      duration_minutes: 13
      recorded_at: 2026-12-28
      notes: "re-summed by the orchestrator from the builder transcript (24 message ids, largest output_tokens each: input 50, cache creation 106,275 (all 5m), cache read 2,126,915, output 10,755) at claude-sonnet-5-5 list rates; duration from the harness (753,526 ms; the handback said about 35). Pushed at 678d164."
    - cycle: verify
      handoff: HANDOFF-111
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 4870656
      estimated_usd: 2.14
      duration_minutes: 15
      recorded_at: 2026-12-28
      notes: "re-summed by the orchestrator from the verifier transcript (43 message ids: input 86, cache creation 139,707 (all 5m), cache read 4,705,742, output 25,121) at claude-opus-5-5 list rates; duration from the harness (923,801 ms). The handback's 4,449,960 was a floor taken before its commit. Verdict APPROVED at b27bc96 (code at 678d164); 11 mutants, one equivalent residue (total_cmp is_le/is_ge); two line-wrap nits, no rework."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-28
      notes: "orchestrator ship session, main-loop, not separately metered. Includes the HANDOFF-111 nits (rule 1 rewrapped in the compare rustdoc and docs/api-contract.md), no second round."
  totals:
    tokens_total: 7114651
    estimated_usd: 2.73
    session_count: 3
---

# PATCH-005: compare symmetric when domain bounds differ only in the sign of zero

## Problem

`compare` (SPEC-038) promises that `compare(a, b)` and `compare(b, a)` are the same bit for bit. They are not when the two cubes' input domains have a bound that differs only in the sign of a zero.

- **Found by** the 24-hour fuzz run on `main` at `98b747c` (run 52396250210, `fuzz-long`, dispatched 2026-12-28): the `compose` target panicked 44 minutes into chunk 1 with `compare property failed: C2 compare(a, b) and compare(b, a) differ in bits`. The crashing input reproduces on aarch64 with `cargo +nightly-2026-07-11 fuzz run compose <file>` (the artifact is `crash-compose-1` on that run).
- **What differed:** every field but one coordinate of `worst`. Forward gave `worst = [0.0, -0.0, 0.0]`, backward `[0.0, 0.0, 0.0]`; `max`, `p99`, `max_combined`, `p99_combined` and `samples` were equal.
- **Cause:** with `opts.domain` unset, `compare` samples the union of the two input domains. `union` in `src/compare.rs` replaces a bound only when the other cube's is strictly smaller (`other_lo < *lo`) or strictly larger (`other_hi > *hi`). `-0.0 < 0.0` is false, so a `-0.0` against a `0.0` is a tie and the first cube's zero is kept. The union's lower corner, and so `worst` (rule 5's "domain's lower corner when every difference is 0", or any sample on that plane), takes its sign from the argument order.
- **Reachable from parsed files:** `DOMAIN_MIN 0 -0 0` parses to a green lower bound of `-0.0` (checked in the prototype). Built domains reach it too.
- **Why the tests missed it:** T2 (`compare_self_and_symmetry`, 316 pairs) and the digest pairs have no two cubes whose bounds differ only in a zero's sign. The test oracle in `tests/compare.rs` was written from rule 1, "the smaller lower bound and the larger upper bound", with the same `<` and `>`, so it agrees with the bug.
- **Not released:** `compare` is in CHANGELOG `[Unreleased]`; no published version has it.

## Fix

**Order the bounds with `f32::total_cmp`.** Every domain bound is finite, so `total_cmp` is numeric order with `-0.0` below `0.0`. The union's lower bound is then `-0.0` and its upper bound `0.0` whichever cube comes first. Every result where the two bounds were not a signed-zero tie is unchanged: the T2 count (316), the oracle count (400) and the pinned digest `0x313D070725260EE3` stay as they are (prototype, below). No evaluation, sample formula or output bit outside this case moves (DEC-006).

1. **`src/compare.rs`, `union`:**
   ```rust
   if other_lo.total_cmp(lo).is_lt() {
       *lo = other_lo;
   }
   if other_hi.total_cmp(hi).is_gt() {
       *hi = other_hi;
   }
   ```
   Its doc comment says why: in `total_cmp` order, `-0.0` below `0.0`, and that `<` and `>` let the first cube's zero win.
2. **The rule text,** rule 1 in the rustdoc of `compare` (`src/compare.rs`) and in `docs/api-contract.md` (the `compare` section, rule 1): "the smaller lower bound and the larger upper bound" gains ", with `-0.0` below `0.0`".
3. **The test oracle** in `tests/compare.rs` (`oracle`, the `None` arm) uses the same `total_cmp` comparisons, with a comment naming this patch. This is an edit to an existing test helper; list it in the handback (signal `disclose-test-edits`).

No new gate, recipe, flag, public API or error. The fuzz targets are unchanged: C2 in `fuzz/fuzz_targets/compose.rs` already checks the property and found the bug.

**The 24-hour run must be repeated.** The fix changes `src/`, so run 52396250210 cannot be SPEC-039's evidence whatever its other seven targets do. After this patch merges, the orchestrator dispatches a new full run on `main` (on the user's word), and SPEC-039's "release code" commit moves to that merge.

## Failing Tests

Write the test first and show it red on today's `src/compare.rs` before the fix.

- **`tests/compare.rs` — `compare_signed_zero_bounds` (T8).** Three pairs, both interpolations, 2 and 9 samples (12 cases):
  - a green lower bound of `-0.0` against `0.0`, built (`identity_over`), where every difference is 0, so `worst` must be `[0.0, -0.0, 0.0]` in both orders;
  - the same with the `-0.0` cube parsed from `DOMAIN_MIN 0 -0 0`, with an assertion that the parse kept the sign;
  - a green upper bound of `-0.0` against `0.0`, where only the top corner differs, so `worst` must be `[0.0, 0.0, 0.0]` in both orders.

  Each case asserts forward and backward bits equal, `worst`'s bits, and agreement with the oracle. It prints `COMPARE signed_zero=12`.

The test as prototyped (append after T7; it uses the file's existing helpers):

```rust
// ---- T8 (PATCH-005) -------------------------------------------------------------------------

/// A cube whose lower bound on green is `-0.0` against one whose bound is `0.0`, and the same
/// for an upper bound. `-0.0 < 0.0` is false, so a union written with `<` and `>` keeps the
/// first cube's zero and the two orders disagree. Found by the 24-hour fuzz run of `compose`
/// (run 52396250210, chunk 1).
#[test]
fn compare_signed_zero_bounds() {
    let neg = -0.0_f32;
    // Lower bound: every difference is 0, so `worst` is the union's lower corner.
    let a = identity_over([0.0, neg, 0.0], [1.0; 3]);
    let b = identity_over([0.0; 3], [1.0; 3]);
    // Upper bound: the top corner differs, so `worst` is the union's upper corner.
    let lut = Lut3d::bake(2, Domain::new([-1.0; 3], [0.0, neg, 0.0]).unwrap(), |c| c).unwrap();
    let c = d3(lut);
    let top = Lut3d::bake(2, Domain::new([-1.0; 3], [0.0; 3]).unwrap(), |c| c).unwrap();
    let d = d3(edited(&top, |i, e| if i == 7 { [0.5; 3] } else { e }));
    // A parsed table reaches it too: `-0` keeps its sign.
    let text = "LUT_3D_SIZE 2\nDOMAIN_MIN 0 -0 0\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    let parsed = lut_rs::parse(text.as_bytes(), &lut_rs::ParseOptions::default())
        .unwrap()
        .cube;
    assert_eq!(input_domain(&parsed).lo()[1].to_bits(), neg.to_bits());

    let mut cases = 0;
    for (x, y, want) in [
        (&a, &b, [0.0, neg, 0.0]),
        (&parsed, &b, [0.0, neg, 0.0]),
        (&c, &d, [0.0; 3]),
    ] {
        for interp in INTERPS {
            for samples in [2_u16, 9] {
                let forward = compare(x, y, &opts(samples, interp)).unwrap();
                let backward = compare(y, x, &opts(samples, interp)).unwrap();
                assert_eq!(bits(&forward), bits(&backward), "{interp:?} {samples}");
                assert_eq!(
                    forward.worst.map(f32::to_bits),
                    want.map(f32::to_bits),
                    "{interp:?}"
                );
                assert_eq!(
                    bits(&forward),
                    oracle(x, y, samples, interp, None),
                    "{interp:?}"
                );
                cases += 1;
            }
        }
    }
    println!("COMPARE signed_zero={cases}");
    assert_eq!(cases, 12);
}
```

**Prototype** (a scratch copy of `main` at `98b747c`, 2026-12-28, aarch64):
- Before the fix: T8 fails at its first case, `Trilinear 2`, forward `worst[1]` bits `0x80000000`, backward `0`.
- After the fix: `tests/compare.rs` 8 passed; `COMPARE signed_zero=12`, `symmetric=316`, `oracle=400`, `digest = 0x313D070725260EE3`. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` clean. The fuzz crash input runs clean against the fixed code (`cargo +nightly-2026-07-11 fuzz run compose <file>`, 2 ms).

**Margin mutants,** each a scratch change that T8 must catch (all four were caught in the prototype; re-run them):

| Mutant | Caught by |
|---|---|
| the lower bound fixed, the upper bound left with `>` | T8, the upper-bound pair |
| the upper bound fixed, the lower bound left with `<` | T8, the lower-bound pairs |
| zeros normalised to `+0.0` after the union (`*v += 0.0`), which is symmetric but changes `worst` | T8, the `worst` assertion on `[0.0, -0.0, 0.0]` |
| ties going to the second cube (`<=` and `>=`) | T8, forward against backward |

## Out of Scope

- Any change to evaluation, the sample formula (rule 2), the difference (rule 3) or the p99 (rule 6).
- An explicit `opts.domain`: it is used as given in both orders, so it is already symmetric.
- The fuzz targets, including the SPEC-038 tidies (the C3 per-cube check and the `figures.clone()` in `fuzz/fuzz_targets/compose.rs`), which stay deferred.
- SPEC-039's files; the orchestrator updates SPEC-039's release commit after this patch merges.
- The CHANGELOG and signals: those are ship.

## Verification (independent — KEPT)

Run in a separate session from the patch pass.

- `just gates` passes, including wasm-test (T8 under wasmtime) and msrv.
- `cargo test --all-features` passes; `tests/compare.rs` prints `signed_zero=12`, `symmetric=316`, `oracle=400` and the unchanged digest in debug, release and wasm32.
- The crash input from run 52396250210 (`gh run download 52396250210 -n crash-compose-1`, into a new empty directory) runs clean through `cargo +nightly-2026-07-11 fuzz run compose <file>`, and `compose` runs 60 s clean from an empty corpus. With `LUT_RS_FUZZ_FAULT=compare` it still fails C2.
- **Adversarial:** re-run the four margin mutants. Then look for another order dependence in `compare` with `opts.domain` unset: a bound pair other than signed zeros that ties, a `worst` update or a difference that depends on which cube is `a`. Say for each whether it can occur.
- **Text against code:** rule 1 in the rustdoc, in `docs/api-contract.md` and in the oracle say the same thing.
- **Output:** ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

*Filled at the end of the patch pass, before verify.*

- **Branch / PR:** `patch/patch-005` (PR not opened; ship opens it)
- **Fix summary:** `union` in `src/compare.rs` orders bounds with `f32::total_cmp`, so `-0.0` is below `0.0` in either argument order. Rule 1 says so in the rustdoc and in `docs/api-contract.md`; the test oracle uses the same comparisons. T8 `compare_signed_zero_bounds` (12 cases) was red before the fix (Trilinear 2, forward `worst[1]` bits `0x80000000`, backward `0`) and is green after. The crash input of run 52396250210 runs clean through `compose`. Margin mutants all caught by T8.
- **New decision emitted:** none
- **Reflection (1 line):** The prototype transcribed cleanly; the fourth mutant is only a real mutant with plain `<=`/`>=`, since `total_cmp` leaves no tie but identical bits.
- **Defect-catch-stage:** ship (the pre-release 24-hour fuzz run, after SPEC-038's build and verify passed it)

## Ship

- **CHANGELOG:** no `Fixed` entry. `compare` has never been released, so there is no shipped behaviour for a user to see change; the `[Unreleased]` entry's claim that `compare(a, b)` equals `compare(b, a)` bit for bit becomes true. SPEC-039 rewrites the section for 0.2.0.
- **Signals:** record the lesson (a property test's corpus needs a pair that differs only in a zero's sign wherever a rule says "smaller" or "larger"; an oracle written from such a rule shares the bug) in `guidance/signals.yaml`, or add it as evidence to an existing signed-zero signal if one fits.
- **Cost:** append the cost sessions (patch and verify metered; ship null-with-note), compute `cost.totals`, run `just cost-audit`.
- **Advance and archive:** `just advance-cycle PATCH-005 ship`, then `just archive-patch PATCH-005`.
- **Then:** the orchestrator updates SPEC-039's release commit and, on the user's word, dispatches the new 24-hour run on `main`.
