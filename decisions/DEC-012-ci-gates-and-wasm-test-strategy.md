---
insight:
  id: DEC-012
  type: decision
  confidence: 0.9
  audience:
    - developer
    - agent

agent:
  id: claude-sonnet-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: lut-rs

created_at: 2026-12-02
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "ci/**"
  - ".github/workflows/ci.yml"
tags:
  - ci
  - wasm
  - gates
  - shown-red
---

# DEC-012: CI gates: one gate script, shown-red self-test, and wasm32 tests on wasip1

## Decision

Every CI gate is a named case in one script, `ci/gates.sh <gate>`, which the workflow jobs, the `just` recipes and the self-test all call, so a gate cannot drift between its definition and its proof. `ci/gates-selftest.sh` shows each gate red: it copies the repository to a temporary directory, applies one deliberate violation, expects the gate to fail, and first runs a control that must pass. wasm32 is built for `wasm32-unknown-unknown` (the browser target) and tested by running the test binaries for `wasm32-wasip1` under wasmtime, which needs no dev-dependency; `wasm-bindgen-test` is not used.

## Context

DEC-002 requires wasm32 to be built and tested in CI, and DEC-009 and the constraint `oracles-shown-red` require every comparison to be shown red. `wasm32-unknown-unknown` has no way to run a test harness without a runtime shim such as `wasm-bindgen-test`, which is a dev-dependency with a large tree. wasm32-wasip1 shares the wasm32 code generation and float semantics, so it exercises the same arithmetic.

## Alternatives Considered

- **wasm-bindgen-test on wasm32-unknown-unknown**
  - Why rejected: adds a heavy dev-dependency tree (each crate to be licence-checked and recorded) only to run tests.
- **Build wasm32 only, never run tests**
  - Why rejected: the claim is bit-identical output on wasm32; it needs execution.
- **Gate commands written inline in the workflow**
  - Why rejected: the workflow YAML cannot be run locally or shown red by the same code that runs in CI.
- **Chosen: one gate script, a self-test, and wasip1 under wasmtime**

## Consequences

- **Positive:** a gate's command, its CI job and its red case share one definition; wasm tests need no dev-dependency.
- **Negative:** the self-test adds CI time and a small amount of shell; wasip1 is not literally the browser target, so any divergence between the two is a risk accepted here and revisited if one ever shows up.
- **Neutral:** wasmtime is installed in CI by a pinned action and is optional locally (the self-test skips wasm cases without it unless `REQUIRE_ALL=1`).

## Validation

The gate self-test passes in CI with `REQUIRE_ALL=1`. Confidence is 0.7 because wasmtime and the wasip1 target could not be probed on the design machine; the crate-skeleton build verifies them first and supersedes this record if they fail.

## References

- Related specs: SPEC-001 (crate skeleton and CI gates)
- Related decisions: DEC-002, DEC-009, DEC-010
- Related constraints: `oracles-shown-red`

**Confidence raised to 0.9 (user, 2026-12-09, STAGE-003 close).** Since SPEC-015 the `wasm-test` gate runs real tests on `wasm32-wasip1` under `wasmtime`, in debug and release: the eval digests (SPEC-015, SPEC-016, SPEC-018) and the apply digests (SPEC-019, SPEC-020) pass there on every pull request, the same values as on x86_64 and aarch64.
