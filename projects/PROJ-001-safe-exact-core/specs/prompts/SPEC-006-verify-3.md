Cycle: verify, round 3. The implementer built SPEC-006 (Native oracle mode). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-021-verify-native-oracle-mode.md`. Read it first, then the spec, HANDOFF-016 (build, including its handback), the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-006-native-oracle-mode-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/33 at head f1b671d (`gh pr diff 33`); the PR code is checked out on branch `verify/spec-006-r3`, with the round-1 verify records cherry-picked on top (with the verify handoff committed on top). Run the checks yourself, in native or host mode: do NOT start Docker. Put the toolchain's own bin first in PATH for any cargo command. Mutate the native scripts on purpose to see whether each self-test case notices. Use a scratch `ORACLE_CACHE` under the session scratchpad, not the default home cache.

Before returning, fill the HANDOFF-021 `handback:` block and `## Handback` section with a real `tokens_total` (sum after your last commit, or label it a floor). Do not append to `cost.sessions`.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-006-ship.md` (model it on `SPEC-005-ship.md`; list non-blocking follow-ups; this is the last spec of STAGE-001, so it ends with the stage ship), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-006-r3`. Do not push, do not merge, do not modify the PR branch on the remote, and restore every mutation before finishing.
