# SPEC-020 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-020-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-09; user decisions: DEC-009's ffmpeg row set from measurement (round-down within 0.05, apply_u16 within 1 code) and 10 files excluded with reasons re-checked each run (DEC-009 amended)
- [?] **build** — PR #101, STOP 2026-12-09: ubuntu-24.04 x86_64 and the container measure `tier1/number_1e37.cube` at x - b = 65535 (outside [-0.05, 1.05]); see HANDOFF-057 handback. Cost floor 29,318,049 tokens (transcript).
