You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-002 (Provenance ledger). Handoff: HANDOFF-006.

Read files in order, before writing anything:

1. /AGENTS.md — conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-006-build-provenance-ledger.md — your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md.
4. Every decision in the handoff: DEC-003, DEC-009, DEC-011, DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-002-provenance-ledger.md — the spec.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-002-provenance-ledger-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `tests/provenance_ledger.rs` exactly as the spec's Failing Tests describe and watch it fail (the missing ledger).
2. Read the primary sources the spec lists and write `docs/provenance.md`. The design probe used search summaries only: read each page yourself and record the date you read it. Do not mark a row `verified` from memory or from the spec. If a page is unreachable, mark the row `unverified` and say what you tried.
3. Make the tests pass on the host and on the MSRV toolchain; run `just gates` and `just gates-selftest`.
4. Apply the brief and `guidance/questions.yaml` edits the spec names.

Rules:

- No dependency of any kind. No `unsafe`. No panic in the checker on any input.
- Do not edit DEC-009 or any other decision. If a finding contradicts one (the CLF terms are the likely case), record it in `guidance/questions.yaml` and in the handback.
- Never copy text, illustrations or sample code from any source; record facts and terms only. Never read a copyleft implementation.
- If the spec is ambiguous, STOP and ask. Do not guess.
- Branch: `feat/spec-002-provenance-ledger`. One cycle per PR.
- Everything you commit is public-friendly (DEC-011).
- Before you report done, sum your cost AFTER your last commit, push and CI wait, or label the figure a floor in its notes (SPEC-001 lesson).

When done:

1. Fill in the handoff's `handback:` front-matter AND its `## Handback` section, including the reflection and a real `tokens_total` with its `basis`. Not optional.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Append your build cost session to the spec's `cost.sessions` using /projects/_templates/prompts/cost-snippet.md.
4. Run: `just advance-cycle SPEC-002 verify`.
5. Open the PR from `feat/spec-002-provenance-ledger`, with the description from `just pr-body SPEC-002 build`.
6. Mark build `[x]` in the timeline with the PR number, cost and date.
