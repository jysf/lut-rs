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
  id: HANDOFF-115
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-6       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-6           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-31
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: PATCH-006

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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-6           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 10
  branch: patch/patch-006
  pr: null
  completed_at: 2026-12-31
  notes: "tokens_total and estimated_usd are null because the verifier cannot read its own count; the orchestrator sums them from the transcript. The duration is approximate."
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-115: compare sees every table node (re-check of the punch list fixes)

## Delegation Summary

`claude-opus-5-6` (acting as architect) hands `PATCH-006` to `claude-opus-5-6` (acting as
verifier) for a **short second verify**, limited to the fixes for HANDOFF-114's punch list.
The orchestrator wrote them; you did not. The first verify found no fault in the code at `71b587d`.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`, whole, and its reading list.
2. `./projects/PROJ-002-fast-and-flexible/patches/PATCH-006-compare-sees-every-table-node.md`: Fix, Verification, and "Punch list fixes".
3. HANDOFF-114's `## Handback`: findings F1 to F5, with reproductions.

### The diff

`git diff f46ba48..b67661e` on branch `patch/patch-006`.

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh. wasm32 tests by hand need `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime`. Put scratch work only under `/private/tmp/claude-501/s/948065006017/scratchpad/patch006-recheck/`. Never use `git stash`. Run independent checks at the same time, at most four heavy ones at once, each with its own `CARGO_TARGET_DIR`.

## Expected Deliverables

1. **Code unchanged:** the diff of `src/compare.rs` from `71b587d` to `b67661e` touches comments only.
2. **F1 to F4:** put each mutant back (HANDOFF-114 describes them) and confirm a new case catches it, for the reason the finding gives. Check that no new case is vacuous, and that the older cases and counts were not weakened.
3. **F5 and the `67 k + 1` sentence:** judge the new wording in the rustdoc and `docs/api-contract.md` against the code and against your own measurements. In particular: "0.0011 at most in random tables of up to 65,536 entries in [0, 1]" (the first verify's figure, for domains near 0), the 0.952 and 0.989 example, and whether the two texts agree.
4. **Checks:** `tests/compare.rs` in debug, release and wasm32 (`nodes=12`, `signed_zero=16`, `ties=4`, `symmetric=316`, `oracle=400`, digest `0x28E6E9505218C3CD`); clippy with `-D warnings`, `cargo fmt --check`, the `docs` gate and `just validate`. The full `just gates` passed on this tree for the orchestrator; run it only if something makes you doubt that.
5. **Wrap up:** fill this handoff's handback with `verdict:` and the findings, commit it (and nothing else) on `patch/patch-006`, and push. Do not fix findings; do not open the PR.

## Out of Scope

- Repeating the first verify, the patch's Out of Scope items, and fixing anything.
- Dispatching any workflow, publishing, tagging.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Push the handoff commit and return your verdict.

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

- **Branch / PR:** `patch/patch-006`; no PR.
- **Completed at:** 2026-12-31
- **Verdict:** ⚠ PUNCH LIST, for `b67661e`. F1 to F4 are closed and the code is unchanged since `71b587d`. F5 is not: two statements in its new text do not hold (G1, G2). Both are doc text; no code or test needs to change.
- **All acceptance criteria met?** Deliverables 1, 2 and 4 yes; 3 no.

### Findings

- **G1, low, `src/compare.rs:150` and `docs/api-contract.md:1028`: "0.0011 at most in random tables of up to 65,536 entries in [0, 1]" is too low.** It was the largest value the first verify happened to sample, not a bound. I evaluated within 4 `f32` steps of every node, plus 200,000 random points a pair. Over 4,000 random `D1` pairs (50,000 to 65,536 against 2,000 to 65,536 entries, all in [0, 1)), 40 exceed 0.0011; the largest gap is 0.0033.
  - Reproduction without a random generator: two `D1` tables of zeros over [0, 1], one of 56,392 entries with entry 52,512 at 1, one of 53,062 entries with entry 49,412 at 1; 2 samples. `max` is 0.99609375, and the input 0.9312301 shows 1.0, a gap of 0.0039.
  - Suggested: "a few thousandths at most" is what I measured, but I did not prove a bound. Safer is to call it a measurement ("gaps up to 0.004 were measured for tables of up to 65,536 entries in [0, 1]") or to give no figure.
- **G2, low, `docs/api-contract.md:1029` to `1031`: the [1000, 1001] example leaves out an entry it needs.** The figures 0.952 and 0.989 are right for entries 2184 to 2186 at -0.9, 1 and 0.95. The text says only "one that jumps from -0.9 to 1 between neighbouring entries", of a pair where the other is zeros. Built from that text there is no gap: with -0.9 and 1 alone among zeros, `max` is 0.936 and so is the true maximum; with a step from -0.9 to 1, both are 1. Suggested: name the three entries.

### Checks

| Check | Result |
|---|---|
| `src/compare.rs`, `71b587d` to `b67661e` | rustdoc lines only |
| F1 mutant (`same_nodes` by upper bound only) | T9 fails at "1D domains, same upper bound": maximum 0 one way round, 0.75 the other |
| F2 mutant (red left out of `is_before`) | T10 fails: `worst` is `[1, 0, 0]` for `[0.25, 0, 0]` |
| F3 mutant (`*x < lo` in `clamp_to`) | T10 fails: `worst` is `[0, -0, 0]` for `[0, 0, 0]` |
| F4 mutant (no node pass over 65 points) | T9 fails at "3D 129": 0 for 0.5 |
| New cases vacuous? | no: for each mutant the other 9 tests pass, so only the new case catches it |
| Older cases and counts | unchanged; one label reworded, `nodes` 10 to 12 |
| `tests/compare.rs`, debug, release, wasm32 | 10 of 10 each; `nodes=12`, `signed_zero=16`, `ties=4`, `symmetric=316`, `oracle=400`, digest `0x28E6E9505218C3CD` |
| clippy `-D warnings`, `cargo fmt --check`, `docs` gate, `just validate` | pass |
| `just decisions-audit --changed main` | DEC-003 only (`src/lib.rs`, doc text); consistent |
| 0.952 and 0.989 | 0.95168 at 2, 9, 68 and 129 samples; 0.98918 at 1000.5336, the largest over every `f32` in the domain (three-entry table, see G2) |
| `67 k + 1` | right: over sizes 2 to 300, exact arithmetic gives 68, 135, 202 and 269 |
| Rustdoc against contract | they agree, and share G1; the rustdoc describes the narrow-domain case without figures, so G2 is the contract's alone |

### Not checked

- x86_64 and every CI job. The full `just gates` and the 15 older mutants were not re-run (out of scope; nothing raised a doubt).

### Cost self-report

- **Tokens (total):** null; the verifier cannot read its own count.
- **Estimated USD:** null
- **Duration (minutes):** 10 (approximate)
- **Source of the number:** none available

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** G1 and G2.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing.
2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.
3. **If you did this task again, what would you do differently?**
   — Search next to the nodes from the start; random points alone rarely land where the gap is.
4. **Which kind of context problem was the worst one above?**
   — fidelity
