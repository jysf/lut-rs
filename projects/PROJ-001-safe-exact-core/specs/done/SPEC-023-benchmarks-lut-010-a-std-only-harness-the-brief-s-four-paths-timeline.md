# SPEC-023 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-023-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-11; design probe on the host: absolute runs swing 10% to 65%, while separate builds of identical apply code interleaved agree within 0.6%; the user chose a same-job A/B gate (base commit and change on the same runner, fail over 10% slower or any moved output bit), and DEC-010 was amended in the design PR
- [x] **build** — completed 2026-12-11 (PR #116): bench crate, A/B gate, CI job on x86_64 and aarch64, docs; first x86-64 tetrahedral u16 measurement 20.8 MP/s (50 not met); cost ~35.7M tokens (floor, transcript); handoff HANDOFF-063
- [x] **verify** — prompt `prompts/SPEC-023-verify.md`, handoff HANDOFF-064, round 1: PUNCH LIST, 3 items, 15,190,680 tokens (re-summed) (a self-test case for a failed bench-crate check; x86_64 runner CPU varies, text; spec gate-order wording, text); items 1 and 2 fixed in PR #119 (merged at `66603b0`; `bench-check-fails` red on mutant G5 on the host), item 3 at ship; completed 2026-12-11
- [x] **ship** — shipped 2026-12-11; PR #116 merged at `71cf0da` (head `b5623d4`), consolidate PR #118, fix PR #119; no decision or brief change; the spec's gate steps 1 and 5 and red cases amended to what was built; 54.08M tokens against a 45M estimate
