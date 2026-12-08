Cycle: ship. Verify round 1 (HANDOFF-048) APPROVED PR https://github.com/jysf/lut-rs/pull/75 for SPEC-015 (domain mapping, cell selection and 1D evaluation, `Lut1d::eval`) at head d991e1a. Merge PR 75 at that commit.

**What the verifier found:**
- **Mutants.** The verifier wrote its own patches: 50 single mutants over `map`, `cell`, `lerp`, the wiring in `Lut1d::eval`, the bound constants and the digest, plus 8 two-fault runs.
  - 43 were killed: 42 by tests and 1 (plain `i + 1`) by the clippy gate.
  - 7 survived. All are equivalent and accepted as residue:
    - in `map`: `t > 1` against `>=`, the two clamp branches swapped, and the NaN test placed after the written-out clamp;
    - in `lerp`: the terms added in the other order, `- (b * -f)`, the multiplication operands swapped, and `-f + 1`.
  - Each equivalence was checked against every `x` bit pattern on six domains (map) or against 400 million random inputs plus an edge grid (lerp). They differ only when two NaN operands meet, which `Lut1d` cannot produce.
- **Real faults injected, and each one caught:**
  - the other lerp form;
  - the `N - 2` cap removed;
  - the bound constant moved by one ULP in each direction;
  - the digest folded over values instead of bits;
  - a one-bit output change.
- **The bound.** The verifier recomputed it with its own code. Every figure matches the test, the builder's handback and `docs/api-contract.md`: overall `0x3B80_0000` = 2^-8 = 32,768 ε, and the per-domain maxima, worst pairs and non-integer counts.
- **The digest on CI.** One literal, with no per-platform constant. `eval_digest_is_pinned` ran and passed on:
  - x86_64 (job 147217919753, `uname -m` = `x86_64`);
  - aarch64 (job 147217919617, `ubuntu-24.04-arm`, `uname -m` = `aarch64`, the same `./ci/gates.sh test`);
  - wasm32 (job 147217919551).
- **Checks.** PR 75's checks at d991e1a are 13 of 13 green, fuzz and gates self-test included. Run locally:
  - a clean `just gates` (MSRV 1.90.0 and wasm under wasmtime included);
  - `REQUIRE_ALL=1 ./ci/gates-selftest.sh` (32 passed);
  - `just validate` and `just decisions-index --check`.
  - Nothing changed under `decisions/`, `Cargo.toml` or `Cargo.lock`.

**For the user (not for ship to decide):**
- **New required-check name.** The `test` job is now a two-leg matrix. The x86_64 leg keeps its name. The aarch64 leg is a new check: `gate test (default, no default features, std) on aarch64`. Adding it to branch protection is the user's decision. Ship does not change branch protection.

**Cost.** The orchestrator re-summed both transcripts in the consolidate PR and synced them into `cost.sessions`. Do not re-sum anything here. The figures are:
- **Build:** 15,706,097 (HANDOFF-047).
- **Verify round 1:** 10,995,148 (HANDOFF-048). Total 26,701,245 against the 50M estimate.

Ship steps for this cycle (coordinator, main loop):
- Merge PR 75 at d991e1a.
- Append the "## Reflection" block to the spec. Draft it from HANDOFF-047's handback and HANDOFF-048's handback. Include:
  - **The spec's own claim was wrong.** "Nearest wrong behaviour" 3 says the lerp with its terms reordered "fails the digest where it matters". It cannot: IEEE addition of non-NaN operands commutes bit for bit. The builder said so and the verifier confirmed it.
  - **Worst defect caught:** `build`. The builder found that the first digest table had no adjacent `-0.0` entries, and re-pinned it.
- Run `just advance-cycle SPEC-015 ship --verdict approved` and `just archive-spec SPEC-015`. `verify_rounds` should record one round, approved.
- Record template and process lessons in `guidance/signals.yaml`. Candidates:
  - A spec's "Nearest wrong behaviour" list should not claim that a reordered commutative IEEE operation (addition, multiplication) changes a result. Such mutants are equivalent by construction, and a verifier following the list literally would punch-list them.
  - `equivalence-needs-two-faults`: applied again in this spec, and the claims held.
- Update STAGE-003's backlog to mark SPEC-015 shipped.
- Non-blocking follow-ups (optional, for SPEC-016's digest re-pin):
  - The `x = -0.0` path on a `lo = 0` domain (`f = -0.0`, which changes the zero sign when `table[0] = -0.0` and `table[1] > 0`) is seen by `matches_reference` but not by the digest. No digest table has `table[0] = -0.0` on a `lo = 0` domain. Add one when the digest is next re-pinned.
  - CI runs the digest in debug builds only. A release-profile digest leg would also cover optimised codegen. The verifier ran release locally, on stable and nightly, and the literal held.
