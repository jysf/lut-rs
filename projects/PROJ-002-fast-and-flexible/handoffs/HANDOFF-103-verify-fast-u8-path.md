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
  id: HANDOFF-103
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-25
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-034

project:
  id: PROJ-002
  stage: STAGE-007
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

# HANDOFF-103: Fast `u8` path (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-034` to `claude-opus-5-5` (acting as
verifier) for the **verify** cycle, round 1. The design and the build (HANDOFF-102, Sonnet 5.5)
were done by others. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-034-fast-u8-path.md`: Outputs,
  the tests T1 to T3, the nearest wrong behaviours M1 to M9 (with the M3 amendment, commit
  5f11d4e) and the STOP conditions are the contract.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **Build:** HANDOFF-102 and its `## Handback`. Its claims are claims, not evidence.
- **The change:** `git diff de797d3..HEAD -- . ':!projects'` on branch
  `feat/spec-034-fast-u8-path` (PR #172, stacked on the design PR #171; de797d3 is the design
  commit, whose code equals `origin/main`).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
The shell is zsh: run word-list loops under `sh`. A pipe into `tail` hides the exit code. Write
long output and scratch copies under your scratch directory, never in the tree. Never use
`git stash`. The bench: `cd bench && cargo run --release --locked -- run`.

### Decisions and constraints

- `DEC-006` (numeric contract and determinism): the fast path must give the same bits as the
  general path; the new 2026-12-25 bullet must describe what was built.
- `DEC-010`.
- Constraints: `test-before-implementation`, `numeric-contract-operations`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Same bits.** Run T1 yourself in release (`just u8-exhaustive` or the gate line) and quote
   its last line. Read T1's reference: is it independent of `fast_u8` (it must go through
   `apply_f32` and the test's own quantise, not through code the fast path shares in a way that
   would hide a fault)? Check its corpus list really is checked against MANIFEST, and that the
   per-pixel strength cycle reaches every entry.
2. **Mutation pass, round 1, whole families.** In a scratch copy, rebuild M1 to M9 and at least
   three of your own on the fast path and the refactor (for example: `locate_channel`'s cap at
   `n - 2`, the D1 byte table's strength test `s > 0`, the T3b overflow pixel's placement, the
   `interpolate` fallback, a channel swap in `eval_channel`). Say what catches each, with a
   failure line. Follow the stop rule and the two-fault rule for any equivalence claim. Check
   the builder's note that T3a does not catch M5 (the spec says it does) and say whether the
   spec should change or a test is missing.
3. **The refactor and the inline hints (commit 866f0dc).** The builder reports the refactor
   alone cost about 25% on tetrahedral `apply_u16`/`apply_f32` on the host, and that
   `#[inline]`/`#[inline(always)]` hints restored them to within 4%. Re-measure: two host bench
   runs on a clean worktree of de797d3 and two on HEAD, every path, with digests. Is any path
   slower than the bench gate's tolerance? Are the hints justified and commented? Is relying
   on them fragile across the CI CPUs, and if so what should ship say?
4. **Visibility widening.** The builder made `Sample`, `Cube::apply_samples`, `check`, `blend`,
   `clamp_strength`, `Layout::channels`, `Layout::is_bgr` and `Lut3d::locate` `pub(crate)`.
   Confirm none leaks into the public API (`cargo doc`, the package gate) and say whether each
   is needed.
5. **Constraints.** No `unsafe`, no panic path (look for indexing that can panic in
   `src/fast_u8.rs`: is every index bounded by type or construction?), no allocation in `src/`
   (the tables are on the stack: check the size against the spec's ~7 KiB and that wasm and
   `no_std` builds still pass), no new dependency.
6. **No regressions.** Run `just gates`, `just validate`, `just decisions-index --check` and
   `just decisions-audit --changed main`. The change touches `ci/gates.sh`: say whether the
   gate self-test (`just gates-selftest`) is needed, and run it if so.
7. **Text against code.** Check every statement and figure in the rustdoc, `docs/api-contract.md`,
   the DEC-006 bullet, `docs/benchmarks.md`, the toolchain-brief line and the CHANGELOG against
   the code and your own runs.
8. **CI on #172:** read the latest runs with `gh` (job logs through `gh api`), name any failing or
   pending job, and quote the CI bench jobs' `u8`, `u16` and `f32` lines if they have run.
9. **Your own cold read:** what you read, and whether it was enough.
10. **Verdict:** exactly one of ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST (numbered, each item
    with its input and where it is), or ❌ REJECTED. Weaknesses that need no change before ship
    go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, or opening or changing a PR.
- SPEC-035 (`u16`) and SPEC-036 (strided apply), and where the `u16` tables live.
- Re-opening the design's choice of per-call stack tables, unless a measurement shows it wrong.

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
