You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-004 (Oracle container and comparison scripts). Handoff: HANDOFF-012.

Read files in order, before writing anything:

1. /AGENTS.md — conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-012-build-oracle-container-and-scripts.md — your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md.
4. Every decision in the handoff: DEC-009, DEC-011, DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-004-oracle-container-and-scripts.md — the spec.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-004-oracle-container-and-scripts-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `oracle/selftest.sh` with the cases in the spec's Failing Tests and `oracle/oracle.py` stubs; watch every case fail (no tool yet).
2. Implement `compare` first (it needs no tool) and make `p99_definition` and `compare_exit_codes` pass. Then the OCIO subcommands and cases, then the ffmpeg ones.
3. Write `oracle/Dockerfile` and `oracle/PINS`, build the container (or say why you could not), and run the self-test inside it. Re-measure every number in "Verified at design time" on the container's tools and write `oracle/FINDINGS.md`.
4. Add the workflow, the `just oracle-selftest` recipe, the provenance and questions edits, then run `cargo test --locked` and `just gates`.

Rules:

- Run the tools; never read their source. No dependency in the crate; nothing under `src/` or `tests/` changes.
- Every self-test case asserts the exit code and the `reason`, never only "it failed". Use the spec's threshold pairs.
- Do not weaken a bound to make a case pass; if one does not hold, record the measurement and stop and ask.
- Do not edit any decision. Contradictions go to `guidance/questions.yaml` and the handback.
- If the spec is ambiguous, STOP and ask. Do not guess.
- Branch: `feat/spec-004-oracle-container`. One cycle per PR.
- Everything you commit is public-friendly (DEC-011).
- Cost: sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your own build session to `cost.sessions`; leave that to `just handback-sync SPEC-004` (see signal `build-prompt-cost-writer`).

When done:

1. Fill in the handoff's `handback:` front-matter AND its `## Handback` section, including the reflection and a real `tokens_total` with its `basis`. Not optional.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-004 verify`.
4. Open the PR from `feat/spec-004-oracle-container`, with the description from `just pr-body SPEC-004 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
