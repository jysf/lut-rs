You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-038 (`compare`). Handoff: HANDOFF-108.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-108-build-compare.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-038-compare.md: the spec. "The rule" is normative.
4. DEC-006, DEC-003, DEC-004, DEC-012 and DEC-014.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-038-compare-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- the code, the test oracle and the spec's rule disagree, or a test would pass only with a change to the rule;
- `COMPARE oracle=400`, `COMPARE symmetric=316` or T7's digest `0x313D070725260EE3` come out different;
- moving the corpus loader changes any printed line or the digest of `tests/canonical.rs`;
- any existing test fails or any existing digest moves;
- a nearest wrong behaviour M1 to M13 is not caught by every test its row names.

**Order of work:**
1. **Corpus move.** The embedded corpus list, the MANIFEST check and `corpus()` from `tests/canonical.rs` into `tests/support/corpus.rs`; `tests/canonical.rs` green, its printed lines unchanged. Commit.
2. **Tests first.** T1 to T7 in `tests/compare.rs`, against the public names in the spec; commit them, saying they do not compile without `compare`.
3. **The code:** `src/compare.rs` and the `lib.rs` lines; T1 to T7 green in debug and release, and on wasm32.
4. **Nearest wrong behaviours** M1 to M13 as the spec's table says, each a scratch edit of `src/compare.rs`, run, restored.
5. **Fuzz:** C1 to C5 and the `LUT_RS_FUZZ_FAULT=compare` hook in `fuzz/fuzz_targets/compose.rs`; the 300-second run and the two 60-second runs.
6. **Gate line and package list:** `--test compare` on the `wasm-test` gate's release line (the gate's time before and after); `src/compare.rs` in `ci/package-files.txt`.
7. **Docs:** rustdoc and its doctest, `docs/api-contract.md`, the README and the CHANGELOG.
8. **Checks:** `just gates`; `just validate` and `just decisions-index --check`.
9. **Push** `feat/spec-038-compare`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-108.
- No new dependency, no `unsafe`, no panic path, no arithmetic in `compare` beyond the rule's.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-108's `handback:` block and its `## Handback` section with:
- your commits;
- the evidence that T1 to T7 were written before `compare`;
- `tests/canonical.rs`'s printed lines before and after the corpus move;
- the three printed lines of `tests/compare.rs` and its debug and release times, and the wasm32 digest;
- each nearest-wrong run (mutant, failing tests and one failure line each);
- the fuzz summary lines (the 300-second run and the two 60-second runs);
- the `wasm-test` gate's time before and after;
- gate counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
