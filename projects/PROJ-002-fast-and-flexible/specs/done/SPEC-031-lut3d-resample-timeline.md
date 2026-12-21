# SPEC-031 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-031-<cycle>.md`.

## Instructions

- [x] **design**: 2026-12-20. The probe found that bake-of-eval is not a copy at a table's own size (so the rule copies), that refinements hold within 128 ε max|entry| (worst 55.67 random, 3.53 corpus), that `ociobakelut` resamples tetrahedrally over [0, 1] (38 files, worst e 5.96e-7), and that tetrahedral eval can overflow near `f32::MAX` (so `resample` returns `TableError`). The fuzz target gets its own CI job.
- [x] **build**: 2026-12-20, branch pushed, no PR yet; on `feat/spec-031-resample`; prompt `prompts/SPEC-031-build.md`, handoff HANDOFF-090. Tests first.
- [x] **verify**: 2026-12-20 at `6cd18ac`, HANDOFF-091: ⚠ PUNCH LIST (3 items, all text). Code, tests, fuzz, oracle and CI hold; 16 wrong behaviours built, two uncaught (one equivalent, one oracle comparison-count gap). The refinement bound is stated for every refinement but tested only for k 2 to 4, size <= 129, and fails beyond.
- [x] **build (round 2)**: 2026-12-20, HANDOFF-092. The three text items plus the oracle's comparison count (architect, from the verifier's follow-up). User chose rework and a second verify.
- [x] **verify (round 2)**: 2026-12-20 at `ef9b88d`, HANDOFF-093: ⚠ PUNCH LIST (2 text items): a `SPEL` typo in DEC-006's Resample bullet, and "5.07e-7 on x86_64" (this round's x86_64 job gave 6.56e-7). Round-1 items closed; the comparison count holds against five wrong versions. Inside the stated range random tables reach C 120 (margin about 1.07x).
- [x] **ship**: 2026-12-20. Round-2 punch list fixed at ship (user decision): the DEC-006 citation typo, and the oracle's worst quoted as 6.56e-7 on every platform run. The bound's margin is now stated over the whole range (up to about 120 of 128).
