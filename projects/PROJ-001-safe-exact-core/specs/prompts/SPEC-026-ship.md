Cycle: ship. Verify round 1 (HANDOFF-073) APPROVED SPEC-026 at commit `1a698c0`, the head of PR https://github.com/jysf/lut-rs/pull/137 (branch `release/v0.1.0`; tests first `cffc9b5`, metadata `c968c04`, rustdoc and crate docs `174e39e`, README, CHANGELOG and CI jobs `05b526b`, the fuzz and bench lockfile version line `ddc184f`, evidence and handback `5f88f42`, cost `32b64a2` and `1a698c0`). The verifier's record is on `verify/spec-026`.

**Run this cycle only after the user has merged PR #137, run "The cut" from the spec, published `lut-rs` 0.1.0 and pushed the tag `v0.1.0`.** If any of those has not happened, stop and say which. No agent runs `cargo publish` (with or without `--dry-run` here), creates, moves or pushes a tag, or yanks anything.

SPEC-026 is Phase 1 of the v0.1 release: version 0.1.0 with an anchored `include` list (30 packaged files), keywords, categories and docs.rs metadata; the `package` and `docs` gates with four self-test cases and CI jobs; the README example as a doctest; crate docs and README led by the numeric contract and the encoding note; the CHANGELOG `[0.1.0] - 2026-12-15` section; the Success Criteria Evidence table and the Release Pre-Flight. The only `src/` changes from `7a9c7a9` are doc comments and the `#[cfg(doctest)]` README item.

**What the verifier found:**
- **Deviations:** all harmless or a fair reading. The `fuzz/Cargo.lock` and `bench/Cargo.lock` diffs are exactly the `lut-rs` version line each. The `package` gate's `--allow-dirty` changes no listed file, and the release's own dry run does not use it. Removing `/README.md` from `include` stays green because cargo always packages the `readme` file: accepted residue. The self-test cases' red evidence is sound (re-run green in a scratch copy, each matching its own pattern). The spec's edits in the PR are the pre-flight and the evidence table only; no criterion, failing test or "Nearest wrong behaviour" item changed.
- **Mutants:** 17 run, 13 killed, 4 survivors accepted as residue (the unanchored `/CHANGELOG.md`, `/src/**/*.rs` and `/LICENSE-MIT` patterns are equivalent today, since no nested copy exists outside the nested `fuzz/` and `bench/` packages; `/README.md` removed is still packaged as `readme`; a repo-relative `](docs/x.md)` link in crate docs passes the `docs` gate and is caught only by the grep, which finds none in `src/`).
- **Dry runs:** `cargo publish --dry-run --locked` on clean checkouts of `ddc184f` and `1a698c0`: 30 files, 297.3 KiB (79.1 KiB compressed), `.crate` 80,996 bytes each; `.cargo_vcs_info.json` `sha1` equal to each HEAD, no `"dirty"`; the two unpacked crates differ only in that `sha1`.

**The `[cut]` checks (Release Pre-Flight items 1, 3 and 5).** Run them in a fresh directory outside the repository.
1. **Tag:** `git fetch origin --tags`; exactly one tag `v0.1.0` exists (`git tag -l 'v0.1*'`), and `git tag --points-at <published sha>` prints `v0.1.0`. Check the tag's commit is on `main` (`git merge-base --is-ancestor v0.1.0 origin/main`).
2. **Provenance:** the published crate's `.cargo_vcs_info.json` `git.sha1` equals `git rev-parse v0.1.0^{commit}`, with no `"dirty"` key. The packaged file list equals `ci/package-files.txt` at the tag. Also confirm `git diff --stat 1a698c0 v0.1.0 -- src Cargo.toml Cargo.lock README.md CHANGELOG.md LICENSE-MIT LICENSE-APACHE examples/raw_video.rs` is empty (or only the CHANGELOG date line, if the user corrected it before publishing), so the published files are the reviewed ones.
3. **crates.io** shows `lut-rs` 0.1.0, licence `MIT OR Apache-2.0`, the four categories and five keywords.
4. **A fresh consumer from crates.io:** `cargo new smoke && cd smoke && cargo add lut-rs@0.1.0`; `src/main.rs` is the README's Rust example; `cargo run` exits 0. Then a `#![no_std]` lib with `default-features = false` builds for `thumbv7m-none-eabi` and `wasm32-unknown-unknown` (both installed on this host; do not install a target).
5. **docs.rs** has built 0.1.0, and its front page opens, after the summary, with "Numeric contract" and then "Encoding note"; the DEC-006 link resolves.

**Permission first.** Steps 2 to 5 download the published crate or read crates.io and docs.rs. Before any of them, ask the user in chat and wait for a clear yes, naming what you will fetch: "To run the `[cut]` checks I need to download `lut-rs-0.1.0.crate` from crates.io (about 80 KB, once by `cargo add` in a scratch crate and once from https://crates.io/api/v1/crates/lut-rs/0.1.0/download to read its `.cargo_vcs_info.json`), and read https://crates.io/crates/lut-rs and https://docs.rs/lut-rs/0.1.0. May I?" If the user declines, record the checks as not run and why.

**Wording to update (text only, at ship):**
- **CHANGELOG date:** the heading is `## [0.1.0] - 2026-12-15`. If the publish date on crates.io differs, correct the heading in the ship PR (the published crate keeps the old date; that is fine and needs no republish).
- **The spec's evidence table**, oracle row: "the self-test cases in `docs/provenance.md` and `oracle/`" points at the wrong file. `docs/provenance.md` is the source ledger; the oracle self-tests are `oracle/selftest.sh` and `oracle/native-selftest.sh`. Correct the cell.
- **HANDOFF-072** (optional): its handback lost the `## Handback` heading and the "On success" steps (the line reads "above AND the `## Handback"), and "Source of the number: none available (estimate)" and "about 420" minutes disagree with its front matter (`basis: transcript`, `duration_minutes: 190`). Restore the heading and make the two lines agree.
- **`CHANGELOG.md` preamble** (optional, next release): "All notable changes to this app" and "a release spec (DEC-006)" are template text; in this repository DEC-006 is the numeric contract. It is already in the 0.1.0 package; fix it for the next release.
- **STAGE-004:** mark SPEC-026 shipped in the backlog.

**Signals to record in `guidance/signals.yaml` (candidates):**
- **`bench-bit-moved` self-test flake:** CI run 49706296982 on `5f88f42` (a markdown-only commit) failed the `gates self-test` job on its first attempt and passed on `gh run rerun --failed`. With run 49607291073 (SPEC-027's `parse_65` at 0.897), that is a second bench noise event on hosted x86_64; record it as `process-debt` (N=2) if the cause is runner noise.
- **A version bump touches sibling lockfiles:** `fuzz/Cargo.lock` and `bench/Cargo.lock` pin `lut-rs` by version, so a release must bump them too, or the fuzz and bench gates fail under `--locked`. Found only by the hour-long self-test. Suggest the release template list "every `Cargo.lock` in the repository" (a `lesson`, N=1).
- **Residue to note, not fix:** the `readme` file is always packaged, so the `package` gate cannot see `/README.md` removed from `include`; and the `docs` gate does not catch repo-relative links in crate docs (rustdoc treats them as plain URLs), only the grep does.

**Cost.** The orchestrator re-sums the transcripts. Do not re-sum anything here.

Ship steps for this cycle (coordinator, main loop):
- Append the `## Cut Record` line: the version live, the tagged commit, and the clean-install result.
- Append the "## Reflection" block to the spec, drafted from HANDOFF-072's and HANDOFF-073's handbacks. Question 5 takes two lines: a plain one, then a `Technical:` one.
  - **Plain line:** before, lut-rs could only be used from a copy of its repository; now anyone can add `lut-rs = "0.1"` to a Rust project and read its documentation on docs.rs, which opens with exactly what the numbers promise.
  - **`Technical:` line:** 0.1.0 on crates.io, 30 files (79.1 KiB compressed), zero dependencies, `no_std + alloc`, MSRV 1.90; the README example runs as a doctest and from a fresh crate; the `package` gate pins the file list and the `docs` gate denies rustdoc warnings; `src/` changed only in doc comments since the 24-hour fuzz run at `5bf01be`.
  - **Worst defect caught:** `verify` if the ship finds nothing new (text only: the evidence row's wrong file and the damaged HANDOFF-072 heading; no package or code defect).
- Run `just advance-cycle SPEC-026 ship --verdict approved` and `just archive-spec SPEC-026`. `verify_rounds` should record one round: approved.
- Closing STAGE-004 (its reflection and the orchestration cost) follows this ship; it is the last spec of the stage and of PROJ-001.
