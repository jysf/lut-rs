You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-007 (Reader core). Handoff: HANDOFF-022.

Read files in order, before writing anything:

1. /AGENTS.md — conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-022-build-reader-core.md — your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md.
4. Every decision in the handoff: DEC-003, DEC-005, DEC-010, DEC-011, DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-007-reader-core-tokenizer-own-number-grammar-parseoptions-and-si.md — the spec. Read "Behaviour" and the rule table twice.
7. /tests/corpus/tier1/MANIFEST.tsv and /tests/corpus/README.md — the outcomes the rule table must agree with.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-007-reader-core-tokenizer-own-number-grammar-parseoptions-and-si-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Re-run the number probe in "Verified at design time" on the MSRV toolchain and on the host. If any line differs from the spec, stop and ask.
2. Write the tests in the spec's Failing Tests (`tests/parse_core.rs` and the unit tests) and watch them fail. They fail to compile first; stub the types so they compile and fail for the right reason.
3. Build `src/parse/*` to the spec: the rule table in `diag.rs` first (the only place that knows lenient from strict), then the number grammar, the line scanner, the keyword set and the size limits. Re-export the public types from `src/lib.rs`.
4. Mutate each rule-table row once (swap its outcome), confirm exactly that rule's test fails, restore. List the rows you mutated in the handback.
5. Run `cargo test --locked` on the host and the MSRV toolchain, the wasm test strategy from DEC-012, `just gates`, `just validate`. Update `docs/api-contract.md`.

Rules:

- No dependency of any kind. No `unsafe`. No panic on any input; the panic lints are deny-level. Use `get`, iterators, `checked_*`.
- Assert exact error values (kind, line, column), never just `is_err()`.
- No `if strict` outside the rule table.
- Do not edit DEC-005, the corpus or the manifest. If something contradicts a decision, record it in `guidance/questions.yaml` and the handback.
- If the spec is ambiguous, STOP and ask. Do not guess.
- Branch: `feat/spec-007-reader-core`. One cycle per PR.
- Everything you commit is public-friendly (DEC-011).
- Cost: sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your own build session to `cost.sessions`; leave that to `just handback-sync SPEC-007`.

When done:

1. Fill in the handoff's `handback:` front-matter AND its `## Handback` section, including the reflection and a real `tokens_total` with its `basis`. Not optional.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-007 verify`.
4. Open the PR from `feat/spec-007-reader-core`, with the description from `just pr-body SPEC-007 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
