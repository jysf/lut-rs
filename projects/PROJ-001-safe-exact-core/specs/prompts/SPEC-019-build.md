You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-019 (`apply_f32`). Handoff: HANDOFF-055.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-055-build-apply-f32-rgb-rgba-and-bgra-layouts-with-alpha-untouched-uni.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md.
4. DEC-006 (its strength bullet was amended for this spec), DEC-004, DEC-011 and DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-019-apply-f32-rgb-rgba-and-bgra-layouts-with-alpha-untouched-uni.md: the spec. Read "User decision", "Behaviour", "Results the tests pin" and "Nearest wrong behaviour" twice.
7. The files the spec names: `src/model/cube.rs`, `src/eval.rs`, `src/error.rs`, `src/lib.rs`, `tests/eval_3d.rs`, `tests/eval_tetra.rs` and `docs/api-contract.md`.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-019-apply-f32-rgb-rgba-and-bgra-layouts-with-alpha-untouched-uni-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. The spec's STOP list names such cases:
- an existing digest changes;
- strength 1 differs from `Cube::eval` on any input, or strength 0 changes any bit;
- the public shape in "Outputs" cannot be built as written.

Work test-first:
1. Add the public types, `ApplyError`, and a stub `apply_f32` that runs both checks and returns `Ok(())` without writing, so the tests compile.
2. Write every test in "Failing Tests". Commit them on their own and push that commit. Record, for the handback, each red test's failure against the stub and each control that passes.
3. Implement the layouts, the clamp, the checks-first order and the blend with its exact ends, exactly as "User decision" and "Behaviour" say, on top of `Cube::eval`.
4. Pin `APPLY_F32_DIGEST`. Write the docs and the "Apply (SPEC-019)" section of `docs/api-contract.md`, including the non-finite result inside (0, 1) and the overflow of `y - x`.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", plus:
  - each comparison in the clamp and the two exact ends;
  - each check;
  - each layout arm.
  Run the tests on each, then restore. Each control must be shown red by its mutant. Before calling a mutant equivalent, try an input that also carries a second fault, and list it. A reordering of a commutative operation is the only equivalence by construction.
- **Checks.** Run:
  - `cargo test --locked`, on the host, on MSRV 1.90, for no_std (`thumbv7m-none-eabi`) and with the wasm strategy;
  - `just gates`, `just validate` and `just decisions-index --check`.
- **CI.** Push. Read the test legs' logs with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs` for the digest test, in debug and release on x86_64, aarch64 and wasm32.

Rules:

- **No dependencies, no `unsafe`, no panics.** Only `+ - * /`, comparisons and conversions. No `mul_add`, and nothing reordered.
- **`eval` is untouched.** Its code and its digest constants do not change.
- **Decisions, the brief and templates are read-only.** If the spec is ambiguous, STOP and ask. Do not guess.
- **CI job names stay.**
- **Branch:** `feat/spec-019-apply-f32`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-019`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the failing-first evidence: the tests-first commit SHA, each red test's failure and each control;
   - the digest constant;
   - the CI job ids of the test legs;
   - the mutant list, with kills, survivors and residue;
   - any proposed DEC-006 or brief wording, if a measured fact contradicts them;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-019 verify`.
4. Open the PR from `feat/spec-019-apply-f32`, with the description from `just pr-body SPEC-019 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
