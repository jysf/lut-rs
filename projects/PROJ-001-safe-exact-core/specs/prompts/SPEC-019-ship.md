Cycle: ship. Verify round 1 (HANDOFF-056) APPROVED PR https://github.com/jysf/lut-rs/pull/95 for SPEC-019 at head 7850387. SPEC-019 adds the first buffer API:
- `Cube::apply_f32`, `Layout`, `Apply` and `Strength` in `src/apply.rs`, and `ApplyError` in `src/error.rs`, exported from `src/lib.rs`;
- `tests/apply_f32.rs` (20 tests), with the digest `APPLY_F32_DIGEST = 0x147D_3FA7_0869_ABCC`;
- the "Apply (SPEC-019)" section of `docs/api-contract.md`;
- `ci/gates.sh`: `--test apply_f32` on the host release line of the `test` gate, and a wasm32-wasip1 release run of it in `wasm-test`. No job was renamed.

Merge PR 95 at that commit. Every check at `7850387` was green when verify finished, including `gate fuzz` and `gates self-test` (run 48266549077: 32 passed, 0 failed, 0 skipped) and the four oracle self-tests (run 48266549135).

**PR #97 first.** The approval judged the build against DEC-006's determinism line as PR https://github.com/jysf/lut-rs/pull/97 amends it ("except the bits of a NaN result"). PR #97 was still open at verify (head `22a4100`). It is the user's decision edit: ask the user to merge it, or confirm it has merged, before or with PR 95. If the user drops #97, the digest's NaN folding has no decision behind it and SPEC-019 goes back to design.

**What the verifier found:**
- **Test-before-implementation.** The tests-first commit `13d9a62` was built on its own. Against the stub, 9 tests are red (the 6 listed and the 3 added), each for its own reason, and 11 pass (the 10 listed controls and `apply_public_shape`). One undisclosed edit: the implementation commit changed `apply_difference_overflow_is_nonfinite` from `1e38`/`-1e38` to `3e38`/`-3e38`, because `1e38 - (-1e38)` is `2e38` and does not overflow. The fix is right; the change was red against the stub in both forms, and it was not listed among the deviations.
- **Mutants.** The verifier wrote 63 of its own, plus 5 two-fault pairs and 6 digest-only runs. 51 of the 63 were killed, covering all 13 "Nearest wrong behaviour" items, every clamp and exact-end comparison, each check and the check order, each layout arm, the BGRA mapping and the per-pixel paths. More than 30 of the kills re-run the builder's kills with fresh patches. Every survivor is equivalent, or it is a NaN bit that is outside the guarantee by the user's decision. One is exotic: turning a `-0.0` result inside (0, 1) into `+0.0`. That result needs `x = -0.0` and a negative subnormal LUT output, and no test table has one. It is accepted residue, not a punch item.
- **The digest's NaN folding.** Only colour samples are folded. An alpha NaN payload that gets canonicalised fails the digest on its own, and a NaN that becomes a non-NaN value (an infinite pixel kept) fails it too. The fold covers every strength, not only (0, 1). At `s = 0` the bit-level `apply_strength_zero_is_identity` catches a canonicalised colour NaN on every platform.
- **Independent reference.** The verifier wrote its own clamp and blend on top of the public `Cube::eval`. On 1,512,000 pixels, it matched the library bit for bit, apart from the 151,980 NaN samples the formula itself produces inside (0, 1), and every one of those came from a non-finite input. The run covered:
  - 7 cubes (`D3` random at N = 2, 5 and 17, the identity at 33, a wide per-channel domain, `D1` and `Shaped`);
  - all 3 layouts and both interpolations;
  - uniform and per-pixel strengths, with specials and random bit patterns.

  It found 0 bad pixels at `s = 0` (195,269 pixels) and 0 at `s = 1` (62,020), and no alpha changed. Fact 2 rechecked: 1,930,543 of 2,000,000 identity-table diagonal points are fixed points, and none moved.
- **Fact 1 rechecked** with the verifier's own probe:
  - the literal form at `s = 1` misses on 875,442 of 2M pairs (the design found 885,635);
  - on the specials, the literal form misses on 60 and 61 of 144, and lerp on 39 and 39;
  - the chosen form misses on 0 in every column;
  - lerp moves a pixel with `x == y` and the literal form never does.

  The two finite special pairs that overflow at `s = 0.5` are (`f32::MAX`, `-1e38`) and (`-1e38`, `f32::MAX`), not the spec's example `1e38`/`-1e38`.
- **CI logs read, run 48266549077 at `7850387`.** `apply_f32_digest_is_pinned ... ok` appears in:
  - x86_64 (job 148173484928) and aarch64 (job 148173485155): debug, `--no-default-features`, `--features std` and `--release`;
  - wasm-test (job 148173485326): debug and the new `--release` run;
  - msrv 1.90 (job 148173485360).
- **Locally:** `cargo test --locked`, `just gates`, `just validate` and `just decisions-index --check` all pass. `git diff origin/main...7850387 -- decisions/ Cargo.toml Cargo.lock docs/brief/` is empty.

**DEC-006 wording: one imprecision, for the user only.** Edit it at ship only if the user approves; otherwise leave it. The strength bullet says "The formula alone misses both ends on wide-range or non-finite input". At `s = 0` the formula also changes a finite `-0.0` sample: `-0.0 + (0 * (y - -0.0))` is `+0.0` when `y > 0` (signal `signed-zero-in-exactness-claims`). The code is right; only the stated reason is incomplete. Suggested text:

> The formula alone misses both ends: at `s = 1` on wide-range input, and at `s = 0` on non-finite input and on a `-0.0` sample. With the exact ends, strength 0 is the identity and strength 1 equals the LUT, bit for bit (decided 2026-12-09, SPEC-019).

The determinism line as PR #97 writes it matches the code, the contract, the rustdoc and the test comments, and so does its "A NaN result arises only from non-finite input": the verifier's 1.5M run found no NaN from finite input. No brief wording needs changing.

**Optional, for the user only** (contract and spec notes, not decision edits):
- `docs/api-contract.md`, "Why the exact ends": "it changes a non-finite pixel at `s = 0`" could read "it changes a non-finite or `-0.0` sample at `s = 0`".
- `docs/api-contract.md`, "Non-finite input inside (0, 1)": "(DEC-006 relies on no NaN payload)" could read "(DEC-006's determinism line excludes the bits of a NaN result)", once PR #97 has merged.
- The spec's fact 1 example of the overflow (`x = 1e38`, `y = -1e38`) is wrong. The overflowing pairs are `f32::MAX` with `-1e38`.

**Cost.** The orchestrator re-sums the build and verify transcripts in the consolidate PR and syncs them into `cost.sessions`. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Confirm PR #97 has merged (see above), then merge PR 95 at 7850387.
- Append the "## Reflection" block to the spec. Draft it from HANDOFF-055's and HANDOFF-056's handbacks. Question 5 takes two lines: a plain one, then a `Technical:` one.
  - **Plain line:** before, a LUT could only map one colour at a time; now it can be applied to a whole RGB, RGBA or BGRA image buffer at any strength, with alpha left alone.
  - **`Technical:` line:** `Cube::apply_f32` with the following properties:
    - strength is clamped to [0, 1], with NaN as 0;
    - the blend is `x + (s * (y - x))`, with exact ends: strength 0 is bit-identical and strength 1 equals `Cube::eval` bit for bit;
    - a length error leaves the buffer unchanged;
    - `APPLY_F32_DIGEST` is pinned on x86_64, aarch64 and wasm32 in debug and release, except the bits of a NaN result;
    - caveats: inside (0, 1), a non-finite sample gives NaN and `y - x` can overflow.
  - **Worst defect caught:** `design`. The spec's overflow example (`1e38`/`-1e38`) does not overflow. The builder fixed the test silently, and verify found it.
- Run `just advance-cycle SPEC-019 ship --verdict approved` and `just archive-spec SPEC-019`. `verify_rounds` should record one round: approved.
- Record lessons in `guidance/signals.yaml`. Candidates:
  - `signed-zero-in-exactness-claims` (another instance): a stated reason ("misses on wide-range or non-finite input") missed the `-0.0` case.
  - New candidate: a test edited in the implementation commit is a deviation to disclose, even when it was red against the stub in both forms.
  - New candidate: check a design fact's worked example by hand (`1e38 - (-1e38)` is `2e38`, below `f32::MAX`).
- Update STAGE-003's backlog to mark SPEC-019 shipped.
