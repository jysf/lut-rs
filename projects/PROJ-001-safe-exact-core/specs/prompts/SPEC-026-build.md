You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-026 (the v0.1 release, Phase 1). Handoff: HANDOFF-072.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps and "Cutting a release".
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-072-build-v0-1-release-the-pre-flight-checklist-every-project-success.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md ("Success Criteria") and /projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md.
4. DEC-001, DEC-002, DEC-006, DEC-007, DEC-010, DEC-011, DEC-012 and DEC-015.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-026-v0-1-release-the-pre-flight-checklist-every-project-success.md: the spec. Read "Verified at design time", "Outputs", "Acceptance Criteria", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
7. The files the spec names in "Inputs".

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-026-v0-1-release-the-pre-flight-checklist-every-project-success-timeline.md
If something needs architect judgment, change it to `[?]` with a one-line reason and stop. The spec's STOP rules apply. In particular, STOP if a rustdoc fix or the README doctest needs a non-comment change in `src/`, or if the packaged crate needs a file outside the seven `include` patterns to build.

Order of work:
- **Branch** `release/v0.1.0` from origin/main.
- **Tests first.** In one commit:
  - `ci/package-files.txt` (the 30 paths, sorted);
  - the `package` and `docs` gates in `ci/gates.sh` (added to `all` and the usage text);
  - the four self-test cases in `ci/gates-selftest.sh`;
  - the `ReadmeDoctests` item.
  Run `./ci/gates.sh package` and `./ci/gates.sh docs` against the unchanged `Cargo.toml` and docs. Run the four self-test cases. Commit with the red output in the message: `package` red with about 500 unexpected paths; `docs` red with the 3 rustdoc errors; each case's own cause.
- **Metadata.** `Cargo.toml` (version, `include`, `keywords`, `categories`, `[package.metadata.docs.rs]`, `publish = false` removed) and the updated `Cargo.lock`. `package` now green.
- **Rustdoc fixes.** Doc comments only. `docs` now green.
- **Docs.**
  - The crate docs in `src/lib.rs` and the README, each led by the numeric contract and the encoding note; the README "Install" section.
  - Remove every stale claim, and record the grep that shows none is left.
  - Check each contract sentence against DEC-006.
- **CHANGELOG.** The 0.1.0 section from the spec's "Release Notes" and `just release-notes`; a fresh empty `[Unreleased]` above it.
- **CI.** Add the `package` and `docs` jobs to `.github/workflows/ci.yml`, following the existing jobs' shape (pinned actions, `permissions: contents: read`).
- **README doctest red.** Break the README example once (for example a wrong `assert_eq!`), run `cargo test --locked --doc`, see it fail, and restore it. Record the failure.
- **Mutants.** For each item of "Nearest wrong behaviour", build it, run the gate or check that should catch it, and restore. Items 1 and 2 go through the gates. Items 3 to 6 are checked by grep, `git diff`, or a scratch `cargo package --allow-dirty`, as the spec says.
- **Clean consumer** (scratch directories outside the repository):
  - a fresh `cargo new` crate with a path dependency on the unpacked `target/package/lut-rs-0.1.0` runs the README example;
  - the same crate builds with `default-features = false` for `thumbv7m-none-eabi` and `wasm32-unknown-unknown`.
- **Checks.**
  - `just gates` (all, including the two new gates), `just gates-selftest`, `just validate`, `just decisions-index --check`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`.
  - `git diff origin/main -- src/` shows doc comments and the `cfg(doctest)` item only.
- **Dry run.** On a clean tree (everything committed), run `cargo publish --dry-run --locked`, never with `--allow-dirty`. Record its output in the handback. Also unpack `target/package/lut-rs-0.1.0.crate` and record its `.cargo_vcs_info.json`; its `sha1` must equal `HEAD`.
- **PR.**
  - Push `release/v0.1.0` and open the PR with `just pr-body SPEC-026 build`, plus the spec's "Release Notes".
  - Wait for CI and read it. Do not push while CI runs.
  - When it is green, fill the spec's "Success Criteria Evidence" and "Release Pre-Flight" with the run ids and evidence, and push that as a final commit. Then wait for that CI run as well.

Rules:
- **Never run `cargo publish` without `--dry-run`. Never create or push a tag.** Never merge, never push to `main`, never enable auto-merge.
- **No non-comment change to `src/`**; no change to `tests/`, `fuzz/`, `bench/`, `decisions/`, the brief or templates. If the spec is ambiguous, STOP and ask. Do not guess.
- **No dependency of any kind**, including dev-dependencies.
- **Commits** end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- **Public-friendly** (DEC-011): no host names, user paths or emails in anything you commit; scratch crates stay outside the repository.
- **The sandbox** rejects command lines containing the word "eval". Use a script file for those. It also blocks `rm` with wildcards; use fresh scratch directories instead.
- **Handback.** Fill HANDOFF-072's `handback:` block (status, agent, basis `transcript`, `tokens_total`, branch, PR, notes) and its `## Handback` section. Include:
  - the red evidence, the mutants, the dry-run output, `.cargo_vcs_info.json` and the clean-consumer runs;
  - the evidence table's run ids;
  - any deviation.
  If you cannot read your own transcript, say the figure is an estimate; the orchestrator re-sums it. Do not append to `cost.sessions`; leave that to `just handback-sync SPEC-026`.
