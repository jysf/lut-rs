# SPEC-001 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-001-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-02
- [x] **build** — prompt: `prompts/SPEC-001-build.md`
       PR #10, 10,412,069 tokens in the first round (USD not computed, see cost sessions), completed 2026-12-02; reworked 2026-12-02 in three rounds after verify punch lists (each with its own build cost session; four build sessions in all), awaiting re-verify
- [x] **verify** — prompt: `prompts/SPEC-001-verify-4.md` (round 4, narrow)
       APPROVED at 3b5bfb76370b1424d25dcb558cd5d860330e15db, 2026-12-02 (after punch lists in rounds 1 to 3)
- [x] **ship** — prompt: `prompts/SPEC-001-ship.md`
       PR #10 merged 2026-12-02 at 3b5bfb7; total 38,865,105 tokens across 10 sessions (USD not computed, no rates in docs)

Markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked (one-line reason).
