# SPEC-022 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-022-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-10; IEEE vectors and the exhaustive hardware digest (`0xe063384da55e2325`) measured on the design host; overflow read as IEEE overflow (magnitude 65520 or more), flagged to the user in the design PR
- [?] **build** — prompt `prompts/SPEC-022-build.md`, handoff HANDOFF-061, branch `feat/spec-022-gpu-export`; STOPPED 2026-12-10: the binary16 sampling model misses 0.002 on tier2/resolve_shaper_3d_17.cube (1.26e-2), see question f16-shaped-table-parity
- [ ] **verify**
- [ ] **ship**
