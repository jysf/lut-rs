You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-021 (STAGE-003 carry-over patch). Handoff: HANDOFF-059.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-059-build-stage-003-carry-over-patch-a-corpus-case-or-a-doctored-self.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md.
4. DEC-009, DEC-011 and DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-021-stage-003-carry-over-patch-a-corpus-case-or-a-doctored-self.md: the spec. Read "Behaviour", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-021-stage-003-carry-over-patch-a-corpus-case-or-a-doctored-self-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if ffmpeg's code for the constant table is not `k` on any platform, or if the crafted shaper's slack disagrees with your independent slack.

Work test-first:
1. Add stub faults that parse `floor_up:<d>` and `floor_out:<n>` and change nothing. Use placeholder checksums of 0 for the crafted file.
2. Write every case in "Failing Tests". Commit them on their own and push that commit. Record, for the handback, each case's failure against the stubs.
3. Measure the constant `c`, ffmpeg's code and `x - b` on the host. Implement the faults, then pin the margins and the checksums.
4. Write the FINDINGS note and the constant comments.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", run the self-tests on each, and restore. Before calling any mutant equivalent, pair it with a second fault, and list the pair.
- **Checks.** Run `oracle/per_image.sh --selftest`, the `per_sample.sh` self-test, `cargo test --locked`, `just gates`, `just validate` and `just decisions-index --check`.
- **CI.** Push. Run the oracle workflow on the branch (`gh workflow run oracle.yml --ref feat/spec-021-harness-pins`) if a path filter skips it. Read every oracle job's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`:
  - the six new cases' lines and their `max_d`, `min_d` and `outside` values;
  - the golden lines;
  - the real corpus's `PERIMAGE` lines, which must be unchanged.

Rules:

- **No change under `src/`, `tests/corpus/` or `fuzz/`.** Every digest stays the same.
- **ffmpeg is a black box.** Do not read its source.
- **Decisions, the brief and templates are read-only.** If the spec is ambiguous, STOP and ask. Do not guess.
- **CI job names stay.**
- **Branch:** `feat/spec-021-harness-pins`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those.
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append to `cost.sessions`; leave that to `just handback-sync SPEC-021`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the tests-first commit SHA, and each case's failure against the stubs;
   - every test edited after the tests-first commit, with the reason;
   - the measured `c`, `k` and `x - b` values per oracle job;
   - the crafted file's checksums, and the independent slack check;
   - the CI job ids you read;
   - the mutant list, with kills, survivors and residue;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-021 verify`.
4. Open the PR from `feat/spec-021-harness-pins`, with the description from `just pr-body SPEC-021 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
