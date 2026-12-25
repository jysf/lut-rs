You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-034 (fast `u8` path). Handoff: HANDOFF-102.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-102-build-fast-u8-path.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-034-fast-u8-path.md: the spec.
4. DEC-006 and DEC-010.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-034-fast-u8-path-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- a stated figure does not hold on your host: the corpus list is not 58 tables (`D1` 5, `D3` 48, `Shaped` 5), or T1 reports any mismatch;
- the refactor or the fast path moves any existing digest (evaluation, apply, bench);
- the host bench shows either `u8` path slower than the merge base;
- a nearest wrong behaviour M1 to M9 is not caught by the test the spec names.

**Order of work:**
1. **Tests first.** T1 (`tests/apply_u8_exhaustive.rs`), T2 (`tests/apply_int.rs`) and, once the module file exists with its tables as stubs that call the general path, T3. Show they pass on the general path, and say so in the commit message.
2. **The refactor:** `Lut3d::locate_channel`, `Lut3d::interpolate`, `Lut1d::eval_channel`, called by the existing `eval`s. `just gates` green, digests unchanged, own commit.
3. **The fast path** in `src/fast_u8.rs` and `apply_u8` calling it; T1 to T3 green.
4. **Nearest wrong behaviours** M1 to M9, each a scratch edit, caught, restored.
5. **Bench:** two host runs on the merge base and two on the branch.
6. **Docs and DEC-006.**
7. **Checks:** `just gates`; `just validate` and `just decisions-index --check`; T1's threaded time.
8. **Push** `feat/spec-034-fast-u8-path`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-102.
- No new dependency, no `unsafe`, no panic path, no allocation in `src/`.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-102's `handback:` block and its `## Handback` section with:
- your commits;
- the evidence that T1 to T3 ran green on the general path before the fast path;
- each nearest-wrong run (mutant, test, failure line);
- T1's last line and threaded host time, and the release `test` gate's time before and after;
- the four bench runs (both `u8` lines with digests);
- gate counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
