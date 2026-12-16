Cycle: verify, round 1. The implementer built SPEC-026, Phase 1 of the v0.1 release, on PR #137 (branch `release/v0.1.0`, head `1a698c0`). It:
- sets the crate to 0.1.0, adds an anchored `include` list, keywords, categories and docs.rs metadata, and updates `Cargo.lock`;
- adds the `package` and `docs` gates with four self-test cases and CI jobs;
- makes the README example a doctest;
- rewrites the crate docs and README to lead with the numeric contract and the encoding note, fixing 3 rustdoc errors (doc comments only in `src/`);
- writes the CHANGELOG `[0.1.0]` section, the Success Criteria Evidence table and the Release Pre-Flight.

The PR is **not merged**. If you approve, the user merges it and publishes to crates.io, which cannot be undone. You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-073-verify-v0-1-release-the-pre-flight-checklist-every-project-success.md`. Read it first. Then read:
- the spec and HANDOFF-072 as they stand on `origin/release/v0.1.0` (`git show origin/release/v0.1.0:<path>`);
- the PROJ-001 brief's success criteria;
- DEC-001, DEC-002, DEC-006, DEC-007, DEC-010, DEC-011 and DEC-012;
- the constraints and signals the handoff lists, and `guidance/toolchain-brief.md`.

Branches:
- Your handoff edits go on the local branch `verify/spec-026` (from `origin/main`, with HANDOFF-073 and this prompt committed). Check it out in your worktree (`git checkout verify/spec-026`).
- Run the code under review in a detached worktree of `1a698c0` in a fresh directory outside the repository, as the handoff says, and remove it with `git worktree remove` when done.
- Do not edit the spec or its timeline on `verify/spec-026`: the branch is based on main, where both are still the design-time copies. Put the timeline line you would write in the handback; the orchestrator applies it at consolidate.

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).
- Put every scratch file in a fresh directory outside the repository; the sandbox blocks `rm` with wildcards, so use new directories rather than cleaning old ones.
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval". Put such commands in a script file.
- `gh` may fail to reach api.github.com. Retry with pauses; if it stays down, say what you could not read.
- NEVER run `cargo publish` without `--dry-run`. Never create or push a tag. Do not dispatch any workflow, do not push any branch, do not merge, do not comment on the PR.
- Do not download anything beyond what cargo fetches for builds already set up on this machine, and do not install toolchains or targets.

Judge the deviations first, then run every mutant item in this round, and apply the stop rule; all are in HANDOFF-073, under "How to run this round". Restore every mutation. `git status` on `verify/spec-026` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-073 `handback:` block and its `## Handback` section with:
- your judgement of each deviation;
- the mutants, the kills, the survivors and the accepted residue;
- the checks you ran yourself and what they showed (commands and numbers, including both dry runs and the `sha1`s);
- a real `tokens_total`: the sum after your last commit, or labelled a floor;
- the timeline line for the verify cycle.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code. Because the PR is not merged, the fixes go on the same branch; say for each item whether it is a defect in the package, the docs, the gates, the tests or only in text;
- REJECTED because [reason].

If APPROVED, write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-026-ship.md`, modelled on `SPEC-027-ship.md`. Ship for this spec runs only after the user has merged PR #137, published and tagged. The prompt must:
- list the `[cut]` checks from the pre-flight: the tag and `git tag --points-at`, the published crate's `.cargo_vcs_info.json` `sha1` against the tag, crates.io showing 0.1.0, a fresh crate with `cargo add lut-rs@0.1.0` running the README example, docs.rs having built 0.1.0 with the contract first;
- say that downloading the published crate or reading crates.io and docs.rs needs the user's explicit permission first, and how to ask;
- say to correct the CHANGELOG date if the publish date differs from 2026-12-15;
- name any signal the round suggests (for example the `bench-bit-moved` self-test flake on 5f88f42, the sibling lockfile bump in a release, or the readme-always-packaged residue);
- not tell the shipper to re-sum costs;
- remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
- note that closing STAGE-004 (its reflection and the orchestration cost) follows this ship.

Commit your edits only on branch `verify/spec-026`, with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not modify any remote branch. Do not edit any file under `decisions/` or the brief. Give one final report when finished; do not send interim notifications.
