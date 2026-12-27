# SPEC-036 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-036-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-26
- [x] **build** — prompt: `prompts/SPEC-036-build.md` — 2026-12-26, branch feat/spec-036-strided-apply, no STOP rule fired, PR to be opened by the orchestrator
- [x] **verify** — 2026-12-27, approved at `12eef39` (round 1 punch list on d0e6971: `D1` `u16` strided 1.05 to 1.24x contiguous; fixed in c3497c5, round 2 measured 0.895 to 0.970)
- [x] **ship** — prompt: `prompts/SPEC-036-ship.md` — PR #176, shipped 2026-12-27, total $10.20 (31,749,871 tokens, 5 sessions)
