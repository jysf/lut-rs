# SPEC-005 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-005-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-03
- [x] **build** — prompt `prompts/SPEC-005-build.md`, handoff HANDOFF-015; PR #29, 39.9M tokens (transcript, a small floor), 2026-12-03
- [x] **verify** — prompt `prompts/SPEC-005-verify.md`, handoff HANDOFF-017, started 2026-12-03; round 1: ⚠ PUNCH LIST (11 items in HANDOFF-017, a rework PR), 8.5M tokens (transcript, a small floor); round 2 (rework PR #30 at 241a252, handoff HANDOFF-018, prompt `prompts/SPEC-005-verify-2.md`): ✅ APPROVED at 241a252, 2026-12-03, 5.7M tokens (transcript, a small floor)
- [ ] **ship** — prompt `prompts/SPEC-005-ship.md`; merge PR #30 at 241a252
