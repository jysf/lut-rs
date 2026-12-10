# SPEC-020 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-020-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-09; user decisions: DEC-009's ffmpeg row set from measurement (round-down within 0.05, apply_u16 within 1 code) and 10 files excluded with reasons re-checked each run (DEC-009 amended)
- [x] **build** — prompt `prompts/SPEC-020-build.md`, handoff HANDOFF-057, branch `feat/spec-020-integer-paths`, PR #101, 50,859,176 tokens (re-summed after merge), 2026-12-09
- [x] **verify** — prompt `prompts/SPEC-020-verify.md`, handoff HANDOFF-058, round 1: APPROVED at 7296ae6 (PR #101), 24,209,618 tokens (re-summed), 2026-12-09
- [ ] **ship** — prompt `prompts/SPEC-020-ship.md`: apply the contract correction, then the reflection, advance-cycle and archive; the STAGE-003 close follows
