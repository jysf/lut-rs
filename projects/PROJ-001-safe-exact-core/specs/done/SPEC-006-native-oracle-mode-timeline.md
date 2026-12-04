# SPEC-006 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-006-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-03
- [x] **build** — prompt `prompts/SPEC-006-build.md`, handoff HANDOFF-016; PR 33, 37.4M tokens (transcript, re-summed); reworks 7.6M and 5.7M, 2026-12-03
- [x] **verify** — prompt `prompts/SPEC-006-verify.md`, handoff HANDOFF-019; round 1 PUNCH LIST at b55c5b3 (6 items: unshown red rules, see HANDOFF-019), 13.4M tokens (transcript, re-summed), 2026-12-03; round 2 (prompt `prompts/SPEC-006-verify-2.md`, handoff HANDOFF-020) PUNCH LIST at df99bf8 (2 items: `provision` repairing a failing venv not shown red, N08/N09; the self-test stop hook usable outside the nested call; see HANDOFF-020), 8.3M tokens (transcript, re-summed), 2026-12-03; round 3 (prompt `prompts/SPEC-006-verify-3.md`, handoff HANDOFF-021) APPROVED at f1b671d (N08, N09 and the stop-hook mutant now red; see HANDOFF-021), 8.0M tokens (transcript, re-summed), 2026-12-03
- [x] **ship** — prompt `prompts/SPEC-006-ship.md`; PR #33 merged, verify records PR #34, 2026-12-03; total recorded 80.47M tokens over 8 sessions (design and ship not metered)
