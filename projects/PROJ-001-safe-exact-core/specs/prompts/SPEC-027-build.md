You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-027 (the raw video example). Handoff: HANDOFF-070.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-070-build-raw-video-example-apply-a-cube-to-frames-piped-from-and-to-f.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md.
4. DEC-001, DEC-006, DEC-009 and DEC-011.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-027-raw-video-example-apply-a-cube-to-frames-piped-from-and-to-f.md: the spec. Read "Verified at design time", "Outputs", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-027-raw-video-example-apply-a-cube-to-frames-piped-from-and-to-f-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- the example cannot be unit-tested without a dependency or a `src/` change;
- the identity pipeline does not reproduce the source's `framemd5`;
- ffmpeg's handling of a `tv`-range source cannot be stated from a run on the host.

Order of work:
- **Branch** `feat/spec-027-raw-video` from origin/main.
- **Tests first.** Write `examples/raw_video.rs` with a stub `process` that returns `Ok(0)` without writing, the argument parser, and the seven tests in "Failing Tests", plus the `[[example]]` entry in `Cargo.toml`. Run `cargo test --locked --example raw_video` and commit with the red output in the commit message (each test failing for its own reason, except `zero_frames_ok` and `frame_size_arguments`, which may pass against the stub; say so).
- **Implementation.** `process`, `main`, the module doc with the pipeline.
- **Docs.** `docs/video.md` (five sections) and the one README line.
- **Mutants.** Build each item in "Nearest wrong behaviour" 1 to 3 and 5, run the tests, and restore. Item 4 by reading and by the host pipeline.
- **Host pipeline.** With the host's ffmpeg (name its version):
  - identity cube: the output's `framemd5` (ffv1, decoded as `rgb48le`) equals the source's;
  - a non-identity cube (any small Adobe 3D file from `tests/corpus/tier1`): the example's output frames equal `apply_u16` run on the same decoded bytes (for example via `examples/oracle_image.rs` on one frame);
  - a `tv`-range source decoded to `rgb48le`: say what ffmpeg did with the range (for example the code values of black and white) and put that, with the command, in `docs/video.md`.
- **Checks.** `just gates`, `just validate`, `just decisions-index --check`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`.
- **PR.** Push `feat/spec-027-raw-video` and open the PR with `just pr-body SPEC-027 build`. Wait for CI and read it; do not push while CI runs.

Rules:
- **No change to `src/`, `tests/`, `fuzz/`, `bench/`, `ci/`, the workflows, `decisions/`, the brief or templates.** If the spec is ambiguous, STOP and ask. Do not guess.
- **No dependency of any kind**, including dev-dependencies.
- **Commits** end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Never merge, never push to `main`, never enable auto-merge.
- **Public-friendly** (DEC-011): no host names or user paths in anything you commit; scratch video files stay outside the repository.
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those.
- **Handback.** Fill HANDOFF-070's `handback:` block (status, agent, basis `transcript`, `tokens_total`, branch, PR, notes) and its `## Handback` section, including the red evidence, the mutants, the host runs and any deviation. If you cannot read your own transcript, say the figure is an estimate; the orchestrator re-sums it. Do not append to `cost.sessions`; leave that to `just handback-sync SPEC-027`.
