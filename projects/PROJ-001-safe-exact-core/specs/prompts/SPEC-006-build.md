You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-006 (Native oracle mode). Handoff: HANDOFF-016.

First check the precondition: `projects/PROJ-001-safe-exact-core/specs/done/SPEC-005-test-corpus.md` must exist (SPEC-005 shipped). If it does not, set `task.blocked: true` on SPEC-006, say why in one line, and stop. SPEC-005's build edits `oracle/selftest.sh` and `.github/workflows/oracle.yml`, which this spec also edits.

Read files in order, before writing anything:

1. /AGENTS.md — conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-016-build-native-oracle-mode.md — your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md.
4. Every decision in the handoff: DEC-009, DEC-011, DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-006-native-oracle-mode.md — the spec.
7. The oracle files named in the handoff, as SPEC-005 left them.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-006-native-oracle-mode-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work test-first, in this order:

1. Write `oracle/native-selftest.sh` with the cases in the spec's Failing Tests and watch each fail (no `native.sh` yet). Use a tiny `file://` tarball with a stub `./configure` and `Makefile` for every case that does not need the real ffmpeg.
2. Write `oracle/native.sh` (`provision`, `check`, `paths`) and the `oracle/run.sh` modes; make the cases pass one at a time, and show each red case failing for its stated reason before its fix.
3. Provision the real thing once on your machine (`oracle/run.sh selftest`, native mode, no Docker): record the build time, the manifest, the exact fractions, the linked libraries, and the result of the `--disable-videotoolbox --disable-audiotoolbox` and `--prefix`/`-ffile-prefix-map` attempts (keep each only if the build and self-test still pass). Re-fetch every new wheel hash from the PyPI JSON and compare with the table in the spec.
4. `oracle/PINS` (wheel hashes, `FFMPEG_CONFIGURE`, `NATIVE_PYTHON_MINORS`), `oracle/Dockerfile` taking `FFMPEG_CONFIGURE` as a build argument, the `selftest.sh` `pins_match` Python-minor change (SPEC-005's margins and mutants untouched), `app.just`, `AGENTS.md` section 5, `guidance/questions.yaml`, the new DEC as `proposed`.
5. The workflow: `native` job (named runners, cache pinned by full SHA, SPEC-005's added steps carried over) and the existing job as `container`. Push, read the CI logs with `gh run view --log`, and record the cold and warm times and the Linux exact fractions in `oracle/FINDINGS.md`. A bound a platform cannot meet is recorded in `guidance/questions.yaml` and the handback, never loosened.
6. Run `oracle/native-selftest.sh`, `oracle/run.sh selftest`, `cargo test --locked`, `just gates`, `just validate`.

Rules:

- Run the tools; never read their source. No Rust dependency; no change under `src/`.
- Do not start Docker. If a step seems to need it, STOP and ask.
- Every red case asserts the `reason=` it names; give each a control and an at-the-bound case; delete stale output before running a tool.
- Do not edit DEC-009 or DEC-012. If the spec is ambiguous, STOP and ask. Do not guess.
- Nothing committed or printed in CI logs by your scripts contains a home path or username (DEC-011).
- Branch: `feat/spec-006-native-oracle-mode`. One cycle per PR.
- Cost: sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor. Do not append your own build session to `cost.sessions`; leave that to `just handback-sync SPEC-006`.

When done:

1. Fill the handoff's `handback:` front-matter AND its `## Handback` section, including the reflection and a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-006 verify`.
4. Open the PR from `feat/spec-006-native-oracle-mode`, with the description from `just pr-body SPEC-006 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
