You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-020 (integer paths and ffmpeg). Handoff: HANDOFF-057.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-057-build-integer-paths-and-ffmpeg-apply-u16-and-apply-u8-bit-equal-to.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md.
4. DEC-006, DEC-009 (its ffmpeg row was amended for this spec), DEC-010, DEC-004, DEC-011 and DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-020-integer-paths-and-ffmpeg-apply-u16-and-apply-u8-bit-equal-to.md: the spec. Read "User decisions", both "Behaviour" sections, "Results the tests pin" and "Nearest wrong behaviour" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-020-integer-paths-and-ffmpeg-apply-u16-and-apply-u8-bit-equal-to-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. The spec's STOP list names such cases, including the container or `ubuntu-24.04` measuring `x - b` outside [-0.05, 1.05].

Work test-first:
1. Add stubs, so the tests compile:
   - `apply_u16` and `apply_u8` that run both checks and return `Ok(())` without writing;
   - a `compare-floor` that always passes.
2. Write every test in "Failing Tests", the self-test cases included. Commit them on their own and push that commit. Record, for the handback, each red test's failure against the stubs and each control that passes.
3. Implement the integer paths exactly as "Behaviour (library)" says, sharing `apply_f32`'s per-pixel rule.
4. Implement the harness exactly as "Behaviour (ffmpeg harness)" says. Provision the native oracle with `oracle/native.sh provision` if it is missing.
5. Pin `APPLY_INT_DIGEST`. Write the docs and the "Integer apply (SPEC-020)" section of `docs/api-contract.md`.
6. Add the `apply` fuzz target to the gate.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", plus:
  - each quantiser comparison;
  - each check;
  - each layout arm;
  - each `compare-floor` comparison.
  Run the tests (or the self-test, for harness mutants) on each, then restore. Each control must be shown red by its mutant. For each of the three items the spec expects to be equivalent, give the evidence it names. Before calling any other mutant equivalent, try an input that also carries a second fault, and list it.
- **Checks.** Run:
  - `cargo test --locked`, on the host, on MSRV 1.90, for no_std (`thumbv7m-none-eabi`) and with the wasm strategy;
  - `oracle/per_image.sh` for both interpolations, and its `--selftest`;
  - `just gates` (with the fuzz gate), `just validate` and `just decisions-index --check`.
- **CI.** Push. Read the test legs' logs with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`:
  - the digest test, in debug and release on x86_64, aarch64 and wasm32;
  - both oracle jobs' `PERIMAGE` lines (run the oracle workflow on the branch with `gh workflow run oracle.yml --ref feat/spec-020-integer-paths` if a path filter skips it);
  - the fuzz gate's `apply` run.
  Record the `PERIMAGE` lines in `oracle/FINDINGS.md`.

Rules:

- **No dependencies, no `unsafe`, no panics.** Only `+ - * /`, comparisons and conversions. No `mul_add`, and nothing reordered.
- **`eval` and `apply_f32` are untouched in behaviour.** Their digest constants do not change. Refactoring `apply_f32`'s loop to share it is allowed.
- **ffmpeg is a black box.** Do not read its source.
- **Decisions, the brief and templates are read-only.** If the spec is ambiguous, STOP and ask. Do not guess.
- **CI job names stay.**
- **Branch:** `feat/spec-020-integer-paths`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-020`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the failing-first evidence: the tests-first commit SHA, each red test's failure and each control;
   - any test edited after the tests-first commit, with the reason;
   - the digest constant;
   - the CI job ids of the test legs, the oracle jobs and the fuzz gate;
   - both modes' `PERIMAGE` lines;
   - the mutant list, with kills, survivors and residue;
   - any proposed DEC-009 or brief wording, if a measured fact contradicts them;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-020 verify`.
4. Open the PR from `feat/spec-020-integer-paths`, with the description from `just pr-body SPEC-020 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
