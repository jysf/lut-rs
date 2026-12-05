You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-011 (the `.cube` writer). Handoff: HANDOFF-036.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-036-build-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md.
4. DEC-003, DEC-004, DEC-005, DEC-006, DEC-007, DEC-009, DEC-010, DEC-012, DEC-013 and DEC-014.
5. /guidance/constraints.yaml and /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-011-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md: the spec. Read "Behaviour", "Nearest wrong behaviour" and "Failing Tests" twice.
7. The reader: /src/parse/number.rs, /src/parse/keyword.rs, /src/parse/lines.rs and /src/parse/reader.rs. The model: /src/model/. The fuzz crate: /fuzz/src/check.rs, /fuzz/src/generate.rs and /fuzz/fuzz_targets/. The gates: /ci/gates.sh and /ci/gates-selftest.sh. The oracle: /oracle/run.sh, /oracle/oracle.py and /tests/corpus/observe_ocio.sh.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-011-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `src/write.rs` with the public types and a `write` that returns a fixed error. Then write `tests/write.rs` and the new `tests/properties.rs` tests, including `explain_refusal` and `check_write` in `fuzz/src/check.rs` and `generate_cube` in `fuzz/src/generate.rs`. Watch every test fail for the right reason.
2. Build `write` until `tests/write.rs` passes on the host.
   - If a round trip fails on the current reader, that is a reader bug or a spec error. STOP and report the input. Do not weaken the property, and do not change the reader.
   - Generate the golden file once with `LUT_RS_BLESS=1`, read it by eye, and commit it.
3. Add `examples/write_samples.rs`, `tests/write_oracle.sh`, `tests/write_oracle.tsv` and `just write-oracle`. Run the script and `--selftest` in native mode. If a tool's result differs from the spec's table, STOP and report it.
4. Add `roundtrip_digits_every_f32` and `just write-exhaustive`, and run it once.
5. Add the `parse_write_parse` fuzz target, its `[[bin]]`, the gate's target list, the `fuzz-write` red case and the `LUT_RS_FUZZ_FAULT=write` hook. Run `FUZZ_SECONDS=60 ./ci/gates.sh fuzz` and `REQUIRE_ALL=1 ./ci/gates-selftest.sh`.
6. Update `docs/api-contract.md` ("Writing"), `docs/data-model.md` and `guidance/toolchain-brief.md`.
7. Run the mutant families yourself before opening the PR.
   - For every item in "Nearest wrong behaviour", build the mutant, run the tests, then restore.
   - For every "X before Y" in "Refusals and their order", build the order mutant with the two faults on adjacent lines.
   - Mutate `check_write` in both directions: too strict fails a correct writer, too loose misses a synthetic bad result.
   - Inject one real writer fault into a copy (trailing `Padding` not checked), and confirm that `tests/properties.rs` or a 60-second `parse_write_parse` run finds it. Restore it.
   - List every mutant in the handback.
8. Run `cargo test --locked` on the host and on MSRV 1.90, the wasm test strategy (DEC-012), `just gates`, `just validate` and `just decisions-index --check`.

Rules:

- **Dependencies and `unsafe`.** No dependency and no `unsafe` in the main crate. The fuzz crate's dependencies stay exactly as DEC-014 lists them.
- **No panics in the library.** Panic lints are deny-level there; tests and the fuzz crate may panic.
- **Reuse the reader's rules.** Use `MAX_MAGNITUDE`, the padding rule, the line classifier and `classify_keyword`. Do not copy them.
- **`numeric-contract-operations`.** Format with `core::fmt`, and compare with `to_bits` and `abs`. Do no other float arithmetic in `src/write.rs`.
- **Assert exact values.** Never assert just `is_err()` or `is_ok()`.
- **Corpus directory order.** The first corpus directory given to `cargo fuzz run` is `fuzz/corpus/<target>`.
- **Decisions are read-only.** Do not edit DEC-007, DEC-010 or DEC-014. If the spec is ambiguous, STOP and ask. Do not guess.
- **Branch:** `feat/spec-011-writer`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-011`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section: the mutant list, the oracle script output, the exhaustive count, the local fuzz numbers, the reflection, and a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-011 verify`.
4. Open the PR from `feat/spec-011-writer`, with the description from `just pr-body SPEC-011 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
