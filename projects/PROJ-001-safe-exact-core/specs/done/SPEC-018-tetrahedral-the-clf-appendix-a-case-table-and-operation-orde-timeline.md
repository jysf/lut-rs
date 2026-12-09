# SPEC-018 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-018-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-08; user decisions: weighted-sum form (DEC-006 amended) and the non-strict tie rule, red before green before blue
- [x] **build** — completed 2026-12-09, PR #90, 39.15M tokens (re-summed after merge, both sessions and the round-2 fix); prompt `prompts/SPEC-018-build.md`, handoff HANDOFF-053, branch `feat/spec-018-tetrahedral`
- [x] **verify** — round 1, HANDOFF-054: PUNCH LIST (3 wording items, the sign-of-zero exception missing from rustdoc and test comments) at `cb02972`; round 2: APPROVED PR #90 at `da422c5`; 56 mutants (55 killed, 1 equivalent survivor); prompt `prompts/SPEC-018-verify.md`, branch `verify/spec-018` (local); 27.76M tokens (re-summed after merge), 2026-12-08
- [x] **ship** — shipped 2026-12-09; PR #90 merged at `7bed252` (head `da422c5`), consolidate PR #91; prompt `prompts/SPEC-018-ship.md`; no DEC-006, DEC-009 or brief edit; contract note on the verifier's larger-sample identity and affine maxima (user-approved); 66.90M tokens against a 55M estimate
