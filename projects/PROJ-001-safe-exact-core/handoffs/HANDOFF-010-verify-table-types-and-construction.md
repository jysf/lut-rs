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
  id: HANDOFF-010
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-4-7           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-02
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-003

project:
  id: PROJ-001
  stage: STAGE-001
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

# HANDOFF-010: Table types and construction (verify, round 1)

## Delegation Summary

The orchestrator hands `SPEC-003` to a fresh reviewer for the **`verify`** cycle. Review PR #19 cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-003-table-types-and-construction.md`
- **Build handoff and its handback:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-009-build-table-types-and-construction.md`
- **Stage and brief:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`, `./projects/PROJ-001-safe-exact-core/brief.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **PR:** https://github.com/jysf/lut-rs/pull/19 (`gh pr diff 19`), head 9d83af4

### Decisions and constraints

`DEC-003`, `DEC-004`, `DEC-006`, `DEC-011`, `DEC-012`; constraints `no-unsafe-no-panics`, `numeric-contract-operations`, `zero-runtime-dependencies`, `public-friendly-content`.

### What to look at hard (earlier verify rounds in this repo found these classes)

1. **Red for the right reason.** For every rejection and ordering test in `tests/table_types.rs`, mutate the code to break exactly the rule it targets and confirm that test fails, and only for that reason. The builder reports two mutations (end-node pin, non-finite check in `Lut3d::from_table`); do those plus at least: the check order in `Domain::new` (swap non-finite and inverted), `from_table` length-before-size, `Lut1d::from_table` non-finite check (the builder only mutated the 3D one), `bake` continuing past the first non-finite result, and a per-channel domain mix-up in `bake`. Restore after each.
2. **Spec fidelity.** Compare the public surface (names, signatures, derives, constants, error variants, `Default`, `From<SizeError> for TableError`) and every row of the `Domain::new` table against the spec. Compare `Display` wording to the tests: one line, carries the numbers.
3. **Numerics.** The node formula uses only `+ - * /`, in the DEC-006 order; ends pinned; no `floor`/`round`/`trunc`/`mul_add`; values never clamped. Check the probed bit patterns yourself with an independent scratch program (do not copy the builder's).
4. **Safety.** No `unsafe`, no panic path in library code (indexing, unwrap, unchecked arithmetic, `as` casts that can truncate), size checked before any allocation. Check the `identity` overflow handling the builder reports (a `OutOfRange` on a length overflow that cannot occur on supported targets) is sound and not misleading.
5. **Docs.** `docs/api-contract.md` and `docs/data-model.md` match the code and list the deviations from the brief's sketch; nothing outside the spec's scope changed; everything is public-friendly (DEC-011).
6. **Cost bookkeeping.** The build session in the spec is 2,908,217 tokens, labelled a floor (summed before the handback and PR steps). Re-sum the builder transcript per `docs/cost-tracking.md` if you can find it and report the figure; do not edit the build entry. The orchestrator will run `just handback-sync` on this branch; check with `--dry-run` only what it would do.
7. Run `cargo test --locked` (host and MSRV 1.90.0), `just gates`, `just gates-selftest`, `just validate`, `just cost-audit` yourself. Also check CI on the PR (`gh pr checks 19`) and report anything red.

## Expected Deliverables

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered honestly?
- Decision drift: run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST (numbered, specific, do not rewrite code) / REJECTED (reason).
- Edits only on the local branch `verify/spec-003` (checked out). Do not push, do not merge, do not modify the PR branch.

## Out of Scope

- Fixing anything (punch list only), editing any decision, pushing or merging.

## Return Criteria — how to hand back

Fill the `handback:` front-matter (real `tokens_total` summed after your last commit and the basis; `verdict`) and the `## Handback` section. Do **not** append to the spec's `cost.sessions`: the orchestrator runs `just handback-sync SPEC-003` (one writer, signal `build-prompt-cost-writer`).

---

## Handback

*Filled in by the reviewer.*

### Verdict

<APPROVED at SHA | PUNCH LIST | REJECTED>

### Findings

<numbered list, specific>

### Checks run

<commands and results, mutations tried and outcomes>

### Cost self-report

- **Tokens (total):** <real number, after your last commit, or label a floor>
- **Duration (minutes):** <n>
- **Source of the number:** <transcript | other>

### Reflection

1. **What was unclear in the spec or handoff?** — <answer>
2. **Where was the worst defect caught?** — <one word>
