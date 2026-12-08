You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-017 (the OCIO per-sample oracle). Handoff: HANDOFF-051.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-051-build-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md.
4. DEC-009, DEC-006, DEC-011 and DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-017-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr.md: the spec. Read "Verified at design time", "Behaviour" and "Nearest wrong behaviour" twice.
7. The files the spec names:
   - `oracle/oracle.py`, `oracle/run.sh`, `oracle/selftest.sh`, `oracle/FINDINGS.md`;
   - `.github/workflows/oracle.yml`;
   - `tests/corpus/README.md`, `tests/corpus/tier1/MANIFEST.tsv`;
   - `examples/write_samples.rs`;
   - `src/model/cube.rs`.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-017-ocio-per-sample-oracle-sample-set-generator-nodes-cell-centr-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. These are such cases:
- any non-shaped file exceeds `e = 1e-6` on any runner;
- a shaped file needs the slack on more than 10% of its components (the probe saw 4.3%);
- a file needs a different bound on a different runner;
- the accepted set is not 50 files;
- lut-rs and OCIO disagree on a special input (NaN, infinity, `-0.0`, `1e30`).

Work test-first:
1. Write the `oracle/per_sample.sh --selftest` cases and the new `oracle/selftest.sh` cases from "Failing Tests".
   - Show each failing first: the driver, the example and the new `compare` options do not exist yet.
   - Then, as each piece lands, show each case failing or passing for its own stated reason.
2. Fix the header reader, and add `--max-rel` and `--slack` to `compare`. Every existing `oracle/selftest.sh` case must keep its result.
3. Write `examples/oracle_samples.rs` (the `points` and `run` modes, the slack and the fault hooks) exactly as "Behaviour" says.
4. Write `oracle/per_sample.sh`. Run it in native mode over the 50 files, then with `ORACLE_MODE=container` if Docker is available. Keep every per-file `ORACLE` line.
5. Add the driver and its self-test to all four `oracle.yml` jobs, and the new paths to its trigger.
6. Write the "Per-sample agreement (SPEC-017)" table in `oracle/FINDINGS.md` from the container job's log, and note any native runner that differs.
7. Note each command and its output for the handback.

Then:
- **Mutants.** Build every item in "Nearest wrong behaviour", plus:
  - each comparison in `compare`'s new path;
  - each class count;
  - the seed;
  - the file-count constant.
  Run the self-tests on each, then restore. Before calling a mutant equivalent, try an input that also carries a second fault, and list it.
- **Checks.** Run `cargo test --locked`, `just gates`, `just validate`, `just decisions-index --check`, and `oracle/run.sh selftest`.
- **CI.** Push. Read the four oracle jobs' logs for the `PERSAMPLE` lines and the self-test results, with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`.

Rules:

- **No dependencies, no `unsafe`.** Add no dependency anywhere. The example is std only, with reasoned `#[allow]`s as in `write_samples.rs`. No `unsafe`.
- **Nothing under `src/` changes.** If OCIO disagrees with lut-rs, report it and stop.
- **Binary data.** Points, outputs and slack are little-endian `f32` files, never text.
- **Self-test style.** Every case asserts the exit code AND the `reason`, next to a passing control.
- **Decisions and the brief are read-only.** Write the proposed DEC-009 and brief wording in the handback; the user approves it at ship. If the spec is ambiguous, STOP and ask. Do not guess.
- **CI job names stay.** Do not rename any job; add steps inside the existing jobs.
- **Branch:** `feat/spec-017-ocio-per-sample`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-017`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section with:
   - the failing-first evidence;
   - the per-file table (max and p99 of `e`, exact fraction, `slack_used`), native and container;
   - the self-test cases and their results, locally and in CI;
   - the CI job ids of the four oracle jobs;
   - the mutant list, with kills, survivors and residue;
   - the proposed DEC-009 clause and brief lines;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-017 verify`.
4. Open the PR from `feat/spec-017-ocio-per-sample`, with the description from `just pr-body SPEC-017 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
