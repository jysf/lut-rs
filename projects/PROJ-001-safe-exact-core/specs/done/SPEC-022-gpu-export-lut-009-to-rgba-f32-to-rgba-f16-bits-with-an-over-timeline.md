# SPEC-022 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-022-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-10; IEEE vectors and the exhaustive hardware digest (`0xe063384da55e2325`) measured on the design host; overflow read as IEEE overflow (magnitude 65520 or more), flagged to the user in the design PR
- [x] **build** — prompt `prompts/SPEC-022-build.md`, handoff HANDOFF-061, branch `feat/spec-022-gpu-export`; PR #112 (opened by the orchestrator: api.github.com was unreachable for the builder), 20.52M tokens (re-summed from the transcript), completed 2026-12-10; stopped once on the shaped-table parity bound, resumed on the user's pinned-exclusion decision
- [x] **verify** — prompt `prompts/SPEC-022-verify.md`, handoff HANDOFF-062, round 1: APPROVED at `ab997fa`, 13,446,998 tokens (re-summed), completed 2026-12-10; 58 mutants, 53 killed, 5 accepted as residue (one equivalent, four that only tighten the derived bound); hardware digest reproduced independently; two text-only wording notes for a later change
- [x] **ship** — shipped 2026-12-10; PR #112 merged at `ab997fa` (head `5e7724f`), consolidate PR #113; prompt `prompts/SPEC-022-ship.md`; no decision or brief change; the two verify wording notes fixed in `docs/api-contract.md` and the `to_rgba_f16_bits` rustdoc; 33.96M tokens against a 45M estimate
