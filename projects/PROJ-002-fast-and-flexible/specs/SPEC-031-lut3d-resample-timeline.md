# SPEC-031 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-031-<cycle>.md`.

## Instructions

- [x] **design**: 2026-12-20. The probe found that bake-of-eval is not a copy at a table's own size (so the rule copies), that refinements hold within 128 ε max|entry| (worst 55.67 random, 3.53 corpus), that `ociobakelut` resamples tetrahedrally over [0, 1] (38 files, worst e 5.96e-7), and that tetrahedral eval can overflow near `f32::MAX` (so `resample` returns `TableError`). The fuzz target gets its own CI job.
- [x] **build**: 2026-12-20, branch pushed, no PR yet; on `feat/spec-031-resample`; prompt `prompts/SPEC-031-build.md`, handoff HANDOFF-090. Tests first.
