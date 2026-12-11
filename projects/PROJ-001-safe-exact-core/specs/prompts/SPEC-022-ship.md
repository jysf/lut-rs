Cycle: ship. Verify round 1 (HANDOFF-062) APPROVED SPEC-022 at commit ab997fa (the merge of PR https://github.com/jysf/lut-rs/pull/112; head `5e7724f`, implementation commit `95a7ac3`, tests first at `33c772e`). PR 112 is already merged, so there is nothing to merge for the code. SPEC-022 adds:
- `Lut3d::to_rgba_f32`, `to_rgba_f16_bits` (`Err(F16Overflow)` for the first entry of magnitude 65520 or more, with the entry's own value) and `to_rgba_f16_bits_saturating` (plus or minus 65504), in `src/gpu.rs`;
- `F16Overflow` in `src/error.rs`, re-exported from the crate root;
- the private integer-only binary16 conversion `f32_to_f16_bits`. Its unit tests check the IEEE vectors, an independent `f64` reference, every 4099th pattern, the decode round trip, and every `f32` pattern against the reference and the hardware digest `0xe063384da55e2325` (release only);
- `tests/gpu_export.rs`: layout, overflow, saturation, the 1e37 corpus file, `f64` models of unfiltered and filtered sampling, the pinned exclusion `F16_TOLERANCE_EXCLUSIONS` (`tier2/resolve_shaper_3d_17.cube`) with the derived precision bound, and pinned export digests;
- the `test` gate's `cargo test --locked --release --lib` line, and the self-test case `test-f16-exhaustive`;
- docs: the rustdoc, the "GPU export (SPEC-022)" section of `docs/api-contract.md`, the crate doc, P-08 in `docs/provenance.md` and the README status.

No change under `src/eval.rs`, `src/apply.rs`, `src/parse`, `src/write.rs`, `tests/corpus/`, `fuzz/`, `decisions/` or `docs/brief/`; `Cargo.toml` and `Cargo.lock` are unchanged and no CI job was renamed.

CI on the PR head `5e7724f` (run 48673672522) was green when verify finished:
- test x86_64 149605992903: `f16_exhaustive ... ok`, release `--lib` 14.69 s;
- test aarch64 149605992877: 8.24 s;
- wasm-test 149605992860;
- gates self-test 149606067059: `PASS test-f16-exhaustive`.

The main run 48681586924 on `ab997fa` was still in progress, though its test jobs had passed. Check it is green before you advance.

**What the verifier found:**
- **Test-before-implementation.** `33c772e` built on its own. Every new test is red against the stubs for its own reason, except `f16_reference_matches_vectors`, which tests the reference alone. The tests edited afterwards loosen nothing beyond the approved amendment (question `f16-shaped-table-parity`).
- **Mutants: 58 run, 53 killed.** They cover every "Nearest wrong behaviour" item (1 to 11), the reference (tie rule, two subnormal decodes), the derived bound, the exclusion list, the overflow comparison, the saturation sign and the digest set. A conversion one binary16 step off at |x| >= 1024 fails the derived bound with ratio 2.2 to 2.3.
  Accepted residue:
  - the conversion's own `>=` changed to `>` at 65520 is equivalent: it survives all 2^32 patterns, and is red when paired with a lost carry;
  - removing or halving the derived bound's 2^-24 and 1e-5 slack terms only tightens it.
- **Independent checks.**
  - The verifier's own clang `_Float16` program reproduces `0xe063384da55e2325` (8.6 s, `fcvt h0, s0`).
  - 20 IEEE vectors were recomputed by hand.
  - An own Python model (CPython `struct 'e'`) gives:
    - `resolve_shaper_3d_17`: 2.96e-3 with 4,096 random points, 1.77e-2 with 150,000;
    - `iridas_acescg_to_srgb_17`: 1.137e-3;
    - `gamma2_17`: 0.
- **Two wording notes, text only, not blocking.** Leave them for the next change that touches these files:
  - `docs/api-contract.md` says "Every export meets the derived bound", but a saturating export that clips does not;
  - "reaches 1.26e-2" is the maximum over the test's inputs; denser sampling reaches at least 1.77e-2.

**DEC-008 and the brief: no wording change is required.**
- DEC-008 and the brief say an export errors when a value "falls outside" or "exceeds" the binary16 range. The spec reads that as IEEE overflow (magnitude 65520 or more), which was flagged to the user at design.
- Neither document claims that every table's binary16 export meets 0.002, so the pinned exclusion contradicts nothing.
- The user may want DEC-008 to carry a one-line binary16-precision caveat: tables with large cancelling entries should use the `f32` export. That is optional, and a decision or the brief is edited only with the user's approval.

**Cost.** The orchestrator re-sums the build and verify transcripts in the consolidate PR and syncs them into `cost.sessions`. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Append the "## Reflection" block to the spec. Draft it from HANDOFF-061's and HANDOFF-062's handbacks. Question 5 takes two lines: a plain one, then a `Technical:` one.
  - **Plain line:** before, a table could not be handed to a GPU; now it can be exported as a ready-to-upload buffer, in full or half precision, with the sampling rules a shader needs written down.
  - **`Technical:` line:**
    - RGBA `f32` and binary16 bits, red fastest, alpha 1.0.
    - Round to nearest even, integer-only, equal to the hardware on all 2^32 `f32` patterns (digest `0xe063384da55e2325`, x86_64 and aarch64), with `F16Overflow` at magnitude 65520 or more.
    - `f64` models of unfiltered and filtered sampling: within 3.2e-6 of `eval` on the `f32` export (53 tables), and within 0.002 on 51 binary16 tables (max 1.04e-3).
    - One pinned exclusion (`resolve_shaper_3d_17`, 1.26e-2), with every table inside `2^-11 * max|corner| + 2^-24 + 1e-5 * max(|b|, 0.1)`.
    - No shader yet (v0.3).
  - **Worst defect caught:** `build`. The design claimed 0.002 for every corpus table in binary16; the builder measured the shaped Resolve table at 1.26e-2 and stopped, and the pinned exclusion with the derived bound was the user-approved fix.
- Run `just advance-cycle SPEC-022 ship --verdict approved` and `just archive-spec SPEC-022`. `verify_rounds` should record one round: approved.
- Record lessons in `guidance/signals.yaml`. Candidates:
  - a design probe of a tolerance claim should run on every corpus table, the shaped ones included (HANDOFF-061 reflection);
  - `equivalence-needs-two-faults`, another instance: the conversion's overflow `>` is equivalent alone and red when paired;
  - a measured maximum over a sampled input set is a lower bound, so a doc should say "at least".
- Update STAGE-004's backlog to mark SPEC-022 shipped.
