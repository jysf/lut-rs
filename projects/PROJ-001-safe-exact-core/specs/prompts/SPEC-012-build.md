You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-012 (the `# lut-rs v1:` encoding comment). Handoff: HANDOFF-039.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-039-build-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md.
4. DEC-015 (proposed with this design), DEC-007, DEC-005, DEC-004, DEC-009, DEC-010 and DEC-014.
5. /guidance/constraints.yaml and /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-012-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md: the spec. Read "Behaviour", "Nearest wrong behaviour" and "Failing Tests" twice.
7. The code:
   - /src/parse/reader.rs (`comment`) and /src/parse/diag.rs (`Rule`, `outcome`, `WarningKind`);
   - /src/model/ and /src/write.rs;
   - /fuzz/src/check.rs and /fuzz/src/generate.rs;
   - /tests/corpus.rs, /tests/corpus/tier1/MANIFEST.tsv and /tests/corpus/observe_ocio.sh;
   - /tests/write.rs, /tests/properties.rs and /tests/parse_core.rs.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-012-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `src/encoding.rs` with the public types, the token table, and a `read_comment` stub. Add `Cube::encoding`. Then write `tests/encoding.rs`, the new tests in `tests/write.rs`, `tests/properties.rs` and `tests/parse_core.rs`, and the seven fixtures with their manifest rows and pinned outcomes. Watch every test fail for the right reason.
2. Build `read_comment` (one owner of the grammar) until `tests/encoding.rs`'s grammar and token tests pass.
3. Wire the reader: the four rows, and `Rule::EncodingComment` in `outcome` and its unit-test table. Wire the writer: line 0, and `EncodingMarker` in its order.
4. Amend P2 in `check_modes`. Add `encoding` to `same_cube_bits`, and the `EncodingMarker` row to `explain_refusal`. Extend both generators and their reach tests. Write `p2_allows_encoding_warnings_only` and watch each synthetic violation rejected.
5. Fill the fixtures' OCIO column with `tests/corpus/observe_ocio.sh --update`, in native mode, for the seven new files only. If a fixture is not `accept`, STOP and report it.
6. Update `docs/api-contract.md` and `docs/data-model.md`.
7. Run the mutant families yourself before opening the PR.
   - For every item in "Nearest wrong behaviour", build the mutant, run the tests, then restore.
   - For every "X before Y" in the spec, build the order mutant with the two faults adjacent.
   - Before calling a pre-check equivalent, try inputs that also carry a later fault, and list them.
   - Inject one real fault in a copy (`acescct` matched by `starts_with("acescc")`), confirm the tests and a 60-second `parse_write_parse` run find it, then restore.
   - List every mutant in the handback.
8. Run `cargo test --locked` on the host and on MSRV 1.90, the wasm test strategy (DEC-012), `FUZZ_SECONDS=60 ./ci/gates.sh fuzz`, `just gates`, `just validate` and `just decisions-index --check`.

Rules:

- **Dependencies and `unsafe`.** No dependency and no `unsafe` in the main crate. The fuzz crate's dependencies stay as DEC-014 lists them.
- **No panics in the library.** Panic lints are deny-level there; tests and the fuzz crate may panic.
- **One owner for the grammar.** The token list exists only in `src/encoding.rs`.
- **Never an error.** The encoding comment never produces a `ParseError` in either mode, apart from the existing text and indentation rules that already apply to any comment.
- **Assert exact values.** Never assert just `is_err()` or `is_ok()`.
- **The manifest.** Do not reword existing manifest rows or the brief's reader-table labels.
- **Decisions are read-only.** Do not edit DEC-007 or DEC-015. If the spec is ambiguous, STOP and ask. Do not guess.
- **Branch:** `feat/spec-012-encoding`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-012`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section: the mutant list, the OCIO column output, the local fuzz numbers, the reflection, and a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-012 verify`.
4. Open the PR from `feat/spec-012-encoding`, with the description from `just pr-body SPEC-012 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
