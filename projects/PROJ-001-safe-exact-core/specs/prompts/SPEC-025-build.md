You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-025 (the 24-hour fuzz workflow). Handoff: HANDOFF-068.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-068-build-24-hour-fuzz-workflow-manually-triggered-each-target-in-four.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md.
4. DEC-010, DEC-014, DEC-012 and DEC-011.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-025-24-hour-fuzz-workflow-manually-triggered-each-target-in-four.md: the spec. Read "Context", "Verified at design time", "Outputs", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-025-24-hour-fuzz-workflow-manually-triggered-each-target-in-four-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- `ci/gates.sh fuzz` without `FUZZ_STATS` would behave or print differently;
- a chunk of 17,280 s cannot fit in a 330-minute job;
- any target crashes in a trial (a library defect: report the input, do not fix it);
- the workflow cannot be shown on GitHub before merge.

Order of work:
- **Branch** `feat/spec-025-fuzz-long` from origin/main.
- **Tests first.** Add the four self-test cases (`fuzz-long-crash`, `fuzz-long-chain-broken`, `fuzz-long-missing-chunk`, `fuzz-long-short`), each with its control and its own expected cause, and commit them before the implementation with the red output in the commit message.
- **Implementation.** `FUZZ_STATS` in `gate_fuzz`, the `fuzz-summary` gate, the usage text, `.github/workflows/fuzz-long.yml`.
- **Docs.** `docs/fuzzing.md` (leave a marked place for the full run's evidence) and `guidance/toolchain-brief.md`.
- **Mutants.** Build every item in "Nearest wrong behaviour" 1 to 5 that a self-test case should catch, run that case, and restore. List the by-reading items (6) and what you read.
- **Checks.** Run the four new self-test cases and the existing `fuzz-*` cases locally (from a scratch copy of `ci/gates-selftest.sh` trimmed to them, kept outside the repository), `just gates`, `just validate` and `just decisions-index --check`.
- **GitHub trials.** Push `fuzz-long/trial-green` (your branch as is) and `fuzz-long/trial-crash` (your branch plus a planted panic in one target, in its own commit). Read both runs: the green summary must show every target clean with each chunk's `corpus_start` equal to the previous `corpus_end`; the red summary must name the planted target's crash, upload its crashing input, and still show the other four targets clean. Record the run ids. Delete the two trial branches from the remote afterwards; they are yours.
- **PR.** Push `feat/spec-025-fuzz-long` and open the PR with `just pr-body SPEC-025 build`. Read the CI run's gates self-test log and confirm the four new cases pass alongside the existing ones.

Rules:
- **No change to `src/`, `tests/`, `fuzz/` sources or `fuzz/Cargo.lock`, the fuzz flags, `ci.yml`'s jobs, `decisions/`, the brief or templates.** If the spec is ambiguous, STOP and ask. Do not guess.
- **Actions pinned by SHA**, as in `ci.yml`.
- **Commits** end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Never merge, never push to `main`, never enable auto-merge, never dispatch the full 24-hour run.
- **Public-friendly** (DEC-011): no host names or user paths in anything you commit.
- **The sandbox** rejects command lines containing the word "eval", including the `eval` fuzz target's name. Use a script file for those.
- **Handback.** Fill HANDOFF-068's `handback:` block (status, agent, basis `transcript`, `tokens_total`, branch, PR, notes) and its `## Handback` section, including the red evidence, the mutants, the two trial run ids and any deviation. Sum your transcript after your last commit, push and CI wait, or label the figure a floor. Do not append to `cost.sessions`; leave that to `just handback-sync SPEC-025`.
