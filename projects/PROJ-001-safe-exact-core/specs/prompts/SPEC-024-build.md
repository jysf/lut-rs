You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-024 (throughput optimisation). Handoff: HANDOFF-065.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-065-build-throughput-optimisation-reach-50-mp-s-tetrahedral-u16-rgb-on.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md.
4. DEC-010, DEC-006, DEC-003, DEC-001, DEC-011 and DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-024-throughput-optimisation-reach-50-mp-s-tetrahedral-u16-rgb-on.md: the spec. Read "Verified at design time", "Outputs", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-024-throughput-optimisation-reach-50-mp-s-tetrahedral-u16-rgb-on-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- any existing test, digest or oracle result changes;
- the lints can only be met with an `#[allow]` of `indexing_slicing`, `arithmetic_side_effects`, `unwrap_used` or `panic`;
- any x86_64 `bench` run of the final commit has tetrahedral `u16` below 50 MP/s (report the per-CPU table, as the spec says; the user decides);
- a CI `bench` job takes over 20 minutes.

Work test-first:
1. Add the private fast tetrahedral function and the case table as stubs (`[0.0; 3]`, an all-zero table), not yet called by `eval`. Write every test in "Failing Tests". Commit them on their own and push that commit. Record, for the handback, each test's failure against the stubs.
2. Implement the case table and the four-corner fetch, and route `Lut3d::eval`'s tetrahedral arm through them. Measure with `BENCH_BASE=<the tests-first commit> ci/gates.sh bench` on the host.
3. Optionally, trilinear's base-index fetch and the `apply.rs` lifts, each its own commit, each measured the same way. Keep a change only if it gains at least 3% on the host's tetrahedral `u16` (trilinear's own path for the trilinear fetch), and every equivalence test and digest still passes.
4. Update `docs/benchmarks.md` and the `throughput-target` notes from the CI runs.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", run the tests that should catch it, and restore. Touch the restored file or clean, so a stale test binary is not reused. Before calling any mutant equivalent, pair it with a second fault, and list the pair. List the by-reading items and what you read.
- **Checks.** Run `cargo test --locked`, `cargo test --locked --release`, `just gates`, `ci/gates.sh bench` with `BENCH_BASE=origin/main`, `just validate` and `just decisions-index --check`.
- **CI.** Push. Re-run the final commit's `bench` jobs until at least four x86_64 runs are recorded (`gh run rerun <run-id> --job <job-id>`). Read each `bench` job log, and the `gates-selftest`, fuzz and wasm jobs, with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`:
  - each run's CPU model and the report table (head median, ratio, verdict) for every path;
  - no "output changed" and no "slower";
  - the bench crate's pinned output digests passing on both architectures.

  If api.github.com is unreachable, push the branch, say so in the handback, and stop there; the orchestrator opens the PR and reads the logs.

Rules:

- **Bits.** No output bit moves. No test under `tests/` and no pinned digest is edited. The equivalence tests compare with `to_bits`.
- **No `unsafe`, SIMD, dependency or new public item.** `forbid(unsafe_code)` and the deny lints stay as they are.
- **No change to `bench/`, `ci/`, `.github/`, `decisions/` or the brief**, and none to the root `Cargo.toml` or `Cargo.lock`.
- **Decisions, the brief and templates are read-only.** If the spec is ambiguous, STOP and ask. Do not guess.
- **Branch:** `feat/spec-024-throughput`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011): no host names or user paths.
- **The sandbox** rejects command lines containing the word "eval", including `cargo test eval...` filters. Use a script file for those.
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append to `cost.sessions`; leave that to `just handback-sync SPEC-024`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the tests-first commit SHA, and each test's failure against the stubs;
   - every test edited after the tests-first commit, with the reason;
   - each optimisation commit with its host gate ratios, kept or dropped;
   - the per-CPU table: every x86_64 run (CPU model, run and job id, tetrahedral `u16` head median, head/base ratio), the aarch64 runs and the host, against 50 MP/s;
   - the CI job ids you read;
   - the mutant list, with kills, survivors and residue;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-024 verify`.
4. Open the PR from `feat/spec-024-throughput`, with the description from `just pr-body SPEC-024 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
