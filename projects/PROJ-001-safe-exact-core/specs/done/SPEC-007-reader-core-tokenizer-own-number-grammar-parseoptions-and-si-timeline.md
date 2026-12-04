# SPEC-007 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-007-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-04
- [x] **build** — prompt `prompts/SPEC-007-build.md`, handoff HANDOFF-022; PR 40, 9.78M tokens (transcript, re-summed); reworks 4.10M, 2.32M, 1.86M and 1.64M, 2026-12-04
- [x] **verify** — approved at 2edf4bc (round 5, HANDOFF-027). Round 1 (HANDOFF-023) returned a PUNCH LIST of 4 items at a10942c: 6 of 72 mutants survived, and the scanner refuses non-ASCII in `TITLE`. 5,458,024 tokens (floor, transcript). Round 2 (HANDOFF-024) returned a PUNCH LIST of 4 test-only items at 758dfac: all round-1 survivors now die (S07 accepted), but 6 of 19 new `TITLE` mutants survive (tab separator, padded columns, `#` around the closing quote, `TITLE` after line 1). 3,472,791 tokens (floor, transcript). Round 3 (HANDOFF-025) returned a PUNCH LIST of 3 test-only items at 0d415a3: all six round-2 survivors now die, but 3 of 7 new `TITLE` mutants survive (`TITLE` not the first token, text after a `#` on a `TITLE` line, mixed-case `Title` at scanner level). 3,843,892 tokens (floor, transcript). Round 4 (HANDOFF-026) returned a PUNCH LIST of 3 test-only items at 4f73bfe: all three round-3 survivors now die, but 3 of 4 new first-token `TITLE` mutants survive (`TITLE` followed directly by a quote, `TITLE` as another keyword's value, a `#` touching the keyword). 3,904,983 tokens (floor, transcript). Round 5 (HANDOFF-027) APPROVED at 2edf4bc: rework 4 changed tests only, all 108 mutants re-run, 100 killed; the 8 survivors are accepted residue (S07, T13, T14, O03 as before; T30, T31, T33 equivalent; T32 a `TITLE` line over 250 bytes, exotic). Tokens in HANDOFF-027's handback (floor, transcript).
- [x] **ship** — prompt `prompts/SPEC-007-ship.md`; PR #40 merged, verify records PR #41, 2026-12-04; total recorded 44.48M tokens over 12 sessions (design and ship not metered)
