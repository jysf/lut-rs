You're the implementer for a spec-driven workflow. Cycle: build, rework round 2. Spec: SPEC-033 (`lut_from_hald`). Handoff: HANDOFF-098.

**Read, in order:**
1. /guidance/cycles/build.md, whole.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-098-build-lut-from-hald.md (your handoff).
3. The spec, projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald.md, especially every place marked "Round 2".
4. HANDOFF-097's `## Handback` (the punch list and its inputs).

**Timeline:** in projects/PROJ-002-fast-and-flexible/specs/SPEC-033-lut-from-hald-timeline.md, add the line "- [~] **build, round 2**: prompt prompts/SPEC-033-build-r2.md, handoff HANDOFF-098" under the build line. STOP and set it to `[?]` with a reason if a fix needs a file outside the allowed set, if the native run is not `looks=10 levels=6 comparisons=120 pass=120 identity=6`, if a self-test case gives a reason other than the spec's, or if either CI oracle job still fails on your head.

**Order of work:**
1. Self-test cases first (`hald_codes_up` and its control, the renumbered rows and counts), seen failing against the round-1 script, example and look list. Put the evidence in the commit message.
2. Then the fixes: the look list, `hald.sh`, `oracle.py`, `examples/oracle_hald.rs`.
3. Show `hald_codes_up` red against a scratch `hald.sh` that ignores the code check's exit status, then restore it.
4. Checks: `./oracle/hald.sh` and `./oracle/hald.sh --selftest` natively; `just gates`; `just validate`; `just decisions-index --check`.
5. Push `feat/spec-033-lut-from-hald`, wait for the oracle workflow on your head, and put the per-platform figures in FINDINGS in a second commit; push again. Do not open a PR.

**Rules:**
- Change only the files HANDOFF-098 names, plus the timeline and HANDOFF-098.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Add no dependency. Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback:** fill HANDOFF-098's `handback:` block and its `## Handback` section with the red evidence, the oracle's last line, each self-test result, the CI per-platform figures, gate counts and any deviation. Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis transcript for the orchestrator, and do not touch `cost.sessions`.
