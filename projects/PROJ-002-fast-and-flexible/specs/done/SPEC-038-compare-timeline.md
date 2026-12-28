# SPEC-038 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-038-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-27
- [x] **build** — prompt: `prompts/SPEC-038-build.md`; HANDOFF-108, branch `feat/spec-038-compare`, completed 2026-12-28
- [x] **verify** — 2026-12-28, approved at `36c4438` (reviewed 2f53bf2..36c4438: `just gates` exit 0, M1 to M13 and two more caught, digest on host and wasm32, fuzz hook red and clean run green, compose peak RSS unchanged against main)
- [x] **ship** — prompt: `prompts/SPEC-038-ship.md`; 2026-12-28, build PR #182; total 14,076,251 tokens, $4.31 over 4 sessions (design and ship not metered)
