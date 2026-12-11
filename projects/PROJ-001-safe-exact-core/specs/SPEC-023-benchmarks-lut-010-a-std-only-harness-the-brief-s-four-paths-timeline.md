# SPEC-023 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-023-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-11; design probe on the host: absolute runs swing 10% to 65%, while separate builds of identical apply code interleaved agree within 0.6%; the user chose a same-job A/B gate (base commit and change on the same runner, fail over 10% slower or any moved output bit), and DEC-010 was amended in the design PR
- [ ] **build** — prompt `prompts/SPEC-023-build.md`, handoff HANDOFF-063, branch `feat/spec-023-benchmarks`
