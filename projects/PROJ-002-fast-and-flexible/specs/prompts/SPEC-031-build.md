You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-031 (`Lut3d::resample`). Handoff: HANDOFF-090.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-090-build-lut3d-resample.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-031-lut3d-resample.md: the spec.
4. DEC-006, DEC-009, DEC-010 and DEC-014.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-031-lut3d-resample-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- a pinned figure does not hold on your host: T1 or T2 find a difference, T3 finds `C > 128`, T5 does not fail at index 13 channel 0, or the oracle checks other than 38 files or its worst `e` exceeds 1e-6;
- the new fuzz job cannot be a copy of the existing one with only its name, id, `FUZZ_TARGETS` and artifact name changed.

**Order of work:**
1. **Tests first.** Write `tests/resample.rs` (T1 to T6). Show they fail (they do not compile) before `resample` exists, and say so in the commit message.
2. **The function**, then T1 to T5 green; compute and pin T6's digest.
3. **Nearest wrong behaviours** from the Failing Tests, each in a scratch edit, caught, restored.
4. **Fuzz target and CI jobs**, then a 60-second local fuzz run.
5. **Oracle script, `cube-table`, the example and the self-test**, run natively.
6. **Docs and DEC-006.**
7. **Checks:**
   - `just gates`;
   - `just validate` and `just decisions-index --check`;
   - `REQUIRE_ALL=1 just gates-selftest`, once, at the end, logged to a file.
8. **Push** `feat/spec-031-resample`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-090.
- No new dependency, no `unsafe`, no panic path in `src/`.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-090's `handback:` block and its `## Handback` section with:
- your commits;
- the red evidence (tests before the function);
- the nearest-wrong runs;
- T3's worst `C` per table and T6's digest;
- the oracle's last line and each self-test case's result;
- the 60-second fuzz run's summary;
- gate and self-test counts;
- any deviation, and a note that the user must add the new fuzz job's name to the `main` ruleset's required checks.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
