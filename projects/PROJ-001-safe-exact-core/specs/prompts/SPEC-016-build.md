You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-016 (trilinear 3D and `Cube::eval`). Handoff: HANDOFF-049.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-049-build-trilinear-3d-and-cube-eval-red-green-blue-order-shaper-then.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md.
4. /docs/brief/lut-rs-technical-brief.md: "Numeric contract" (normative), the API sketch and "Property tests". Then DEC-004, DEC-006, DEC-008, DEC-010, DEC-012 and DEC-014.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-016-trilinear-3d-and-cube-eval-red-green-blue-order-shaper-then.md: the spec. Read "Verified at design time", "Behaviour" and "Nearest wrong behaviour" twice.
7. The shipped SPEC-015 in `specs/done/`, and the files the spec names: `src/eval.rs`, `src/model/lut3d.rs`, `src/model/lut1d.rs`, `src/model/cube.rs`, `src/lib.rs`, `tests/eval_1d.rs`, `fuzz/Cargo.toml`, `fuzz/fuzz_targets/parse_structured.rs`, `ci/gates.sh`, `ci/gates-selftest.sh`, `docs/api-contract.md`.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-016-trilinear-3d-and-cube-eval-red-green-blue-order-shaper-then-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. These are such cases:
- a result that contradicts DEC-006;
- a digest that differs between platforms (never pin a per-platform constant);
- a measured bound far from the probe's figures (1 ULP when `N - 1` is a power of two, up to 4 ULP otherwise; about `3.2e-7` for the general affine table);
- a dyadic affine case that is not exact on the `2^-10` grid.

Work test-first:
1. Write `tests/eval_3d.rs`, add the new table to `tests/eval_1d.rs`'s digest, and write the unit test for the trilinear step.
   - Show the tests failing to compile.
   - Then show each failing for its own reason, against stubs that return the input.
   - Show the old 1D literal failing once the new table is in.
2. Implement `Interp`, the trilinear step, `Lut3d::eval` and `Cube::eval`, operation by operation as the spec writes them. Call `eval::map`, `eval::cell` and `eval::lerp`; do not copy them.
3. Measure the identity bound and the affine bound as the spec says. Pin each by equality, and state them in `docs/api-contract.md` together with the dyadic exact subset.
4. Compute and pin the 3D digest, and re-pin the 1D digest.
5. Add the release run of the evaluation tests to the `test` gate, and the `eval` fuzz target to the `fuzz` gate. Run `REQUIRE_ALL=1 ./ci/gates-selftest.sh`.
6. Run the `eval` fuzz target locally for at least 10 minutes. Keep its final stats and the count of inputs that reached `eval` in each mode.
7. Note each command and its output for the handback.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", plus the verify plan's mutants:
  - each of the seven lerps' argument order;
  - each stride;
  - each `+ 1`;
  - each `Body` arm.
  Run the tests on each, then restore. Before calling a mutant equivalent, try an input that also carries a second fault, and list it. Only reordering a commutative operation is equivalent by construction.
- **Checks.** Run:
  - `cargo test --locked` on the host and on MSRV 1.90;
  - the wasm test strategy (DEC-012);
  - `just gates`, `just validate` and `just decisions-index --check`.
- **CI.** Push. Check that both digests ran on x86_64, aarch64 and wasm32, and in release on the two native legs. Check that the `fuzz` job ran the `eval` target. Read logs with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`.

Rules:

- **Dependencies and `unsafe`.** No new dependency, in the crate or the fuzz crate. No `unsafe`.
- **No panics in the library.** The crate's deny-level lints apply. Integer arithmetic is saturating or checked, and each cast has a reasoned `#[allow]`.
- **Numeric contract.** Only `+ - * /`, comparisons and conversions on the evaluation path. No `mul_add`, and no `f32::max`, `min`, `clamp`, `floor`, `round` or `trunc`.
- **Assert exact values.** Assert bits (`to_bits()`) where the spec says bit for bit, and bounds by equality. Never assert just `is_err()` or `is_ok()`.
- **Decisions are read-only.** Do not edit any decision or the brief. If the spec is ambiguous, STOP and ask. Do not guess.
- **CI job names stay.** Do not rename any CI job; job names are required checks.
- **Branch:** `feat/spec-016-trilinear`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-016`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the failing-first evidence;
   - the identity bound for each class, and the affine bound, with the samples each was measured on;
   - the dyadic exact result;
   - both digest literals (the old and new 1D, and the 3D);
   - the CI job ids of the three platforms, and of the release runs;
   - the fuzz stats and the per-mode counts;
   - the mutant list, with kills, survivors and residue;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-016 verify`.
4. Open the PR from `feat/spec-016-trilinear`, with the description from `just pr-body SPEC-016 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
