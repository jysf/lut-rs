Cycle: verify, round 1. The implementer built SPEC-012 (the encoding comment). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-040-verify-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md`. Read it first. Then read the spec, HANDOFF-039 (the build, including its handback and mutant list), DEC-015 and DEC-007, the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-012-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/60 at head 384bcf3 (`gh pr diff 60`). The PR code is already checked out on branch `verify/spec-012`, with the verify handoff and this prompt committed on top. Run the checks yourself. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).

This round runs every rule's edges as one mutant family, in this round, and applies the stop rule (both in HANDOFF-040, "How to run this round"). A survivor goes on the punch list only if it changes the result or a warning for real input, the written bytes, or a refusal for a `Cube` a caller can build. Record equivalent and exotic survivors as accepted residue in the handback. Restore every mutation.

Before returning, fill the HANDOFF-040 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- the real faults you injected, and what found each one;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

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
