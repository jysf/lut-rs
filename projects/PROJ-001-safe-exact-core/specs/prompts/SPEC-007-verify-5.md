Cycle: verify, round 5. The implementer built SPEC-007 (Reader core) and reworked it after rounds 1 to 4. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-027-verify-reader-core-r5.md`. Read it first, then the spec, HANDOFF-022 (build and rework, including its handback), HANDOFF-026 (round 4, including its handback), the stage, the decisions and constraints they list, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-007-reader-core-tokenizer-own-number-grammar-parseoptions-and-si-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/40 at head 2edf4bc (`gh pr diff 40`); the PR code is merged into branch `verify/spec-007`, with the earlier verify records and the round-5 handoff on top. Run the checks yourself (`export PATH="$HOME/.cargo/bin:$PATH"`). Mutate the code on purpose; restore every mutation.

Before returning, fill the HANDOFF-027 `handback:` block and `## Handback` section with a real `tokens_total` (sum after your last commit, or label it a floor). Do not append to `cost.sessions`.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-007-ship.md` (model it on `SPEC-006-ship.md`, minus the stage ship), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-007`. Do not push, do not merge, do not modify the PR branch on the remote. Give one final report when finished; do not send interim notifications.
