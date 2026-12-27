# SPEC-035 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-035-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-26
- [x] **build** — prompt: `prompts/SPEC-035-build.md`; completed 2026-12-26 on `feat/spec-035-fast-u16-path` (no PR yet); gates green, M1 to M10 caught, `tetrahedral_u16_rgb` 1.01 to 1.04 over the merge base; see HANDOFF-104
- [x] **verify**: 2026-12-26 at `8525ce3`, HANDOFF-105: punch list of 4 in round 1 (a stale `dead_code` allow, the inline-hint explanation incomplete, two CHANGELOG inaccuracies, no fast-path test above 33 nodes so mutant O3b survived), fixed at ship in `57ec5a3`. T1 and T3 rerun with 0 mismatches; 29 mutant runs; fuzz 330 s.
- [x] **ship**: 2026-12-26. CI's aarch64 bench on PR #174 failed the plain-`D3` tetrahedral table path (0.516; x86_64 0.919); a same-job experiment on both CI CPUs (`exp/spec-035-table-bench`, run 52014256508) measured `D1` tables faster everywhere and `Shaped` slower on the Neoverse-N2. On the user's decision (Apple speed first) the tables go by body and target in `4fa3fbe`: `D1` everywhere, `Shaped` and tetrahedral plain `D3` on Apple only. CI of the final code (run 52021627558) within noise on every path. Totals: 44,682,057 tokens, $10.25, 4 sessions, against a 30M estimate; complexity M expected, L actual. Signals: `shared-definition-inlining` and `mutant-catcher-not-probed` at N=2, new `host-only-speed-claim`.
