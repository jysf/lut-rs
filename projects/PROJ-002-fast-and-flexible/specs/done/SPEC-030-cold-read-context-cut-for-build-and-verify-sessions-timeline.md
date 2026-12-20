# SPEC-030 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-030-<cycle>.md`.

## Instructions

- [x] **design**: 2026-12-18. The probe found that build and verify sessions grep `AGENTS.md` rather than read it, and that the fixed read (`AGENTS.md`, toolchain brief, constraints) costs 36,529 tokens. `just template-update` never writes `AGENTS.md` or `guidance/`. Target: each cycle's fixed read is at most 20,000 tokens, checked by an `agents` gate with a 38,000-byte budget.
- [x] **build**: 2026-12-19 on `feat/spec-030-cold-read-cut`; prompt `prompts/SPEC-030-build.md`, handoff HANDOFF-084. Tests first: six self-test cases, then `agents-section`, the gate and the move.
- [x] **verify**: 2026-12-19, round 1 at `0bd6b3d`, HANDOFF-085: ⚠ PUNCH LIST (5 items). The move is verbatim, 78 of 78 self-test cases pass and `just gates` passes. The `agents` gate has no CI job and is skipped on docs-only PRs. Verify's read misses §16 and §9. The self-test leaves three margins unpinned. Some spec text is stale.
- [x] **build (round 2)**: 2026-12-19, HANDOFF-086. All five items fixed; `agents` CI job added; 79 of 79 self-test cases pass; cold reads 36,165 and 36,693 bytes.
- [x] **verify (round 2)**: 2026-12-19 at `9e6ab42`, HANDOFF-087: ✅ APPROVED. All five round-1 items are fixed in the tree. The `agents` CI job passed on #153. Each pinned margin was caught by its case when rebuilt as a fault. `just gates` passes, and 79 of 79 self-test cases pass. The cold reads are 36,165 and 36,693 bytes, so 1.3 KB of margin is left on verify.
- [x] **ship**: 2026-12-19; reflection with the re-run token probe (16,295 build, 16,385 verify), CHANGELOG, signals (context-coldread-cost done; template-per-cycle-read-files, agents-gate-residue, cold-read-budget-margin, output-filter-truncates-reads new); acceptance text brought up to date (sections line, 79 cases).
