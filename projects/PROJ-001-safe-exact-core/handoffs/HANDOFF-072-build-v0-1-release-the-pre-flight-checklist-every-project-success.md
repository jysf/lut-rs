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
  id: HANDOFF-072
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-15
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
  agent: claude-sonnet-5-5         # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript               # re-summed by the orchestrator from the subagent transcript, deduped by message.id
  tokens_total: 33442335          # input 370 + cache_creation 474727 + cache_read 32901279 + output 65959, 182 messages
  estimated_usd: null
  duration_minutes: 190            # agent wall clock (11,392 s), mostly the long self-test and CI waits
  branch: release/v0.1.0
  pr: 137
  completed_at: 2026-12-16
  notes: "tokens_total re-summed by the orchestrator from the subagent transcript after its final completion. Deviation: fuzz/Cargo.lock and bench/Cargo.lock carry the lut-rs version bump (see Handback)."
  synced_at: 2026-12-16
---

# HANDOFF-072: v0.1 release, Phase 1 (prep)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-026` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle: the reversible Phase 1 of the v0.1 release. The user runs Phase 2 (publish and tag).

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-026-v0-1-release-the-pre-flight-checklist-every-project-success.md`. It is a release spec (`task.type: release`). Read "Verified at design time", "Outputs", "Acceptance Criteria", "Failing Tests", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Project:** `./projects/PROJ-001-safe-exact-core/brief.md`, "Success Criteria" (the rows of the evidence table).
- **Release process:** AGENTS.md "Cutting a release", `projects/_templates/release-spec.md`.
- **Code and config:** `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/write.rs`, `src/parse/lines.rs`, `ci/gates.sh`, `ci/gates-selftest.sh`, `.github/workflows/ci.yml`, `app.just`.
- **Docs:** `README.md`, `CHANGELOG.md`, `SECURITY.md`, `docs/api-contract.md` "Guarantees", `docs/fuzzing.md`, `docs/benchmarks.md`, `docs/brief/lut-rs-technical-brief.md` ("Numeric contract", "Colour-encoding metadata", "Release gate for v0.1"), `guidance/toolchain-brief.md`.

### Decisions that apply

All read-only:
- DEC-001: no dependency of any kind.
- DEC-002: MSRV 1.90.
- DEC-006: the numeric contract the docs must state, no stronger.
- DEC-007 and DEC-015: the encoding comment.
- DEC-010: the evidence the release cites.
- DEC-011: public-friendly content.
- DEC-012: one gate script, every gate shown red.

### Constraints that apply

- `test-before-implementation`, `zero-runtime-dependencies`, `license-policy`, `public-friendly-content`, `no-secrets-in-code`.
- **Signals** (`guidance/signals.yaml`): `disclose-test-edits`, `harness-red-end-to-end`, `sandbox-rejects-eval-word`.

### Prior related work

- SPEC-001: the gate script and its self-test, the model for the two new gates and their cases.
- SPEC-025: the 24-hour fuzz evidence the release cites.
- SPEC-023 and SPEC-024: the benchmark figures.
- SPEC-027: the video example and docs, the most recent docs.

## Expected Deliverables

- The changes in SPEC-026's "Outputs", tests first.
- The spec's "Release Pre-Flight" and "Success Criteria Evidence" sections filled with evidence: CI run ids on the PR's head, docs and gates.
- The `cargo publish --dry-run --locked` output and the clean-consumer runs, in the handback.
- A PR from `release/v0.1.0`, with its description from `just pr-body SPEC-026 build` and the spec's "Release Notes" pasted in.

## Out of Scope

- Running `cargo publish` (only `--dry-run`), creating or pushing any tag, or a GitHub Release.
- Any non-comment change to `src/`; any change to `tests/`, `fuzz/`, `bench/`, `decisions/`, the brief or templates.
- Re-running the 24-hour fuzz workflow or dispatching any workflow.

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

- **Branch / PR:** `release/v0.1.0`, https://github.com/jysf/lut-rs/pull/137. CI run 49698836100 (CI) and 49698836101 (oracle) green on `ddc184f`; run ids per job are in the spec's "Success Criteria Evidence".
- **Completed at:** 2026-12-16
- **All acceptance criteria met?** yes, with the `[cut]` items left for the ship cycle. One deviation below.

**Red evidence (tests-first commit `cffc9b5`):**
- `./ci/gates.sh package` on the unchanged `Cargo.toml`: red, 501 `package: unexpected path:` lines, "530 listed, 29 expected".
- `./ci/gates.sh docs`: red, 3 rustdoc errors (`write` is both a function and a macro, twice; public docs for `scan_lines` link to private item `LineScanner`).
- The four self-test cases each failed at their own control on the unmodified copy (the red state above). After the metadata and rustdoc fixes: `PASS package-extra-file` (names `tests/`), `PASS package-missing-file` (names `LICENSE-MIT`), `PASS package-unanchored` (names `guidance/agents/README.md` and `tests/corpus/README.md`), `PASS docs-broken-link` (`unresolved link to no_such_item_anywhere`).
- README doctest: green first; with `assert_eq!(out, [0.75, 0.5, 0.26])` it failed (`left: [0.75, 0.5, 0.25]`, `right: [0.75, 0.5, 0.26]`, test `src/lib.rs - ReadmeDoctests`); restored.

**Mutants ("Nearest wrong behaviour"), each in a scratch copy:**
1. Unanchored `README.md`: red, names the two nested READMEs. `exclude` list instead of `include`: red, hundreds of unexpected paths. `/README.md` removed from `include`: gate stays green, because cargo always packages the file named by `readme`; the list still holds it.
2. Ambiguous or private intra-doc link: killed by the `docs` gate (the 3 original errors, and `docs-broken-link`). Repo-relative links: `grep -rn "](" src` shows only intra-doc links and one absolute GitHub URL.
3. Stale claims: grep `pre-release|not yet on crates|until v0\.1|planned for v0\.1|numeric contract pending|Status:|unpublished|publish = false` over `README.md src SECURITY.md Cargo.toml CHANGELOG.md docs/*.md`: only `docs/fuzzing.md:9` and `docs/benchmarks.md:3` remain, and they describe the separate `fuzz/` and `bench/` crates, which are unpublished. The Install text gives the dependency line only. Each contract sentence was read against DEC-006.
4. `git diff origin/main HEAD -- src/` and `git diff 7a9c7a9 HEAD -- src/`: only `//!` and `///` lines plus the `#[cfg(doctest)] #[doc = include_str!("../README.md")] struct ReadmeDoctests;` item.
5. `Cargo.lock` left at 0.0.0: `package` fails ("cannot update the lock file ... because --locked was passed", "cargo package --list failed"). Changelog heading is `## [0.1.0] - 2026-12-15`.
6. `cargo package --allow-dirty` on an edited scratch git tree wrote `"dirty": true` in `.cargo_vcs_info.json`; the real one is clean (below).

**Dry run** (`cargo publish --dry-run --locked`, clean tree at `ddc184f`, no `--allow-dirty`; paths shortened):
```
    Updating crates.io index
   Packaging lut-rs v0.1.0 (<repo>)
    Packaged 30 files, 297.3KiB (79.1KiB compressed)
   Verifying lut-rs v0.1.0 (<repo>)
   Compiling lut-rs v0.1.0 (<repo>/target/package/lut-rs-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.65s
   Uploading lut-rs v0.1.0 (<repo>)
warning: aborting upload due to dry run
```
`.cargo_vcs_info.json` of the unpacked `.crate`: `{"git": {"sha1": "ddc184fd82a2326c66e50757d62320f285535699"}, "path_in_vcs": ""}`, equal to `HEAD` at that time, no `"dirty"`. The packaged file list equals `ci/package-files.txt`. The commits after `ddc184f` change only markdown outside the package.

**Clean consumer** (scratch directory outside the repository, path dependency on the unpacked `lut-rs-0.1.0`): the README example runs, exit 0; with `default-features = false`, a `#![no_std]` lib builds for `thumbv7m-none-eabi` and `wasm32-unknown-unknown`.

**Checks:** `just gates` (all 11 gates, including `package` and `docs`) passed; `just validate`, `just cost-audit` and `just decisions-index --check` pass; the full `just gates-selftest` passed: 38 cases up to the fuzz section in the first run, then, after the lockfile fix, the remaining 21 (fuzz, long-run, bench) all passed, and CI's `gates self-test` job (`REQUIRE_ALL=1`) passed.

### Cost self-report

- **Tokens (total):** 33,442,335, re-summed by the orchestrator from the transcript (182 messages; cache reads 32,901,279).
- **Estimated USD:** null
- **Duration (minutes):** 190 (agent wall clock, 11,392 s), mostly waiting on the self-test and CI.
- **Source of the number:** harness transcript `subagents/agent-a69526d6777a54a4b.jsonl`, re-summed by the orchestrator, deduplicated by `message.id`

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:**
  - `fuzz/Cargo.lock` and `bench/Cargo.lock` each changed by one line (the `lut-rs` version, 0.0.0 to 0.1.0), against the handoff's "no change to `fuzz/`, `bench/`". The fuzz gate fails if `fuzz/Cargo.lock` changes during a run, and the bench gate builds `--locked`, so the bump needs it. The first full self-test showed `fuzz-control`, the four `fuzz-long-*` cases and `fuzz-corpus-order` red on "Updating lut-rs v0.0.0 -> v0.1.0"; all green after (commit `ddc184f`). No code or dependency changed.
  - The `package` gate passes `--allow-dirty` and ignores `.cargo_vcs_info.json` in both lists, since cargo writes it only in a git checkout and refuses a dirty tree. `ci/package-files.txt` still lists all 30 paths. The release's dry run does not use `--allow-dirty`.
- **Follow-up work identified:** a spec that bumps the version should list the fuzz and bench lockfiles; consider having the release template say so.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The spec did not say that `fuzz/Cargo.lock` and `bench/Cargo.lock` hold the version; the full self-test, which takes about an hour, was the only thing that showed it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No decision; the "no change to fuzz/ and bench/" rule needed an exception for the lockfile version line.

3. **If you did this task again, what would you do differently?**
   — Grep every `Cargo.lock` for the crate's version before the bump, and run the fuzz section of the self-test first.

4. **Which kind of context problem was the worst one above?** — `actionability`
