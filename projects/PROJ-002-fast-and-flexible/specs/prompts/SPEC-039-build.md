You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-039 (v0.2 release). Handoff: HANDOFF-109.

**Precondition.** The orchestrator gives you the id of a `fuzz-long` run on `main` whose summary job is green for all eight targets. If it does not, or the run's commit has a different `src/`, `fuzz/fuzz_targets/` or `fuzz/src/` from `origin/main` (other than comment lines), stop.

**Read these, in order, before writing anything.**

1. /guidance/cycles/build.md, whole; then the `AGENTS.md` sections, the toolchain brief and the constraints it names.
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-109-build-v0-2-release.md: your handoff.
3. /projects/PROJ-002-fast-and-flexible/specs/SPEC-039-v0-2-release.md: the spec. "The check" is the code to transcribe.
4. SPEC-026 (PROJ-001, `specs/done/`), the template this spec follows.
5. DEC-006, DEC-016, DEC-010, DEC-014 and DEC-002.

**Timeline.** Before starting, mark the build cycle `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-039-v0-2-release-timeline.md. If something needs architect judgment, change it to `[?]` with a one-line reason and stop. In particular, STOP if:
- the 24-hour summary is not green, or the run tested other code;
- a doc fix needs a non-comment change in `src/`;
- `cargo semver-checks --baseline-rev v0.1.0` reports a major failure;
- `cargo package --list --locked` at 0.2.0 differs from `ci/package-files.txt`, or the dry run fails for a reason metadata cannot fix;
- a self-test case is not red for its own line, or the control is not green;
- an evidence row cannot be filled from a CI run, a doc or a gate.

**Order of work:**
1. **The check first.** `package_version_check` in `ci/gates.sh` as "The check" gives it, called first in `gate_package_in`; the three self-test cases in `ci/gates-selftest.sh`. `./ci/gates.sh package` green on 0.1.0. Run the cases singly (handoff, Toolchain). Commit.
2. **The bump alone is red.** `Cargo.toml` at 0.2.0 and `cargo update -p lut-rs --offline` in the root only; `./ci/gates.sh package` red; record its lines. Commit.
3. **The rest of the version.** The same in `bench/` and `fuzz/`, the README install lines; the gate's remaining red line is the CHANGELOG's. Commit.
4. **CHANGELOG 0.2.0**, outward-facing, as the spec's Outputs say; the gate green. Commit.
5. **Docs:** `src/lib.rs` (comments only), `README.md`, `docs/fuzzing.md` (the v0.2 run). The greps. Commit.
6. **Evidence:** semver checks; the dry run on a clean checkout without `--allow-dirty`; the clean consumer; push, then run CI on the branch head with `gh workflow run ci.yml --ref release/v0.2.0` and `gh workflow run oracle.yml --ref release/v0.2.0` (CI runs on pull requests and `main` only, and you do not open the PR), wait for each once with `gh run watch <id> --exit-status` (no polling loop), and read the job logs; the evidence table and the pre-flight in the spec. Commit.
7. **Checks:** `just gates`; `just validate` and `just decisions-index --check`.
8. **Push** `release/v0.2.0`. Do not open the PR.

**Rules:**
- Change only the files the spec's Outputs and the handoff's deliverables name, plus the timeline and HANDOFF-109.
- `git diff origin/main HEAD -- src/` changes only `//!` and `///` lines; nothing under `fuzz/` changes except the `lut-rs` line of `fuzz/Cargo.lock`.
- Never run `cargo publish` without `--dry-run`, never push a tag.
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly: no host paths, user names or emails.

**Handback.** Fill HANDOFF-109's `handback:` block and its `## Handback` section with:
- your commits;
- the gate's red lines at step 2 and the green line at the end;
- each self-test case's output (control, three cases, the first-match-only check by hand);
- the semver summary line;
- the dry-run lines (file count, size, "aborting upload due to dry run") and the commit it ran on;
- the clean-consumer runs;
- the CI run and job ids the evidence table cites;
- the greps;
- gate counts;
- any deviation.

Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis `transcript`, for the orchestrator to re-sum, and do not touch `cost.sessions`.
