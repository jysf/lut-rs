# SPEC-005 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-005-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-03
- [x] **build** — prompt `prompts/SPEC-005-build.md`, handoff HANDOFF-015; PR #29, 41.4M tokens (transcript, re-summed); rework PR #30, 10.4M, 2026-12-03
- [x] **verify** — prompt `prompts/SPEC-005-verify.md`, handoff HANDOFF-017, started 2026-12-03; round 1: ⚠ PUNCH LIST (11 items in HANDOFF-017, a rework PR), 9.6M tokens (transcript, re-summed); round 2 (rework PR #30 at 241a252, handoff HANDOFF-018, prompt `prompts/SPEC-005-verify-2.md`): ✅ APPROVED at 241a252, 2026-12-03, 6.2M tokens (transcript, re-summed)
- [x] **ship** — prompt `prompts/SPEC-005-ship.md`; PRs #29 (build) and #30 (rework) merged, verify records PR #31, 2026-12-03; total recorded 67.66M tokens over 5 metered sessions (design and ship not metered)
