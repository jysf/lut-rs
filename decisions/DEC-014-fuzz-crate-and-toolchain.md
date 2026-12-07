---
insight:
  id: DEC-014
  type: decision
  confidence: 0.8
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: lut-rs

created_at: 2026-12-04
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "fuzz/**"
  - "ci/gates.sh"
  - "ci/gates-selftest.sh"
  - ".github/workflows/ci.yml"
tags:
  - fuzzing
  - dependencies
  - licence
  - ci
---

# DEC-014: The fuzz crate: libfuzzer-sys only, pinned nightly and cargo-fuzz, licences reviewed

## Decision

The `parse` fuzz targets live in a separate, unpublished crate, `fuzz/` (package `lut-rs-fuzz`, `publish = false`). That crate has two dependencies: `lut-rs` by path, and `libfuzzer-sys = "=0.4.13"`. Its `fuzz/Cargo.lock` is committed. No `arbitrary` derive is used: the structure-aware generator is written by hand over a byte cursor, so the same source also runs in the main crate's tests on stable, with no dependency.

The fuzz gate runs on the pinned toolchain `nightly-2026-07-11` (rustc 1.99.0-nightly) with `cargo-fuzz` 0.13.2. It uses cargo-fuzz's defaults: AddressSanitizer, plus debug assertions and overflow checks in the fuzz build. Each target runs with `-max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048`. The largest legitimate single allocation within `-max_len=65536` is 1.5 MiB (the `extra` list at 32,768 entries of 48 bytes), and `memory_bound` checks it. A memory-bound check in the fuzz crate uses a counting global allocator. That is the only `unsafe` in the repository, and it lives in test tooling, never in the library.

The full dependency tree of `fuzz/`, read with `cargo metadata` on 2026-12-04, and its licences:

| Crate | Version | Licence |
|---|---|---|
| libfuzzer-sys | 0.4.13 | (MIT OR Apache-2.0) AND NCSA |
| arbitrary | 1.5.0 | MIT OR Apache-2.0 |
| cc | 1.13.0 | MIT OR Apache-2.0 |
| jobserver | 0.1.35 | MIT OR Apache-2.0 |
| libc | 0.2.191 | MIT OR Apache-2.0 |
| shlex | 2.0.1 | MIT OR Apache-2.0 |
| find-msvc-tools | 0.1.17 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| getrandom | 0.4.3 | MIT OR Apache-2.0 |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later (taken under MIT) |

NCSA (the University of Illinois/NCSA Open Source License) covers the libFuzzer sources vendored in `libfuzzer-sys`. It is a permissive BSD-style licence. It is accepted here for `libfuzzer-sys` only, and only in the fuzz crate, which is never published or linked into `lut-rs`. `deny.toml`'s allow-list, which governs the main crate, does not change.

## Context

DEC-010 requires a `parse` fuzz target in a separate crate, 10 minutes per target in CI, and seeds from the corpus. The constraints `no-new-top-level-deps-without-decision` and the licence policy require each dependency of `fuzz/Cargo.toml` to be recorded and its licences reviewed in a DEC, because `cargo deny` checks only the main crate. A design-time probe on 2026-12-04 (SPEC-010) gave these results:
- The crate built in 5 s.
- 60 s of fuzzing ran 2.07M inputs, about 34k per second, clean with a 1 MB single-allocation limit.
- A deliberate panic and a deliberate 2 MB allocation each exit 1, with `deadly signal` and `out-of-memory (malloc(2097152))` respectively.

## Alternatives Considered

- **`arbitrary` with `derive` for the structure-aware target**
  - Why rejected: it adds a proc-macro dependency tree (`syn`, `quote`, `proc-macro2`, `unicode-ident`). It would also tie the generator to the fuzz crate, so the main tests could not reuse it.
- **An unpinned `nightly`**
  - Why rejected: a new nightly can break the gate on a day nothing in the repository changed.
- **A counting allocator in the main crate's tests**
  - Why rejected: it needs `unsafe`, and the main crate forbids `unsafe` for every target.
- **Chosen:** a separate crate with one pinned dependency, a hand-written generator, a pinned nightly and a pinned cargo-fuzz.

## Consequences

- **Positive:** the main crate's dependency list stays empty, and the fuzz tree is short and fully reviewed. The generator also runs in `cargo test` on stable, MSRV and wasm.
- **Negative:** the nightly pin needs bumping by hand, and CI installs cargo-fuzz from source (about 2 minutes).
- **Neutral:** the 24-hour pre-release run (DEC-010) uses the same targets and flags, with a longer time.

## Validation

The gate self-test shows the fuzz gate red eight ways, each next to a passing control: a panic, an allocation over the limit, a memory ratio above the bound, a single allocation over the ceiling, the ceiling not passed to `memory_bound`, a change to `fuzz/Cargo.lock` during the gate, the corpus directories given in the wrong order, and a failed write round trip (SPEC-011). The `memory_bound` bin takes its single-allocation ceiling from the same number as `-malloc_limit_mb` (SPEC-013), and asserts that the largest single allocation on the 65,536-byte worst cases stays at or under it, so the fuzz limit cannot sit below what the parser legitimately allocates. Revisit when `libfuzzer-sys` releases 0.5 or the pinned nightly stops building.

## References

- Related decisions: DEC-001 (licence policy), DEC-003 (no `unsafe` in the library), DEC-010 (fuzzing budgets), DEC-012 (gates and their self-test)
- Related specs: SPEC-010
