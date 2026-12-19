# SPEC-030 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-030-<cycle>.md`.

## Instructions

- [x] **design**: 2026-12-18. The probe found that build and verify sessions grep `AGENTS.md` rather than read it, and that the fixed read (`AGENTS.md`, toolchain brief, constraints) costs 36,529 tokens. `just template-update` never writes `AGENTS.md` or `guidance/`. Target: each cycle's fixed read is at most 20,000 tokens, checked by an `agents` gate with a 38,000-byte budget.
- [x] **build**: 2026-12-19 on `feat/spec-030-cold-read-cut`; prompt `prompts/SPEC-030-build.md`, handoff HANDOFF-084. Tests first: six self-test cases, then `agents-section`, the gate and the move.
- [ ] **verify**
- [ ] **ship**
