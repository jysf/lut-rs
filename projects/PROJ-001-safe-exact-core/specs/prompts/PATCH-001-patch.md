# PATCH-001 patch pass (build): link the bench's parse path into its own binary

You are the implementer for PATCH-001, handoff HANDOFF-066. Read, in order:

1. `AGENTS.md` (the patch lane, test-first, git and PR conventions).
2. `projects/PROJ-001-safe-exact-core/patches/PATCH-001-bench-gate-link-the-parse-path-into-its-own-binary-so-evalua.md`: the problem, the evidence, the fix, its guardrails and the failing tests. It is the contract.
3. `decisions/DEC-010-fuzzing-benchmarks-portability-evidence.md` and `DEC-012-ci-gates-and-wasm-test-strategy.md`.
4. `bench/`, `ci/gates.sh` (`gate_bench`), `ci/gates-selftest.sh` (the three `bench-*` cases and `run_bench_case`), `.github/workflows/ci.yml` (the `bench` and self-test jobs), `docs/benchmarks.md`, `guidance/toolchain-brief.md`.

## Order of work

- **Tests first.** Add the self-test cases `bench-parse-isolated` and `bench-parse-placement` and commit them before the fix, with the red output for each in the commit message. If `bench-parse-placement` is green against today's single binary, say so in the commit message and keep it.
- **Fix.** Split the bench crate into the two binaries and update `gate_bench` as the patch says. Keep the workload code in one place.
- **Docs.** `docs/benchmarks.md` and `guidance/toolchain-brief.md`, as the patch says, including the known limit (placement within one family).
- **Checks.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test --release` in `bench/`; `ci/gates.sh bench` with `BENCH_BASE=origin/main`; `ci/gates-selftest.sh` locally where it runs; `just validate`.
- **CI.** Open the pull request (branch `patch/bench-parse-binary`, title `patch(PATCH-001): …`, body from `just pr-body PATCH-001 patch` if it works, otherwise by hand, ending with the Claude Code line). Read the `bench` jobs (both architectures) and the gates self-test job with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. The self-test must show the new cases red-then-green as the existing cases do, and the bench jobs must pass with every digest unchanged.

## Rules

- **No change to `src/`, the root `Cargo.toml` or `Cargo.lock`, `decisions/`, the brief or templates.** If the patch is ambiguous, STOP and ask; do not guess.
- **No change to the comparison**: thresholds, rounds, exit codes and the result-line format stay as they are.
- **STOP and report** on any of the patch's STOP conditions.
- **Commits** end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Never merge, never push to `main`, never enable auto-merge.
- **Public-friendly** (DEC-011): no host names or user paths in anything you commit.
- **The sandbox** rejects command lines containing the word "eval". Put such commands, and `nm | grep` filters naming evaluation symbols, in a script file.
- **Handback.** Fill HANDOFF-066's `handback:` block (status, agent, basis `transcript`, `tokens_total`, branch, PR, notes) and the patch's "Patch Completion" section. Sum your transcript after your last commit and CI wait, or label the figure a floor. Do not touch `cost.sessions`; the orchestrator runs `just handback-sync PATCH-001`.
