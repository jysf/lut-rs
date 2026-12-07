Cycle: verify, round 1. The implementer built SPEC-013 (the corpus and oracle hardening patch). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-043-verify-corpus-and-oracle-hardening-patch-the-carried-stage-001-foll.md`. Read it first. Then read the spec, HANDOFF-042 (the build, including its handback, its per-item evidence and its mutants), STAGE-001's carried items, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-013-corpus-and-oracle-hardening-patch-the-carried-stage-001-foll-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/64 at head 67d88ed (`gh pr diff 64`). The PR code is already checked out on branch `verify/spec-013`, with the verify handoff and this prompt committed on top. Run the checks yourself. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).

This round runs every item's edges as one mutant family, in this round, and applies the stop rule (both in HANDOFF-043, "How to run this round"). A survivor goes on the punch list only if it lets a script, a gate or a test pass on a real fault it is meant to catch, or changes the one `Display` text. Record equivalent and exotic survivors as accepted residue in the handback. Restore every mutation.

Before returning, fill the HANDOFF-043 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- the real faults you injected, and what found each one;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED — merge at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-013-ship.md` (model it on `SPEC-012-ship.md`). It must say that DEC-014's Validation wording is a pending user decision, and that ship applies it only on the user's explicit approval;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.
Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-013`, and commit them there. Do not push, do not merge, and do not modify the PR branch on the remote. Give one final report when finished; do not send interim notifications.
