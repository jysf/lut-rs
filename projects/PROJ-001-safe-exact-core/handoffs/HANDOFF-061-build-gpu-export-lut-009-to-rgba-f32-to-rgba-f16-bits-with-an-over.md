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
  id: HANDOFF-061
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-10
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-022

project:
  id: PROJ-001
  stage: STAGE-004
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
  agent: claude-sonnet-5-5                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: transcript                    # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 20515542           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: feat/spec-022-gpu-export
  pr: 112
  completed_at: 2026-12-10               # YYYY-MM-DD
  notes: "tokens_total is null: the agent has no access to its own token count; the orchestrator re-sums from the transcript. Build stopped once at a STOP condition and resumed on the architect's decision (question f16-shaped-table-parity). The orchestrator opened PR 112 and read the CI logs because api.github.com was unreachable for the builder. tokens_total re-summed by the orchestrator from the build transcript (101 messages, each message.id once with its largest output_tokens): 20,515,542."                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-061: Build SPEC-022 (GPU export: RGBA `f32` and binary16 bits, addressing and parity tolerance)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-022` to `claude-sonnet-5-5` (acting as `implementer`) for the **`build`** cycle.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-022-gpu-export-lut-009-to-rgba-f32-to-rgba-f16-bits-with-an-over.md`. Read "Behaviour", "Nearest wrong behaviour" and "Notes for the Implementer" twice.
- **Stage:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md`.
- **Brief:** `docs/brief/lut-rs-technical-brief.md`, the `Lut3d` signatures and "GPU parity".
- **Code:** `src/model/lut3d.rs`, `src/error.rs`, `src/lib.rs`, `src/eval.rs` (its unit-test module), `tests/eval_3d.rs` (the digest helpers), `tests/corpus.rs`, `ci/gates.sh`, `ci/gates-selftest.sh`.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.

### Decisions that apply

- DEC-008: the export's shape, the overflow rule and the tolerance. It is read-only.
- DEC-006: domain mapping and cell selection, which the sampling model follows.
- DEC-003: no `unsafe`, and the panic lints.
- DEC-004: public types.
- DEC-011: public-friendly content.
- DEC-012: CI gates; job names stay.

### Constraints that apply

- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `numeric-contract-operations`, `provenance-and-clean-room`, `public-friendly-content`.
- **Signals** (`guidance/signals.yaml`):
  - `red-case-both-sides`: the overflow boundary gets a case on each side, with both signs;
  - `equivalence-needs-two-faults`;
  - `nan-bits-differ-by-platform`: NaN results are inside the exhaustive digest;
  - `signed-zero-in-exactness-claims`;
  - `tolerance-text-from-grep`;
  - `disclose-test-edits`;
  - `sandbox-rejects-eval-word`.

### Prior related work

- SPEC-016 and SPEC-018 (`Lut3d::eval`, the CPU reference) and SPEC-003 (`Lut3d`, `TableError`'s first-entry rule).

## Expected Deliverables

- The changes in SPEC-022's "Outputs", tests first.
- A PR from `feat/spec-022-gpu-export`, with its description from `just pr-body SPEC-022 build`.

## Out of Scope

- A shader, GPU parity tests, or a software GPU adapter (v0.3).
- Shaper export, a public conversion function, or a new fuzz target.
- Any change to evaluation, apply, the reader, the writer, the corpus or DEC-008's wording.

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

- **Branch / PR:** `feat/spec-022-gpu-export`. The PR is not opened yet: `gh` could not reach api.github.com (retried over several minutes). Branch pushed.
- **Completed at:** 2026-12-10
- **All acceptance criteria met?** yes. CI run 48664920074 passed every job (read by the orchestrator).
- **Tests-first commit:** `33c772e14df032f758be80cdba1931de99a0e4e4`. Against the stubs every new test failed except `f16_reference_matches_vectors` (the reference is independent of the conversion, by design); `f16_exhaustive` is ignored in debug and failed in release.
- **Tests edited after `33c772e`:** only `filtered_and_unfiltered_models_within_tolerance_f16` (tests/gpu_export.rs), on the architect's decision (question `f16-shaped-table-parity`): it now takes the pinned `F16_TOLERANCE_EXCLUSIONS` (each entry must still exceed 0.002) and adds the derived precision bound for every table. The two export digest literals in `export_digests_pinned` were filled from 0 to the host values (pinning, not an edit of the test). No other test was changed.
- **Hardware digest:** `clang -O1 -o f16digest f16digest.c && ./f16digest` (Apple clang 21, `_Float16`, FNV-1a 64 over the LE bytes of every `f32` pattern in order) gives `0xe063384da55e2325` in 8 s. The Rust digest is the same.
- **Exhaustive test time, host (release):** 8.8 s. CI release `--lib` run: 13.76 s on x86_64 (job 149575341872), 8.82 s on aarch64 (job 149575341777); `f16_exhaustive ... ok` on both.
- **Sampling maxima (host):** `f32` export, 53 tables: unfiltered 3.19e-6, filtered 3.19e-6 (bound 1e-5). Binary16 export: 51 tables within 0.002, max 1.04e-3 (`tier2/iridas_acescg_to_srgb_17.cube`), unfiltered and filtered equal; 1 table excluded, `tier2/resolve_shaper_3d_17.cube`, 1.26e-2 under both models; 1 overflows (`number_1e37.cube`). Derived bound `2^-11 * max|corner| + 2^-24 + 1e-5 * max(|b|, 0.1)`: worst ratio 0.9745 over all 52 exporting tables, headroom 1.026x (so 2^-12 fails).
- **Pinned export digests:** f32 `0xCE2F_49D9_64F6_B749`, binary16 (saturating) `0xCFC4_F182_AE51_E8A6`, over 13 corpus tables. `export_digests_pinned ... ok` on x86_64, aarch64 and wasm32-wasip1 (job 149575341746).
- **CI job ids read (by the orchestrator):** 149575341872 (test, x86_64), 149575341777 (test, aarch64), 149575341746 (wasm-test), 149575419025 (gates self-test: `PASS test-f16-exhaustive`). Every existing digest test passed on all three.
- **Mutants** (every item of "Nearest wrong behaviour" plus the three added by the architect; 44 mutants, all killed, no survivors, so no pairing was needed). Rounding: truncation (normal, subnormal, both), ties away (normal, subnormal), ties to odd (both), sticky ignored (both). Subnormals: flushed, shift +1 and -1, threshold high. Carry lost. Overflow: `> 65504`, `> 65520`, sign dropped. NaN: quiet bit, sign, payload. Sign lost on underflow. Layout: blue fastest (f32 and f16 saturating), alpha first (f32, f16), alpha 0 (f32, f16), three channels (f32, f16). Errors: last entry, wrong channel, value after rounding. Saturation: infinity, wrong sign, mid-range clamped differently. Addressing (test-side models): `coord = t`, `1/(2(N-1))` offset, uncapped cell. Reference tie rule ties-away (caught by `f16_reference_matches_vectors`). Exclusion entry removed, a non-failing table added, derived `2^-11` to `2^-12`: all red in `filtered_and_unfiltered_models_within_tolerance_f16`. Residue: my first mutant run reused stale test binaries after restoring a file (mtime), so mutants 10a to 12 were rerun with the restored file touched; the reported results are the clean runs.
- **Checks run:** `cargo test --locked` (all pass), `cargo test --locked --release --lib` (97 pass, exhaustive 8.7 s), `just gates` (exit 0), gate self-test cases `test-fails`, `test-fails-std`, `test-fails-nostd`, `test-f16-exhaustive` and the two lint cases (6 passed; the full self-test with fuzz cases was not run), `just validate`, `just decisions-index --check`.

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** 20,515,542, re-summed by the orchestrator from the build transcript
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
   — The claim that every corpus 3D table meets 0.002 in binary16 was not probed at design time for the shaped file's 3D table, whose entries reach -2030; one probe would have shown it.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — A pointer to the test-binary mtime trap when running mutants across files, and the sandbox rule on PATH plus git, both cost a few runs.

3. **If you did this task again, what would you do differently?**
   — Probe every corpus table against the claim first, and touch restored files in the mutant script from the start.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — fidelity
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
