# SPEC-021 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-021-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-09; no user decision needed (pins existing thresholds, no bound changes)
- [x] **build** — PR #108, 20.13M tokens (re-summed after merge), completed 2026-12-09; prompt `prompts/SPEC-021-build.md`, handoff HANDOFF-059, branch `feat/spec-021-harness-pins`
- [x] **verify** — prompt `prompts/SPEC-021-verify.md`, handoff HANDOFF-060, round 1: APPROVED at a85d9d3 (PR #108), 11,172,197 tokens (re-summed), 2026-12-10
- [x] **ship** — shipped 2026-12-10; PR #108 merged at `a85d9d3` (head `12a5cbe`), consolidate PR #109; prompt `prompts/SPEC-021-ship.md`; no decision or brief change; 31.31M tokens against a 20M estimate
