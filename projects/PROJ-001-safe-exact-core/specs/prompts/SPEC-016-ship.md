Cycle: ship. Verify round 1 (HANDOFF-050) APPROVED PR https://github.com/jysf/lut-rs/pull/79 for SPEC-016 at head b474346. SPEC-016 adds trilinear 3D evaluation, `Interp`, `Lut3d::eval` and `Cube::eval`. Merge PR 79 at that commit.

**What the verifier found:**
- **Mutants.** The verifier wrote its own patches: 79 single and two-fault mutants. They cover:
  - every "Nearest wrong behaviour" item;
  - the six axis orders;
  - each of the seven lerps' arguments, plus the high-corner-first form on each axis;
  - every stride and every `+ 1` (27);
  - the shared `cell` cap and `map`;
  - each `Body` arm;
  - `Interp`;
  - the bound constants and the digest.
- **Kills and survivors.** 76 were killed. 3 survived, and all are accepted residue:
  - the unreachable `None` fallback arm. A second fault that makes it reachable is killed with either arm.
  - a wildcard arm in `match interp`. It is equivalent while there is one variant. Inspection shows the crate's only match on `Interp` has no wildcard.
  - the lerp's terms added in the other order. It is equivalent by construction (`commutative-mutant-not-a-kill`).
- **Real faults injected, and each one caught:**
  - green before red;
  - the green and blue strides swapped;
  - the 3D table applied before the shaper;
  - each bound constant moved by one ULP;
  - the 3D digest folded over values;
  - a 3D output's zero sign changed. `eval_3d_digest_is_pinned` and `negative_zero_tables` catch it.
- **The 1D re-pin.** It closes SPEC-015's `-0.0` follow-up. A `t <= 0.0` mutant in `map` passes the old 1D digest and fails the new one.
- **The bounds.** The verifier recomputed them with its own code.
  - **Identity.** The figures equal the constants, the tests and `docs/api-contract.md`:
    - 1 ULP, `0x3380_0000`, where N - 1 is a power of two;
    - 4 ULP, `0x3440_0000`, at other sizes.
  - **The probe's figure.** The probe's `0x3480_0000` never appeared, even on 5 million independent inputs per size.
  - **Affine per size.** The figures equal the pins on the stated 50,000-input set.
  - **The dyadic exact subset.** It holds exhaustively: all 1025^3 grid inputs at each of the six sizes match.
  - **The N = 256 skip.** wasm32 skips N = 256, and that size sets neither maximum.
- **The digests on CI.** Each has one literal and no per-platform constant. `eval_digest_is_pinned` and `eval_3d_digest_is_pinned` passed:
  - on x86_64 (job 147359853577), in debug three times and in release once;
  - on aarch64 (job 147359853574, `ubuntu-24.04-arm`, toolchain `stable-aarch64-unknown-linux-gnu`), in debug three times and in release once;
  - on wasm32 (job 147359853213).
- **Checks.**
  - PR 79's checks at b474346 are 13 of 13 green. The fuzz job shows the `eval` target ran 600 s, 2.45M runs, with no crash.
  - Run locally:
    - `just gates`, including MSRV 1.90.0 and wasm under wasmtime;
    - `REQUIRE_ALL=1 ./ci/gates-selftest.sh`;
    - `just validate` and `just decisions-index --check`;
    - the `eval` fuzz target, which goes red with `LUT_RS_FUZZ_FAULT=panic`.
  - Nothing changed under `decisions/`, `Cargo.toml` or `Cargo.lock`.

**For the user (not for ship to decide):**
- **The brief's affine sentence is false.** `docs/brief/lut-rs-technical-brief.md` says affine transforms baked into a 3D LUT are "reproduced exactly". That is false. Exactness holds only for dyadic affine tables on the 2^-10 input grid at the tested sizes. General affine tables differ from the `f64` result by about 2.5e-7 to 3.3e-7. `docs/api-contract.md` records what holds. Changing the brief is for the user; ship does not edit it.
- **The fuzz job's name no longer covers the `eval` target.** It is still `gate fuzz (parse targets, 10 minutes each, then the memory bound)`, byte-identical to `main`'s, but it now also runs `eval`. Renaming a required check is for the user, because branch protection lists it by name. Ship does not rename it.
- **Optional wording in `docs/api-contract.md`.** The general-affine paragraph names its sample (50,000 xorshift triples per size). It does not say, as the identity paragraph does, that the figures are maxima on that sample and not bounds for all inputs. On 500,000 independent inputs the maximum reaches 3.07e-7 at N = 2 (pinned 2.65e-7). Whether to add that sentence is the user's call.

**Cost.** The orchestrator re-sums the build and verify transcripts in the consolidate PR and syncs them into `cost.sessions`. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Merge PR 79 at b474346.
- Append the "## Reflection" block to the spec. Draft it from HANDOFF-049's handback and HANDOFF-050's handback. Include:
  - **The brief's affine claim was wrong.** The design probe found it; the build measured it; the verifier proved the dyadic subset exhaustively. The brief's edit is raised for the user (above).
  - **Worst defect caught:** `build`. The builder's zero-sign mutant first survived the 3D digest. A whole-channel `-0.0`/`+0.0` table and `negative_zero_tables` fixed it before verify.
- Run `just advance-cycle SPEC-016 ship --verdict approved` and `just archive-spec SPEC-016`. `verify_rounds` should record one round, approved.
- Record template and process lessons in `guidance/signals.yaml`. Candidates:
  - `commutative-mutant-not-a-kill`: the spec avoided the claim this time, and the verifier recorded the commutative lerp mutant as equivalent by construction.
  - `equivalence-needs-two-faults`: applied to the unreachable fallback arm (a second fault that reaches it is killed with either arm). The claim held.
  - The sandbox rejects shell lines that contain the word "eval". Builder and verifier both hit it, so the toolchain brief may want a line on it.
- Update STAGE-003's backlog to mark SPEC-016 shipped.
