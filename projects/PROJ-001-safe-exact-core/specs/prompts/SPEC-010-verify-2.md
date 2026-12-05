Cycle: verify, round 2. The implementer built SPEC-010 (error taxonomy, security fixtures, `parse` fuzz target) and reworked it after round 1. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-035-verify-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d.md`. Read it first, then the spec, HANDOFF-034 (round 1), HANDOFF-033 (build, including its "Rework 1" section), DEC-014, the stage, the decisions and constraints it lists, and `guidance/toolchain-brief.md`.

Before reading code, add a round 2 note to the verify line in `projects/PROJ-001-safe-exact-core/specs/SPEC-010-error-taxonomy-security-fixtures-and-the-parse-fuzz-target-d-timeline.md` (keep it `[~]`).

Review PR https://github.com/jysf/lut-rs/pull/52 at head 4e26f2e (`gh pr diff 52`); the PR code is already checked out on branch `verify/spec-010` (with both verify handoffs and prompts committed on top). Run the checks yourself. Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).

This round checks rework 1 only (HANDOFF-035, "How to run this round"): reproduce item 1, rebuild your own versions of round 1's seven check-harness survivors and confirm the new tests kill them, mutate the new single-allocation check, and apply the same stop rule. Do not start new mutant families outside the reworked code or reopen round 1's accepted residue. Restore every mutation.

Before returning, fill the HANDOFF-035 `handback:` block and `## Handback` section (the mutants you rebuilt and what killed them) with a real `tokens_total` (sum after your last commit, or label it a floor). Do not append to `cost.sessions`.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, specific, each with the input that shows it; do not rewrite code); REJECTED because [reason].

If APPROVED: write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-010-ship.md` (model it on `SPEC-009-ship.md` in the same folder; also note that ship flips DEC-014 to `accepted` with the user as decider), mark verify `[x]` in the timeline with the approved SHA, and add the ship line. Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-010`, and commit them there. Do not push, do not merge, do not modify the PR branch on the remote. Give one final report when finished; do not send interim notifications.
