Cycle: verify, round 2. The implementer built SPEC-012 (the encoding comment) and reworked it after round 1. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-041-verify-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md`. Read it first. Then read the spec, HANDOFF-040 (round 1), HANDOFF-039 (the build, including its "Rework 1" section), DEC-015, DEC-007, and `guidance/toolchain-brief.md`.

Before reading code, add a round 2 note to the verify line in `projects/PROJ-001-safe-exact-core/specs/SPEC-012-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p-timeline.md`, and keep it `[~]`.

Review PR https://github.com/jysf/lut-rs/pull/60 at head 497b752 (`gh pr diff 60`). The PR code is already checked out on branch `verify/spec-012`, with both verify handoffs and prompts committed on top. Run the checks yourself. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).

This round checks rework 1 only (HANDOFF-041, "How to run this round"):
- rebuild your own versions of round 1's two survivors (V-X3, V-R1) and their variants, and confirm the new tests kill them;
- check the new test and the new error text;
- apply the same stop rule.
Do not start new mutant families outside the reworked code, and do not reopen round 1's accepted residue. Restore every mutation.

Before returning, fill the HANDOFF-041 `handback:` block and its `## Handback` section with the mutants you rebuilt and what killed each one. Give a real `tokens_total`: the sum after your last commit, or labelled a floor. Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED — merge at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-012-ship.md` (model it on `SPEC-011-ship.md`; it must say that ship flips DEC-015 to `accepted` with the user as decider);
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.
Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-012`, and commit them there. Do not push, do not merge, and do not modify the PR branch on the remote. Give one final report when finished; do not send interim notifications.
