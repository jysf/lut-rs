# SPEC-026 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-026-<cycle>.md`.

## Instructions

## Instructions

- [x] **design** — completed 2026-12-15; type `release`, size M kept; two phases (Phase 1 the build PR, Phase 2 the user's publish and tag; ship after the cut); probe: an unanchored `include` pulled in nested READMEs, the anchored list packages 30 files (76.7 KiB compressed) and verifies, `cargo doc -D warnings` fails on 3 rustdoc errors, `lut-rs` free on crates.io
- [x] **build** — prompt `prompts/SPEC-026-build.md`, handoff HANDOFF-072; tests first (the `package` and `docs` gates and four self-test cases), metadata, docs led by the numeric contract and the encoding note, changelog, dry run, evidence table
- [x] **verify** — prompt `prompts/SPEC-026-verify.md`, handoff HANDOFF-073; round 1 APPROVED at `1a698c0`; 17 mutants (13 killed, 4 accepted residue: 3 equivalent unanchored patterns, `readme` always packaged; the repo-relative doc link found by grep only); both dry runs 30 files, 297.3 KiB (79.1 KiB compressed), `sha1` = HEAD, no dirty; clean consumer on host, thumbv7m and wasm32; the CHANGELOG preamble, the evidence-table oracle cell and the HANDOFF-072 heading corrected before merge
- [ ] **ship** — prompt `prompts/SPEC-026-ship.md`; after the user merges PR #137, publishes 0.1.0 and pushes tag `v0.1.0`; the `[cut]` checks
