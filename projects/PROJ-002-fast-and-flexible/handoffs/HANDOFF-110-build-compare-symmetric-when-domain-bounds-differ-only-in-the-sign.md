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
  id: HANDOFF-110
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-28
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-005

project:
  id: PROJ-002
  # No stage: a patch attaches to the project.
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
  agent: claude-sonnet-5-5          # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 2243995            # REAL combined count — what cost-audit reads
  estimated_usd: 0.59              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 35
  branch: patch/patch-005
  pr: null
  completed_at: 2026-12-28               # YYYY-MM-DD
  notes: "No token counter readable from inside the session: tokens_total and estimated_usd are null; the orchestrator re-sums from the transcript. Edited existing test helper: oracle (None arm) in tests/compare.rs." # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-110: compare symmetric when domain bounds differ only in the sign of zero

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-005` to `claude-sonnet-5-5` (acting as
implementer) for the **patch pass**: design and build fused, test first. Verify is a
separate handoff, run by a different agent.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/build.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec for this pass):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-005-compare-symmetric-when-domain-bounds-differ-only-in-the-sign.md`. Problem, Fix, Failing Tests (with the test as prototyped and four margin mutants) and Out of Scope are all there; follow it.
- **Code:**
  - `src/compare.rs`: `union`, the rustdoc of `compare` (rule 1);
  - `tests/compare.rs`: `oracle` (its `None` arm), the helpers `identity_over`, `edited`, `d3`, `input_domain`, `bits`, `opts`;
  - `docs/api-contract.md`, the `compare` section, rule 1;
  - `fuzz/fuzz_targets/compose.rs` (C2), read only.
- **Background, read only:** SPEC-038 in `projects/PROJ-002-fast-and-flexible/specs/done/`.

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh: run word-list loops under `sh`. wasm32 tests by hand need `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime`. The fuzz toolchain is `nightly-2026-07-11` (DEC-014). Run long commands in the background and log them to `/private/tmp/claude-501/s/948065006017/scratchpad/patch005/`. Do not pipe a command you need the exit code of into `tail`.

### Decisions and constraints

- `DEC-006` (output bits and evaluation rules: only the signed-zero union case may change).
- `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

1. **Test first.** Add T8 `compare_signed_zero_bounds` to `tests/compare.rs` and show it red on today's `src/compare.rs` (record the failing case and the two `worst` bit patterns). Do mutants in scratch copies under `/private/tmp/claude-501/s/948065006017/scratchpad/patch005/`, never in the working tree.
2. **The fix,** items 1 to 3 of the patch's Fix section.
3. **Margin mutants:** run the patch's four and record which T8 case catches each.
4. **Checks:**
   - `just gates`;
   - `cargo test --all-features`, recording the `COMPARE` lines (signed_zero, symmetric, oracle, digest) in debug, release and wasm32;
   - the crash input from run 52396250210 through the fixed `compose` target: `gh run download 52396250210 -n crash-compose-1 -D <new empty dir>`, then `cargo +nightly-2026-07-11 fuzz run compose <file>`;
   - `just validate`.
5. **Wrap up:**
   - Fill PATCH-005's `## Patch Completion`.
   - Run `just advance-cycle PATCH-005 verify`.
   - Fill this handoff's handback, listing every existing test or helper you edited and why (signal `disclose-test-edits`).
   - Commit on branch `patch/patch-005`, which already exists and is checked out; do not create another. Push it. Do **not** open the PR.

## Out of Scope

- Everything in the patch's Out of Scope section, in particular the fuzz targets and SPEC-039's files.
- New gates, recipes, flags, errors or public API. If the fix seems to need one, stop: add a question to `guidance/questions.yaml` and hand back `blocked`.
- `AGENTS.md`, the CHANGELOG, signal updates and `just archive-patch`: those are ship.
- Dispatching any workflow, including `fuzz-long`.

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

- **Branch / PR:** `patch/patch-005`; no PR (ship opens it)
- **Completed at:** 2026-12-28
- **All acceptance criteria met?** yes
- **T8:** red before the fix (Trilinear 2: forward `worst[1]` bits 0x80000000, backward 0), green after. COMPARE signed_zero=12, symmetric=316, oracle=400, digest 0x313D070725260EE3 in debug, release and wasm32.
- **Mutants:** upper-only fix caught by the upper-bound pair; lower-only fix by the lower-bound pairs; `+= 0.0` normalisation by the `worst` assertion; ties to the second cube (plain `<=`/`>=`) by forward against backward.
- **Checks:** `just gates` exit 0; `cargo test --all-features` ok; crash input runs clean through `compose`; `just validate` run before commit.
- **Existing test edits (disclose-test-edits):** `oracle` in `tests/compare.rs`, `None` arm: `<`/`>` replaced by `total_cmp` (patch Fix item 3). No other existing test or helper edited.

### Cost self-report

- **Tokens (total):** null (no counter readable in session)
- **Estimated USD:** null
- **Duration (minutes):** 35
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** the patch's fourth mutant ("`<=` and `>=`") is equivalent when written with `total_cmp` (no tie but identical bits), so it was run with plain `<=`/`>=`; caught.
- **Follow-up work identified:** none

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Only that mutant 4 is ambiguous about which comparison it mutates.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start gates earlier in the background while running the mutants.

4. **Which kind of context problem was the worst one above?**
   — none
