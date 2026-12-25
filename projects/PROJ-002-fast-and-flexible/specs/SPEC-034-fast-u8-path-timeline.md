# SPEC-034 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-034-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-25
- [x] **build** — prompt: `prompts/SPEC-034-build.md` — completed 2026-12-25; branch `feat/spec-034-fast-u8-path`, M3 per the architect's amendment; gates green; u8 bench 1.49x and 1.19x on the host
- [ ] **verify** — prompt: pending (waiting on build)
- [ ] **ship** — prompt: pending (waiting on verify)
