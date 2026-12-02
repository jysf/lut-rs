You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-001 (Crate skeleton and CI gates). Handoff: HANDOFF-001.

Read files in order, before writing code:

1. /AGENTS.md — conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-001-build-crate-skeleton-and-ci-gates.md — your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md — the project context.
4. /projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md — the stage.
5. Every decision listed in the handoff: DEC-001, DEC-002, DEC-003, DEC-009, DEC-012.
6. /guidance/constraints.yaml — constraints for the paths you will touch.
7. /guidance/toolchain-brief.md — read it; it lists the gotchas.
8. /projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates.md — the spec.

Before coding, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-001-crate-skeleton-and-ci-gates-timeline.md
so anyone checking can see this cycle is live. If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `ci/gates-selftest.sh`, `tests/crate_metadata.rs` and `tests/platform_canary.rs` exactly as the spec's Failing Tests describe, and watch them fail.
2. Probe before building on an assumption (spec "Unprobed"): confirm `wasm32-wasip1`, `thumbv7m-none-eabi` and wasmtime work in CI. If they do not, set the timeline to `[?]`, record what failed, and stop; the architect will supersede DEC-012.
3. Implement the crate files and `ci/gates.sh` until the tests pass.
4. Determine how cargo-deny covers dev-dependencies and record the answer (acceptance criteria and handoff).

Rules:

- Do not add any dependency, runtime or dev.
- Do not violate constraints. If one needs breaking, STOP and ask.
- For non-trivial decisions, create /decisions/DEC-NNN-<slug>.md with an honest confidence value.
- If the spec is ambiguous, STOP and ask. Do not guess.
- Branch: `feat/spec-001-crate-skeleton-and-ci-gates`. One cycle per PR.
- Everything you commit is public-friendly (DEC-011).

When done:

1. Fill in the handoff's `handback:` front-matter AND its `## Handback` section, including the four reflection questions and a real `tokens_total` with its `basis`. Not optional.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Append your build cost session to the spec's `cost.sessions` using the snippet in /projects/_templates/prompts/cost-snippet.md (real numbers, never invented).
4. Run: `just advance-cycle SPEC-001 verify`.
5. Open the PR from `feat/spec-001-crate-skeleton-and-ci-gates`, with the description from `just pr-body SPEC-001 build`; tick the constraints you checked.
6. Mark build `[x]` in the timeline with the PR number, cost and date:
     - [x] **build** — prompt: `prompts/SPEC-001-build.md`
            PR #NNN, $X.XX, completed YYYY-MM-DD
