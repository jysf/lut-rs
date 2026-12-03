You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-003 (Table types and construction). Handoff: HANDOFF-009.

Read files in order, before writing anything:

1. /AGENTS.md — conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-009-build-table-types-and-construction.md — your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md.
4. Every decision in the handoff: DEC-003, DEC-004, DEC-006, DEC-011, DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-003-table-types-and-construction.md — the spec.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-003-table-types-and-construction-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `tests/table_types.rs` exactly as the spec's Failing Tests describe and watch it fail (it does not compile: the types do not exist). Use the probed bit patterns from "Verified at design time" as literals; if one does not reproduce, stop and ask.
2. Build `src/error.rs` and `src/model/*` to the spec's "Public surface" and "Behaviour", re-export from `src/lib.rs`, and make the tests pass on the host and on the MSRV toolchain.
3. Run the two adversarial checks in the spec (remove the end-node pin; remove the non-finite check in `from_table`), confirm each goes red for the right reason, and restore.
4. Run `just gates` and `just gates-selftest`; update `docs/api-contract.md` and `docs/data-model.md`.

Rules:

- No dependency of any kind. No `unsafe`. No panic on any input; the panic lints are deny-level.
- Assert exact error values in tests, never just `is_err()`.
- Do not edit any decision. If something contradicts one, record it in `guidance/questions.yaml` and in the handback.
- If the spec is ambiguous, STOP and ask. Do not guess.
- Branch: `feat/spec-003-table-types`. One cycle per PR.
- Everything you commit is public-friendly (DEC-011).
- Cost: sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your own build session to `cost.sessions`; leave that to `just handback-sync SPEC-003` (see signal `build-prompt-cost-writer`).

When done:

1. Fill in the handoff's `handback:` front-matter AND its `## Handback` section, including the reflection and a real `tokens_total` with its `basis`. Not optional.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-003 verify`.
4. Open the PR from `feat/spec-002-table-types-and-construction`, with the description from `just pr-body SPEC-003 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
