# SPEC-024 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-024-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-11; design probe on the host: a four-corner fetch and a branch-free case table take tetrahedral `u16` from 32.9 to 88.9 MP/s (about 2.7x) with every digest and test unchanged; x86-64 unmeasured; user decision: the 50 MP/s target is met only if every x86_64 CPU seen reaches it, otherwise the per-CPU table goes to the user
- [x] **build** — completed 2026-12-11; prompt `prompts/SPEC-024-build.md`, handoff HANDOFF-065, PR #122; four-corner fetch and case table, every digest unchanged; tetrahedral u16 27.6 to 33.8 MP/s on five x86_64 CI runs (about 2x), 37.3 on Neoverse-N2, 93.9 on the host; the 50 MP/s STOP fired and the user recalibrated DEC-010 (no absolute target, the per-CPU table is the record)
- [x] **verify** — round 1 2026-12-12, prompt `prompts/SPEC-024-verify.md`, handoff HANDOFF-067: PUNCH LIST, text only (the per-CPU record, the `parse_65` ranges, README); code at `5d76b76` confirmed (29 mutants, 6,386,234 inputs bit-identical); fixed in PR #125 with DEC-010, DEC-003 and the brief (user approval)
- [x] **ship** — completed 2026-12-12; reflection, signals (`bench-placement-false-alarm`, `bench-selftest-exact-count` new), STAGE-004 row; archived
