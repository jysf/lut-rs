You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-037 (`Cube::canonical_bytes`). Handoff: HANDOFF-107.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-107-build-canonical-bytes.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-037-canonical-bytes.md: the spec.
4. /decisions/DEC-016-canonical-bytes-format-v1.md (normative), then DEC-015, DEC-004, DEC-006, DEC-003 and DEC-014.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-037-canonical-bytes-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- the code and DEC-016 disagree, or a test would pass only with a change to DEC-016's layout;
- T1's 99 bytes, `CANONICAL decoded=118`, `CANONICAL roundtrip=109 skipped=9` or T5's digest `0xD956A0C26BDDB988` come out different;
- any existing test fails or any existing digest moves;
- a nearest wrong behaviour M1 to M12 is not caught by every test its row names.

**Order of work:**
1. **Tests first.** T1 to T5 in `tests/canonical.rs`, against the public names in the spec; commit them, saying they do not compile without `canonical_bytes`.
2. **The code:** `src/canonical.rs` and `mod canonical;`; T1 to T5 green in debug and release.
3. **Nearest wrong behaviours** M1 to M12 as the spec's table says, each a scratch edit of `src/canonical.rs`, run, restored.
4. **Fuzz:** K1 to K4 in `fuzz/src/check.rs`, called from `parse_write_parse`, and the `LUT_RS_FUZZ_FAULT=canonical` hook read in the target; the 300-second run and the two 60-second runs.
5. **Gate line:** `--test canonical` on the `wasm-test` gate's release line, with the gate's time before and after.
6. **Docs:** rustdoc and its doctest, `docs/api-contract.md`, `docs/data-model.md`, the README and the CHANGELOG.
7. **Checks:** `just gates`; `just validate` and `just decisions-index --check`.
8. **Push** `feat/spec-037-canonical-bytes`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-107.
- No new dependency, no `unsafe`, no panic path, no float arithmetic in `canonical_bytes`.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-107's `handback:` block and its `## Handback` section with:
- your commits;
- the evidence that T1 to T5 were written before `canonical_bytes`;
- the three printed lines and the debug and release times of `tests/canonical.rs`;
- each nearest-wrong run (mutant, failing tests and one failure line each);
- the fuzz summary lines (the 300-second run and the two 60-second runs);
- the `wasm-test` gate's time before and after;
- gate counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
