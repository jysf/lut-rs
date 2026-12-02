---
insight:
  id: DEC-001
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
  - "deny.*"
  - "LICENSE-MIT"
  - "LICENSE-APACHE"
tags:
  - dependencies
  - licence
  - cargo-deny
  - supply-chain
---

# DEC-001: Zero runtime dependencies, dev-dependency policy and licence

## Decision

`lut-rs` has an empty `[dependencies]` table. Dev-dependencies are allowed only for tests, fuzzing and benchmarks, each recorded in its own short DEC when first added. The crate is licensed `MIT OR Apache-2.0` (files `LICENSE-MIT` and `LICENSE-APACHE`), and a `cargo-deny` job over the full feature graph enforces a permissive-only allow-list.

## Context

The crate competes on being small and embeddable, including in closed-source products, in browser/wasm builds and as a base for other crates. Every runtime dependency adds audit surface, compile time and licence risk, and a copyleft dependency would relicense the artifact. The brief names two Rust reference implementations (`lut-cube`, `ocio`) that are useful as differential oracles but must never reach users.

## Alternatives Considered

- **Allow a small set of runtime crates (for example for f16 conversion or number parsing)**
  - Why rejected: both are small enough to write and test here, and the number grammar and binary16 conversion are part of the exactness contract.
- **Single licence (MIT only or Apache-2.0 only)**
  - Why rejected: the Rust ecosystem convention is the dual licence; it lets downstream crates pick, and Apache-2.0 carries the patent grant.
- **Skip the licence gate while there are no dependencies**
  - Why rejected: the gate is what makes the later addition of a dev-dependency safe, and it costs one CI job (`docs/license-policy.md`).
- **Chosen: empty runtime dependencies, dual licence, cargo-deny on all features**

## Consequences

- **Positive:** `cargo tree` stays trivially auditable; no transitive licence risk; the release gate "zero runtime dependencies" is mechanical.
- **Negative:** parsing, f16 conversion and any float formatting are written and verified in-crate.
- **Neutral:** `cargo deny` is the licence gate. Design-time probes (cargo-deny 0.19.9, see SPEC-001) found that it did not flag a GPL-3.0 path crate used as a dev-dependency, although it did flag the same crate as a runtime dependency and flagged a GPL root package; and that `lut-cube` 0.3.1 (crates.io licence field `non-standard`, repository licence MIT) passed as a normal dependency without any `clarify` entry. Whether dev-dependencies are covered by the gate, and whether `lut-cube` needs a clarify entry, are therefore settled by the spec that first adds a dev-dependency, not assumed here.

## Validation

CI fails if `cargo tree --edges normal` lists any crate other than `lut-rs`, and if `cargo deny check licenses` fails; both gates are shown red against a deliberate violation in the crate-skeleton spec. Revisit if a runtime dependency is ever proposed: that needs a superseding DEC.

## References

- Related specs: crate skeleton and CI gates (STAGE-001)
- Related decisions: DEC-009 (oracle and provenance policy), DEC-002 (toolchain)
- External docs: `docs/license-policy.md` (cargo-deny worked example)
