You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-013 (the corpus and oracle hardening patch). Handoff: HANDOFF-042.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-042-build-corpus-and-oracle-hardening-patch-the-carried-stage-001-foll.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md, /projects/PROJ-001-safe-exact-core/stages/STAGE-002-cube-i-o.md, and STAGE-001's "Carried to the next stage's backlog".
4. DEC-005, DEC-009, DEC-012, DEC-013 and DEC-014.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-013-corpus-and-oracle-hardening-patch-the-carried-stage-001-foll.md: the spec. Read "Verified at design time", "Behaviour" and "Nearest wrong behaviour" twice.
7. The files each item names.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-013-corpus-and-oracle-hardening-patch-the-carried-stage-001-foll-timeline.md
If you hit something that needs architect judgment or an external unblock, change it to `[?]` with a one-line reason and stop.

Work item by item, test-first. For each of items 1 to 10:
1. Write its red case or test, and watch it fail for the right reason, or show the mutant surviving on today's code.
2. Make the change.
3. Show the red case or mutant now failing, and its control passing.
4. Note the command and its output for the handback.

Then:
- Run the mutant families yourself.
  - For every item in "Nearest wrong behaviour", build the mutant, run the relevant test or self-test, then restore.
  - Before calling a mutant equivalent, try an input that also carries a second fault, and list it.
- Run, in native mode:
  - `tests/corpus/regen_tier2.sh --selftest` and `--check`;
  - `tests/corpus/observe_ocio.sh --selftest`;
  - `oracle/run.sh selftest`;
  - `tests/write_oracle.sh --selftest`.
- Run `FUZZ_SECONDS=60 ./ci/gates.sh fuzz` and `REQUIRE_ALL=1 ./ci/gates-selftest.sh`.
- Run `cargo test --locked` on the host and on MSRV 1.90, the wasm test strategy (DEC-012), `just gates`, `just validate` and `just decisions-index --check`.
- Push, and check that the oracle workflow's native job ran without `CORPUS_ASSUME_HOST` and passed. Read its log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`.

Rules:

- **Dependencies and `unsafe`.** No dependency. No `unsafe` outside `memory_bound`'s allocator.
- **No panics in the library.** Panic lints are deny-level there.
- **Shell.** Keep the scripts POSIX `sh`. Exit 0 for pass, 1 for a finding, and 2 for "could not run".
- **Assert exact values.** Never assert just `is_err()` or `is_ok()`.
- **Decisions are read-only.** Do not edit DEC-014 or any other decision. If the spec is ambiguous, STOP and ask. Do not guess.
- **Branch:** `feat/spec-013-hardening`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-013`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section:
   - per item: the red case or mutant, the command and the output;
   - the mutant list;
   - which cases only the container or CI can show;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-013 verify`.
4. Open the PR from `feat/spec-013-hardening`, with the description from `just pr-body SPEC-013 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
