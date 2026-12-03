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
  id: HANDOFF-006
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-4-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-02
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-002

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
  status: completed
  agent: claude-sonnet-5-5
  verdict: null
  basis: transcript
  tokens_total: 4196879            # first build session; rework is in notes
  estimated_usd: null
  duration_minutes: 6
  branch: feat/spec-002-provenance-ledger
  pr: 15
  completed_at: 2026-12-02
  notes: "Verify-corrected re-sum of the build transcript (34 messages, 22:21:04 to 22:26:33 UTC); estimated_usd null as list rates were not available. The rework turn (798,728 tokens, about 1 minute) and the cost-correction turn (1,331,012 tokens, about 1 minute) are recorded as the second and third build sessions in the spec; this handback.tokens_total is the first build session only."
  synced_at: null
---

# HANDOFF-006: Provenance ledger

## Delegation Summary

`claude-opus-4-7` (acting as `architect`) hands `SPEC-002` to `claude-sonnet-4-6` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

The receiving agent MUST read these before starting work.

### Primary

- **Project brief:** `./projects/PROJ-001-safe-exact-core/brief.md`
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`
- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-002-provenance-ledger.md` (read "Verified at design time" and "Notes for the Implementer" twice; the CLF terms finding contradicts the brief)
- **Build prompt:** `./projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-002-build.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions that apply

- `DEC-009` — the ledger rule and the shown-red rule. It states the CLF terms as CC BY 4.0, which the design probe could not confirm; do not edit it, report the finding.
- `DEC-011` — public-friendly content.
- `DEC-003` — panic lints apply to code outside tests; the checker must not panic on a malformed ledger.
- `DEC-012` — the test must run on the MSRV toolchain and under wasmtime (`wasm32-wasip1`) too; no file I/O at run time, so use `include_str!`.

### Constraints that apply

- `provenance-and-clean-room` — the point of this spec.
- `public-friendly-content` — no business notes, product names or pricing.
- `oracles-shown-red` — each checker rule has a deliberately broken input that fails, and a control that passes.
- `zero-runtime-dependencies` — no dependency of any kind.

### Prior related work

- `PR #10` — the crate skeleton and gates; copy the gate-test style (assert the failure names the right cause).
- SPEC-001 verify rounds 1 to 3 punch lists (HANDOFF-002 to 004): gates shown red for the wrong reason. Assert on the specific message.

## Expected Deliverables

- `docs/provenance.md` and `tests/provenance_ledger.rs` as the spec describes, all tests passing, `just gates` green.
- The small brief and `guidance/questions.yaml` edits the spec names.
- A PR against `main` from branch `feat/spec-002-provenance-ledger`, description from `just pr-body SPEC-002 build`; tick the constraints you checked.
- In the handback: for every row, how you checked it (page read, or why not), and any finding that contradicts DEC-009 or the brief.

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered
  honestly (*"nothing was unclear"* is suspicious)?
- Decision drift — run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- For any criterion claiming **runtime behavior** (a component registers, a hook
  fires, a binary resolves on PATH, a config takes effect), confirm the
  *behavioral* surface was exercised — not just the shape validated. That is the
  defect class that escapes (AGENTS.md §12).
- Output exactly ONE of: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Editing DEC-009 or any other decision (report; the architect amends).
- Any library code, dependency or CI job.
- Corpus files and `tests/corpus/NOTICE` (SPEC-005).
- Choosing or pinning the ffmpeg and OpenColorIO versions (SPEC-004).
- Reading any copyleft implementation for any reason.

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

- **Branch / PR:** `feat/spec-002-provenance-ledger`; PR #15
- **Completed at:** 2026-12-02
- **All acceptance criteria met?** Partly. Tests and gates pass and rows P-01 to P-12 exist, but P-01 is `unverified` (the spec expected `verified`) because the Adobe PDF could not be reached. See Deviations.
- **For `verify`:** n/a

### Cost self-report

- **Tokens (total):** 4,196,879 (verify-corrected re-sum); the rework round added 798,728 and the cost-correction turn 1,331,012 (second and third build sessions in the spec)
- **Estimated USD:** null (list rates for the running model were not available to the agent)
- **Duration (minutes):** 6 (rework about 1 more)
- **Source of the number:** transcript of the build subagent, each message.id counted once

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:**
  - P-01 is `unverified`: the Adobe-hosted PDF returned HTTP 404 and the web archive could not be fetched; the terms (CC BY-NC-SA 3.0) are unconfirmed.
  - P-02 `unverified` rather than `secondary`: the only copy named (a Blackmagic forum thread) returned HTTP 403 and was seen only in a search summary.
  - P-08 and P-09 `unverified`: only the IEEE catalogue page was read.
  - P-03 and P-04 are `verified` against the CLF v3.0 page and the SMPTE ST 2136-1:2026 PDF text (headings and notices read, not the formulas).
  - `minimal_valid_ledger_passes`: the spec says "three-row" but also "all twelve required ids"; I built a twelve-row compact ledger.
  - I added one rule and red test beyond the spec (`vandenberg-journal`, P-06 must name the journal), to enforce an acceptance criterion; and a malformed-input test.
  - The prompt says to append the build session to `cost.sessions`; AGENTS.md says leave that to `handback-sync`. I followed the prompt; `handback-sync` may double it, so check before running it.
- **Contradictions with DEC-009 or the brief:** none found. The CLF v3.0 page footer reads "Distributed under CC BY 4.0", so DEC-009 holds for that document. The SMPTE ST 2136-1:2026 PDF is marked all rights reserved (facts only). Recorded as a low-priority note in `guidance/questions.yaml` (`provenance-clf-terms-note`); the Luxen and Vandenberg titles match DEC-009. The journal page gives DOI 10.5594/JMI.2020.2965022; a search summary gave a different DOI.
- **Follow-up work identified:** a person with the Adobe PDF, the Resolve documentation and IEEE 754-2019 should finish P-01, P-02, P-08, P-09 (three questions added).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The "three-row" versus "twelve ids" minimal ledger, and the prompt versus AGENTS.md on who writes `cost.sessions`.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Run `cargo fmt` and clippy before the first gates run; they failed on formatting and a collapsible `if`.

4. **Which kind of context problem was the worst one above?**
   — fidelity
