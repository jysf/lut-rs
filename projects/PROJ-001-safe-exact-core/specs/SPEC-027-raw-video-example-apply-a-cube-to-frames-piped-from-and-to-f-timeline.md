# SPEC-027 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-027-<cycle>.md`.

## Instructions

- [x] **design** — completed 2026-12-15; size S kept; the example's frame loop unit-tested under `cargo test` via an `[[example]] test = true` entry; probe: an `rgb48le` pipe through `cat` and ffv1 reproduced the source `framemd5` on ffmpeg 9.0.2, so an identity cube must too
- [~] **build** — prompt `prompts/SPEC-027-build.md`, handoff HANDOFF-070; tests first, two host pipeline runs, `docs/video.md`
