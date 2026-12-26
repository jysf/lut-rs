# SPEC-034 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-034-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-25
- [x] **build** — prompt: `prompts/SPEC-034-build.md` — completed 2026-12-25; branch `feat/spec-034-fast-u8-path`, M3 per the architect's amendment; gates green; u8 bench 1.49x and 1.19x on the host
- [x] **verify**: 2026-12-25 at `ac37aa9`, HANDOFF-103: ✅ APPROVED in round 1. T1 rerun with 0 mismatches; 22 mutant runs with pairs; host bench two runs each side; CI bench ratios tetrahedral `u8` 1.743 (x86_64) and 1.397 (aarch64).
- [x] **ship**: 2026-12-25. Verify follow-ups fixed at ship: benchmarks host table from the verify runs plus the CI ratios and the aarch64 margin; the inline hints commented; a `test-u8-exhaustive` gate self-test case; the M5 row reworded. Totals: 27,965,474 tokens, $8.32, 4 sessions, against a 35M estimate; complexity M expected, M actual. Signals: `mutant-catcher-not-probed`, `shared-definition-inlining`.
