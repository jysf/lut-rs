# SPEC-034 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-034-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-25
- [?] **build** — prompt: `prompts/SPEC-034-build.md` — stopped at step 4: M3 is not caught by T1 (no corpus D3 or Shaped table has per-channel-different domains, so green's and blue's tables coincide); T1, T2, T3 and the fast path are done and green
- [ ] **verify** — prompt: pending (waiting on build)
- [ ] **ship** — prompt: pending (waiting on verify)
