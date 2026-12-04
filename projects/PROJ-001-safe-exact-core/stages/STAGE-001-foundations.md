---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-001                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-001                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-02
shipped_at: 2026-12-03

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

- **Did we deliver the outcome in "What This Stage Is"?** Yes, with one criterion that did not hold as written. The crate skeleton and gates, the table types, the provenance ledger, the oracle (container and native), and the test corpus all shipped, each shown red for its stated reason. The criterion "an identity LUT compares at zero error in both tools" is false: measured identities are about 1e-7 in OCIO and within one code in ffmpeg (0.97 to 0.99 exact), so exactness gates need measured bounds. Recorded as `identity-baseline` and `oracle-identity-baseline` for the architect, and DEC-009's 99.9% exact bound cannot hold for an identity.
- **How many specs did it actually take?** Six against five planned: SPEC-006 (native oracle mode) was added mid-stage so the oracle does not need Docker. Cost across the stage: 239.4M tokens (SPEC-001 38.9M, SPEC-002 12.3M, SPEC-003 13.6M, SPEC-004 26.5M, SPEC-005 67.7M, SPEC-006 80.5M). Verify rounds: SPEC-001 three, SPEC-002 two punch lists, SPEC-003 punch list then approved, SPEC-004 punch list then approved, SPEC-005 punch list then approved, SPEC-006 two punch lists then approved.
- **How many outlines survived unchanged?** n/a (the stage was not framed with `just frame-stage`).
- **What changed between starting and shipping?** The oracle moved from a container-only design to native-first (SPEC-006), and the corpus and oracle work cost far more than the foundations: the last two specs are 148M of the 239M, driven by tests that could not yet show their own rules red.
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - Design checklist: for each rule ask whether a check can tell the right call from the nearest wrong one with the same output, and probe that input (signals `value-independent-checks-limits`, `pinned-list-same-file`, `selftest-host-cannot-show-strict-red`).
  - Spec design names test-only hooks and their exit codes, which cases need the network (probed with a seeded cache), and re-reads Failing Tests against Outputs for wording conflicts.
  - Build prompt names `handback-sync` as the only writer of `cost.sessions`, and a self-reported cost is a floor until re-summed (signals `cost-sum-after-final-commit`, `build-prompt-cost-writer`, `estimated-usd-zero-looks-free`).
  - Verify prompts: read job logs through `gh api`, and pair a harness mutant with a real fault.
- **Signals dispositioned at this close?** Every stage-close signal was walked on 2026-12-03. Accepted and scheduled: `cost-sum-after-final-commit`, `build-prompt-cost-writer`, `estimated-usd-zero-looks-free`, `value-independent-checks-limits`, `selftest-host-cannot-show-strict-red`, `pinned-list-same-file`, `corpus-spec-wording-conflicts`, `probe-network-claims`, `test-hook-exit-code`, `gh-run-log-drops-steps`, `harness-mutant-needs-pair`. Still watch with a trigger: `flag-default-explicitness` (N unchanged), `deny-gate-dev-dependencies` (first dev-dependency), `dec-012-confidence` (first test under wasmtime). Nothing was codified: none meets its bar.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - The oracle differs by platform in the last printed digit, so tier-2 corpus bytes are the container's and a macOS host sees INFO for three files. The spec should say which results are platform-stable before any release gate uses them.
  - A subagent builder cannot ask: two spec wording conflicts were resolved alone in SPEC-005. Resolve conflicts at design.

### Carried to the next stage's backlog

- Pin the `HOST_DIFFERS` list and loop its host-mode red case over both host-stable files; add a container-mode red case for the sidecar checksum; add an OCIO version guard to `observe_ocio.sh --update`.
- Harden `nested()` in `oracle/selftest.sh` to check the hook's message; key `tests/corpus/regen_tier2.sh` host leniency to the native mode, so the default macOS run no longer needs `CORPUS_ASSUME_HOST=1`.
- Run Linux aarch64 native mode once (wheel hashes are pinned; it has never run).
- Pin the corpus expected outcomes to the brief's cells and DEC-005 (SPEC-005 verify item 10).
- Provenance rows P-01, P-02, P-08 and P-09 are still unverified.

### Open for the architect (guidance/questions.yaml)

- `native-oracle-dec`: whether the container job stays a required check, and DEC-013 (native oracle mode, `proposed`). Deferred: DEC-013 stays proposed until accepted.
- `identity-baseline`, `oracle-identity-baseline`: the DEC-009 99.9% bound and the identity baselines.
- `corpus-brief-vs-dec005-rows`, `corpus-ocio-accept-reject`, `corpus-tier3-authorship`, `corpus-identity-65-not-committed`, `corpus-line-length-terminator`, `corpus-resolve-3d-only-identical`.
