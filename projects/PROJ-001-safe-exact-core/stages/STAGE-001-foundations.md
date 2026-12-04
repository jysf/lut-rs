---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-001                     # stable, zero-padded, continuous across the repo
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-02
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >-
    Makes "exact" measurable before any numerics exist: a crate whose CI enforces the
    small and safe rules (zero dependencies, no_std, wasm32, MSRV, lints), the table types
    every later spec builds on, and external oracles that are shown red before they are trusted.
  delivers:
    - A publishable crate skeleton whose CI enforces MSRV, no_std, wasm32-unknown-unknown, the licence policy and the panic lints
    - Domain, Lut1d and Lut3d with identity, bake, from_table and table access, all Send + Sync
    - A pinned oracle container with ffmpeg and OpenColorIO, comparison scripts that print max and p99 error, and recorded default-interpolation findings
    - A test corpus (tiers 1 to 3 committed, tier 4 fetched) that the parsers and evaluators are checked against
  explicitly_does_not:
    - Parse or write .cube files (STAGE-002)
    - Evaluate or apply LUTs (STAGE-003)
    - Export GPU tables or benchmark (STAGE-004)

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-001: foundations

## What This Stage Is

Lay the ground that every later stage lands on: a Rust crate skeleton whose CI already
enforces the project's hard rules, the table types and constructors that tests and
fixtures need, and an oracle harness and corpus that compare against OpenColorIO and
ffmpeg and are shown red against deliberate faults. When this stage ships there is no
`.cube` parsing or evaluation yet, but there is a place to put it and a measurement to
check it against.

## Why Now

Table construction (`identity`, `bake`, `from_table`) must exist before the corpus can
hold the identity and baked analytic fixtures, and the oracle harness must exist before
any parser or interpolator is written, so each later spec lands against a measurement.
The crate skeleton comes first because the `justfile` recipes (`build`, `test`, `lint`,
`typecheck`) are still placeholders and every spec needs them.

## Success Criteria

- `just build`, `just test`, `just lint` and `just typecheck` run against the crate, and CI runs jobs for MSRV 1.90, `no_std`, `wasm32-unknown-unknown` and the licence policy, each shown red against a deliberate violation.
- `cargo tree` shows zero runtime dependencies, and `Cargo.toml` declares `MIT OR Apache-2.0`.
- `Lut3d::identity`, `bake` and `from_table` construct validated tables (non-finite entries and invalid domains are rejected), expose the table and domain, and are `Send + Sync`.
- The oracle container builds reproducibly, the comparison scripts print max and p99 error, an identity LUT compares at zero error in both tools, and a deliberate fault fails.
- ffmpeg's default `lut3d` interpolation and OCIO's `INTERP_DEFAULT` and `INTERP_BEST` resolution are recorded from the pinned versions.
- The corpus holds tiers 1 to 3 with a `NOTICE`, and the tier-4 fetch script works from a local cache without being required for the suite to pass.

## Scope

### In scope
- Crate skeleton, lint configuration, `just` recipes, CI jobs and `deny.toml`.
- The provenance ledger (`docs/provenance.md`).
- `Domain`, `Lut1d`, `Lut3d`, their constructors and accessors, and the construction error types.
- The oracle container, comparison scripts, and red/control tests for each oracle.
- Corpus tiers 1 to 4.

### Explicitly out of scope
- Any `.cube` parsing or writing, and any evaluation or apply path.
- GPU export, benchmarks, fuzz targets (each ships with the spec that adds the code it fuzzes).
- The `lut-cube` and `ocio` Rust dev-dependencies (added with the spec that first uses them, each with its own DEC).

## Spec Backlog

Ordered. Run `just frame-stage STAGE-001` to turn each line into a spec at `cycle: frame`.

- [x] SPEC-001 (shipped) [M] Crate skeleton and CI gates: `Cargo.toml`, `deny.toml`, `rust-toolchain`, `clippy.toml`, lints, `app.just` recipes wired, extension of `.github/workflows/ci.yml` (MSRV, `no_std`, wasm32 and licence-policy jobs, each shown red), and the choice of wasm32 test runner
- [x] SPEC-002 (shipped) [S] Provenance ledger: `docs/provenance.md` with source and terms for every algorithm and format fact; re-check the CLF CC BY 4.0 licence and Vandenberg and Andriani (SMPTE MIJ 129(2), 2020); cite Luxen as background by its real title; mark the Resolve copy secondary
- [x] SPEC-003 (shipped) [M] Table types and construction: `Domain`, `Lut1d`, `Lut3d`, `identity`, `bake`, `from_table`, table access, `Send + Sync`, and the error types they need (`src/error.rs`: `SizeError`, `TableError`)
- [x] SPEC-004 (shipped) [M] Oracle container and comparison scripts: pinned ffmpeg and OCIO, max/p99 error output, identity at zero error, deliberate fault red, default-interpolation findings recorded
- [x] SPEC-005 (shipped on 2026-12-03) [M] Test corpus: tiers 1 to 3 with `NOTICE`, tier-4 fetch script, sidecars recording generating commands
- [x] SPEC-006 (shipped on 2026-12-03) [M] Native oracle mode: the pinned oracle run natively (checksummed ffmpeg build and hashed OCIO wheel in a cache directory) on a developer host and in CI, container optional; builds after SPEC-005

**Count:** 0 shipped / 6 active / 0 pending

Rescope note: the brief's single oracle-harness spec (LUT-000) covered the container,
scripts, red/control tests and all four corpus tiers, which is complexity L. It is split
in two above, with the corpus second because tiers 1 and 2 depend on the table types
and on the scripts.

## Design Notes

- Order matters: skeleton, then the provenance ledger (the constraint `provenance-and-clean-room` and DEC-009 point at it, and corpus tier 3 attribution depends on it), then table types, then the oracle container, then the corpus. The corpus needs the constructors (tier 1) and the comparison scripts (tier 2 sidecars).
- DECs expected by this stage's design: zero runtime dependencies and the dev-dependency policy, licence layout and `cargo-deny` (with a `licenses.clarify` entry for `lut-cube` only if the spec that adds it finds one is needed), toolchain and versioning (MSRV 1.90, edition 2024, semver), the lint set, the public data model and its invariants, and the oracle policy with provenance and corpus licensing.
- `.repo-context.yaml` still has placeholders (`repo.id: my-app`, `scheme: calver`); the design session updates it to `lut-rs` and `semver`.
- `no_std` constraint: `f32::floor`, `round`, `trunc` and `mul_add` are unavailable in `core`, so table and index code uses the cast-based idioms from the numeric contract.

## Dependencies

### Depends on
- Previous stages: none (first stage of the first project)
- External: ffmpeg and OpenColorIO tools, run in a pinned container and never read or linked; a container runtime in CI

### Enables
- STAGE-002 (Cube I/O) and STAGE-003 (Evaluation): both land against this crate, these types and these oracles

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m — only if this stage was
  framed with `just frame-stage`. Counts outlines whose scope held from frame to
  ship. A low number means framing ran ahead of what was knowable; a high one
  means it's paying for itself.>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** (Prompt 1d step 7) Every
  `type: lesson` signal in `/guidance/signals.yaml` owned by this stage close
  was walked — codified (at its bar), left `watch`, or dropped. No silent carry.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items — record below-bar ones as `watch` signals; don't codify yet>
