# SPEC-033 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-033-<cycle>.md`.

## Instructions

- [x] **design**: 2026-12-23. The probe found that `haldclutsrc` must be made in `rgb48le` inside the graph (its default `rgb24` is off by up to 548 codes; in 16 bits it is within 1 code of the node values), that ffmpeg's `haldclut` agrees with lut-rs on the same pixels (11 looks, levels 2, 3, 4, 6, 8 and 16, both interpolations: 132 of 132 within 1 code, floor `x - b` in [-0.0151, 1.0203]), that a 1/65536 scale passes the code check and fails only the floor (so both comparisons stay), that trilinear and tetrahedral agree on per-channel looks (so the red cases use an ACEScg look), and that the fuzz malloc limit allows exact counts only up to level 7. `HaldError` has three variants; the table is the pixels bit for bit.
- [x] **build**: branch `feat/spec-033-lut-from-hald`; prompt `prompts/SPEC-033-build.md`, handoff HANDOFF-096. Tests first. Done 2026-12-23: lut_from_hald, HaldError, fuzz target, oracle (132 of 132), docs; gates 12 of 12, gates-selftest 86 passed. Pushed, PR not opened.
- [?] **build, round 2**: prompt prompts/SPEC-033-build-r2.md, handoff HANDOFF-098. Blocked: the `ubuntu-24.04-arm` oracle job fails in its `Install Rust` step (rustup `clippy-preview` conflict on the runner), before any Hald step, in run 51642972917 and its rerun; the fix is a workflow file, outside the allowed set. The other three jobs pass the Hald check.
