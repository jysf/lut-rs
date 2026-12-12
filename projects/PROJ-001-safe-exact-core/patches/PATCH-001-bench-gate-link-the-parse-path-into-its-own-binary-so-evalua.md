---
# A PATCH is a lightweight fix to ALREADY-SHIPPED behavior (a bug or UX
# papercut) that adds NO new feature/command and doesn't warrant a full
# spec + stage. See AGENTS.md "Patch lane" and docs/decisions/DEC-003.
#
# Collapsed cycle: patch -> verify -> ship (design+build fused into one
# test-first pass; the INDEPENDENT verify is KEPT). It uses the same task.*
# schema as a spec, so `just validate`, `just cost-audit`, and `just status`
# treat a patch as first-class.

task:
  id: PATCH-001
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: patch                     # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false
  priority: medium
  complexity: S                    # S | M  (an L fix is probably a spec, not a patch)

project:
  id: PROJ-001
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: lut-rs

agents:
  implementer: claude-sonnet-5-5  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5-5        # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-11

references:
  decisions: [DEC-010, DEC-012]   # the relative bench gate; CI gates and the self-test
  related_specs: [SPEC-023, SPEC-024]

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions: []
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# PATCH-001: Bench gate: link the parse path into its own binary so evaluation changes cannot move it

## Problem

The bench gate (SPEC-023, `ci/gates.sh bench`) builds one binary, `lut-rs-bench`, that runs every
path: the six evaluation paths and `parse_65`. A change to evaluation code therefore moves the
unchanged parser, and the standard library's `f32` parsing it calls, to other addresses in that
binary, and some CPUs are sensitive to where code sits.

Evidence, pull request #122 (SPEC-024), run 48904128235:

- The x86_64 `bench` job drew an AMD EPYC 9V45 on attempts 1 and 2 and failed both on `parse_65`,
  head over base 0.888 and 0.885. Each side was steady over its five rounds (base 261 to 276 MB/s,
  head 231 to 234), so this is not round-to-round noise.
- SPEC-024 changes no parser code. Built for `x86_64-unknown-linux-gnu` with the runner's compiler
  (rustc 1.100.1), every parse function of the library has the same instructions at base `03d8dbd`
  and head `15b5978`, apart from label numbering. What changed is beside it: `Lut3d::eval` grew from
  12 to 474 instructions, and `eval_with`, `eval::tetrahedral` and `eval::trilinear` were inlined
  into it.
- The five other x86_64 jobs of the same code (run 48893375233: three EPYC 9V74, one Xeon 8573C,
  one EPYC 7763) and both aarch64 jobs measured `parse_65` at 1.00 to 1.07.

So the gate reports a slowdown on a path the change did not touch. Any later change to evaluation
code can do the same, and the reverse holds for parser changes and the evaluation paths.

## Fix

Link the parse path into a binary of its own, so the linker's dead-code removal (`--gc-sections`,
the default for Rust on Linux and macOS) leaves out all evaluation code, and the evaluation paths
into a binary that does not contain the bench's parse workload.

- **Bench crate (`bench/`).** Two binaries from the same sources: one runs `parse_65` only and does
  not reference evaluation or apply code; the other runs the six evaluation paths and keeps
  `compare`. Each prints the same result-line format as today, so `compare` and the result files are
  unchanged. Choose the layout (a `src/bin/` target, a small shared module); keep the workload code
  in one place, not copied.
- **Gate (`ci/gates.sh bench`).** Build both binaries for head and for base (the base build keeps
  using the head's bench sources), and in each round write one result file per side holding both
  binaries' lines, in the same interleaved order as today. The comparison, its thresholds and its
  exit codes do not change.
- **Docs.** `docs/benchmarks.md` (how the paths are built and why, citing this patch) and the
  `bench` notes in `guidance/toolchain-brief.md`.

Not in this patch: function or loop alignment flags (they do not reach the precompiled standard
library, whose `f32` parsing `parse_65` spends time in), more rounds, a different threshold, and any
change to `src/`. Placement inside one family (a change to tetrahedral code moving trilinear code)
remains possible; record it as a known limit in the docs.

**Guardrails.** No new gate, no new command beyond the second binary, no change to the comparison
rules or DEC-010's thresholds, no dependency. STOP and report if:

- the parse binary still contains evaluation or apply code after the split (the linker did not drop
  it), or the split needs a change to the library;
- either binary's output for a path differs from today's (`compare` sees the same digests);
- the CI `bench` job takes over 20 minutes.

## Failing Tests

Write these FIRST and show them red against today's single binary:

- **`ci/gates-selftest.sh`** — new case `bench-parse-isolated` — builds the bench crate and checks
  that the parse binary holds no symbol of the library's evaluation or apply code (for example
  `Lut3d::eval`, `Cube::apply_*`, the `eval` module), read with `nm` on the built binary. Red today,
  because the one binary holds them; green after the split. It runs in the existing self-test job,
  next to `bench-slowdown`, `bench-bit-moved` and `bench-check-fails`.
- **`ci/gates-selftest.sh`** — new case `bench-parse-placement` — builds the parse binary twice: from
  the tree as it is, and from a copy whose evaluation code grows (for example a sizeable function
  called from `Lut3d::eval`), and checks that the parse functions (`Reader::data_row`,
  `LineScanner::next_line` and the others the parse binary contains) sit at the same addresses in
  both, by `nm`. Red today (or say so plainly if today's link order happens to keep them still, and
  rely on `bench-parse-isolated`); green after the split.
- The three existing bench self-test cases stay green, with the gate's output for them unchanged.

## Verification (independent — KEPT)

Run in a SEPARATE session/agent from the patch pass. This is the one discipline
the framework retrospective proved catches real defects; it is non-negotiable
for a patch.

- Run the project's full gate suite (tests, lint/format, and any security/
  dependency gates the repo defines).
- Confirm the failing tests now pass and no existing test regressed.
- Output: ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

*Filled at the end of the patch pass, before verify.*

- **Branch / PR:**
- **Fix summary:** <one or two lines>
- **New decision emitted:** `DEC-NNN` (only if a real decision was made)
- **Reflection (1 line):** what would make this class of fix faster next time?
- **Defect-catch-stage:** where the bug this patch fixes was caught —
  `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) —
  one word, for the cross-project defect-escape distribution. (A patch usually
  fixes an `escaped` defect; that's the signal a behavioral pre-flight was missed.)

## Ship

- Add a CHANGELOG entry under `[Unreleased] → Fixed`.
- Append cost sessions (patch + verify metered; ship null-with-note), then
  compute `cost.totals`.
- `just advance-cycle PATCH-NNN ship`, then `just archive-patch PATCH-NNN`.
- **No stage bookkeeping** — a patch attaches to the project, not a stage.
