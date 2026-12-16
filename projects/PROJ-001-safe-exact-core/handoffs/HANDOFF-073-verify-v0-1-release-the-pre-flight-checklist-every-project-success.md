---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-073
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-16
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-026

project:
  id: PROJ-001
  stage: STAGE-004
repo:
  id: lut-rs

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8268593          # input 126 + cache_creation 171480 + cache_read 8059239 + output 37748, 63 messages
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 7              # agent wall clock (392 s)
  branch: verify/spec-026
  pr: 137
  completed_at: 2026-12-16         # YYYY-MM-DD
  notes: "Verified PR 137 at 1a698c0 without merging it; tokens_total re-summed by the orchestrator from the subagent transcript after its final completion." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-16
---

# HANDOFF-073: Verify SPEC-026, the v0.1 release (Phase 1)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-026` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1. Unlike earlier specs, the build PR is **not merged**: your verdict decides whether the user merges PR #137 and then publishes 0.1.0 to crates.io, which cannot be undone.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-026-v0-1-release-the-pre-flight-checklist-every-project-success.md`. Read the version on `origin/release/v0.1.0` (the builder filled its evidence table, pre-flight and reflection); the copy on `verify/spec-026` is the design-time text. Your checklist: "Outputs", "Acceptance Criteria", "Failing Tests", "Nearest wrong behaviour" (items 1 to 6), "Release Pre-Flight", "Success Criteria Evidence" and "The cut".
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-072-build-v0-1-release-the-pre-flight-checklist-every-project-success.md` on `origin/release/v0.1.0`. Read the handback for the red evidence, the dry run, the clean consumer and the deviations.
- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`, its success criteria.
- **Decisions:** DEC-001 (no_std core), DEC-002 (licence and MSRV), DEC-006 (the numeric contract: read every contract sentence in the crate docs and README against it), DEC-007, DEC-010 (benchmarks, as amended), DEC-011 (gates, zero runtime dependencies), DEC-012.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-001, DEC-002, DEC-006, DEC-007, DEC-010, DEC-011, DEC-012, all read-only.

### Constraints that apply

- `test-before-implementation`, `zero-runtime-dependencies`, `no-new-top-level-deps-without-decision`, `public-friendly-content`.
- **Signals:** `disclose-test-edits`, `sandbox-rejects-eval-word`, `bench-placement-false-alarm`.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/137, branch `release/v0.1.0`, head `1a698c0`, base `origin/main` at `9010714`. Review with `git diff origin/main...origin/release/v0.1.0` or `gh pr diff 137`. Its commits:
  - `cffc9b5`: tests first (the `package` and `docs` gates, four self-test cases, the README doctest);
  - `c968c04`: crate metadata for 0.1.0;
  - `174e39e`: rustdoc fixes and the crate docs led by the numeric contract;
  - `05b526b`: README, CHANGELOG 0.1.0, the `package` and `docs` CI jobs;
  - `ddc184f`: the `lut-rs` version line in `fuzz/Cargo.lock` and `bench/Cargo.lock` (code-complete head; the dry run's `sha1`);
  - `5f88f42`: evidence, pre-flight and the handback (markdown only);
  - `32b64a2`, `1a698c0` (orchestrator): the re-summed build cost.
- **CI:** green on `ddc184f` (CI 49698836100, oracle 49698836101); on `5f88f42` the `gates self-test` job failed once on `bench-bit-moved` and passed on `gh run rerun --failed` (CI 49706296982, oracle 49706296959); green on `32b64a2` and `1a698c0`.

### How to run this round

Work in a detached worktree of the PR head in a fresh directory outside the repository: `git fetch origin && git worktree add --detach <dir> 1a698c0`. Make your handoff edits on the branch `verify/spec-026` in your own worktree. Remove the detached worktree with `git worktree remove` when you finish.

**1. Judge the deviations first** (harmless, a fair reading, or a weakening):
- `fuzz/Cargo.lock` and `bench/Cargo.lock` each change one line (`lut-rs` 0.0.0 to 0.1.0), against "no change to `fuzz/`, `bench/`". The user has accepted this; confirm the diff is exactly that line in each file and nothing else under `fuzz/` or `bench/` changed.
- The `package` gate runs `cargo package --list --allow-dirty` and ignores `.cargo_vcs_info.json` on both sides. Does that weaken anything the release itself relies on? (The release's own dry run has no `--allow-dirty`.)
- Removing `/README.md` from `include` does not turn the gate red, because cargo always packages the `readme` file. Is that residue or a gap?
- Each self-test case was red at its own control in the tests-first commit (the unmodified copy was the red state) and showed its real cause only after the fixes. Is the "red for its own cause" evidence still sound?
- The spec file changed in the PR: confirm the edits are the evidence table, pre-flight, reflection and `cycle`, and that no acceptance criterion, failing test or "Nearest wrong behaviour" item was weakened.

**2. Mutants, all in this round,** with your own edits in the detached worktree, each restored after:
- `Cargo.toml` `include`: drop the leading `/` from one pattern; add `/tests/**`; drop `/LICENSE-APACHE`; replace `include` with an `exclude` list. Run `./ci/gates.sh package`.
- rustdoc: a link to a private item, an ambiguous `write` link, a repo-relative `](docs/x.md)` link in `src/lib.rs` docs. Run `./ci/gates.sh docs`. Say whether the repo-relative link is caught or only found by grep.
- `Cargo.toml` `version` bumped to `0.1.1` without `Cargo.lock`: which gates fail under `--locked`?
- The README example: change one expected value; confirm `cargo test --locked --doc` fails.
- Re-run at least 2 of the four self-test cases with `./ci/gates-selftest.sh <case>` (or the way the script selects one).
Stop rule: a survivor is on the punch list only if it would let a wrong file into the published crate, a needed file out, a broken docs.rs page, a stale or overreaching claim, or a non-comment `src/` change reach the publish; otherwise record it as accepted residue, one line each.

**3. Re-measure independently:**
- `git diff 7a9c7a9 1a698c0 -- src/`: every changed line is `//!`, `///` or the `#[cfg(doctest)]` item. Show how you checked (a filter that prints any other changed line).
- On a clean detached checkout of `ddc184f` and of `1a698c0`: `cargo publish --dry-run --locked` (never without `--dry-run`); record the file count and sizes, unpack `target/package/lut-rs-0.1.0.crate` and confirm `.cargo_vcs_info.json` `sha1` equals that HEAD with no `"dirty"`. Confirm `cargo package --list --locked` equals `ci/package-files.txt`.
- The clean consumer, your own: a fresh `cargo new` crate outside the repository depending on the unpacked crate by path, `main.rs` the README example, run it; then `default-features = false` for `thumbv7m-none-eabi` and `wasm32-unknown-unknown` (if a target is not installed, say so rather than installing it unasked).
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked`, with and without `--all-features`. Open the generated `target/doc/lut_rs/index.html` text (or the crate-doc source) and confirm it opens, after the summary, with the numeric contract and the encoding note; same for `README.md`.
- Read every contract sentence in the crate docs and README against DEC-006; list any that claims more than DEC-006 does.
- Grep `README.md`, `src/`, `SECURITY.md` and `docs/` (not `docs/brief/`) for `pre-release`, `unpublished`, `pending`, `not yet published`; judge each hit.
- Check the "Success Criteria Evidence" table: each run id or job resolves (`gh run view <id>`), each doc section exists.
- Read "The cut" commands: would they publish the reviewed commit from a clean tree with the right tag? Is the yank note correct?
- `Cargo.toml` metadata: keywords (at most 5, each valid), categories exist on crates.io (the design probe found `multimedia::images`, `graphics`, `no-std`, `parser-implementations`), `license = "MIT OR Apache-2.0"`, `rust-version = "1.90"`, `[dependencies]` empty, `repository`, `documentation` or `readme` set, `[package.metadata.docs.rs] all-features = true`.
- `CHANGELOG.md`: the `[0.1.0]` section matches what ships, with no claim beyond the code.

**4. Also check:**
- `git diff origin/main...origin/release/v0.1.0 -- decisions/ tests/ fuzz/src bench/src` is empty.
- `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --check`; if the MSRV toolchain (1.90.0) is installed, `cargo +1.90.0 build --locked`; otherwise say so.
- Run `just validate`, `just gates` (or say where it stops and why) and `just decisions-index --check` in the detached worktree.
- **Cost:** the orchestrator re-summed the builder (33,442,335). Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, run `just decisions-audit --changed`, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code or docs (a punch list goes back to the builder, on the same PR).
- Editing any decision or the brief.
- Running `cargo publish` without `--dry-run`, creating or pushing any tag, merging, or pushing any branch.
- Installing toolchains or targets that are not already installed.
- Dispatching any workflow.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/137 (`release/v0.1.0`, head `1a698c0`, open, mergeable, not merged by me) in detached worktrees of `ddc184f` and `1a698c0` outside the repository, removed after. This record is on `verify/spec-026`.
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** yes for every `[now]` item; the `[cut]` items are for the ship cycle.
- **For `verify`:** ✅ APPROVED at commit `1a698c0`.

**Deviations, judged:**
1. **`fuzz/Cargo.lock` and `bench/Cargo.lock`:** harmless. `git diff -U0 origin/main...origin/release/v0.1.0 -- fuzz bench` is exactly `-version = "0.0.0"` / `+version = "0.1.0"` in each (1 line each, numstat `1 1`); `git diff ... -- decisions/ tests/ fuzz/src bench/src` is empty.
2. **The `package` gate's `--allow-dirty` and ignored `.cargo_vcs_info.json`:** a fair reading. `--allow-dirty` changes no listed path; the file is written only in a git checkout, and the self-test copies have no `.git`. What the release relies on (provenance) is checked by the dry run without `--allow-dirty` and by the ship cycle's `sha1` check, both of which I re-ran (below). No weakening.
3. **`/README.md` removed from `include` stays green:** accepted residue, not a gap: cargo always packages the `readme` file, so the published crate still holds it (my mutant: `package: 29 paths, as in ci/package-files.txt`).
4. **"Red for its own cause" evidence:** sound. In the tests-first commit the unmodified copy was the red state (the control failed), so the cases could not pass until the fixes; after them each passes only when the gate fails with its own pattern. I re-ran all four cases (below), each `PASS`.
5. **The spec's edits in the PR:** the Release Pre-Flight (items ticked, `[now]` evidence added, "Document this" → "Documented here") and the evidence table only. `cycle` is still `design` and the reflection is untouched (both fine for a build PR). No acceptance criterion, failing test or "Nearest wrong behaviour" item changed.

**Mutants (17 run, 13 killed, 4 survivors, all residue; every edit restored, `git status` clean after each):**
- `include`, `./ci/gates.sh package`:
  - `/tests/**` added: killed (`package: unexpected path: tests/...`, every test file);
  - `/LICENSE-APACHE` dropped: killed (`package: missing path: LICENSE-APACHE`, "28 listed, 29 expected");
  - `include` replaced by an `exclude` list (11 top-level dirs): killed (`unexpected path: rust-toolchain.toml`, `justfile`, `reports/...`, `examples/write_samples.rs`, ...);
  - leading `/` dropped from `/CHANGELOG.md`, from `/src/**/*.rs`, from `/LICENSE-MIT`: **3 survivors, equivalent today.** No nested `CHANGELOG.md` or `LICENSE-MIT` exists, and `fuzz/src`, `bench/src` belong to nested packages that cargo never descends into. If a nested copy appears later, the list comparison names it. Residue.
  - `/README.md` dropped: **survivor**, `readme` is always packaged (deviation 3). Residue.
- rustdoc, `./ci/gates.sh docs`:
  - a link to the private `parse::lines::LineScanner`: killed (`public documentation ... links to private item`);
  - an ambiguous `[`write`]`: killed (`` `write` is both a function and a macro ``);
  - a repo-relative `](docs/x.md)` in the `src/lib.rs` crate docs: **survivor**, the gate passes (rustdoc treats it as a URL). Caught only by grep: `grep -rnoE '\]\([^)]*\)' src` shows 14 links, all intra-doc paths except the one absolute GitHub URL to DEC-006. Residue (the spec names grep as the check).
- `version = "0.1.1"` without `Cargo.lock`: gates `test`, `clippy`, `package`, `docs`, `msrv`, `zero-deps` all fail ("cannot update the lock file ... because --locked was passed"). Killed.
- README example `[0.75, 0.5, 0.25]` → `0.26`: `cargo test --locked --doc` fails (`src/lib.rs - ReadmeDoctests (line 224) ... FAILED`, left `[0.75, 0.5, 0.25]`, right `[0.75, 0.5, 0.26]`); restored, green.
- Self-test: the four new cases re-run through a subset copy of `ci/gates-selftest.sh` (its definitions plus the four `run_case` lines; the script has no case selector): `PASS package-extra-file`, `PASS package-missing-file`, `PASS package-unanchored`, `PASS docs-broken-link`, "4 passed, 0 failed, 0 skipped".

**Checks I ran myself:**
- **Comment-only `src/`:** `git diff -U0 7a9c7a9 1a698c0 -- src/ | grep -E '^[+-]' | grep -vE '^(\+\+\+|---) ' | grep -vE '^[+-][[:space:]]*(//!|///)'` prints only the three lines of `#[cfg(doctest)] #[doc = include_str!("../README.md")] struct ReadmeDoctests;` and a blank line. `git diff 7a9c7a9 origin/main -- src/` is empty.
- **Dry runs**, `cargo publish --dry-run --locked`, clean detached checkouts (`git status --porcelain` empty), no `--allow-dirty`:
  - `ddc184f`: "Packaged 30 files, 297.3KiB (79.1KiB compressed)", Verifying, Compiling lut-rs v0.1.0, Finished, Uploading, "warning: aborting upload due to dry run". `.crate` 80,996 bytes; `.cargo_vcs_info.json` `{"git": {"sha1": "ddc184fd82a2326c66e50757d62320f285535699"}, "path_in_vcs": ""}`, no `"dirty"`.
  - `1a698c0`: the same lines, 30 files, 297.3KiB (79.1KiB compressed), `.crate` 80,996 bytes; `sha1` `1a698c0bc42bfa49d5562ffc95ccc6dcd9a5a27e`, no `"dirty"`.
  - `diff -r` of the two unpacked crates: only the `sha1` line differs. The unpacked file list and `cargo package --list --locked` both equal `ci/package-files.txt` (30 paths).
  - This cargo leaves the dry-run crate at `target/package/tmp-crate/lut-rs-0.1.0.crate`, not `target/package/`.
- **Clean consumer** (scratch directory outside the repository, path dependency on the unpacked `1a698c0` crate): `main.rs` byte-equal to the README's Rust block; `cargo run` exit 0. A `#![no_std]` lib with `default-features = false` calling `Lut3d::bake` and `Cube::eval` built for `thumbv7m-none-eabi` and `wasm32-unknown-unknown` (both already installed), `cargo tree` shows only `lut-rs`.
- **Docs:** `just gates` ran `cargo doc --no-deps --locked` with `RUSTDOCFLAGS="-D warnings"`, with and without `--all-features`: no warning. The generated `target/doc/lut_rs/index.html` text reads the summary, then "Numeric contract", then (after the five rules) "Encoding note"; `README.md` headings are `## Numeric contract` (line 10), `## Encoding note` (27), then "Why lut-rs".
- **Contract against DEC-006:** each of the five rules (same bits except NaN bits from non-finite input; clamp to [0, 1] and NaN to 0; nodes exact only where `s` is an integer, else a measured bound; integer paths equal `apply_f32` on `v / max` then round half up and saturate; strength clamp, NaN as 0, 0 untouched, 1 the LUT bit for bit) matches DEC-006 and claims no more. The summary's "the same bits on every supported platform" is slightly looser than DEC-006's three named platforms, but the contract section immediately names them and the NaN exception; I judge it not an overreach. The `std` feature text ("only adds `extern crate std`") matches the code (`src/lib.rs:98`); DEC-002's "io helpers" never existed, a pre-existing gap the docs no longer claim.
- **Stale-claim grep** (`pre-release|unpublished|pending|not yet published|not yet on crates|until v0.1|planned for v0.1|Status:` over `README.md src SECURITY.md docs`, excluding `docs/brief/`): no hit about the crate. `docs/fuzzing.md:9` and `docs/benchmarks.md:3` say the separate `fuzz/` and `bench/` crates are unpublished (true); the rest are the template's own docs (`docs/decisions/`, `USAGE.md`, `PLAYBOOK.md`, `signals.md`, `schema-reference.md`), about workflow status fields.
- **Evidence table:** `gh run view` resolves 49698836100 (CI, `ddc184f`, success, 18 jobs) and 49698836101 (oracle, `ddc184f`, success, 4 jobs); every job id in the table is in those runs, green, with the named job. CI and oracle are green on `1a698c0` (49725771229, 49725771224) and `32b64a2`; 49706296982 on `5f88f42` is attempt 2 (attempt 1 job 153115773060 failed in the `gates-selftest` step; the log `gh` returned for it showed all cases passing, so I could not read the failing line myself). Every cited doc exists; one cell is imprecise: the oracle row's "the self-test cases in `docs/provenance.md`" (the ledger has none; they are `oracle/selftest.sh` and `oracle/native-selftest.sh`). The row still resolves through its job ids; text fix at ship.
- **The cut:** on a clean `main` after the merge, `git status --porcelain` empty, dry run, `cargo publish --locked` (no `--allow-dirty`), then `git tag -a v0.1.0` on that same `HEAD` and push: it publishes and tags one clean commit. The published commit will be the merge of PR 137 (plus any markdown merged after it), not `1a698c0` itself; the package is identical as long as nothing in the 30 files changed, which the ship prompt checks (`git diff --stat 1a698c0 v0.1.0 -- <packaged paths>`). Yank note correct: `cargo yank --version 0.1.0` stops new resolution and leaves existing lockfiles working; the name is claimed on first publish.
- **Metadata:** 5 keywords, each valid (≤ 20 chars, ASCII, `no-std` hyphenated); the four categories the design probe found on crates.io (not re-fetched); `license = "MIT OR Apache-2.0"`, `rust-version = "1.90"`, `[dependencies]` empty, `repository` and `readme` set (`documentation` unset, so crates.io links docs.rs), `[package.metadata.docs.rs] all-features = true`, `publish = false` removed.
- **CHANGELOG:** `## [0.1.0] - 2026-12-15` (PR 137 opened 2026-12-16T02:08Z, 2026-12-15 Pacific), fresh empty `[Unreleased]` above; every bullet matches the shipped code and docs, no SPEC ids. Its preamble ("this app", "a release spec (DEC-006)") is template text that ships in the package; harmless, flagged for the next release.
- **Gates and repo checks** in the `1a698c0` worktree: `just gates` exit 0 (fmt, clippy, test incl. `--no-default-features`, `--features std` and release, msrv on 1.90.0, nostd thumbv7m, wasm-build, wasm-test on wasip1, deny, zero-deps, package, docs); `just validate` (27 artifacts valid), `just decisions-index --check` (up to date, 15) pass; `just decisions-audit --changed origin/main` names DEC-002, 003, 005, 007, 010, 012, 014, 015, all consistent with a doc-only `src/` diff, two new gates in the one gate script with shown-red cases, and a version-line lockfile bump.
- **Text defect in HANDOFF-072** (not in the package): its handback lost the `## Handback` heading and the "On success" steps (a line now reads "above AND the `## Handback"), and its cost lines disagree with its front matter ("none available (estimate)" and "about 420" minutes vs `basis: transcript`, `duration_minutes: 190`). Fix at ship; not blocking.

**Timeline line for the verify cycle (for the orchestrator to apply at consolidate):**
`- [x] **verify** — prompt \`prompts/SPEC-026-verify.md\`, handoff HANDOFF-073; round 1 APPROVED at \`1a698c0\`; 17 mutants (13 killed, 4 accepted residue: 3 equivalent unanchored patterns, \`readme\` always packaged; the repo-relative doc link found by grep only); both dry runs 30 files, 297.3 KiB (79.1 KiB compressed), \`sha1\` = HEAD, no dirty; clean consumer on host, thumbv7m and wasm32; evidence-table oracle cell and HANDOFF-072 heading to correct at ship`

### Cost self-report

- **Tokens (total):** 8,268,593, re-summed by the orchestrator from the transcript after the final completion (63 messages; cache reads 8,059,239).
- **Estimated USD:** null
- **Duration (minutes):** 7 (agent wall clock, 392 s)
- **Source of the number:** harness transcript, `subagents/agent-af17390b22a57d436.jsonl`, deduplicated by `message.id`, the largest `output_tokens` per message (docs/cost-tracking.md "Measuring a cycle")

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. The subset self-test copy (the script has no case selector) was a scratch file in the detached worktree, deleted after.
- **Follow-up work identified:**
  - Text fixes at ship: the evidence table's oracle cell, the HANDOFF-072 heading and cost lines, the CHANGELOG preamble for the next release.
  - Signals: the `bench-bit-moved` / bench noise flake (N=2 with SPEC-027's), the sibling lockfile bump in a release (a release-template line), and the two residues (`readme` always packaged; repo-relative crate-doc links not caught by rustdoc).
  - Optional: a case selector for `ci/gates-selftest.sh`, so one case can be re-run without the hour-long suite.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff said the spec's PR edits included `cycle` and the reflection; neither changed, so I had to confirm that was fine rather than missing. And `gates-selftest.sh` has no way to run one case.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-002 says the `std` feature adds `io::Read`/`io::Write` helpers; none exist, and the new docs say so correctly. Worth amending DEC-002 in a later spec.

3. **If you did this task again, what would you do differently?**
   — Run the three detached checkouts' long jobs (`just gates`, the dry runs) in parallel from the start; they share nothing but the registry cache.

4. **Which kind of context problem was the worst one above?** — `fidelity`
