You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-036 (strided `apply_*`). Handoff: HANDOFF-106.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-106-build-strided-apply.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-036-strided-apply.md: the spec.
4. DEC-006, DEC-010 and DEC-014.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-036-strided-apply-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- the refactor moves any existing digest (evaluation, apply, bench) or fails any existing test;
- after the refactor commit, any bench path is below 0.97 of the merge base in both host gate runs;
- T1 does not count 3,600 cases, or any T1 to T4 case differs;
- a strided figure in the 1080p timing is more than 10% slower than its contiguous figure;
- a nearest wrong behaviour M1 to M8 or M11 is not caught by every test its row names.

**Order of work:**
1. **Tests first.** T1 to T4 in `tests/apply_strided.rs`, against the public names in the spec; commit them, saying they do not compile without the strided forms.
2. **The refactor:** `Rows`, `check_rows`, `for_rows`, `Cube::apply_rows`, `fast_u8::drive` and `run_rows`, `rows: Option<Rows>` through `d3`, `d1` and `with_tables`, with `one`, `run` and the general pixel loop unchanged (the spec's "The code shape"). Own commit; every existing test green; digests unchanged; two bench gate runs against the merge base.
3. **The public forms** and `ApplyError::Stride` and `RowsLength`; T1 to T4 green; T2 in the `test` gate's release line.
4. **Fuzz:** the strided mode and the `LUT_RS_FUZZ_FAULT=strided` hook; the 300-second run and the two 60-second runs.
5. **Nearest wrong behaviours** M1 to M11 as the spec's table says, each a scratch edit, run, restored.
6. **Bench:** two final host gate runs, and the 1080p timing (a scratch example, not committed).
7. **Docs.**
8. **Checks:** `just gates`; `just validate` and `just decisions-index --check`.
9. **Push** `feat/spec-036-strided-apply`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-106.
- No new dependency, no `unsafe`, no panic path, no allocation in `src/`.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-106's `handback:` block and its `## Handback` section with:
- your commits;
- the evidence that T1 to T4 were written before the strided forms;
- each nearest-wrong run (mutant, tests run, failing tests and their failure lines), and M9's and M10's figures;
- T1's printed line and the debug and release times of `tests/apply_strided.rs`;
- the bench gate runs: after the refactor (two) and the branch (two), all seven lines each;
- the 1080p timing table;
- the fuzz summary lines (the normal run and the two 60-second runs);
- gate counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
