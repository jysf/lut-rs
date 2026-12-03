# SPEC-004 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-004-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-03
- [x] **build** — prompt `prompts/SPEC-004-build.md`, handoff HANDOFF-012; PR #24, 9,551,667 tokens (floor) plus a rework turn after verify round 1, 2026-12-03
- [x] **verify** — prompts `prompts/SPEC-004-verify.md`, `prompts/SPEC-004-verify-2.md`; round 1 PUNCH LIST (5 items, HANDOFF-013, at dc9335e); round 2 APPROVED at d4fad3f (HANDOFF-014); merged as PR #24, 2026-12-03
- [x] **ship** — prompt `prompts/SPEC-004-ship.md`; PR #24 merged 2026-12-03; total recorded 26.54M tokens over 6 sessions (design and ship not metered)
