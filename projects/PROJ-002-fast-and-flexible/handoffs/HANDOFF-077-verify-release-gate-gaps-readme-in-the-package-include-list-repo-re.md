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
  id: HANDOFF-077
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-028

project:
  id: PROJ-002
  stage: STAGE-005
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

# HANDOFF-077: Release-gate gaps: README in the package include list, repo-relative links in crate docs

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-028` to `claude-opus-5-5` (acting as
verifier) for the **verify** cycle, round 1. A different agent built it (HANDOFF-076). Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re.md`. Its Outputs, Token rule, Acceptance Criteria and Failing Tests are the contract.
- **Build handoff:** `./projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-076-build-release-gate-gaps-readme-in-the-package-include-list-repo-re.md`. Its handback (red evidence, nine nearest-wrong runs) gives claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/147, based on `design/spec-028` (#146, not merged yet). The build diff is `git diff design/spec-028...feat/spec-028-release-gate-gaps`. Branch `feat/spec-028-release-gate-gaps` is checked out in this worktree.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.
- **Code:** `ci/gates.sh` (`package_files_no_readme`, `package_include_check`, `gate_package_in`, `docs_link_check`, `gate_docs`), `ci/gates-selftest.sh` (`run_control` and the eight new cases), `Cargo.toml` (the comment above `include`).

### Toolchain: read this before running anything

Homebrew `rustc` 1.99.1 comes before rustup on this Mac's PATH. It gives false failures. Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1), and check `rustc --version` first.

### Decisions that apply

- `DEC-012`: one gate script, and a self-test that shows each gate red after a passing control.
- `DEC-011`: public-friendly content. `DEC-001`: no dependencies.

### Constraints that apply

- `test-before-implementation`, `no-new-top-level-deps-without-decision`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Gates:**
   - Run `just gates`, `just gates-selftest` (every case; it is slow, so log it to a file in the scratchpad and wait for it) and `just validate`.
   - Report counts.
2. **Re-run the red evidence yourself.** For each of the eight new cases, in a scratch copy, show:
   - the red cases pass on the old gates (`design/spec-028`'s `ci/gates.sh`) and fail on the new ones, for their named reason;
   - the two pass cases fail their pattern on the old gates and pass on the new.
3. **Nearest wrong behaviour:** rebuild at least four of the builder's nine wrong versions and confirm the named case catches each. Then try ones of your own:
   - an allow-list that accepts `docs::x.md`, or anything containing `::`;
   - a target that ends at `(` and drops `()`;
   - a reference definition indented after `//!`;
   - a `////` line (not a doc comment; say whether the check should scan it).
4. **The token rule against the code:** read the `awk` in `docs_link_check` against the spec's Token rule. Check:
   - start and end delimiters;
   - every match on a line;
   - empty targets;
   - upper-case `HTTPS://`.

   Test it on **GNU awk and mawk** if you can (CI's Ubuntu runner defaults to mawk). The `[^]]` bracket expression and `match()` with `RSTART`/`RLENGTH` must behave the same there. If neither is installed, say so and judge the portability by reading.
5. **Known gap to judge:** if a file listed in `ci/package-files.txt` is missing, `awk` prints an error, the output is redirected, and its exit status is ignored. The docs check then passes. Say whether this is a defect, and show it with an input.
6. **The include check's copy.** Check these:
   - `tar --exclude=./target` and the other excludes behave the same with BSD tar (macOS) and GNU tar (CI);
   - the copy is removed on both pass and fail;
   - the check works without `.git`.
7. **Docs against code:** check the comments in `ci/gates.sh` and `Cargo.toml`. Also confirm the CI job names in `.github/workflows/ci.yml` are unchanged.
8. **Decision drift:** run `just decisions-audit --changed`.
9. **Verdict:** exactly one of ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST (numbered, each with the input that shows it, saying whether the defect is in code, tests or text) / ❌ REJECTED.

## Out of Scope

- Fixing anything. Report it. Revert every experiment, and end with `git status` clean apart from this handoff.
- Merging, editing or retargeting #146 or #147.
- STAGE-005's other specs, and DEC-013.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Commit only this handoff file to the branch, push it, and return your verdict. Do not merge, and do not change either PR.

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
