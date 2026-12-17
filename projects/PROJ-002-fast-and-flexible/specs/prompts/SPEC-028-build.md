You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-028 (release-gate gaps). Handoff: HANDOFF-076.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-076-build-release-gate-gaps-readme-in-the-package-include-list-repo-re.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly, the toolchain note first.
3. /projects/PROJ-002-fast-and-flexible/stages/STAGE-005-carry-over-and-groundwork.md.
4. DEC-012, DEC-011 and DEC-001.
5. /guidance/constraints.yaml and /guidance/toolchain-brief.md.
6. /projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re.md: the spec. Read "What the design probe found", "Outputs", "Token rule", "Failing Tests" and "Notes for the Implementer" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- the include check cannot run in a self-test copy, which has no `.git`;
- an allowed link form in the `docs-valid-links` case needs a target rustdoc cannot resolve and no other target of the same form resolves;
- the token rule rejects a link already in the published files.

Order of work:
- **Branch** `feat/spec-028-release-gate-gaps` from origin/main.
- **Tests first.** Add the `run_control` setup argument and the eight cases in "Failing Tests" to `ci/gates-selftest.sh`. Run each new case on its own against the unchanged `ci/gates.sh`, using a scratch copy of the self-test with only that case, or by running its setup in a copy and then the gate. Record each result: the red cases pass on the violation, or don't match their pattern, and the two pass cases don't match their pattern. Commit with that evidence in the commit message.
- **Implementation.** The include check in the `package` gate, the link check in the `docs` gate, the comments, and the `Cargo.toml` comment.
- **Nearest wrong behaviour.** For each case that names one, build that wrong version in a scratch copy, confirm its case catches it, and restore. Report each in the handback.
- **Checks.** `just gates`, `just gates-selftest` (every case; it is slow, so run it once at the end with output to a log file), `just validate`, `just decisions-index --check`.
- **PR.** Push `feat/spec-028-release-gate-gaps` and open the PR with `just pr-body SPEC-028 build`. Wait for CI and read it; do not push while CI runs.

Rules:
- **Change only** `ci/gates.sh`, `ci/gates-selftest.sh`, the comment in `Cargo.toml`, the timeline and HANDOFF-076. If the spec is ambiguous, STOP and ask. Do not guess.
- **No dependency of any kind.** POSIX sh only in `ci/`.
- **Commits** end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Never merge, never push to `main`, never enable auto-merge.
- **Never use `git stash`.** The stash is shared with other sessions.
- **Public-friendly** (DEC-011): no host names or user paths in anything you commit.
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those.
- **Handback.** Fill HANDOFF-076's `handback:` block (status, agent, basis `transcript`, `tokens_total`, branch, PR, notes) and its `## Handback` section, including the red evidence, the nearest-wrong-behaviour runs and any deviation. If you cannot read your own transcript, say the figure is an estimate; the orchestrator re-sums it. Do not append to `cost.sessions`; leave that to `just handback-sync SPEC-028`.
