You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-010 (error taxonomy, security fixtures and the `parse` fuzz target). Handoff: HANDOFF-033.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-033-build-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md.
4. DEC-001, DEC-003, DEC-005, DEC-009, DEC-010, DEC-011, DEC-012 and DEC-014 (proposed with this design).
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md and /docs/license-policy.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-010-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md: the spec. Read "Behaviour", "Nearest wrong behaviour" and "Failing Tests" twice.
7. The reader: /src/parse/diag.rs, /src/parse/reader.rs and /src/parse/lines.rs. The tests: /tests/parse_core.rs, /tests/parse.rs and /tests/corpus.rs. The gate files: /ci/gates.sh, /ci/gates-selftest.sh, /.github/workflows/ci.yml and /app.just.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-010-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `fuzz/src/check.rs` and `fuzz/src/generate.rs` as stubs, then `tests/properties.rs`, `tests/security.rs` and the two new `tests/parse_core.rs` tests. Watch them fail for the right reason.
2. Build `check` (P1 to P6) and the generator until `tests/properties.rs` passes on the host. If a property fails on the current parser, that is a parser bug or a spec error: STOP and report the input. Do not weaken the property.
3. Build the fuzz crate:
   - `cargo +nightly-2026-07-11 fuzz init`, then edit to DEC-014's exact dependency (`libfuzzer-sys = "=0.4.13"`);
   - the two targets, with the `fault()` hook;
   - the `memory_bound` bin;
   - `.gitignore` entries;
   - commit `fuzz/Cargo.lock`.
   Check that `cargo metadata` for the fuzz crate lists exactly DEC-014's crates and versions. If it differs, stop and report.
4. Add the `fuzz` gate, its four self-test cases, the CI job, the self-test job's installs, and `just fuzz`. Run `FUZZ_SECONDS=60 ./ci/gates.sh fuzz` and the gate self-test locally.
5. Change the `DialectMix` text. Add the error table and the memory bound to `docs/api-contract.md`, and the fuzz facts to `guidance/toolchain-brief.md`.
6. Run the mutant families yourself before opening the PR. For every item in "Nearest wrong behaviour", build the mutant, run the tests, then restore. For the property checker, mutate in both directions: a checker that is too strict fails on the corpus, and one that is too loose misses a synthetic wrong position. For every "X before Y" in the spec, build the order mutant. Also inject one real parser fault into a copy of `src/` (a column off by one in `ValueCount`), and confirm `tests/properties.rs` or a short fuzz run finds it. Restore it. List every mutant in the handback.
7. Run `cargo test --locked` on the host and on MSRV 1.90, the wasm test strategy (DEC-012), `just gates`, `just validate` and `just decisions-index --check`.

Rules:

- **Dependencies and `unsafe`.**
  - No dependency in the main crate, and no `unsafe` in it.
  - The fuzz crate has exactly DEC-014's dependency.
  - The counting allocator is the only `unsafe`, in `memory_bound`.
- **No panics in the library.** Panic lints are deny-level there; tests and the fuzz crate may panic.
- **Shared files compile on both toolchains.** `check.rs` and `generate.rs` must compile on stable, MSRV 1.90 and the pinned nightly.
- **Assert exact values.** Never assert just `is_err()` or `is_ok()`.
- **Corpus directory order.** The first corpus directory given to `cargo fuzz run` is `fuzz/corpus/<target>`, never `tests/corpus/tier1`.
- **Decisions are read-only.** Do not edit DEC-010 or DEC-014. If the spec is ambiguous, STOP and ask. Do not guess.
- **Branch:** `feat/spec-010-fuzz-and-taxonomy`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-010`.

When done:

1. Fill in the handoff's `handback:` front-matter AND its `## Handback` section: the mutant list, the local fuzz run numbers, the reflection, and a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-010 verify`.
4. Open the PR from `feat/spec-010-fuzz-and-taxonomy`, with the description from `just pr-body SPEC-010 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
