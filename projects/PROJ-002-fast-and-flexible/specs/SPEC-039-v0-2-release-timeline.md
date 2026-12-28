# SPEC-039 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-039-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-28
- [ ] **fuzz-long** — the 24-hour run on `main` (trial branch first), on the user's word; the build waits for its green summary
- [ ] **build** — prompt: `prompts/SPEC-039-build.md`
- [ ] **verify** — prompt: pending (waiting on build)
- [ ] **ship** — prompt: pending (waiting on verify and the user's publish)
