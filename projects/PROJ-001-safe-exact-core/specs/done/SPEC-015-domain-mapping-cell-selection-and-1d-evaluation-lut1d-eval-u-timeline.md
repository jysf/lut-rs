# SPEC-015 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-015-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-07
- [x] **build** — prompt `prompts/SPEC-015-build.md`, handoff HANDOFF-047; PR #75; 15.71M tokens (re-summed from the transcript); completed 2026-12-07
- [x] **verify** — round 1, prompt `prompts/SPEC-015-verify.md`, handoff HANDOFF-048; APPROVED at d991e1a; 10.99M tokens (re-summed from the transcript); completed 2026-12-07
- [x] **ship** — PR #75 merged at `d991e1a` (merge commit `c75d843`), records in PR #76; 26.70M tokens over 2 metered sessions against a 50M estimate; 2026-12-07, prompt `prompts/SPEC-015-ship.md`
