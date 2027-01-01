# SPEC-040 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-040-<cycle>.md`.

## Instructions

- [x] **design**: 2027-01-01, orchestrator; probes in a scratch clone at `85edf41`
- [ ] **24-hour fuzz run**: `fuzz-long` on `main`, dispatched on the user's word
- [ ] **build**: after the run's summary is green
- [ ] **verify**: independent
- [ ] **cut**: the user publishes and tags
- [ ] **ship**
