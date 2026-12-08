You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-014 (the STAGE-002 carry-over patch). Handoff: HANDOFF-044.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-044-build-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md, /projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md, and STAGE-002's "Carried to STAGE-003's first patch".
4. DEC-005, DEC-006, DEC-009, DEC-011, DEC-012, DEC-013, DEC-014 and DEC-015.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-014-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac.md: the spec. Read "Verified at design time", "Behaviour" and "Nearest wrong behaviour" twice.
7. The files each item names.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-014-stage-002-carry-over-patch-run-the-linux-aarch64-native-orac-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop. A wrong aarch64 pin, or a provenance fact that differs from the brief, is such a case.

Work item by item, test-first. For each of items 1 to 4:
1. Write its red case or test, and watch it fail for the right reason, or show the mutant surviving on today's code.
2. Make the change.
3. Show the red case or mutant now failing, and its control passing.
4. Note the command and its output for the handback.

Item 3 is a retry, not a guarantee. Read what can be read, record status by the spec's rules, and list everything you could not read. Never mark a row `verified` from an archived or third-party copy.

Then:
- Build every item in "Nearest wrong behaviour" as a mutant, run the relevant test or self-test, then restore. Before calling a mutant equivalent, try an input that also carries a second fault, and list it.
- Run, in native mode: `tests/corpus/regen_tier2.sh --selftest` and `--check`, `tests/corpus/observe_ocio.sh --selftest` (before and after item 4, diffed), and `oracle/run.sh selftest`.
- Run `REQUIRE_ALL=1 ./ci/gates-selftest.sh`.
- Run `cargo test --locked` on the host and on MSRV 1.90, the wasm test strategy (DEC-012), `just gates`, `just validate` and `just decisions-index --check`.
- Push, and check that the oracle workflow's three native legs ran every step and passed. Read the arm leg's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs` and copy its measurements into `oracle/FINDINGS.md` in a follow-up commit.

Rules:

- **Dependencies and `unsafe`.** No dependency. No library change.
- **Shell.** Keep the scripts POSIX `sh`. Exit 0 for pass, 1 for a finding, and 2 for "could not run".
- **Assert exact values.** Never assert just `is_err()` or `is_ok()`.
- **Decisions and pins are read-only.** Do not edit any decision or any hash in `oracle/PINS`. If the spec is ambiguous, STOP and ask. Do not guess.
- **Branch:** `feat/spec-014-carry-over`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011). Quote at most short facts from any document you read; never copy its text.
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-014`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section:
   - per item: the red case or mutant, the command and the output;
   - the mutant list;
   - the list of unreadable provenance sources;
   - which cases only CI can show;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-014 verify`.
4. Open the PR from `feat/spec-014-carry-over`, with the description from `just pr-body SPEC-014 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
