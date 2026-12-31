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
  id: HANDOFF-112
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-30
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
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-112: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `SPEC-039` to `claude-opus-5-6` (acting as
verifier) for the **independent verify** of the v0.2 release. You did not write this; the build was
HANDOFF-109 (claude-sonnet-5-6). Judge the pushed branch against the spec, not against the
builder's report. After your verdict the user publishes, and a publish cannot be undone.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-039-v0-2-release.md`. Its Acceptance
  Criteria and "Nearest wrong behaviour" are your checklist.
- **The build's report:** HANDOFF-109's `## Handback`. Claims to check, not facts.
- **The diff:** `git diff 6620b27..HEAD` on `release/v0.2.0`. Code, docs and gates were last
  changed at `c41590e`; later commits change only the spec, timeline and handoffs.
- **CI on `c41590e`:** CI run 52900286938, oracle run 52900290423. CI run 52883691693 on `76fdcbc`
  failed in the self-test (the README line number), fixed in `c41590e`.
- **24-hour run:** 52653359955 on `6620b27`, summary job 163704534133.

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh:
run word-list loops under `sh`. Run long commands in the background, logged to your scratch
directory; do not pipe a command you need the exit code of into `tail`. Mutants go only in scratch
copies. Never run or source `ci/gates-selftest.sh` whole: use a scratch driver for single cases.

### Decisions and constraints

- `DEC-006`, `DEC-010`, `DEC-014`, `DEC-016`, `DEC-002`, `DEC-001`, `DEC-011`.
- `test-before-implementation`, `zero-runtime-dependencies`, `license-policy`,
  `public-friendly-content`, `no-secrets-in-code`.

## Expected Deliverables

1. **Every acceptance criterion,** checked yourself with the result logged. That includes the dry run
   on a clean checkout without `--allow-dirty`, the clean consumer, and the package's file list.
2. **Semver:** the spec's command skips every check at 0.2.0, since 0.1 to 0.2 already counts as a
   major step. Confirm that, run it with `--release-type minor`, show it red on a planted removal,
   and judge whether the CHANGELOG's "no major check fails" is a fair statement.
3. **The version check:** the control and three cases singly, then your own mutants of
   `package_version_check` (each lockfile, a README line it could miss, the heading's date).
   `package-readme-version` expects a fixed README line number (121), which already broke once; say
   whether that should change before the release.
4. **Text against contract:** each contract sentence added to `src/lib.rs` and `README.md` against
   DEC-006, in particular that `resample` at the table's own size is a copy and the "Derived
   tables" bullet. Each figure in the CHANGELOG and README against its source, with its CPU.
5. **CHANGELOG as a user reads it:** no internal ids, nothing a crate user cannot act on presented
   as a crate fix. The `Fixed` section keeps five entries about oracles, licence, release and bench
   checks; say whether they belong in a published changelog.
6. **Evidence table and pre-flight:** open every cited job id and confirm it shows what the row says.
7. **The `apply` fuzz target:** 3,517,356 runs in the 24-hour run against 1,227,478,164 for v0.1.
   The likely cause is the tiled mode added with the faster `u16` path (about one input in 16
   processes 262,144 pixels), which has not been measured. Measure it, and say whether "24 hours
   clean" is still a fair claim for `apply` and whether the docs should mention the difference.
8. **Wrap up:** fill this handoff's handback with `verdict:` approved, punch-list or rejected, and
   list every finding with file, line, a reproduction, and whether it must be fixed before the
   publish. Commit the handoff (and nothing else) on `release/v0.2.0` and push. Leave
   `tokens_total` null with basis `transcript` for the orchestrator to re-sum.

## Out of Scope

- Fixing anything, opening the PR, `cargo publish` without `--dry-run`, any tag.
- Dispatching any workflow.
- The spec's Non-Goals, including any change under `fuzz/`.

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
