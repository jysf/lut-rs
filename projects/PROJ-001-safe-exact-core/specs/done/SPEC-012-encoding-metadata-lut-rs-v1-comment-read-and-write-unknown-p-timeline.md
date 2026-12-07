# SPEC-012 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-012-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-05
- [x] **build** — PR #60, 35.6M tokens (a floor, transcript basis), completed 2026-12-06; prompt `prompts/SPEC-012-build.md`, handoff HANDOFF-039
- [x] **verify** — round 1: PUNCH LIST (1 item, test-only: pin padding before the marker) at `384bcf3`; prompt `prompts/SPEC-012-verify.md`, handoff HANDOFF-040; round 2: APPROVED at `497b752` (8 padding mutants rebuilt, all killed; CI 15/15), prompt `prompts/SPEC-012-verify-2.md`, handoff HANDOFF-041; completed 2026-12-06
- [x] **ship** — PR #60 merged at `497b752`, records in PR #61; 67.29M tokens re-summed over 6 sessions; DEC-015 accepted (decider: jysf); 2026-12-06
