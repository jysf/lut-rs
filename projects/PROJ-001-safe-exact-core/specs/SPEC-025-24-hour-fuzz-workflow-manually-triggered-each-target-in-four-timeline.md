# SPEC-025 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-025-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-12; resized S to M; five chained chunks of 17,280 s per target (a hosted job is cancelled at 6 hours including setup, so four 6-hour chunks cannot fit); probe: a 20 s `parse` chunk printed the corpus, seconds and stats lines a summary needs
- [~] **build** — prompt `prompts/SPEC-025-build.md`, handoff HANDOFF-068; tests first, two GitHub trials on `fuzz-long/**` branches before the PR; the full 24-hour run on main follows the merge
