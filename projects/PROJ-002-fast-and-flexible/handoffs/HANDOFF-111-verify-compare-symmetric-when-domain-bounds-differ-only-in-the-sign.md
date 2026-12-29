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
  id: HANDOFF-111
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-28
  status: completed                  # pending | accepted | completed | rejected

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
  status: completed                      # completed | blocked | rejected
  agent: claude-opus-5-5                       # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                     # verify handoffs: approved | punch-list | rejected
  basis: transcript                       # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4449960                # REAL combined count — what cost-audit reads
  estimated_usd: 1.98               # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 16
  branch: patch/patch-005
  pr: null
  completed_at: 2026-12-28                # YYYY-MM-DD
  notes: "APPROVED at 678d164 with two advisory line-wrap nits (src/compare.rs:111, docs/api-contract.md:998) and a DEC-006 affected_scope observation. tokens_total is a floor from this verify subagent's own transcript, taken just before the commit (each message.id once at its largest output_tokens; 40 message ids; input 80, output 22,149, cache write 5m 136,661 / 1h 0, cache read 4,291,070); priced at claude-opus-5-5 list rates."                       # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-111: compare symmetric when domain bounds differ only in the sign of zero

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `PATCH-005` to `claude-opus-5-5` (acting as
verifier) for the **independent verify**. You did not write this patch; the patch pass was
HANDOFF-110 (claude-sonnet-5-5). Judge the code at the pushed commit against the patch, not
against the builder's report.

## Context the Receiving Agent Needs

### Your first read

1. `guidance/cycles/verify.md`: read it whole, first, and follow it. It replaces reading
   `AGENTS.md` whole and tells you which `just agents-section` file to read.
2. Then `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

### Primary

- **Patch (the spec):** `./projects/PROJ-002-fast-and-flexible/patches/PATCH-005-compare-symmetric-when-domain-bounds-differ-only-in-the-sign.md`. Its `## Verification` section is your checklist.
- **The patch pass's report:** HANDOFF-110's `## Handback` and PATCH-005's `## Patch Completion`. Treat their claims as claims to check.
- **The diff:** `git diff 98b747c..HEAD` on branch `patch/patch-005` (code at `678d164`).
- **The crash:** run 52396250210 (`fuzz-long` on `main` at `98b747c`), artifact `crash-compose-1`. Download it into a new empty directory and pass its path as an argument.

### Toolchain

Run **every** cargo and `just` command with `export PATH=$HOME/.cargo/bin:$PATH`. The shell is zsh: run word-list loops under `sh`. wasm32 tests by hand need `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime`. The fuzz toolchain is `nightly-2026-07-11` (DEC-014). Run long commands in the background, logged under `/private/tmp/claude-501/s/948065006017/scratchpad/patch005-verify/`; do not pipe a command you need the exit code of into `tail`. Mutants go only in scratch copies under that directory. Never run or source `ci/gates-selftest.sh` whole.

### Decisions and constraints

- `DEC-006` (no output-bit or evaluation change outside the signed-zero union case).
- `test-before-implementation`, `public-friendly-content`.

## Expected Deliverables

1. Every check in the patch's `## Verification` section, with each result logged, including the 60 s `compose` run from an empty corpus and the `LUT_RS_FUZZ_FAULT=compare` run.
2. **Adversarial:** the four margin mutants, then your own. Look for any other order dependence in `compare` with `opts.domain` unset, and say for each candidate whether it can occur.
3. **Text against code:** rule 1 in the `compare` rustdoc, `docs/api-contract.md`, the `union` doc comment and the test oracle.
4. **CI:** the PR is not open yet; you do not need CI results. Say which claims only CI can show (x86_64 bits).
5. **Wrap up:**
   - Fill this handoff's handback with `verdict:` approved, punch-list or rejected, and a `## Handback` that lists every finding with file, line and a reproduction.
   - Commit the handoff (and nothing else) on `patch/patch-005` and push. Do not fix findings yourself; do not open the PR.

## Out of Scope

- Fixing anything. A finding goes in the punch list.
- The patch's Out of Scope items (evaluation changes, the fuzz targets, SPEC-039).
- Dispatching any workflow.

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

- **Branch / PR:** `patch/patch-005`; no PR (ship opens it). Code verified at `678d164`; branch head at the start of verify `917b78a` (handoff-only commits after the fix).
- **Completed at:** 2026-12-28
- **All acceptance criteria met?** yes
- **For `verify`:** ✅ APPROVED at `678d164`, with two advisory nits (below) that need no rework.

**Checks (patch `## Verification`), each run in this session on aarch64 (Apple silicon), logs in the session scratch directory:**

| Check | Result |
|---|---|
| `just gates` (fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny, zero-deps, package, docs, agents) | exit 0; `compare_signed_zero_bounds ... ok` in all six test runs of the gate, wasm-test included |
| `cargo test --all-features` | exit 0, 551 passed, 0 failed |
| `cargo test --test compare -- --nocapture`, debug | 8 passed; `signed_zero=12`, `symmetric=316`, `oracle=400`, `digest = 0x313D070725260EE3` |
| the same, `--release` | 8 passed; the same four lines |
| the same, `--target wasm32-wasip1` under wasmtime | 8 passed; the same four lines |
| crash input of run 52396250210 (`crash-compose-1`, downloaded into a new empty directory; one file, 97 bytes) through `cargo +nightly-2026-07-11 fuzz run compose <file>` | exit 0, executed in 2 ms |
| the same input against a scratch copy with `union` reverted to `<` / `>` | exit 1, `C2 compare(a, b) and compare(b, a) differ in bits` (the crash reproduces on the old code, so the input exercises the fix) |
| `compose` 60 s from an empty corpus (`-max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048`) | exit 0, 187,923 runs in 61 s, cov 750, 452 corpus inputs |
| `LUT_RS_FUZZ_FAULT=compare`, same flags, empty corpus | exit 1, `C2 ... differ in bits` (the hook still fires) |
| `just decisions-audit --changed main` | no active decision's `affected_scope` matches (see observation 3) |
| `just validate` | ok |

**Mutants** (scratch copy of `HEAD` outside the working tree; each run as `cargo test --test compare`):

| # | Mutant | Result | Caught by |
|---|---|---|---|
| M1 | lower bound fixed, upper left `>` | killed | T8 forward vs backward, upper-bound pair (`worst[1]` bits `0x80000000` vs `0`) |
| M2 | upper bound fixed, lower left `<` | killed | T8 forward vs backward, lower-bound pairs |
| M3 | zeros normalised after the union (`*v += 0.0`) | killed | T8 `worst` assertion (`[0, 0, 0]` vs `[0, 0x80000000, 0]`) |
| M4 | ties to the second cube, plain `<=` / `>=` | killed | T8 forward vs backward |
| M5 | full revert to `<` / `>` (test-first: T8 red on the old `union`) | killed | T8 forward vs backward, first case Trilinear 2 (`worst[1]` `0x80000000` vs `0`), as the patch says |
| M6 | `total_cmp(..).is_le()` / `.is_ge()` | survives: accepted residue | equivalent by construction: `total_cmp` is `Equal` only for identical bits, so the extra assignment writes the same bits; no state differs, so no second fault can tell it apart |
| M7 | lower bound picks the larger (`is_gt`) | killed | T8, oracle T5, T6 options, digest |
| M8 | `worst` starts at `input_domain(a).lo()` instead of the union's | killed | T8 forward vs backward, oracle T5 |
| M9 | harness: oracle alone reverted to `<` / `>`, code fixed | killed | T8 oracle assertion, upper-bound pair (oracle keeps the first cube's `-0.0` upper bound) |
| M10 | harness pair: code and oracle both reverted (the oracle shares the bug, as before the patch) | killed | T8 forward vs backward: T8 does not depend on the oracle to see the bug |
| M11 | `worst` tie rule `>=` | killed | T2, T5, T6, digest, T8 and the non-finite test |

**Order dependence in `compare` with `opts.domain` unset** (candidates, and whether each can occur):

1. Union bound ties other than signed zeros: cannot occur. Bounds are finite (`Domain`'s fields are private; `Domain::new` rejects non-finite values and `UNIT` is finite), and the only distinct finite `f32` bit patterns that compare equal are `0.0` and `-0.0`. `total_cmp` is a total order, so `union(a, b)` and `union(b, a)` give the same bits.
2. `Domain::new` on the union (an inverted or overflowing span): cannot differ, it sees the same bits in both orders. The union cannot be `[-0.0, 0.0]` on a channel, because `lo <= a.lo < a.hi <= hi` numerically.
3. `difference(x, y)`: cannot occur. Equal bits give 0 in both orders; otherwise `x - y` is the exact negation of `y - x` under round to nearest, so `abs` is equal; NaN either way becomes `+inf`; `0.0` against `-0.0` gives `+0.0` both ways.
4. The `max`, `largest` and `worst` updates: cannot occur. They read only the per-channel differences, which are symmetric (3), and the sample order, which comes from the shared domain.
5. p99: cannot occur. The lists hold the same multiset in both orders and the `total_cmp` selection's value at a rank does not depend on the order of the list.
6. Evaluation: both cubes are evaluated at the same points in both orders; nothing about `a` versus `b` reaches `eval`.

**Text against code.** Rule 1 in the `compare` rustdoc (`src/compare.rs:109-111`) and in `docs/api-contract.md:997-998` both say "the smaller lower bound and the larger upper bound, with `-0.0` below `0.0`"; the `union` doc comment (`src/compare.rs:239-243`) says the same and why; the oracle (`tests/compare.rs:159-170`) uses the same `total_cmp` comparisons as `union`. They agree. The CHANGELOG `[Unreleased]` claim "`compare(a, b)` equals `compare(b, a)` bit for bit" now holds for this case.

**What only CI can show:** the x86_64 bits (T8, `symmetric=316`, `oracle=400` and the digest `0x313D070725260EE3` on an x86_64 runner), the Linux `fuzz` job, and the `cost-data` job. Every run above was on aarch64 (native and wasm32 under wasmtime).

**Findings (all advisory, no rework needed):**

1. Nit, `src/compare.rs:111`: the edited rustdoc line is 120 columns; the rest of the paragraph wraps near 95 (lines 109 to 116 are 92, 85, 92, **120**, 97, 94, 70, 95). Reproduce: `awk 'NR>=106 && NR<=116 {print NR": "length}' src/compare.rs`. `cargo fmt` does not wrap comments, so no gate sees it.
2. Nit, `docs/api-contract.md:998`: the edited line is 130 columns against about 106 to 110 for its neighbours. Reproduce: `awk 'NR>=995 && NR<=1000 {print NR": "length}' docs/api-contract.md`.
3. Observation, not this patch's: `DEC-006`'s `affected_scope` lists `src/eval/**` and `src/apply/**` but not `src/compare.rs`, so `just decisions-audit --changed main` reports no governing decision for a change the patch says DEC-006 governs. Reproduce: `just decisions-audit --changed main`. A scope edit is the architect's call.
4. Observation on the cost record: HANDOFF-110's handback says 35 minutes; the orchestrator's re-sum already records 13 from the harness. No action.

**Process checks (verify rules):** 1 criteria met and tested, yes; 2 T8 shown red on the old `union` (M5) and green now; 3 no drift from DEC-006 (no evaluation, sample, difference or p99 code changed; only the union's ordering; T2, T5 and the digest counts unchanged); 4 no constraint violation (`no-unsafe-no-panics`: `total_cmp` does not panic; clippy clean); 5 no non-trivial choice needing a DEC; 6 the patch reflection is short but substantive (it records the mutant-4 ambiguity); 7 `cost.sessions` has the patch entry; 8 the runtime claim (the crash input runs clean) was exercised through the fuzz binary, on both the fixed and the reverted code. The one existing test edit is the oracle's `None` arm, disclosed in HANDOFF-110.

### Cost self-report

- **Tokens (total):** 4,449,960 (a floor, measured just before the commit)
- **Estimated USD:** 1.98
- **Duration (minutes):** 16
- **Source of the number:** this session's own subagent transcript, each `message.id` once at its largest `output_tokens` (basis: transcript): 40 message ids; input 80, output 22,149, cache write 5m 136,661 / 1h 0, cache read 4,291,070. Priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok).

### Drift and new artifacts

- **New decisions emitted:**
  - none
- **Deviations from spec:**
  - none. Mutant 4 was run as plain `<=` / `>=` (as the patch pass did); its `total_cmp` form is M6, recorded as equivalent residue.
- **Follow-up work identified:**
  - optional: rewrap the two long lines (findings 1 and 2) at ship or in the next change to those files.
  - optional: add `src/compare.rs` to DEC-006's `affected_scope` (finding 3).

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing material. Mutant 4's wording ("`<=` and `>=`") still reads two ways; I ran both forms and recorded the `total_cmp` one as equivalent.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. DEC-006 was listed; only its `affected_scope` misses `src/compare.rs`, so the audit tool cannot find it on its own.

3. **If you did this task again, what would you do differently?**
   — Wait on background jobs with a single until-loop from the start instead of fixed sleeps.

4. **Which kind of context problem was the worst one above?**
   — none
