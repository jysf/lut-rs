# SPEC-037 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-037-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-27
- [x] **build** — prompt: `prompts/SPEC-037-build.md`; T1 to T5 green, M1 to M12 caught, fuzz and `just gates` green, branch `feat/spec-037-canonical-bytes` pushed, 2026-12-27
- [x] **verify** — 2026-12-27, approved at `44b4fea` (reviewed 1fc0475..44b4fea: `just gates` exit 0, M1 to M12 and four more caught, fuzz hook red and clean run green)
- [x] **ship** — completed 2026-12-27 (PR #180; total $3.81 over 13,122,024 metered tokens, design and ship unmetered)
