# SPEC-032 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-032-<cycle>.md`.

## Instructions

- [x] **design**: 2026-12-20. The probe found that the loss against sequential application is in the baking and large for real looks (0.07 to 0.32 on the ACEScg pairs, clamp kinks), that OCIO's chained `ociobakelut` bakes the same table (tetrahedral, 11 pairs within 1e-6, worst 7.15e-7), that two pairs disagree with OCIO beyond 1e-6 and stay unchecked (a 1D step amplified by a steep table; a wide-domain shaper as `then`), and that a shaped `first` with a wide shaper domain keeps little of its look (0.83 to 0.96 on [0, 1]). Every failure is a `TableError`, so there is no `ComposeError`. T4 pins 36 measured figures on a stated sample.
- [x] **build**: 2026-12-21. Branch `feat/spec-032-compose`; handoff HANDOFF-094. All 36 T4 pins matched, T3 at index 13 channel 0, oracle `pairs=11 pass=11 worst=7.15256e-07`, gates and self-test (86 passed) green; branch pushed, no PR.
