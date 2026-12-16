# SPEC-026 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-026-<cycle>.md`.

## Instructions

## Instructions

- [x] **design** — completed 2026-12-15; type `release`, size M kept; two phases (Phase 1 the build PR, Phase 2 the user's publish and tag; ship after the cut); probe: an unanchored `include` pulled in nested READMEs, the anchored list packages 30 files (76.7 KiB compressed) and verifies, `cargo doc -D warnings` fails on 3 rustdoc errors, `lut-rs` free on crates.io
- [ ] **build** — prompt `prompts/SPEC-026-build.md`, handoff HANDOFF-072; tests first (the `package` and `docs` gates and four self-test cases), metadata, docs led by the numeric contract and the encoding note, changelog, dry run, evidence table
