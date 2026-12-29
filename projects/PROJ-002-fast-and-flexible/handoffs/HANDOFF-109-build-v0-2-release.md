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
  id: HANDOFF-109
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-28
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-039

project:
  id: PROJ-002
  stage: STAGE-008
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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model)
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null
  estimated_usd: null
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null
  notes: null
---

# HANDOFF-109: v0.2 release (build)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-039` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- the 0.2.0 version in `Cargo.toml` and the three lockfiles;
- `package_version_check` in the `package` gate, exactly as the spec's "The check" gives it, and
  three self-test cases, written first;
- the crate docs (doc comments only), the README, the CHANGELOG 0.2.0 section and the v0.2 run in
  `docs/fuzzing.md`;
- the evidence: semver checks, the dry run, the clean consumer, the PROJ-002 evidence table and the
  pre-flight.

**Precondition:** the 24-hour `fuzz-long` run on `main` has finished with a green summary. The
orchestrator gives you its run id. If it has not, stop.

Branch: `release/v0.2.0`, cut from `origin/main` after the design PR merges.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-039-v0-2-release.md`. Read "Verified at
  design time", "The check", "Outputs", "Acceptance Criteria" and "Notes for the Implementer" twice.
- **The template it follows:** `./projects/PROJ-001-safe-exact-core/specs/done/SPEC-026-v0-1-release-the-pre-flight-checklist-every-project-success.md`,
  for the evidence table, the pre-flight and the dry-run record.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-008-compare-canonical-bytes-and-release.md`;
  **project:** `./projects/PROJ-002-fast-and-flexible/brief.md` "Success Criteria" (the evidence rows).
- **The files you change:** `Cargo.toml`, the three `Cargo.lock` files, `ci/gates.sh`
  (`gate_package_in`), `ci/gates-selftest.sh` (the `package-*` cases near line 605), `src/lib.rs`
  (the `//!` block), `README.md`, `CHANGELOG.md`, `docs/fuzzing.md`.
- **Where the evidence is:** each shipped spec in `projects/PROJ-002-fast-and-flexible/specs/done/`
  (its Reflection Q5 and the CI runs it cites), `docs/benchmarks.md`, `docs/api-contract.md` "v0.2
  additions", `oracle/`, DEC-006, DEC-016.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool.

- **Self-test cases singly:** never run or source `ci/gates-selftest.sh` whole (about an hour). A
  scratch driver: the script's lines above the first `run_case`, then only your new `run_case` lines
  and `package-include-control`, then the script's closing summary lines.
- **Semver:** `cargo semver-checks --baseline-rev v0.1.0` (installed; the tag is local after `git
  fetch --tags`).
- **Clean consumer targets:** `thumbv7m-none-eabi` and `wasm32-unknown-unknown` are installed for
  the gates.
- **CI logs:** `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`.
- No bench run: `src/` changes only in comments.

### Decisions that apply

- `DEC-006`: every contract sentence in the crate docs and README must hold under it.
- `DEC-016`: the canonical format the docs link.
- `DEC-010` and `DEC-014`: the 24-hour fuzz evidence and its toolchain.
- `DEC-002`: MSRV 1.90 and the version scheme. `DEC-001`: licences. `DEC-011`: public content.

### Constraints that apply

- `test-before-implementation`: the check and its cases land before the bump; the bump alone is
  shown red.
- `zero-runtime-dependencies`, `license-policy`, `public-friendly-content`, `no-secrets-in-code`.

### Prior related work

- SPEC-026 (the v0.1 release), SPEC-025 (the 24-hour workflow), SPEC-028 (the `package` and `docs`
  gate gaps), SPEC-029 (deny on dev-dependencies), PATCH-002 (`bench-bit-moved`).

## Expected Deliverables

- **Tests first:** `package_version_check` and the three self-test cases, green on `main`'s
  versions; then `Cargo.toml` and the root `Cargo.lock` at 0.2.0 alone, and the gate's red lines
  recorded; then the other lockfiles, the README and the CHANGELOG, and the gate green.
- **The cases singly:** the control green and each case red for its own line; and the README case
  once more by hand against a first-match-only edit of the check, recorded and restored.
- **Docs:** `src/lib.rs` (comments only), `README.md`, `CHANGELOG.md`, `docs/fuzzing.md`, as the
  spec's Outputs say; the greps from the acceptance criteria.
- **Evidence:** semver summary; the dry run on a clean checkout; the clean consumer; the evidence
  table and the pre-flight filled in the spec.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`.
- Push the branch. Do not open the PR.

## Out of Scope

- Any non-comment change in `src/`, `fuzz/fuzz_targets/` or `fuzz/src/`; `cargo publish`; a tag; a
  new CI bench path; a `semver` gate; the SPEC-038 fuzz tidies; a new DEC; a dependency.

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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — <one word>
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
