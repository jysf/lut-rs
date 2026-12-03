# SPEC-002 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-002-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-02
- [x] **build** — PR #15, ~4.20M tokens (verify-corrected), rework 0.80M, cost-correction 1.33M, total recorded 6.33M, 2026-12-02
- [x] **verify** — prompts `prompts/SPEC-002-verify.md`, `prompts/SPEC-002-verify-2.md`; round 1 PUNCH LIST (3 items, HANDOFF-007, ~3.71M floor); round 2 PUNCH LIST (1 item, rework cost, HANDOFF-008, ~2.24M floor); item fixed in PR #15 at 97b23dd, 2026-12-02
- [x] **ship** — prompt `prompts/SPEC-002-ship.md`; PR #15 merged 2026-12-02; total recorded 12.28M tokens over 7 sessions (ship not metered)

Markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked (one-line reason).
