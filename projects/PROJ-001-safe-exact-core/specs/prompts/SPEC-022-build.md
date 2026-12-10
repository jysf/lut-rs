You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-022 (GPU export). Handoff: HANDOFF-061.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-061-build-gpu-export-lut-009-to-rgba-f32-to-rgba-f16-bits-with-an-over.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md.
4. DEC-008, DEC-006, DEC-003, DEC-004, DEC-011 and DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-022-gpu-export-lut-009-to-rgba-f32-to-rgba-f16-bits-with-an-over.md: the spec. Read "Behaviour", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-022-gpu-export-lut-009-to-rgba-f32-to-rgba-f16-bits-with-an-over-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- your host's hardware digest is not `0xe063384da55e2325`;
- your conversion disagrees with the hardware on any IEEE vector;
- a sampling model misses its bound on any corpus table;
- the release exhaustive test takes over 60 seconds on a CI runner.

Work test-first:
1. Add stubs. The three methods return an empty `Vec` (or `Ok` of one), `f32_to_f16_bits` returns 0, `F16Overflow` exists, and the pinned digests are 0.
2. Write every test in "Failing Tests", and the gate self-test case. Commit them on their own and push that commit. Record, for the handback, each test's failure against the stubs.
3. Reproduce the hardware digest on the host with a C program using clang's `_Float16`, outside the repository. Then implement the conversion, the exports and the error, and pin the digests.
4. Write the docs: rustdoc, `docs/api-contract.md`, `src/lib.rs`, `docs/provenance.md` and README. Grep for each changed claim, as AGENTS.md section 15 item 9 asks.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", run the tests on each, and restore. Before calling any mutant equivalent, pair it with a second fault, and list the pair.
- **Checks.** Run `cargo test --locked`, `cargo test --locked --release --lib`, `just gates`, `ci/gates-selftest.sh` (at least the new case and the `test` cases), `just validate` and `just decisions-index --check`.
- **CI.** Push. Read the logs of both test jobs and the wasm-test job with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`:
  - `f16_exhaustive` ran (not ignored), and how long it took;
  - the export digests passed;
  - every existing digest test passed.

Rules:

- **No change to evaluation, apply, the reader, the writer, `tests/corpus/` or `fuzz/`.** Every existing digest stays the same.
- **`[dependencies]` stays empty.** Add no dev-dependency. Use no `unsafe` and no `f16` type.
- **Clean room.** Write the conversion from the binary16 format definition, and read no copyleft implementation.
- **Decisions, the brief and templates are read-only.** If the spec is ambiguous, STOP and ask. Do not guess.
- **CI job names stay.**
- **Branch:** `feat/spec-022-gpu-export`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those.
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append to `cost.sessions`; leave that to `just handback-sync SPEC-022`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the tests-first commit SHA, and each test's failure against the stubs;
   - every test edited after the tests-first commit, with the reason;
   - the hardware digest command and result, and the Rust digest;
   - the exhaustive test's time on the host and in each test job;
   - the sampling models' measured maxima (the `f32` and binary16 exports, filtered and unfiltered) and the number of corpus tables;
   - the pinned export digests;
   - the CI job ids you read;
   - the mutant list, with kills, survivors and residue;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-022 verify`.
4. Open the PR from `feat/spec-022-gpu-export`, with the description from `just pr-body SPEC-022 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
