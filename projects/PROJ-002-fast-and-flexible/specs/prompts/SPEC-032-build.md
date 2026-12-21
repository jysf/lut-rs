You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-032 (`compose`). Handoff: HANDOFF-094.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-094-build-compose.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-032-compose.md: the spec.
4. DEC-006, DEC-009, DEC-010 and DEC-014.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-032-compose-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- a pinned figure does not hold on your host: any of T4's 36 pins differs, T3 does not fail at index 13 channel 0, or the oracle checks other than 11 pairs or its worst `e` exceeds 1e-6;
- a rule in the spec cannot be written as stated (for example, the T1 nearest-wrong behaviours are not all caught).

**Order of work:**
1. **Tests first.** Write `tests/compose.rs` (T1 to T5). Show they fail (they do not compile) before `compose` exists, and say so in the commit message.
2. **The function**, then T1 to T4 green; compute and pin T5's digest.
3. **Nearest wrong behaviours** from T1, each in a scratch edit, caught, restored.
4. **Fuzz target and CI**, then a 60-second local fuzz run.
5. **Oracle**: write the self-test cases first, show them red against the unfinished script, then the script, the pair list and the example; run both natively.
6. **Docs and DEC-006.**
7. **Checks:**
   - `just gates`;
   - `just validate` and `just decisions-index --check`;
   - `REQUIRE_ALL=1 just gates-selftest`, once, at the end, logged to a file.
8. **Push** `feat/spec-032-compose`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-094.
- No new dependency, no `unsafe`, no panic path in `src/`.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-094's `handback:` block and its `## Handback` section with:
- your commits;
- the red evidence (tests before the function, oracle cases before the script);
- the nearest-wrong runs;
- T4's printed figures (all 36 matched, or the STOP) and T5's digest;
- the oracle's last line and each self-test case's result;
- the 60-second fuzz run's summary;
- gate and self-test counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
