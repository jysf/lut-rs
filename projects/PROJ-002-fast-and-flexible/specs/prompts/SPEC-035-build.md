You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-035 (fast `u16` path). Handoff: HANDOFF-104.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-104-build-fast-u16-path.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-035-fast-u16-path.md: the spec.
4. DEC-006, DEC-010 and DEC-014.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-035-fast-u16-path-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- a stated figure does not hold on your host: the corpus list is not 58 tables (`D1` 5, `D3` 48, `Shaped` 5), or T1 or T3 reports any mismatch;
- the shared-loop refactor or the fast path moves any existing digest (evaluation, apply, bench);
- after the shared-loop refactor, any `u8` or `f32` bench path is more than 3% below the merge base in both host runs;
- the host bench shows `tetrahedral_u16_rgb` not faster than the merge base in both runs;
- a nearest wrong behaviour M1 to M10 is not caught by every test its row names.

**Order of work:**
1. **Tests first.** T1 (`tests/apply_u16_corpus.rs`), T5 (`tests/apply_int.rs`) and, once `src/fast_u16.rs` exists with table builders as stubs that return the general step, T2 to T4. Show they pass on the general path, and say so in the commit message.
2. **The shared loop:** `one` and `run` in `src/fast_u8.rs` generic over the sample type. Own commit; `just gates` green; digests unchanged; two bench runs of every path.
3. **The fast path** in `src/fast_u16.rs` and `apply_u16` calling it; T1 to T5 green.
4. **Gates:** the `test` gate's release line, `just u16-corpus`, the `test-u16-corpus` self-test case shown red on the host, and the `bench-slowdown` case run on the host (HANDOFF-104, Toolchain).
5. **Fuzz:** the tiled mode; the `apply` target's normal run, and the 120-second M1 run.
6. **Nearest wrong behaviours** M1 to M10, each a scratch edit, caught, restored.
7. **Bench:** two host runs on the merge base and two on the branch.
8. **Docs and DEC-006.**
9. **Checks:** `just gates`; `just validate` and `just decisions-index --check`; T1's and T3's threaded times.
10. **Push** `feat/spec-035-fast-u16-path`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-104.
- No new dependency, no `unsafe`, no panic path, and no allocation in `src/` but the tables, behind `try_reserve_exact`.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-104's `handback:` block and its `## Handback` section with:
- your commits;
- the evidence that T1 to T5 ran green on the general path before the fast path;
- each nearest-wrong run (mutant, test, failure line);
- T1's and T3's last lines and threaded host times, and the release `test` gate's time before and after;
- the bench runs: merge base, after the shared loop, and the branch (all seven lines with digests);
- the self-test results (`test-u16-corpus`; `bench-slowdown`'s six ratios);
- the fuzz summary lines;
- gate counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
