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
  id: HANDOFF-041
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-06
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-012

project:
  id: PROJ-001
  stage: STAGE-002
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
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 2521516            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 30
  branch: verify/spec-012
  pr: https://github.com/jysf/lut-rs/pull/60
  completed_at: 2026-12-06         # YYYY-MM-DD
  notes: "tokens_total is a floor: this verify session's transcript (subagents/agent-ab65baed8578402f5.jsonl), each message.id once at its largest output_tokens, measured before the handback edit and the final commit (27 messages: input 54, cache creation 112,750, cache read 2,393,674, output 15,038); cache-read dominated. estimated_usd is null: no list rates for claude-opus-5-5 are recorded in the repository. Verdict APPROVED at 497b752."
  synced_at: 2026-12-06
---

# HANDOFF-041: Verify SPEC-012 (the encoding comment), round 2

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-012` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 2.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-012-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md`
- **Round 1:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-040-verify-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md` (the punch list and the accepted residue).
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-039-build-encoding-metadata-lut-rs-v1-comment-read-and-write-unknown-p.md` (its "Rework 1" section).
- **DEC-015** (proposed) and **DEC-007**.

### Decisions and constraints

As in HANDOFF-040.

### What changed since round 1

Rework 1 is one commit, `497b752`, on top of `384bcf3`:
- **Tests:**
  - `read_comment_cases` lists `\x0blut-rs v1`, `\x0clut-rs v1` and `\u{a0}lut-rs v1` as `NotOurs`.
  - A new test, `other_whitespace_is_not_padding`, checks that those comments are written as they are, with exact bytes, and read back into `comments` with no `EncodingComment`. It also covers a `#\x0b...` file being silent in both modes.
- **The generator:** the cube generator's clean menu gains two such texts.
- **`src/write.rs`:** one line. The `EncodingMarker` `Display` text becomes "would be read as the lut-rs encoding comment", so a `WriteError` reads "comment 3 would be read as the lut-rs encoding comment". Both pinned-text tests are updated.

### How to run this round

- **The source diff.** `git diff 384bcf3 497b752 -- src` must be exactly that one `Display` line.
- **Round 1's survivors.** Rebuild YOUR OWN versions of V-X3 (the writer refusal using `trim_start()`) and V-R1 (`padding_len` also skipping VT). Confirm each now fails a test. Also try the FF variant and a variant that skips every ASCII whitespace byte.
- **The new test.** Check that `other_whitespace_is_not_padding` asserts exact bytes and warnings in both modes. The no-break space case also expects `NonAsciiText` at 1:2.
- **The new error text.** Check that it reads correctly in a full `WriteError` and matches `docs/api-contract.md`, if the doc quotes it.
- **Scope.** Do not reopen round 1's residue, or start new mutant families outside the reworked code. Same stop rule.
- **Checks:** `cargo test --locked` on the host and on MSRV 1.90, `just gates`, `just validate`, and `gh pr checks 60` at `497b752`.
- **Cost:** the builder's rework figure (9.58M) is a floor; do not re-sum it.

## Expected Deliverables

Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- New mutant families outside the reworked code.
- Reopening accepted residue.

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

- **Branch / PR:** PR https://github.com/jysf/lut-rs/pull/60 at head `497b752`, reviewed on local branch `verify/spec-012` (not pushed).
- **Completed at:** 2026-12-06
- **All acceptance criteria met?** yes. Round 1's one punch item is closed.
- **For `verify`:** ✅ APPROVED — merge at commit `497b752edb5086e70c646f56cf5f4ee76f1cc133`.

### Verdict

**✅ APPROVED — merge at commit 497b752.**

### The source diff

`git diff 384bcf3 497b752 -- src` is the one `EncodingMarker` `Display` arm in `src/write.rs`. rustfmt folded the old three-line block into one line, so the diff shows three lines removed and one added. No logic changed.

### Round 1's survivors, rebuilt (my own edits; each built, run with `cargo test --locked --no-fail-fast`, restored; the harness checked each edit matched exactly once and that `src` was clean afterwards)

| Mutant | Edit | Killed by |
|---|---|---|
| V-X3 | writer refusal `comment.trim_start().starts_with("lut-rs v")` | `other_whitespace_is_not_padding`, `write_properties_on_generated_cubes` |
| V-X3-VT | writer refusal trims `' '`, `'\t'`, `'\x0b'` | `other_whitespace_is_not_padding` |
| V-X3-FF | writer refusal trims `' '`, `'\t'`, `'\x0c'` | `other_whitespace_is_not_padding`, `write_properties_on_generated_cubes` |
| V-X3-ASCII | writer refusal trims every ASCII whitespace char and VT | `other_whitespace_is_not_padding`, `write_properties_on_generated_cubes` |
| V-R1 | `padding_len` also skips `\x0b` | `other_whitespace_is_not_padding`, `read_comment_cases` |
| V-R1-FF | `padding_len` also skips `\x0c` | `other_whitespace_is_not_padding`, `read_comment_cases`, `write_properties_on_generated_cubes` |
| V-R1-ASCII | `padding_len` skips every ASCII whitespace byte and VT | the same three |
| V-R1-NBSP | `padding_len` also skips `0xc2` and `0xa0` (U+00A0's bytes) | the same three |

8 rebuilt, 8 killed, 0 survivors. VT-only writer mutants are killed only by the pinned test, since the generator's menu has FF and no-break space but no VT; the pinned test covers VT, so that is enough.

### The new test

- `other_whitespace_is_not_padding` pins the written bytes exactly: the comment line is the file's prefix (no line 0, since the encoding is unknown), and the next line must be `LUT_3D_SIZE 2`.
- It asserts the whole warning list: empty for VT and FF, and `[NonAsciiText at 1:2]` for the no-break space.
- The reader half (`#\x0blut-rs v1: input=unknown output=unknown`) is checked in both modes: silent, kept in `comments`, encoding unknown.
- The writer half reads back in lenient mode only. A probe of my own (a temporary test file, deleted) read each written case in strict mode too: VT and FF are silent and kept; the no-break space is the usual strict `NonAsciiText` error at 1:2. `padding_len` takes no mode, so no mutant can hide in this gap; it is noted as optional hardening, not a punch.
- The generator's two new texts are at indices 20 and 21, and `GOOD_TEXTS` gained exactly 20 and 21.

### The new error text

- A full `WriteError` reads "comment 3 would be read as the lut-rs encoding comment" (probe, and `encoding_marker_text_is_pinned`), and "comment 1 would be read as ..." in `write_error_display_is_pinned`. The doubled "comment" from round 1 is gone.
- `docs/api-contract.md` describes `EncodingMarker` ("the reader would take it for the encoding comment: after spaces and tabs it starts with `lut-rs v`") but does not quote the display text, so nothing there needs to change. The description agrees with the code.

### Checks

- Host `cargo test --locked --no-fail-fast`: all pass (one ignored, as before).
- `just gates`: exit 0. fmt, clippy, test, MSRV 1.90.0 (`cargo test --locked`, all pass), nostd, wasm-build, wasm-test on wasmtime 51, deny, zero-deps; nothing skipped.
- `just validate`: pass.
- `gh pr checks 60`: 15 of 15 pass at `497b752` (head confirmed by `gh pr view`), including `gate fuzz` (31m18s) and `gates self-test` (16m44s).
- `git status` after the mutants and the probe: only my handoff, timeline and ship prompt edits.

### Cost self-report

- **Tokens (total):** 2,521,516, a floor. It was measured before the handback edit and the final commit.
- **Estimated USD:** null (no list rates for claude-opus-5-5 are recorded)
- **Duration (minutes):** about 30
- **Source of the number:** the session transcript, deduplicated per `docs/cost-tracking.md` "Measuring a cycle"

### Drift and new artifacts

- **New decisions emitted:** none. DEC-015 stays `proposed`; ship flips it to `accepted` with the user as decider.
- **Deviations from spec:** none.
- **Follow-up work identified:** optional: read the writer half of `other_whitespace_is_not_padding` back in strict mode too.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. "Asserts exact bytes and warnings in both modes" fits the reader half but not the writer half, which reads back leniently; I settled it with a probe.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Write the probe of strict read-back first, before the mutant run, since it answers the "both modes" question directly.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — clarity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
