# SPEC-008 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-008-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-04
- [x] **build** — prompt `prompts/SPEC-008-build.md`, handoff HANDOFF-028; PR #44, 24.57M tokens (floor), 2026-12-04
- [x] **verify** — round 1, HANDOFF-029: PUNCH LIST (4 items, missing tests) at `2dc83ec`; 10.99M tokens (floor), 2026-12-04; round 2, HANDOFF-030: APPROVED at `f598611`; 2.28M tokens (floor), 2026-12-04
- [ ] **ship** — prompt `prompts/SPEC-008-ship.md`; merge PR #44 at `f598611`
