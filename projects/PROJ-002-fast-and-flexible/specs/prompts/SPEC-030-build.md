You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-030 (the cold-read context cut for build and verify sessions). Handoff: HANDOFF-084.

**Read these, in order, before writing anything.** This spec is the one that cuts the read, so its own build still reads the old way. Read only the `AGENTS.md` sections the handoff names, not the whole file.

1. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-084-build-cold-read-context-cut-for-build-and-verify-sessions.md: your handoff. Follow its "Context the Receiving Agent Needs" section, the toolchain note first.
2. /projects/PROJ-002-fast-and-flexible/specs/SPEC-030-cold-read-context-cut-for-build-and-verify-sessions.md: the spec.
3. `AGENTS.md` §11, §12, §13, §15 and §17, read with `awk` as the handoff shows.
4. DEC-004 and DEC-012.
5. /guidance/toolchain-brief.md and /guidance/constraints.yaml.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-030-cold-read-context-cut-for-build-and-verify-sessions-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- a moved body cannot stay verbatim (for example, it refers to "this section" in a way that breaks once moved): record the line instead of rewording it;
- the build fixed read is over the 38,000-byte budget after the move.

**Order of work:**
1. **Tests first.** Add the six cases to `ci/gates-selftest.sh`, and run them against the unchanged tree and gate. Then add `ci/agents-section.sh`, the recipe and the `agents` gate, still before the move, and run the six again. Record both results and their reasons, as the spec's Failing Tests asks, in the commit message.
2. **The move and the text updates.**
   - Move §15's build and verify bodies into `guidance/cycles/`, and leave the pointers in §15.
   - Add the §17 line, and update `CLAUDE.md`, `FIRST_SESSION_PROMPTS.md` and DEC-004's amendment.
   - Show with `diff` that each moved body is verbatim: compare `git show origin/main:AGENTS.md` cut to the subsection against the cycle file's rules section.
3. **Nearest wrong behaviours.** For each case that names one, build that wrong version in a scratch copy, confirm its case catches it, and restore.
4. **Checks.**
   - `just gates`;
   - `just gates-selftest`, all 76 cases. It is slow: run it once at the end, logged to a file;
   - `just validate` and `just decisions-index --check`;
   - the three `just agents-section` runs.
5. **Push** `feat/spec-030-cold-read-cut`. Do not open the PR.

**Rules:**
- Change only these files:
  - `ci/agents-section.sh`, `ci/gates.sh`, `ci/gates-selftest.sh`, `app.just`;
  - `guidance/cycles/build.md`, `guidance/cycles/verify.md`;
  - `AGENTS.md`, `CLAUDE.md`, `FIRST_SESSION_PROMPTS.md`;
  - `decisions/DEC-004-*.md`, and `decisions/INDEX.md` if needed;
  - the timeline and HANDOFF-084.
- POSIX sh only. Add no dependency.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback.** Fill HANDOFF-084's `handback:` block and its `## Handback` section with:
- your commits;
- the red evidence;
- the nearest-wrong runs;
- the verbatim `diff` results;
- each cycle's fixed read in bytes (from the gate's pass line);
- gate counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
