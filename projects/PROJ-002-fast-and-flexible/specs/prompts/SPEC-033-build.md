You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-033 (`lut_from_hald`). Handoff: HANDOFF-096.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-096-build-lut-from-hald.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald.md: the spec.
4. DEC-006, DEC-009, DEC-010 and DEC-014.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- a stated figure does not hold on your host: the oracle checks other than 11 looks at 6 levels (132 comparisons, 6 identity checks), any comparison fails its bound (1 code; floor [-0.05, 1.05]), or a self-test case gives a reason other than the spec's;
- a rule in the spec cannot be written as stated (for example, a nearest-wrong behaviour of T1 to T4 is not caught, or the allocate-first fault does not crash the fuzz target).

**Order of work:**
1. **Tests first.** Write `tests/hald.rs` (T1 to T6 and T1b). Show they fail (they do not compile) before `lut_from_hald` exists, and say so in the commit message.
2. **The function and `HaldError`**, then T1 to T5 and T1b green; compute and pin T6's digest.
3. **Nearest wrong behaviours** from T1 to T4, each in a scratch edit, caught, restored.
4. **Fuzz target and CI**, then a 60-second local fuzz run.
5. **Oracle**: write the self-test cases first, show them red against the unfinished script, then the script, the look list, the example and the two `oracle.py` subcommands; run both natively.
6. **Docs and DEC-006.**
7. **Checks:**
   - `just gates`;
   - `just validate` and `just decisions-index --check`;
   - `REQUIRE_ALL=1 just gates-selftest`, once, at the end, logged to a file.
8. **Push** `feat/spec-033-lut-from-hald`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-096.
- No new dependency, no `unsafe`, no panic path in `src/`.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-096's `handback:` block and its `## Handback` section with:
- your commits;
- the red evidence (tests before the function, oracle cases before the script);
- the nearest-wrong runs;
- T6's digest, and the allocate-first fuzz run;
- the oracle's last line and each self-test case's result;
- the 60-second fuzz run's summary;
- gate and self-test counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
