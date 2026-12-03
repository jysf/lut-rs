You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-005 (Test corpus). Handoff: HANDOFF-015.

Read files in order, before writing anything:

1. /AGENTS.md — conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-015-build-test-corpus.md — your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md.
4. Every decision in the handoff: DEC-005, DEC-009, DEC-011, DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-005-test-corpus.md — the spec.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-005-test-corpus-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `tests/corpus.rs` with the cases in the spec's Failing Tests and watch them fail (no corpus exists). Put the reader-row names in a literal list copied from the brief's table.
2. Build the tier-1 generator and files, then the manifest and property checks, then `observe_ocio.sh` and the `ocio` column (run with `ORACLE_HOST=1`; do not start Docker).
3. Tier 2: `regen_tier2.sh`, the baked files and sidecars, the `--check`. Probe and record what the tool writes without a shaper and whether host and container bytes match (the container only if it is already running; do not start Docker, say so in the handback).
4. Tier 4 script and `fetch_selftest.sh`; tier 3 (read each licence page yourself; zero files is a valid result); `NOTICE`, `README.md`, `.gitignore`, the `oracle/selftest.sh` margin tightening with a mutant for each, the workflow edit, provenance rows, questions.
5. Run `cargo test --locked` (host and MSRV), `just gates`, the two scripts, `just validate`.

Rules:

- Run the tools; never read their source. No dependency; no change under `src/`.
- Every red case asserts the rule it names; give each a control and an at-the-bound case.
- Do not edit any decision. Contradictions go to `guidance/questions.yaml` and the handback.
- If the spec is ambiguous, STOP and ask. Do not guess.
- Branch: `feat/spec-005-test-corpus`. One cycle per PR. Everything committed is public-friendly (DEC-011).
- Cost: sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor. Do not append your own build session to `cost.sessions`; leave that to `just handback-sync SPEC-005`.

When done:

1. Fill the handoff's `handback:` front-matter AND its `## Handback` section, including the reflection and a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-005 verify`.
4. Open the PR from `feat/spec-005-test-corpus`, with the description from `just pr-body SPEC-005 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
