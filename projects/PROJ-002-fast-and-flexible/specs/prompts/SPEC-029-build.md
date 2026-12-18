You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-029 (the deny gate checks dev-dependency licences). Handoff: HANDOFF-080.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-080-build-deny-gate-checks-dev-dependency-licences.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly, the toolchain note first.
3. /projects/PROJ-002-fast-and-flexible/stages/STAGE-005-carry-over-and-groundwork.md.
4. DEC-001, DEC-012 and DEC-011.
5. /guidance/constraints.yaml (`license-policy`), /guidance/toolchain-brief.md and `deny.toml`.
6. /projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences.md: the spec. Read "What the design probe found", "Outputs", "Failing Tests" and "Notes for the Implementer" twice.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- a probe in the spec does not reproduce on this host (for example, the renamed copy does not exit 4);
- cargo rejects one of the five red manifests before the gate's own check runs.

Order of work:
- **Branch:** `feat/spec-029-deny-dev-dependencies` from origin/main.
- **Tests first:** add the helper and the seven cases in "Failing Tests" to `ci/gates-selftest.sh`. Run each new case on its own against the unchanged `ci/gates.sh`, either through a scratch copy of the self-test that holds only those cases, or by running each case's setup in a copy and then the gate. Record each result: the red cases pass on the violation, and the two controls do not match their pattern. Commit with that evidence in the commit message.
- **Implementation:** `gate_deny`, its comment, and the text updates (`deny.toml`, DEC-001's amendment, `constraints.yaml`, `toolchain-brief.md`, `questions.yaml`). Grep for `dev-dependenc` outside `projects/` and `feedback/`, and update every claim that says dev-dependencies are not checked.
- **Nearest wrong behaviour:** for each case that names one, build that wrong version in a scratch copy, confirm its case catches it, and restore. Report each in the handback.
- **Checks:**
  - `just gates`;
  - `just gates-selftest`, all 66 cases. It is slow, so run it once at the end with output to a log file;
  - `just validate`;
  - `just decisions-index --check`.
- **Push** `feat/spec-029-deny-dev-dependencies`. Do not open the PR.

Rules:
- **Change only** `ci/gates.sh`, `ci/gates-selftest.sh`, `deny.toml`, DEC-001, `guidance/constraints.yaml`, `guidance/toolchain-brief.md`, `guidance/questions.yaml`, the timeline and HANDOFF-080. If the spec is ambiguous, STOP and ask. Do not guess.
- **No dependency of any kind.** POSIX sh only in `ci/`.
- **Commits** end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Never merge, never push to `main`, never enable auto-merge. Never use `git stash`.
- **Public-friendly** (DEC-011): no host names or user paths in anything you commit.
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those.
- **Handback:** fill HANDOFF-080's `handback:` block and its `## Handback` section, including the red evidence, the nearest-wrong-behaviour runs and any deviation. Leave `tokens_total` null with basis `transcript`; the orchestrator re-sums it. Do not append to `cost.sessions`.
