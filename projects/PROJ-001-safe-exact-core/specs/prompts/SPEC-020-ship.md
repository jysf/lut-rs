Cycle: ship. Verify round 1 (HANDOFF-058) APPROVED SPEC-020 at commit 7296ae6 (the merge of PR https://github.com/jysf/lut-rs/pull/101; head `1b1aeb2`, last code commit `62670a3`). PR 101 is already merged, so there is nothing to merge for the code. SPEC-020 adds:
- `Cube::apply_u16` and `Cube::apply_u8` in `src/apply.rs`, sharing `apply_f32`'s loop and per-pixel step through a private `Sample` trait, with one private quantiser;
- `tests/apply_int.rs` (14 tests) and the unit tests `quantise_non_finite` and `quantise_adds_in_f32`, with the digest `APPLY_INT_DIGEST = 0x30A6_BDDE_8709_5A54`;
- the "Integer apply (SPEC-020)" and "Against ffmpeg (SPEC-020)" sections of `docs/api-contract.md`;
- the ffmpeg whole-image check: `examples/oracle_image.rs`, `oracle/per_image.sh` (and `--selftest`), `oracle.py compare-floor` and the skip arguments of `compare`, `oracle/ffmpeg_exclusions.tsv`, and three new steps in each oracle job;
- the `apply` fuzz target, in `ci/gates.sh` (`FUZZ_TARGETS`) and three new gate self-test cases. No CI job was renamed and no gate is skipped.

Every check at `62670a3` and at `1b1aeb2` was green when verify finished: CI 48444124700 and 48451699446, oracle 48444124504, 48444127253 (dispatched) and 48451699337.

**What the verifier found:**
- **Test-before-implementation.** `5d1f437` was built on its own. Against the stubs, 10 integration tests and `quantise_non_finite` are red, each because the stub writes nothing (or the stub quantiser returns 0); the 4 controls pass. Against the stub `compare-floor`, `per_image.sh --selftest` goes red at `compare_floor_low_below`. The only test edited after the tests-first commit is `apply_int_round_half_up` (interior points of a 2-entry 1D table are not exactly constant), which the handback lists.
- **Mutants.** The verifier wrote its own: 46 library mutants plus 16 two-fault pairs, 41 harness mutants, and an exhaustive check of the quantiser over all 2^32 `f32` patterns for both maxima. Every "Nearest wrong behaviour" item is red or equivalent with evidence. The survivors are the quantiser's redundant comparisons (Q1, Q2, Q3, Q5, Q10, N4a, N4b, and two of the verifier's own), N7 and N9, all equivalent, and six harness survivors (two redundant checks, and the constants `SKIP_AT` by 1, `DIFFERS_MIN_OUTSIDE` (the builder's H20) and `FLOOR_HIGH` by 0.01), all accepted residue. The builder's Q5+Q8 pair drops `apply_int_bgra_is_rgba_swapped`; that does not matter (see HANDOFF-058).
- **Independent reference** on the public `apply_f32`: 625,287,168 samples (every `u8` and every `u16` value in every colour position, 12 cubes, 3 layouts, 2 interpolations, 12 strengths). 0 mismatches, 0 alpha changes, 0 moved samples at strength 0, 0 differences from the quantised `Cube::eval` at strength 1.
- **ffmpeg re-measured locally** (macOS arm64, native oracle), with the verifier's own image (seed 4242, 320 by 240) and its own comparison: 40 of 40 files pass under both interpolations, `x - b` from -0.0241 to 1.0199, at most 1 code. All 10 exclusions hold. Fact 3's swap results hold. `number_1e37.cube` skips 75,281 (trilinear) and 25,286 (tetrahedral) samples of this image, and no other file skips any.
- **Locally:** `cargo test --locked`, `just gates`, `just validate` and `just decisions-index --check` pass.

**A required correction to the contract** (not a decision; apply it at ship): `docs/api-contract.md`, "Against ffmpeg (SPEC-020)", says `x - b` lies in [-0.05, 1.05] "on every sample". That has not been true since `62670a3`: the skip rule is missing from the contract. Replace the two bullets and add the skip sentence:

> - `x - b` lies in [-0.05, 1.05] on every compared sample (`oracle.py compare-floor`);
> - `apply_u16` is within 1 code of `b` on every compared sample (`oracle.py compare --max-codes 1`).
>
> A sample is not compared when lut-rs's unclamped `f32` output times 65535 is non-finite or at least 2^31 in magnitude: there ffmpeg's float-to-integer conversion overflows, differently on x86_64 and aarch64. Such samples are counted (`skipped=<n>`); the count depends only on lut-rs's output and is the same on every platform (65535 trilinear and 21882 tetrahedral on the CI image, all from `tier1/number_1e37.cube`; DEC-009, decided 2026-12-09).

**DEC-006, DEC-009 and the brief: wording for the user only.** Edit any of these at ship only if the user approves; otherwise leave them. The code is right in each case.
- **DEC-009, ffmpeg row.** "Samples where lut-rs's unclamped `f32` output times 65535 is at least 2^31 in magnitude are not compared" leaves out the non-finite case that the harness also skips (a NaN output is not "at least 2^31"). Suggested: "...times 65535 is non-finite or at least 2^31 in magnitude are not compared...". Optionally add the CI figures after the macOS ones: "(`ubuntu-24.04`, the container and `ubuntu-24.04-arm`: -0.047 to 1.026)".
- **DEC-006, integer paths.** "round half up (`(x + 0.5) as u32` on a non-negative value, which equals half away from zero)" is not exact for one value: the `+ 0.5` is an `f32` addition, so `q = 0.49999997` (the `f32` just below 0.5) gives 1. The contract already says so. Suggested: "...which equals half away from zero except that the `f32` just below 0.5 gives 1, because the addition is in `f32`".
- **The brief**, `docs/brief/lut-rs-technical-brief.md` line 436 (the ffmpeg tolerance row) does not mention the skipped samples. Suggested addition: "; samples whose output times 65535 is non-finite or at least 2^31 in magnitude are skipped and counted".

**Cost.** The orchestrator re-sums the build and verify transcripts in the consolidate PR and syncs them into `cost.sessions`. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Apply the contract correction above, in a small ship PR with the reflection and the archive.
- Append the "## Reflection" block to the spec. Draft it from HANDOFF-057's and HANDOFF-058's handbacks. Question 5 takes two lines: a plain one, then a `Technical:` one.
  - **Plain line:** before, a LUT could only be applied to floating-point images; now it can be applied to ordinary 8-bit and 16-bit images, with results that match the floating-point path exactly and stay within one code of ffmpeg on 40 corpus files.
  - **`Technical:` line:** `Cube::apply_u16` and `Cube::apply_u8`, bit for bit `apply_f32` on `v / max` then the quantiser (NaN and `q <= 0` give 0, `q >= max` gives `max`, otherwise `(q + 0.5) as u32` in `f32`); `APPLY_INT_DIGEST` pinned on x86_64, aarch64 and wasm32 in debug and release; ffmpeg 9.0.2 `x - b` in [-0.05, 1.05] and `apply_u16` within 1 code on 40 files under both interpolations, 10 exclusions re-checked each run, overflow samples skipped and counted; the `apply` fuzz target clean for 10 minutes.
  - **Worst defect caught:** `build`. The design's fact 2 called two 3D files 1D, and the first CI run found the x86_64 ffmpeg overflow on `number_1e37.cube`, which led to the user's skip decision. The contract then missed the skip, which verify found.
- Run `just advance-cycle SPEC-020 ship --verdict approved` and `just archive-spec SPEC-020`. `verify_rounds` should record one round: approved.
- Record lessons in `guidance/signals.yaml`. Candidates:
  - `tolerance-text-from-grep` (another instance): the build-time skip amendment changed the bound's scope, and the contract's "on every sample" (and the brief's row) were not found by a grep.
  - `equivalence-needs-two-faults` (another instance): the quantiser's redundant comparisons are equivalent alone over all 2^32 patterns, but several mask a second fault (`q >= max - 0.5` masks truncation in the top half-code; `&&` masks a raised low threshold). The claim holds for the shipped code.
- Update STAGE-003's backlog to mark SPEC-020 shipped.
- **SPEC-020 is the last spec of STAGE-003.** The stage close follows this ship.
