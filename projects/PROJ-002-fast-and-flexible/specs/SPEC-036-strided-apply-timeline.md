# SPEC-036 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-036-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-26
- [x] **build** — prompt: `prompts/SPEC-036-build.md` — 2026-12-26, branch feat/spec-036-strided-apply, no STOP rule fired, PR to be opened by the orchestrator
- [~] **verify** — 2026-12-27, reviewed ace5e47..d0e6971: punch list (1080p `D1` `u16` strided 1.05 to 1.24x contiguous on the host, over the 10% criterion); rework in the same cycle
- [ ] **ship** — prompt: pending (waiting on verify)
