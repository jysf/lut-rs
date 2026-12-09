You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-018 (tetrahedral interpolation). Handoff: HANDOFF-053.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-053-build-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md.
4. DEC-006 (its tetrahedral bullet was amended for this spec), DEC-009, DEC-011 and DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-018-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde.md: the spec. Read "User decisions", "Verified at design time", "Results the tests pin" and "Nearest wrong behaviour" twice.
7. The files the spec names:
   - `src/eval.rs`, `src/model/lut3d.rs`, `src/model/cube.rs`;
   - `tests/eval_3d.rs`, `fuzz/fuzz_targets/eval.rs`;
   - `examples/oracle_samples.rs`, `oracle/per_sample.sh`, `oracle/oracle.py`, `oracle/selftest.sh`, `oracle/FINDINGS.md`;
   - `.github/workflows/oracle.yml`, `docs/api-contract.md`.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-018-tetrahedral-the-clf-appendix-a-case-table-and-operation-orde-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. The spec's STOP list names such cases:
- a file without a shaper over 1e-6 with tetrahedral, on any runner;
- the shaper file needs the slack on more than 10% of its components;
- `shaper_3d_reversed` fails once it is reachable;
- a tie pair differs in value (not only a zero's sign);
- the neutral axis differs from `lerp` in value (not only a zero's sign) on any input.

Work test-first:
1. Add `Interp::Tetrahedral` with a stub arm that returns the input, so the tests compile.
2. Write every test in "Failing Tests": the Rust tests, the new `per_sample.sh --selftest` cases and the `oracle/selftest.sh` case. Commit them on their own and push that commit, with each failing against the stub for its own stated reason. Note each failure for the handback.
3. Implement the case selection, the weights and the left-to-right sum exactly as "User decisions" says, reusing `map`, `cell` and `corners`.
4. Measure the identity and affine figures, pin them per class, and pin the tetrahedral digest. Write the contract text in `docs/api-contract.md`, with the figures stated as maxima on the stated sample.
5. Extend the fuzz target so one input byte picks the interpolation.
6. Extend the oracle:
   - give `run` its interpolation argument and compute the slack with that interpolation;
   - add `per_sample.sh --interp tetrahedral` (OCIO linear for `D1` files) and the `interp=` summary field;
   - fix the header reader's keyword order;
   - add both runs to all four `oracle.yml` jobs.
   Run it in native mode over the 50 files, then with `ORACLE_MODE=container` if Docker is available.
7. Write the "Per-sample agreement, tetrahedral (SPEC-018)" table in `oracle/FINDINGS.md` from the container job's log, and note any native runner that differs.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", plus:
  - each of the five comparisons in the case selection;
  - each weight and each corner index;
  - each `Interp` arm;
  - the fuzz mode byte.
  Run the tests and self-tests on each, then restore. Before calling a mutant equivalent, try an input that also carries a second fault, and list it. A reordering of a commutative operation is the only equivalence by construction.
- **Checks.** Run:
  - `cargo test --locked`, on the host, on MSRV 1.90 and with the wasm strategy;
  - `just gates`, `just validate` and `just decisions-index --check`;
  - `oracle/run.sh selftest` and `oracle/per_sample.sh --selftest`.
- **CI.** Push. Read the logs with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`:
  - the test legs, for the digest tests in debug and release on x86_64, aarch64 and wasm32;
  - the four oracle jobs, for both `PERSAMPLE` lines.

Rules:

- **No dependencies, no `unsafe`, no panics.** Only `+ - * /`, comparisons and conversions on the evaluation path. No `mul_add`, and nothing reordered.
- **Trilinear is untouched.** Its code and its digest constant do not change.
- **No wildcard arm** on `Interp` inside the crate.
- **Binary data** in the oracle: little-endian `f32` files, never text.
- **Self-test style:** every case asserts the exit code AND the `reason`, next to a passing control.
- **Decisions, the brief and templates are read-only.** If a measured figure contradicts DEC-009 or the brief, write the proposed wording in the handback for the user. If the spec is ambiguous, STOP and ask. Do not guess.
- **CI job names stay.** Add steps inside the existing jobs.
- **Branch:** `feat/spec-018-tetrahedral`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-018`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the failing-first evidence (the tests-first commit SHA, and each test's failure);
   - the identity, affine, tie and neutral results, and the digest constant;
   - the per-file tetrahedral table (max and p99 of `e`, the exact fraction, `slack_used`), native and container;
   - the CI job ids of the test legs and the four oracle jobs;
   - the mutant list, with kills, survivors and residue;
   - any proposed DEC-009 or brief wording;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-018 verify`.
4. Open the PR from `feat/spec-018-tetrahedral`, with the description from `just pr-body SPEC-018 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
