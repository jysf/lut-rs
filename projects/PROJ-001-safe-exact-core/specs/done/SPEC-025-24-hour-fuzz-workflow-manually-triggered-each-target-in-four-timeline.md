# SPEC-025 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-025-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-12; resized S to M; five chained chunks of 17,280 s per target (a hosted job is cancelled at 6 hours including setup, so four 6-hour chunks cannot fit); probe: a 20 s `parse` chunk printed the corpus, seconds and stats lines a summary needs
- [x] **build** — completed 2026-12-12, PR #129 (merged 86ed709); four self-test cases red then green; trials 48951327412 (green) and 48951345130 (planted crash, red); full run 49021168841 on main at 5bf01be, every target clean at 86,405 s (recorded in `docs/fuzzing.md`)
- [x] **verify** — completed 2026-12-13, APPROVED at 86ed709 (evidence in `docs/fuzzing.md` checked at 30e1c74); 5 deviations judged harmless or fair; 15 mutants, 12 killed, 3 accepted residue; full-run summary matches the log; handoff HANDOFF-069
- [x] **ship** — completed 2026-12-13, prompt `prompts/SPEC-025-ship.md`; reflection, signals (`hosted-job-cap-includes-setup`, `single-target-selftest-misses-cross-target`, `estimate-low-by-half`), README and STAGE-004 wording, headroom text corrected; 32.24M tokens against a 40M estimate
