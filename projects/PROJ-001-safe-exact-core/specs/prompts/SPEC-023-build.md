You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-023 (benchmarks). Handoff: HANDOFF-063.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-063-build-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md.
4. DEC-010 (amended 2026-12-11), DEC-001, DEC-003, DEC-006, DEC-011, DEC-012 and DEC-014.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-023-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths.md: the spec. Read "Behaviour", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-023-benchmarks-lut-010-a-std-only-harness-the-brief-s-four-paths-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- on either CI runner, the control (identical code on both sides) gives any path a ratio outside [0.95, 1.05] in any run you observe;
- a CI `bench` job takes over 20 minutes;
- the bench does not build against main's library;
- any existing test or digest changes.

Work test-first:
1. Add the `bench/` crate with stubs: `compare` always passes, `run` prints nothing, and the pinned digests are 0. Add the `bench` gate and the two self-test cases.
2. Write every test in "Failing Tests". Commit them on their own and push that commit. Record, for the handback, each test's failure against the stubs.
3. Implement the workload, the runs and the decision, then pin the digests from the host.
4. Add the CI job, the `just bench` recipe, `docs/benchmarks.md`, the README line and the `throughput-target` note. Fill the measurements from the first green CI `bench` runs.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", run the tests or the self-test case that should catch it, and restore. Before calling any mutant equivalent, pair it with a second fault, and list the pair. List the three by-reading items and what you read.
- **Checks.** Run `cargo test --locked`, `ci/gates.sh bench` with `BENCH_BASE=origin/main`, `just gates`, `ci/gates-selftest.sh` (at least the two new cases and the `test` cases), `just validate` and `just decisions-index --check`.
- **CI.** Push. Read the logs of both `bench` jobs and the `gates-selftest` job with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`:
  - each runner's CPU model and the report table;
  - the control ratios;
  - the pinned output digests, matching on both architectures;
  - `PASS bench-slowdown` and `PASS bench-bit-moved`.

  If api.github.com is unreachable, push the branch, say so in the handback, and stop there; the orchestrator opens the PR and reads the logs.

Rules:

- **No change under `src/`, `tests/`, `fuzz/`, `decisions/` or the brief**, and none to the root `Cargo.toml` or `Cargo.lock`. Every existing digest stays the same.
- **Dependencies.** The root `[dependencies]` stays empty. `bench/Cargo.toml` depends on `lut-rs` only, and uses no `unsafe`.
- **Decisions, the brief and templates are read-only.** If the spec is ambiguous, STOP and ask. Do not guess.
- **CI job names stay.** Only the new `bench` job is added.
- **Branch:** `feat/spec-023-benchmarks`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011): no host names or user paths.
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those.
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append to `cost.sessions`; leave that to `just handback-sync SPEC-023`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the tests-first commit SHA, and each test's failure against the stubs;
   - every test edited after the tests-first commit, with the reason;
   - the pinned input and output digests;
   - the control ratios from the host, each CI `bench` job and the `gates-selftest` job;
   - both runners' CPU models and the recorded medians;
   - the CI job ids you read;
   - the mutant list, with kills, survivors and residue;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-023 verify`.
4. Open the PR from `feat/spec-023-benchmarks`, with the description from `just pr-body SPEC-023 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
