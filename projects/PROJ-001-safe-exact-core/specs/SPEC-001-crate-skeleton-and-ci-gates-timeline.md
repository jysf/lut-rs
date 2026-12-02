# SPEC-001 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-001-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-02
- [x] **build** — prompt: `prompts/SPEC-001-build.md`
       PR #10, 10,412,069 tokens in the first round (USD not computed, see cost sessions), completed 2026-12-02; reworked 2026-12-02 in three rounds after verify punch lists (each with its own build cost session; four build sessions in all), awaiting re-verify
- [ ] **verify** — prompt: pending (waiting on build)
- [ ] **ship** — prompt: pending (waiting on verify)

Markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked (one-line reason).
