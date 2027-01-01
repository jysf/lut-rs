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
  id: PATCH-006
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: ship  # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false
  verify_verdict: punch-list  # text and tests only; fixed by the orchestrator, no third round
  verify_rounds: [punch-list, punch-list]
  priority: medium
  complexity: M

project:
  id: PROJ-002
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: lut-rs

agents:
  implementer: claude-sonnet-5-6  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5-6        # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-31

references:
  decisions: [DEC-006]             # no evaluation or output-bit change. No new DEC.

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      handoff: HANDOFF-113
      agent: claude-sonnet-5-6
      interface: claude-code
      basis: transcript
      tokens_total: 3902388
      estimated_usd: 1.14
      duration_minutes: 24
      recorded_at: 2026-12-31
      notes: "re-summed by the orchestrator from the builder transcript (28 message ids) at claude-sonnet-5-6 list rates. Pushed at 71b587d."
    - cycle: verify
      handoff: HANDOFF-114
      agent: claude-opus-5-6
      interface: claude-code
      basis: transcript
      tokens_total: 2418170
      estimated_usd: 2.15
      duration_minutes: 12
      recorded_at: 2026-12-31
      notes: "re-summed by the orchestrator from the verifier transcript (16 message ids) at claude-opus-5-6 list rates. Punch list at 71b587d: four missing test cases and one doc sentence, no code fault; fixed by the orchestrator in b67661e."
    - cycle: verify
      handoff: HANDOFF-115
      agent: claude-opus-5-6
      interface: claude-code
      basis: transcript
      tokens_total: 912599
      estimated_usd: 1.17
      duration_minutes: 3
      recorded_at: 2026-12-31
      notes: "re-check, re-summed by the orchestrator from the verifier transcript (8 message ids) at claude-opus-5-6 list rates. Punch list at b67661e: F1 to F4 closed, two doc sentences wrong; both corrected by the orchestrator in 11eff04, no third round."
    - cycle: ship
      agent: claude-opus-5-6
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-31
      notes: "orchestrator ship session, main-loop, not separately metered. Includes the punch list fixes (b67661e) and the two doc sentences (11eff04)."
  totals:
    tokens_total: 7233157
    estimated_usd: 4.46
    session_count: 4
---

# PATCH-006: compare sees every table node

## Problem

`compare` in 0.2.0 can report a maximum of exactly 0 for two tables that differ. It samples a grid of at most 129 points per axis, so an entry of a finer table can fall between samples. Reported by a downstream user on 2026-12-31 and reproduced on the published 0.2.0.

- **Repro:** `Lut1d::identity(65536)` against a copy with entry 30,001 set to `[0.0; 3]`. `max` is `[0.0; 3]` at 68 and at 129 samples, although `canonical_bytes` differs.
- **How often one wrong entry gives 0** (0.2.0, aarch64; 100 places per 1D size, 40 random places per 3D size):

  | Table | 68 samples | 129 samples |
  |---|---|---|
  | 1D, 33 to 129 | 0 | 0 |
  | 1D, 256 | 48 | 0 |
  | 1D, 1,024 | 86 | 74 |
  | 1D, 4,096 | 96 | 92 |
  | 1D, 65,536 | 98 | 98 |
  | 3D, 33 and 65 | 0 | 0 |
  | 3D, 129 | 20 | 0 |
  | 3D, 256 | 40 | 15 |

- **Smaller tables lose size, not sight:** in a 65-point 3D table an entry off by 1.0 was reported as low as 0.34 at the default (8 places).
- **Why it matters:** the README and the contract offer `compare` as the gate for a re-exported table, and neither states this limit.
- **A wrong sentence in the docs.** The rustdoc, `docs/api-contract.md` and the CHANGELOG say a look baked at 17 and at 33 points agrees exactly over 17, 33, 65 and 129 samples and differs by 0.0445 over 38, 68 or 97. On 0.2.0 only 17 samples gives 0. The maxima are 0.0466 at 33, 65, 97 and 129, 0.0403 at 38 and 0.0445 at 68.
- **An unclear sentence.** The README and crate docs say "NaN maps to 0" of an input. That 0 is the position in the domain, so the input reads as the domain minimum, as the per-table docs say. The code is right.

## Fix

**The grid stays, and the tables' own nodes are added to the maxima.** Rule 7, new:

> 7. Both cubes are also evaluated at every node of each cube's first table (the one an input meets first: the 1D table, the 3D table, or the shaper), each coordinate clamped to the sampled box. A 1D table's channels are independent, so its node `k` is one point, node `k` of all three channels. These points count for `max`, `max_combined` and `worst`. They do not count for the p99 figures or `samples`.

Rule 5's `worst` becomes the lowest point, by blue, then green, then red in `total_cmp` order, where the combined difference reaches `max_combined`. On the grid that is the first point in sample order, as before. It must not depend on visiting order, because the tables' nodes are visited `a` first and symmetry would break on a tie.

**What it guarantees, and what it does not** (state both in the docs):
- Two `D1` cubes of any sizes and domains: the difference is piecewise linear with its corners at the nodes, so `max` is the true maximum over the sampled box, up to rounding.
- Two `D3` cubes with the same size and domain: the difference at any point is a weighted mean of the differences at the nodes, so the same holds over the whole input domain. With an explicit box the nodes outside it are clamped to its surface, so the maximum inside a cell the box cuts is only sampled.
- `D3` cubes of different sizes or domains, a `D1` against a `D3`, and any shaped cube: a sampled maximum, as before, with more points. The nodes of a shaped cube's 3D table are not visited, since that needs the shaper's inverse.
- To check that two tables are identical, compare `canonical_bytes`.

**What changes for a caller.** No signature, option or error changes. `max` and `max_combined` can only rise, `worst` can move, and p99 and `samples` are bit for bit as before. A caller who gates on `max` may see a pair fail that used to pass; the CHANGELOG says so.

**Cost** (release, Apple M4 Pro, 7 runs, default options, two identical-size `D3` tables): 17 points 5.8 to 5.9 ms (was 5.2 to 5.4), 33 points 6.2 to 6.6 (5.3 to 5.4), 65 points 10.1 to 10.4 (5.2 to 5.4), 129 points 39 to 41 (5.3 to 5.6), 256 points 276 to 282 (7.2 to 7.5). Two 65,536-entry `D1` tables: 4.7 to 5.0 (3.4 to 3.6). Two large tables of different sizes cost both passes. The extra memory is one axis list, at most 786 KB.

**Files:**
1. `src/compare.rs`: the diff below, plus rules 5 and 7, the "Why 68 samples" and "Cost" paragraphs of the rustdoc.
2. `docs/api-contract.md`, the `compare` section: the same rules, the guarantee list, the corrected 17-against-33 figures, and "Size and time". Re-measure the "33-point corpus table with its own 17-point resample" sentence or remove it. The p99 example (9.216 and 7.180) does not move.
3. `README.md`, the Compare bullet: say the maximum also covers every node of each cube's first table, and that `canonical_bytes` is the identity check.
4. `README.md` and `src/lib.rs`, "Domain mapping": "a NaN input reads as the domain minimum".
5. `tests/compare.rs`: the diff below.

**Not a new DEC.** No evaluation rule changes: DEC-006's line on NaN is about `t` and is correct. If the builder finds a numeric choice this file does not settle, stop and ask.

## Failing Tests

Write the tests first and show them red on today's `src/compare.rs`. On 0.2.0's code five tests fail: `compare_sees_every_table_node`, `compare_matches_oracle`, `compare_red_pairs`, `compare_signed_zero_bounds` and `compare_digest`.

- **`compare_sees_every_table_node` (T9, new), 10 cases,** each in both orders: the repro at 68 and 129 samples; one entry per channel at different places; a 2-point table against the 65,536-entry one; the same size over different domains; a shaper entry; an off-diagonal 3D entry in both interpolations; an explicit box with the entry inside, and one with it outside. Each checks `max`, `samples`, a p99 near 0, and that evaluating at `worst` gives `max_combined`. Prints `COMPARE nodes=10`.
- **Edits to existing tests** (list them in the handback):
  - the oracle gains rule 7 and the order-free rule 5, written out from the text;
  - T3: a 17-sample grid over the 17 and 33-point looks now has p99 0 and a maximum above 0.04;
  - T8: the third pair's `worst` is now `[0.0, -0.0, 0.0]`, and a pair of `D1` cubes is added because the third pair no longer sees the upper bound's sign; `signed_zero` goes from 12 to 16;
  - T7: the digest becomes `0x28E6E9505218C3CD`.

**Prototype** (a scratch copy of `main` at `d2805fc`, 2026-12-31): 9 tests pass in release, debug and wasm32-wasip1 with that digest on aarch64 and wasm32; x86_64 is CI's to confirm. `symmetric=316` and `oracle=400` hold. Clippy with `-D warnings` and `cargo fmt --check` are clean. The `compose` fuzz target ran 41 s clean (172,617 runs, C1 to C5 unchanged). The full debug test file took about 13 s with other jobs running, against about 2.5 s for the old code; most of it is the oracle.

**Mutants.** All were caught in the prototype; re-run them:

| Mutant | Caught by |
|---|---|
| only `a`'s nodes | T2, T3, T7, T8, T9, oracle |
| shaper nodes left out | T7, T9, oracle |
| nodes not clamped to the box | T9, oracle |
| nodes skipped when `domain` is given | T9, oracle |
| ties go to the first point visited | T8, oracle |
| ties go to the highest point | T2, T5, T6, T7, T8, oracle |
| order by red first | T6, T7, oracle |
| node differences counted in the p99 | T3, T7, T8, oracle |
| "same nodes" ignores the size | T2, T3, T7, T9, oracle |
| "same nodes" ignores the domain | T7, T8, T9, oracle |
| only the diagonal of a 3D table | T7, T9, oracle |
| nodes of an axis one point short in a 1D table | T9, oracle |
| `worst` not updated by nodes | T7, T8, T9, oracle |
| the union's lower bound with `<` | T8 |
| the union's upper bound with `>` | T8 |

## Out of Scope

- A new option, field or figure (an "identical" flag, an entry count). That would be a feature and needs a spec.
- Visiting a shaped cube's 3D nodes, and finding the exact maximum for 3D tables of different sizes.
- `samples` above 129, or a different default.
- Making the 256-point case faster. It is recorded, not gated.
- The released 0.2.0 section of the CHANGELOG. The `Fixed` entry carries the correction.
- The cleanup patch recorded in the PROJ-002 roadmap, and the 0.2.1 release itself.

## Verification (independent — KEPT)

Run in a separate session from the patch pass.

- `just gates` passes, including wasm-test and msrv; `tests/compare.rs` prints `nodes=10`, `signed_zero=16`, `symmetric=316`, `oracle=400` and the pinned digest in debug, release and wasm32.
- Re-run every mutant above, then look for one the tests miss.
- Check the two guarantees with a test of your own: random `D1` pairs of different sizes and domains, and `D3` pairs of one size, against a dense random sample. No sampled difference may exceed `max` by more than rounding.
- Look for an order dependence in `worst`: ties between nodes of different tables, signed zeros in domains and in an explicit box, and infinite differences.
- Confirm p99 and `samples` have the same bits as 0.2.0 on the corpus pairs.
- `compose` fuzz runs 60 s clean, and `LUT_RS_FUZZ_FAULT=compare` still fails C2.
- **Text against code:** the rules agree in the rustdoc, `docs/api-contract.md` and the oracle. No claim says the maximum is exact for a case the list above calls sampled.
- **Output:** ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

*Filled at the end of the patch pass, before verify.*

- **Branch / PR:** `patch/patch-006`; the PR is opened at ship.
- **Fix summary:** rule 7 and the order-free rule 5 in `src/compare.rs`, both prototype diffs applied unchanged; rustdoc, `docs/api-contract.md`, `README.md` and `src/lib.rs` rewritten to match. The five named tests were red before the fix; 9 pass after it in debug, release and wasm32 with digest `0x28E6E9505218C3CD`. All 15 mutants are caught.
  - The 17-against-33 look on the new code: maximum 0.0466 at 2, 17, 33, 38, 65, 68, 97 and 129 samples; p99 0 at 17, 0.0445 at 68. The reason given for 68 now rests on the p99 and the sampled maxima.
  - The corpus resample sentence is removed: the only 33-point 3D corpus table is `identity_33`, which shows nothing about the gate.
  - Beyond the patch's file list: the Compare bullet in `src/lib.rs`, and the guarantee list is limited to tables whose evaluation does not overflow (a built table near `f32::MAX` can).
- **New decision emitted:** none
- **Reflection (1 line):** a doc line that starts with a bracketed link and a colon is read as a link definition, and only the `docs` gate caught it.
- **Defect-catch-stage:** escaped (reported by a downstream user of 0.2.0)

### Punch list fixes (after the verify of 2026-12-31, HANDOFF-114)

Tests and doc text only; the code of `src/compare.rs` is as verified at `71b587d`.

- **F1:** T9 gains two 1,024-entry tables with the same upper and a different lower domain bound.
- **F4:** T9 gains a wrong entry in a 129-point 3D table. `nodes` goes from 10 to 12.
- **F2, F3:** new T10 `compare_node_ties`, prints `COMPARE ties=4`: a tie decided by red, and a `-0.0` lower bound clamped to an explicit box, each in both interpolations and both orders.
- **F5:** the `D1` guarantee in the rustdoc and the contract now names the rounding (the node's `f32` coordinate), its size over [0, 1] and the case where it matters. The re-check (HANDOFF-115) found two faults in the first wording, both confirmed and corrected in the docs: 0.0011 was a sampled value given as a bound (0.0039 is reachable), and the [1000, 1001] example left out its third entry.
- **Older sentence:** the default grid shares interior nodes with tables of `67 k + 1` points (68, 135, 202, 269 and so on), not only 68, 135 and 202.
- **Checks:** F1 to F4 as mutants are each caught by the new cases; the 15 mutants above are still caught; `just gates` passes; `tests/compare.rs` passes 10 of 10 in debug, release and wasm32 with `nodes=12`, `signed_zero=16`, `ties=4`, `symmetric=316`, `oracle=400` and the same digest.

## Ship

- **CHANGELOG `[Unreleased]`, `Fixed`:** `compare` could report 0 for a wrong entry in a table finer than its grid; the maxima now cover each cube's first-table nodes, so `max` can be higher than in 0.2.0; the 17-against-33 sentence was wrong; the NaN wording.
- **Signals:** record the lesson (a sampled check offered as a gate needs a test with a single wrong entry in the largest accepted table) in `guidance/signals.yaml`.
- **Cost:** append the sessions, compute `cost.totals`, run `just cost-audit`.
- **Advance and archive:** `just advance-cycle PATCH-006 ship`, then `just archive-patch PATCH-006`.
- **Then:** a 0.2.1 release, on the user's word. Its spec decides what fuzz evidence a `compare`-only change needs.

## Prototype diffs

`src/compare.rs` (the rustdoc text is still to write):

```diff
@@ -6,7 +6,7 @@ use core::fmt;

 use crate::error::DomainError;
 use crate::eval::Interp;
-use crate::model::{Body, Cube, Domain, axis};
+use crate::model::{Body, Cube, Domain, Lut1d, Lut3d, axis};

 /// What [`compare`] samples and how it evaluates.
 ///
@@ -184,50 +184,155 @@ pub fn compare(a: &Cube, b: &Cube, opts: &CompareOptions) -> Result<Comparison,
     ];
     let mut combined: Vec<f32> = Vec::with_capacity(capacity);

-    let mut max = [0.0_f32; 3];
-    let mut max_combined = 0.0_f32;
-    let mut worst = domain.lo();
+    let mut top = Top {
+        max: [0.0; 3],
+        combined: 0.0,
+        worst: domain.lo(),
+    };
     for blue in &nodes {
         for green in &nodes {
             for red in &nodes {
                 let point = [red[0], green[1], blue[2]];
-                let x = a.eval(point, opts.interp);
-                let y = b.eval(point, opts.interp);
-                let mut largest = 0.0_f32;
-                for ((list, top), (&x, &y)) in channels
-                    .iter_mut()
-                    .zip(max.iter_mut())
-                    .zip(x.iter().zip(y.iter()))
-                {
-                    let d = difference(x, y);
+                let (each, largest) = differences(a, b, point, opts.interp);
+                for (list, d) in channels.iter_mut().zip(each) {
                     list.push(d);
-                    if d > *top {
-                        *top = d;
-                    }
-                    if d > largest {
-                        largest = d;
-                    }
                 }
                 combined.push(largest);
-                if largest > max_combined {
-                    max_combined = largest;
-                    worst = point;
-                }
+                top.visit(point, each, largest);
             }
         }
     }

+    // Rule 7: the tables' own nodes, which the grid steps over in a table finer than it.
+    let mut at_node = |point: [f32; 3]| {
+        let point = clamp_to(&domain, point);
+        let (each, largest) = differences(a, b, point, opts.interp);
+        top.visit(point, each, largest);
+    };
+    for_each_node(a, &mut at_node);
+    if !same_nodes(a, b) {
+        for_each_node(b, &mut at_node);
+    }
+
     let [red, green, blue] = &mut channels;
     Ok(Comparison {
-        max,
+        max: top.max,
         p99: [p99(red), p99(green), p99(blue)],
-        max_combined,
+        max_combined: top.combined,
         p99_combined: p99(&mut combined),
-        worst,
+        worst: top.worst,
         samples: total,
     })
 }

+/// The running maxima (rule 5).
+struct Top {
+    max: [f32; 3],
+    combined: f32,
+    worst: [f32; 3],
+}
+
+impl Top {
+    /// Takes one point. A tie for the largest combined difference goes to the lower point, blue
+    /// first, then green, then red: that is the grid's own order, and it does not depend on which
+    /// cube is `a`, although the order the tables' nodes are visited in does.
+    fn visit(&mut self, point: [f32; 3], each: [f32; 3], largest: f32) {
+        for (top, d) in self.max.iter_mut().zip(each) {
+            if d > *top {
+                *top = d;
+            }
+        }
+        let tie = largest.to_bits() == self.combined.to_bits();
+        if largest > self.combined || (tie && is_before(point, self.worst)) {
+            self.combined = largest;
+            self.worst = point;
+        }
+    }
+}
+
+/// Whether `p` is below `q`, blue first, then green, then red, in `total_cmp` order.
+fn is_before([pr, pg, pb]: [f32; 3], [qr, qg, qb]: [f32; 3]) -> bool {
+    pb.total_cmp(&qb)
+        .then(pg.total_cmp(&qg))
+        .then(pr.total_cmp(&qr))
+        .is_lt()
+}
+
+/// Rules 3 and 4 at one point: the difference in each channel, and the largest of them.
+fn differences(a: &Cube, b: &Cube, point: [f32; 3], interp: Interp) -> ([f32; 3], f32) {
+    let [xr, xg, xb] = a.eval(point, interp);
+    let [yr, yg, yb] = b.eval(point, interp);
+    let each = [difference(xr, yr), difference(xg, yg), difference(xb, yb)];
+    let mut largest = 0.0_f32;
+    for d in each {
+        if d > largest {
+            largest = d;
+        }
+    }
+    (each, largest)
+}
+
+/// The table an input meets first, whose nodes rule 7 visits.
+enum First<'c> {
+    OneD(&'c Lut1d),
+    ThreeD(&'c Lut3d),
+}
+
+fn first_table(cube: &Cube) -> First<'_> {
+    match &cube.body {
+        Body::D1(lut) => First::OneD(lut),
+        Body::D3(lut) => First::ThreeD(lut),
+        Body::Shaped { shaper, .. } => First::OneD(shaper),
+    }
+}
+
+/// Calls `visit` at each node of the cube's first table. A 1D table's channels are independent, so
+/// node `k` of all three at once covers every entry in `N` points; a 3D table has `N^3`.
+fn for_each_node(cube: &Cube, visit: &mut impl FnMut([f32; 3])) {
+    match first_table(cube) {
+        First::OneD(lut) => {
+            for node in axis(&lut.domain(), lut.size()) {
+                visit(node);
+            }
+        }
+        First::ThreeD(lut) => {
+            let nodes = axis(&lut.domain(), u32::from(lut.size()));
+            for blue in &nodes {
+                for green in &nodes {
+                    for red in &nodes {
+                        visit([red[0], green[1], blue[2]]);
+                    }
+                }
+            }
+        }
+    }
+}
+
+/// Whether the two cubes' first tables have the same nodes, so one pass covers both. It only saves
+/// time: visiting them twice gives the same result.
+fn same_nodes(a: &Cube, b: &Cube) -> bool {
+    let same_size = match (first_table(a), first_table(b)) {
+        (First::OneD(x), First::OneD(y)) => x.size() == y.size(),
+        (First::ThreeD(x), First::ThreeD(y)) => x.size() == y.size(),
+        _ => false,
+    };
+    let bits = |d: Domain| (d.lo().map(f32::to_bits), d.hi().map(f32::to_bits));
+    same_size && bits(input_domain(a)) == bits(input_domain(b))
+}
+
+/// `point` moved to the nearest point of the sampled box, channel by channel. `total_cmp`, as in
+/// [`union`], so no point is below the box's lower corner in the order [`is_before`] uses.
+fn clamp_to(domain: &Domain, mut point: [f32; 3]) -> [f32; 3] {
+    for ((x, lo), hi) in point.iter_mut().zip(domain.lo()).zip(domain.hi()) {
+        if x.total_cmp(&lo).is_lt() {
+            *x = lo;
+        } else if x.total_cmp(&hi).is_gt() {
+            *x = hi;
+        }
+    }
+    point
+}
+
 /// The input domain: the table's for a `D1` or `D3`, the shaper's for a `Shaped` body.
 fn input_domain(cube: &Cube) -> Domain {
     match &cube.body {
```

`tests/compare.rs`:

```diff
@@ -147,6 +147,41 @@ fn bits(c: &Comparison) -> Vec<u32> {
     out
 }

+/// The nodes of the table an input meets first, from DEC-006's node formula written out: a 1D
+/// table (or a shaper) gives node `k` of all three channels at once, a 3D table every combination.
+fn first_table_nodes(cube: &Cube) -> Vec<[f32; 3]> {
+    let (size, one_d) = match &cube.body {
+        Body::D1(lut) => (lut.size(), true),
+        Body::Shaped { shaper, .. } => (shaper.size(), true),
+        Body::D3(lut) => (u32::from(lut.size()), false),
+    };
+    let (lo, hi) = (input_domain(cube).lo(), input_domain(cube).hi());
+    let at = |k: u32, c: usize| {
+        if k == 0 {
+            lo[c]
+        } else if k == size - 1 {
+            hi[c]
+        } else {
+            lo[c] + (hi[c] - lo[c]) * (k as f32 / (size - 1) as f32)
+        }
+    };
+    let mut out = Vec::new();
+    if one_d {
+        for k in 0..size {
+            out.push([at(k, 0), at(k, 1), at(k, 2)]);
+        }
+    } else {
+        for b in 0..size {
+            for g in 0..size {
+                for r in 0..size {
+                    out.push([at(r, 0), at(g, 1), at(b, 2)]);
+                }
+            }
+        }
+    }
+    out
+}
+
 fn oracle(a: &Cube, b: &Cube, n: u16, interp: Interp, domain: Option<Domain>) -> Vec<u32> {
     // Rule 1: the explicit domain, or the union of the two input domains.
     let (lo, hi) = match domain {
@@ -230,18 +265,67 @@ fn oracle(a: &Cube, b: &Cube, n: u16, interp: Interp, domain: Option<Domain>) ->
             .copied()
             .fold(0.0_f32, |m, v| if v > m { v } else { m })
     };
+    let p99s = [
+        p99(&diffs[0]),
+        p99(&diffs[1]),
+        p99(&diffs[2]),
+        p99(&combined),
+    ];
+    // Rule 7 (PATCH-006): the nodes of each cube's first table, both cubes' every time, clamped to
+    // the box. They count for the maxima and `worst` only, so the p99s are taken above.
+    for cube in [a, b] {
+        for node in first_table_nodes(cube) {
+            let mut p = node;
+            for c in 0..3 {
+                if p[c].total_cmp(&lo[c]).is_lt() {
+                    p[c] = lo[c];
+                } else if p[c].total_cmp(&hi[c]).is_gt() {
+                    p[c] = hi[c];
+                }
+            }
+            let (x, y) = (a.eval(p, interp), b.eval(p, interp));
+            let mut worst_channel = 0.0_f32;
+            for c in 0..3 {
+                let d = if x[c].to_bits() == y[c].to_bits() {
+                    0.0
+                } else {
+                    let d = (x[c] - y[c]).abs();
+                    if d.is_nan() { f32::INFINITY } else { d }
+                };
+                diffs[c].push(d);
+                if d > worst_channel {
+                    worst_channel = d;
+                }
+            }
+            combined.push(worst_channel);
+            points.push(p);
+        }
+    }
     let max_combined = max(&combined);
-    // Rule 5: the first point at the largest combined difference.
-    let at = combined
-        .iter()
-        .position(|c| c.to_bits() == max_combined.to_bits())
-        .unwrap();
+    // Rule 5: the lowest point, by blue, then green, then red, at the largest combined difference;
+    // the lower corner when every difference is 0.
+    let worst = if max_combined == 0.0 {
+        lo
+    } else {
+        let mut at: Vec<[f32; 3]> = points
+            .iter()
+            .zip(&combined)
+            .filter(|(_, c)| c.to_bits() == max_combined.to_bits())
+            .map(|(p, _)| *p)
+            .collect();
+        at.sort_by(|p, q| {
+            p[2].total_cmp(&q[2])
+                .then(p[1].total_cmp(&q[1]))
+                .then(p[0].total_cmp(&q[0]))
+        });
+        at[0]
+    };
     let mut out = Vec::new();
     out.extend(diffs.iter().map(|d| max(d).to_bits()));
-    out.extend(diffs.iter().map(|d| p99(d).to_bits()));
+    out.extend(p99s[..3].iter().map(|v| v.to_bits()));
     out.push(max_combined.to_bits());
-    out.push(p99(&combined).to_bits());
-    out.extend(points[at].iter().map(|v| v.to_bits()));
+    out.push(p99s[3].to_bits());
+    out.extend(worst.iter().map(|v| v.to_bits()));
     out.push(total as u32);
     out
 }
@@ -356,10 +440,13 @@ fn compare_red_pairs() {
     assert_eq!(c.max_combined, c.max[1]);
     assert_eq!(c.p99_combined, c.p99[1]);

-    // Between nodes only: the 17-point table against its own look baked at 33.
+    // Between nodes only: the 17-point table against its own look baked at 33. A 17-sample grid
+    // lands on the shared nodes, so the p99 is 0; the 33-point table's own nodes give the maximum
+    // (rule 7, PATCH-006).
     let finer = d3(look(33));
     let on_nodes = compare(&a, &finer, &opts(17, Interp::Tetrahedral)).unwrap();
-    assert_eq!(on_nodes.max_combined, 0.0);
+    assert_eq!(on_nodes.p99_combined, 0.0);
+    assert!(on_nodes.max_combined > 0.04, "{}", on_nodes.max_combined);
     let between = compare(&a, &finer, &defaults).unwrap();
     assert!(
         between.max_combined > 1e-4,
@@ -507,7 +594,7 @@ fn compare_non_finite() {

 /// The pinned FNV-1a 64 hash of every neighbouring corpus pair's comparison. One literal for
 /// every platform: a mismatch anywhere is a contract failure.
-const DIGEST: u64 = 0x313D_0707_2526_0EE3;
+const DIGEST: u64 = 0x28E6_E950_5218_C3CD;

 #[test]
 fn compare_digest() {
@@ -551,6 +638,14 @@ fn compare_signed_zero_bounds() {
     let c = d3(lut);
     let top = Lut3d::bake(2, Domain::new([-1.0; 3], [0.0; 3]).unwrap(), |c| c).unwrap();
     let d = d3(edited(&top, |i, e| if i == 7 { [0.5; 3] } else { e }));
+    // Two 1D tables that differ in green's last entry: the lowest point that shows it is off the
+    // diagonal, so only the grid has it, and its green is the union's upper bound (PATCH-006).
+    let line = |hi: f32, last: f32| {
+        let domain = Domain::new([-1.0; 3], [0.0, hi, 0.0]).unwrap();
+        let table = Box::new([[0.0; 3], [0.0, last, 0.0]]);
+        Cube::new(Body::D1(Lut1d::from_table(2, domain, table).unwrap()))
+    };
+    let (e, f) = (line(neg, 1.0), line(0.0, 0.5));
     // A parsed table reaches it too: `-0` keeps its sign.
     let text = "LUT_3D_SIZE 2\nDOMAIN_MIN 0 -0 0\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
     let parsed = lut_rs::parse(text.as_bytes(), &lut_rs::ParseOptions::default())
@@ -562,7 +657,9 @@ fn compare_signed_zero_bounds() {
     for (x, y, want) in [
         (&a, &b, [0.0, neg, 0.0]),
         (&parsed, &b, [0.0, neg, 0.0]),
-        (&c, &d, [0.0; 3]),
+        // The `-0.0` cube's own corner node is the lowest of the tied points.
+        (&c, &d, [0.0, neg, 0.0]),
+        (&e, &f, [-1.0, 0.0, -1.0]),
     ] {
         for interp in INTERPS {
             for samples in [2_u16, 9] {
@@ -584,5 +681,110 @@ fn compare_signed_zero_bounds() {
         }
     }
     println!("COMPARE signed_zero={cases}");
-    assert_eq!(cases, 12);
+    assert_eq!(cases, 16);
+}
+
+// ---- T9 (PATCH-006) -------------------------------------------------------------------------
+
+fn ramp(size: u32, domain: Domain, edit: impl Fn(u32, [f32; 3]) -> [f32; 3]) -> Lut1d {
+    let table: Vec<[f32; 3]> = (0..size)
+        .map(|i| edit(i, [i as f32 / (size - 1) as f32; 3]))
+        .collect();
+    Lut1d::from_table(size, domain, table.into_boxed_slice()).unwrap()
+}
+
+fn d1(lut: Lut1d) -> Cube {
+    Cube::new(Body::D1(lut))
+}
+
+/// One wrong entry in a table finer than the grid. In 0.2.0 each of these reported a maximum of 0
+/// or a fraction of the real one, because no sample was near the entry.
+#[test]
+fn compare_sees_every_table_node() {
+    let mut cases = 0;
+    let mut check = |a: &Cube, b: &Cube, options: &CompareOptions, want: [f32; 3], what: &str| {
+        let forward = compare(a, b, options).unwrap();
+        let backward = compare(b, a, options).unwrap();
+        assert_eq!(bits(&forward), bits(&backward), "{what}");
+        for (got, want) in forward.max.iter().zip(want) {
+            assert!((got - want).abs() < 1e-3, "{what}: {got} for {want}");
+        }
+        // The nodes count for the maxima and `worst` only.
+        let n = u32::from(options.samples);
+        assert_eq!(forward.samples, n * n * n, "{what}");
+        assert!(forward.p99_combined < 1e-6, "{what}");
+        // `worst` is a point that shows the maximum.
+        let (x, y) = (
+            a.eval(forward.worst, options.interp),
+            b.eval(forward.worst, options.interp),
+        );
+        let there = (0..3).fold(0.0_f32, |m, c| m.max((x[c] - y[c]).abs()));
+        assert_eq!(there, forward.max_combined, "{what}");
+        cases += 1;
+    };
+    let default = CompareOptions::default();
+    let finest = opts(129, Interp::Tetrahedral);
+
+    // The reported case, then one entry in each channel at different places.
+    let line = d1(ramp(65_536, Domain::UNIT, |_, e| e));
+    let zeroed = d1(ramp(65_536, Domain::UNIT, |i, e| {
+        if i == 30_001 { [0.0; 3] } else { e }
+    }));
+    for options in [&default, &finest] {
+        check(&line, &zeroed, options, [0.457_78; 3], "1D 65536");
+    }
+    let spread = d1(ramp(65_536, Domain::UNIT, |i, [r, g, b]| match i {
+        101 => [r + 0.25, g, b],
+        40_001 => [r, g + 0.5, b],
+        65_001 => [r, g, b + 0.125],
+        _ => [r, g, b],
+    }));
+    check(&line, &spread, &default, [0.25, 0.5, 0.125], "1D channels");
+
+    // Different sizes: the finer table's nodes find it, whichever argument it is.
+    let coarse = d1(ramp(2, Domain::UNIT, |_, e| e));
+    check(&coarse, &zeroed, &default, [0.457_78; 3], "1D sizes");
+
+    // Same size, different domains: neither table's nodes stand in for the other's.
+    let shifted = Domain::new([0.0; 3], [2.0; 3]).unwrap();
+    let flat = d1(ramp(4_001, Domain::UNIT, |_, _| [0.0; 3]));
+    let spike = d1(ramp(4_001, shifted, |i, _| {
+        if i == 3_001 { [0.75; 3] } else { [0.0; 3] }
+    }));
+    check(&flat, &spike, &default, [0.75; 3], "1D domains");
+
+    // A shaper entry.
+    let shaped = |shaper: Lut1d| {
+        Cube::new(Body::Shaped {
+            shaper,
+            lut: Lut3d::identity(5).unwrap(),
+        })
+    };
+    let good = shaped(ramp(4_096, Domain::UNIT, |_, e| e));
+    let bad = shaped(ramp(4_096, Domain::UNIT, |i, [r, g, b]| {
+        [if i == 1_001 { r + 0.5 } else { r }, g, b]
+    }));
+    check(&good, &bad, &default, [0.5, 0.0, 0.0], "shaper");
+
+    // A 3D entry off the diagonal, in both interpolations.
+    let cube = Lut3d::identity(49).unwrap();
+    let at = 11 + 29 * 49 + 37 * 49 * 49;
+    let dent = d3(edited(&cube, |i, [r, g, b]| {
+        [r, g, if i == at { b - 0.5 } else { b }]
+    }));
+    let cube = d3(cube);
+    for interp in INTERPS {
+        check(&cube, &dent, &opts(68, interp), [0.0, 0.0, 0.5], "3D 49");
+    }
+
+    // An explicit box: an entry inside it counts, one outside it does not.
+    let boxed = |lo: f32, hi: f32| CompareOptions {
+        domain: Some(Domain::new([lo; 3], [hi; 3]).unwrap()),
+        ..default
+    };
+    check(&line, &zeroed, &boxed(0.4, 0.5), [0.457_78; 3], "box in");
+    check(&line, &zeroed, &boxed(0.5, 0.6), [0.0; 3], "box out");
+
+    println!("COMPARE nodes={cases}");
+    assert_eq!(cases, 10);
 }
```
