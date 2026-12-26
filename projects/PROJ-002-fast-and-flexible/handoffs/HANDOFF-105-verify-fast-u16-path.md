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
  id: HANDOFF-105
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-26
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-035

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

# HANDOFF-105: Fast `u16` path (verify)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-035` to `claude-opus-5-5` (acting as
verifier) for the **verify** cycle, round 1. The design and the build (HANDOFF-104, Sonnet 5.5)
were done by others. Review cold.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it (it names the `just
   agents-section` command; read the file it writes with your file tool, not `cat`).
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-035-fast-u16-path.md`: Outputs,
  the tests T1 to T5, the mutant table M1 to M10, the equivalent mutants and the STOP
  conditions are the contract.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-007-fast-integer-paths.md`.
- **Build:** HANDOFF-104 and its `## Handback`. Its claims are claims, not evidence.
- **The change:** `git diff 887c692..HEAD -- . ':!projects'` on branch
  `feat/spec-035-fast-u16-path` (887c692 only advanced the cycle; its code equals
  `origin/main` 314bbaf). No PR is open; CI has not run on this branch.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
The shell is zsh: run word-list loops under `sh`. A pipe into `tail` hides the exit code. Write
long output and scratch copies under your scratch directory, never in the tree. Never use
`git stash`. Never run or source `ci/gates-selftest.sh` whole (about an hour): run single
cases. The bench: `cd bench && cargo run --release --locked -- run`.

### Decisions and constraints

- `DEC-006` (numeric contract and determinism): the fast path must give the general path's bits;
  the new sentence must describe what was built.
- `DEC-010`, `DEC-014` (fuzz limits: `-max_len=65536`, `-malloc_limit_mb=2`).
- Constraints: `test-before-implementation`, `numeric-contract-operations`,
  `no-unsafe-no-panics`, `zero-runtime-dependencies`, `shared-definition-inlining`,
  `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Same bits.** Run T1 (`just u16-corpus` or the gate line) and T3 in release yourself and
   quote their last lines. Read T1's reference: it must go through `apply_f32` and the test's
   own conversion and quantise, not through `fast_u16`. Check the corpus list is checked
   against MANIFEST (58 = 5 + 48 + 5), that every value 0 to 65535 reaches every channel, and
   that the strength cases reach the `D1` `out` and `y` tables and both 3D arms.
2. **Mutation pass, round 1.** In a scratch copy, rebuild M1 to M10 and at least three of your
   own (for example: `MIN_PIXELS` off by one, the trilinear-D3 exclusion dropped or widened, a
   `u8` cell index that overflows near 255 cells, the `try_reserve_exact` failure branch, the
   `D1` table chosen by the wrong strength kind, a channel swap in the table build). Say what
   catches each, with a failure line. Follow the stop rule and the two-fault rule for any
   equivalence claim. Check the builder's notes that M8 to M10 also fail `u8` tests and that
   M3, M7 and M8 pass T1 and T3.
3. **The `#[inline(always)]` deviation** on `one` and `run` in `src/fast_u8.rs` (commit
   0d35c94). The builder says that without it `trilinear_u8_rgb` fell about 15% (A/B 0.845).
   Re-measure: two host bench runs on a clean worktree of 314bbaf and two on HEAD, every path,
   with digests, plus one run of HEAD with the two hints removed. Is it justified, commented
   and consistent with `shared-definition-inlining`? Is relying on it fragile on the CI CPUs,
   and what should ship check?
4. **The gain.** The builder measured `tetrahedral_u16_rgb` 1.01 to 1.04× on the host against
   the probe's 1.07×. Say whether that meets the spec's acceptance criterion as written, and
   whether `docs/benchmarks.md` states it honestly.
5. **Allocation and fallback.** Tables total at most 960 KiB and are freed before return;
   allocation failure runs the general path. Read the code: is every allocation fallible, is
   there no panic path or unbounded index in `src/fast_u16.rs`, and do small buffers and the
   trilinear-D3 case allocate nothing? Does `no_std` + `alloc` and wasm still build and pass?
6. **Fuzz tiled mode.** Read `fuzz/fuzz_targets/apply.rs`: does the tile reach `MIN_PIXELS`
   within DEC-014's limits (does a 262,144-pixel `u16` buffer plus 960 KiB of tables fit under
   `-malloc_limit_mb=2`, or does libFuzzer's malloc limit apply per allocation?), and does it
   compare against the general path? Run it for at least 5 minutes with the gate's flags. The
   builder found M1 missed in 120 s: say whether that is a gap to record or fix.
7. **No regressions.** Run `just gates`, `just validate`, `just decisions-index --check` and
   `just decisions-audit --changed main`. The change touches `ci/gates.sh` and
   `ci/gates-selftest.sh`: run the new `test-u16-corpus` case and the `bench-slowdown` case
   alone, and say whether any other case is affected.
8. **Text against code.** Check every statement and figure in the `apply_u16` rustdoc,
   `docs/api-contract.md`, the DEC-006 sentence, `docs/benchmarks.md`, the toolchain-brief
   lines and the CHANGELOG against the code and your own runs.
9. **Your own cold read:** what you read, and whether it was enough.
10. **Verdict:** exactly one of ✅ APPROVED (at a commit SHA), ⚠ PUNCH LIST (numbered, each item
    with its input and where it is), or ❌ REJECTED. Weaknesses that need no change before ship
    go under "Follow-up work identified".

## Out of Scope

- Fixing anything, merging, pushing code changes, or opening or changing a PR.
- SPEC-036 (strided apply).
- Re-opening per-call heap tables or the 2^18 threshold, unless a measurement shows them wrong.
- CI per-CPU bench figures (ship's job).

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
