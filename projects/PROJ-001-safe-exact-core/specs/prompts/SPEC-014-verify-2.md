Cycle: verify, round 2. Spec: SPEC-014. Handoff: HANDOFF-046.

The local branch `verify/spec-014` now holds PR #71's rework head `08b524f`, merged on top of your round 1 commits, plus HANDOFF-046 and this prompt. Read HANDOFF-046 and follow "How to run this round". Put `$HOME/.cargo/bin` first in PATH for cargo.

Fill the HANDOFF-046 `handback:` block and `## Handback` section (mutants, kills, residue, a real `tokens_total` or a labelled floor). Do not append to `cost.sessions`.

Output exactly ONE of: APPROVED — merge at commit <SHA>; PUNCH LIST (numbered, each with the input that shows it); REJECTED because [reason].

If APPROVED: write `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-014-ship.md` (model it on `SPEC-013-ship.md`; it must say the Adobe licence citation and the still-unreadable provenance sources are for the user), mark verify `[x]` in the timeline with both rounds and the approved SHA, and add the ship line.

Commit only on local `verify/spec-014`, messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, do not touch the remote PR branch. One final report.
