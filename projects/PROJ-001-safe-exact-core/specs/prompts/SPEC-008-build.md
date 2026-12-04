You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-008 (Adobe parser). Handoff: HANDOFF-028.

Read files in order, before writing anything:

1. /AGENTS.md — conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-028-build-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md — your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md.
4. Every decision in the handoff: DEC-003, DEC-004, DEC-005, DEC-009, DEC-010, DEC-011, DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-008-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro.md — the spec. Read "Behaviour", the pinned outcomes table and "Nearest wrong behaviour" twice. The token-end and rule-owner table says where every token ends and which file decides each rule; do not decide a rule anywhere else.
7. All of /src/parse/, /src/model/, /src/error.rs, /tests/parse_core.rs, and in /tests/corpus.rs the generator, `parse_manifest`, the check functions and their red cases.
8. /tests/corpus/tier1/MANIFEST.tsv and /tests/corpus/README.md.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-008-adobe-parser-1d-and-3d-bodies-keywords-strict-and-lenient-ro-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Stub the public types (`parse`, `Parsed`, `Cube`, `Body`, the new kinds) so the tests compile. Write `parse_matches_pinned_outcomes` and the rest of the spec's Failing Tests, and watch them fail for the right reason. If any pinned row disagrees with what the spec's rules give on the committed bytes, stop and ask; do not change the row.
2. Refactor the scanner into `LineScanner` (move `scan_lines`' loop state into it; leave `scan_line` alone) and confirm every SPEC-007 test still passes before building on it.
3. Add the rule-table rows, warning kinds and error kinds in `diag.rs`, then `src/model/cube.rs`, then `src/parse/reader.rs`: the line dispatch (comments, words as numbers, keyword lines in the header, data rows, keyword lines after data), the `TITLE` table, values and value counts, the domain at the end of the header, the row count at the end of input, then the table.
4. Make the two `limits.rs` changes (return the size; drop the 10-digit cap) and update `refusals_3d`.
5. Edit the two manifest notes with a script that rewrites only column 6 of those two rows; check `git diff` shows exactly two changed manifest lines.
6. Run the mutant families yourself before opening the PR. For every item in the spec's "Nearest wrong behaviour", and for each rule's edges as one family (where the token starts, where it ends, its spelling and case, its position on the line, both modes), build the mutant, run the tests, restore. Also mutate each new rule-table row once. List every mutant in the handback with the test that killed it; for a survivor, either add the test that kills it or say why it cannot change the output for input a real file could contain.
7. Run `cargo test --locked` on the host and on MSRV 1.90, the wasm test strategy (DEC-012), `just gates`, `just validate`. Update `docs/api-contract.md`, `docs/data-model.md`, the crate-level doc in `src/lib.rs` and `tests/corpus/README.md`.

Rules:

- No dependency of any kind. No `unsafe`. No panic on any input; the panic lints are deny-level. Use `get`, iterators, `checked_*`.
- Assert exact values (kind, line, column, warnings in order), never just `is_err()` or `is_ok()`.
- No `if strict` outside `diag.rs`.
- The parser never holds a vector of lines and never reserves the declared row count up front.
- `tests/parse.rs` reads no files (it runs under wasmtime); corpus checks go in `tests/corpus.rs`.
- Do not edit DEC-004, DEC-005, the corpus files, or any manifest cell other than the two notes. If something contradicts a decision, record it in `guidance/questions.yaml` and the handback.
- If the spec is ambiguous, STOP and ask. Do not guess.
- Branch: `feat/spec-008-adobe-parser`. One cycle per PR.
- Everything you commit is public-friendly (DEC-011).
- Cost: sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your own build session to `cost.sessions`; leave that to `just handback-sync SPEC-008`.

When done:

1. Fill in the handoff's `handback:` front-matter AND its `## Handback` section, including the mutant list, the reflection and a real `tokens_total` with its `basis`. Not optional.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-008 verify`.
4. Open the PR from `feat/spec-008-adobe-parser`, with the description from `just pr-body SPEC-008 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
