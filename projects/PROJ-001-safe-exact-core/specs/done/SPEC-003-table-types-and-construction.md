---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-003
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, approved]  # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-001
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-003, DEC-004, DEC-006, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, numeric-contract-operations, zero-runtime-dependencies, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-001, SPEC-002]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-001]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-001's <capability>". Optional; null is acceptable.
value_link: "Advances STAGE-001's delivery of the public table types that fixtures, oracles and every later stage build on."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 6000000
  sessions:
    - cycle: design
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-02
      notes: "main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-009
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 5523044
      estimated_usd: 1.36
      duration_minutes: 5
      recorded_at: 2026-12-02
      notes: "tokens_total summed from the build subagent transcript through the final report (42 unique message ids, each counted once at its largest output); matches the verify reviewer's re-sum. duration_minutes is a 5-minute estimate of the build span. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-aa6f33b60597a31c8 (each message.id once): input 83, output 43,321, cache write 5m 157,223 / 1h 0, cache read 5,322,417."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 3181158
      estimated_usd: 0.83
      duration_minutes: 3
      recorded_at: 2026-12-02
      notes: "Rework after verify round 1. Re-summed by the round 2 reviewer from the complete builder transcript: messages 43 to 61, 19 unique ids, each counted once at its largest output, through the delivered report (about 2.5 minutes). Corrects the earlier floor of 320,622, which counted two messages. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-aa6f33b60597a31c8 (each message.id once): input 40, output 9,925, cache write 5m 173,320 / 1h 0, cache read 2,997,873."
    - cycle: verify
      handoff: HANDOFF-010
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3652660
      estimated_usd: 1.93
      duration_minutes: 5
      recorded_at: 2026-12-02
      notes: "tokens_total is a FLOOR: summed from the verify subagent transcript (27 unique message ids; input 53, cache creation 141503, cache read 2900588, output 20918) before the records commit and final report. Build re-sum for the architect: 5523044 tokens (recorded floor 2908217). Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a1c257d158ff37ce2 (each message.id once): input 61, output 24,839, cache write 5m 147,567 / 1h 0, cache read 3,480,193. tokens_total re-summed from the full transcript: was 3,063,062 (a floor)."
    - cycle: verify
      handoff: HANDOFF-011
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 1921237
      estimated_usd: 1.19
      duration_minutes: 5
      recorded_at: 2026-12-02
      notes: "Re-summed by the orchestrator from the reviewer transcript (subagents/agent-a7b8049f1f960ba87.jsonl) after the records commit: 21 unique message ids, each counted once at its largest output. The reviewer's own figure was a 1,700,000 floor. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a7b8049f1f960ba87 (each message.id once): input 43, output 15,337, cache write 5m 103,716 / 1h 0, cache read 1,802,141. tokens_total re-summed from the full transcript: was 1,815,751 (a floor)."
    - cycle: ship
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "main-loop, not separately metered"
  totals:
    tokens_total: 14278099
    estimated_usd: 5.31
    session_count: 6
shipped_at: 2026-12-03
---

# SPEC-003: Table types and construction

## Context

The parser, the evaluators and the corpus all need validated table types. The corpus generates its tier-1 fixtures with `identity` and `bake`; the parser produces tables through `from_table`; evaluation relies on every entry and bound being finite so that it needs no defensive branches. DEC-004 fixes the invariants (private fields, validating constructors, typed errors) and leaves the exact public visibility to this spec. DEC-006 fixes the `bake` node-coordinate formula. DEC-003 and the panic lints apply: nothing here may panic on any input.

The crate has no public items yet (`src/lib.rs` is the skeleton from SPEC-001). This spec adds the first ones, and no dependency.

## Goal

`Domain`, `Lut1d` and `Lut3d` exist with validating constructors (`identity`, `bake`, `from_table`), accessors for size, domain and table, and the construction errors `DomainError`, `SizeError` and `TableError` in `src/error.rs`. Non-finite entries, inverted or non-finite domains and out-of-range sizes are rejected with typed errors. Every type is `Send + Sync`. A table that exists is valid, and `bake` produces the node coordinates DEC-006 specifies, bit for bit.

## Verified at design time (AGENTS.md section 12 probe)

Run on 2026-12-02 with a scratch Rust program on the host toolchain (rustc 1.100.1); the bit patterns below are measured, not computed by hand. The build agent re-derives none of them but must reproduce them in the tests.

- **Node coordinate formula.** `lo + (hi - lo) * (k as f32 / (n - 1) as f32)` with the end nodes pinned (k = 0 gives `lo`, k = n - 1 gives `hi`) is DEC-006's rule. The pin is not cosmetic: for the domain [-0.7, 0.9] and n = 5 the unpinned formula gives `0x3F666665` at the last node while `hi` is `0x3F666666`. The pinned nodes for that domain are `0xBF333333`, `0xBE99999A`, `0x3DCCCCC8`, `0x3EFFFFFE`, `0x3F666666` (k = 0 to 4); `0x3DCCCCC8` and `0x3EFFFFFE` are the unpinned results and are what the middle nodes must be.
- **Other fixed values.** For the unit domain, n = 7, k = 1 gives `0x3E2AAAAB` (1/6); n = 17, k = 5 gives `0x3EA00000`; n = 3, k = 1 gives `0x3F000000`. For the domain [-1, 1], n = 3, k = 1 gives `0x00000000` (zero, positive sign).
- **Domain span overflow.** `f32::MAX - (-f32::MAX)` is infinity, so a domain with finite bounds can still have a non-finite span, which would make the evaluation divisor infinite. `Domain::new` rejects it (`DomainError::SpanNotFinite`).
- **Largest table.** A 256-point 3D table is 256^3 = 16,777,216 entries, 201,326,592 bytes of `f32`. A 65,536-point 1D table is 786,432 bytes.
- **`core::error::Error`.** It compiles in a `#![no_std]` library on both the host toolchain and the pinned MSRV toolchain (1.90.0), so the error types implement it without the `std` feature.

## Inputs

- **Files to read:** `AGENTS.md`; `decisions/DEC-003-*.md`, `DEC-004-*.md`, `DEC-006-*.md`, `DEC-011-*.md`, `DEC-012-*.md`; `docs/data-model.md` and `docs/api-contract.md` (the invariants table and the surface table you update); `src/lib.rs`; `Cargo.toml` and `clippy.toml` (the lints that apply); `tests/platform_canary.rs` (test style); the brief's "API sketch" and "Numeric contract" sections (the sketch shows the shape; where this spec differs, this spec wins).
- **External sources:** none. Nothing here depends on a published algorithm or format fact beyond DEC-006, so no provenance row is added.

## Outputs

- **Files created:**
  - `src/error.rs`: `DomainError`, `SizeError`, `TableError` (below).
  - `src/model/mod.rs`, `src/model/domain.rs`, `src/model/lut1d.rs`, `src/model/lut3d.rs` (the paths DEC-004 names). `src/lib.rs` re-exports `Domain`, `Lut1d`, `Lut3d` and the three error types at the crate root, and its crate documentation drops "no public items yet".
  - `tests/table_types.rs`: the tests below. Standard library only.
- **Files modified:**
  - `docs/api-contract.md` and `docs/data-model.md`: record the surface below and where it differs from the brief's sketch.
- **Public surface (exact):**
  - `Domain` (`Clone, Copy, Debug, PartialEq`; `Default` is `UNIT`): `const UNIT` (lo `[0,0,0]`, hi `[1,1,1]`); `fn new(lo: [f32; 3], hi: [f32; 3]) -> Result<Domain, DomainError>`; `fn lo(&self) -> [f32; 3]`; `fn hi(&self) -> [f32; 3]`.
  - `Lut3d` (`Clone, Debug, PartialEq`): `const MIN_SIZE: u16 = 2`, `const MAX_SIZE: u16 = 256`; `fn identity(size: u16) -> Result<Lut3d, SizeError>` (domain `UNIT`); `fn bake(size: u16, domain: Domain, f: impl FnMut([f32; 3]) -> [f32; 3]) -> Result<Lut3d, TableError>`; `fn from_table(size: u16, domain: Domain, rgb: Box<[[f32; 3]]>) -> Result<Lut3d, TableError>`; `fn size(&self) -> u16`; `fn domain(&self) -> Domain`; `fn table(&self) -> &[[f32; 3]]`; `fn into_table(self) -> Box<[[f32; 3]]>`.
  - `Lut1d` (same derives): `const MIN_SIZE: u32 = 2`, `const MAX_SIZE: u32 = 65_536`; the same six functions with `size: u32`; one table entry per node holds the three channel values; `bake` passes the node coordinate of channel `c` in component `c`.
  - Errors, all `#[non_exhaustive]`, `Debug, Clone, PartialEq, Eq`, `Display` (one line, no trailing newline) and `core::error::Error`:
    - `DomainError::{NonFinite { channel: u8 }, Inverted { channel: u8 }, SpanNotFinite { channel: u8 }}`; `channel` is 0, 1, 2 for red, green, blue.
    - `SizeError::OutOfRange { size: u32, min: u32, max: u32 }`.
    - `TableError::{Size(SizeError), Length { expected: usize, found: usize }, NonFinite { index: usize, channel: u8 }}`, with `From<SizeError> for TableError`. `index` counts table entries (not floats).
- **Deviations from the brief's sketch**, all deliberate: `bake` returns `TableError` (the closure can produce non-finite values, which the invariant forbids); `Domain` is built by `Domain::new`, not by a struct literal; `Lut1d` sizes are `u32` because 65,536 does not fit `u16`; `into_table` and the size constants are added.
- **Behaviour (the rules the tests pin):**
  - *Order of checks.* `Domain::new`: channels 0, 1, 2 in turn; within a channel, non-finite (lo or hi) first, then `lo >= hi` (`Inverted`, so equal bounds are rejected), then a non-finite span `hi - lo`; the first violation is returned. `from_table`: size, then length, then the first non-finite entry in table order (lowest index, then lowest channel). `bake`: size first; then each node in table order, stopping at the first non-finite closure result.
  - *Table order.* Red varies fastest: `index = r + N*g + N*N*b`. `bake` calls the closure in that order, once per node, and never after an error. For `Lut1d`, node `k` is index `k`.
  - *Node coordinates* are DEC-006's formula per channel, computed from that channel's `lo` and `hi`, with `k = 0` and `k = N - 1` set exactly to `lo` and `hi`.
  - *Values are never clamped.* Entries below 0 or above 1, `-0.0` and subnormals are accepted and stored bit for bit.
  - *No allocation before the size check.* Allocation failure for a valid size is not reported (it aborts, as for any `Vec`); callers who must bound memory lower the size they accept (the parser's `max_3d_size` does this).
- **No new flags**, no `unsafe`, no dependency, no `std` use.

## Acceptance Criteria

- [ ] The public surface above exists with those exact signatures, and `cargo doc` has no missing-docs warnings for it.
- [ ] `Domain::new` rejects every case in the table below with the named error and channel, and `Domain::UNIT` is valid.
- [ ] `identity`, `bake` and `from_table` reject sizes outside [2, 256] (3D) and [2, 65 536] (1D) with `SizeError::OutOfRange` carrying size, min and max, before any allocation; sizes 2 and the maximum are accepted.
- [ ] `from_table` rejects a wrong length with `Length`, and the first NaN or infinite entry with `NonFinite { index, channel }`, in the order of checks above; it accepts negative, above-one, `-0.0` and subnormal values unchanged.
- [ ] `bake` produces the DEC-006 node coordinates bit for bit (the probed bit patterns), calls the closure in red-fastest order, and stops at the first non-finite result without calling it again.
- [ ] `identity(n)` equals `bake(n, UNIT, |c| c)`, and `Lut3d::identity(2)` has the table `[[0,0,0],[1,0,0],[0,1,0],[1,1,0],[0,0,1],[1,0,1],[0,1,1],[1,1,1]]`.
- [ ] `Domain`, `Lut1d`, `Lut3d` and the three error types are `Send + Sync` (compile-time assertion), and the errors coerce to `&dyn core::error::Error`.
- [ ] `cargo test --locked` passes on the host, on the MSRV toolchain and under wasmtime (`wasm32-wasip1`), and `just gates` and `just gates-selftest` still pass (clippy with the panic lints denied, `no_std` on `thumbv7m-none-eabi`, zero dependencies).
- [ ] `docs/api-contract.md` and `docs/data-model.md` describe the surface and the deviations; everything committed is public-friendly (DEC-011).

`Domain::new` cases, each must return exactly the named error:

| lo | hi | Result |
|---|---|---|
| `[0,0,0]` | `[1,1,1]` | `Ok` |
| `[NaN,0,0]` | `[1,1,1]` | `NonFinite { channel: 0 }` |
| `[0,0,0]` | `[1,inf,1]` | `NonFinite { channel: 1 }` |
| `[0,0,-inf]` | `[1,1,1]` | `NonFinite { channel: 2 }` |
| `[0,0.5,0]` | `[1,0.5,1]` | `Inverted { channel: 1 }` (equal bounds) |
| `[0,0,2]` | `[1,1,1]` | `Inverted { channel: 2 }` |
| `[NaN,0,0]` | `[-1,1,1]` | `NonFinite { channel: 0 }` (non-finite wins over inverted) |
| `[inf,0,0]` | `[1,1,1]` | `NonFinite { channel: 0 }` (non-finite wins over inverted; `NaN >= -1` is false, so the NaN row cannot show this) |
| `[1,-f32::MAX,0]` | `[0,f32::MAX,1]` | `Inverted { channel: 0 }` (first channel wins) |
| `[0,-f32::MAX,0]` | `[1,f32::MAX,1]` | `SpanNotFinite { channel: 1 }` |

## Failing Tests

Written during design; the build agent writes `tests/table_types.rs` first, watches it fail to compile (the types do not exist), then builds. Each rejection test asserts the exact error value, not just `is_err()`, so a case cannot pass for the wrong reason (the lesson of SPEC-001 and SPEC-002 verify).

- **`tests/table_types.rs`**
  - `"domain_cases_table"`: every row of the table above.
  - `"domain_default_is_unit"`.
  - `"size_bounds_3d"`: sizes 0, 1, 257 and 65 535 give `OutOfRange { size, min: 2, max: 256 }` from `identity`, `bake` (closure never called) and `from_table`; size 2 is accepted; size 256 is accepted by `identity` (one allocation of 201 MB; if it takes more than a few seconds in debug, mark only that line `#[ignore]` with the reason and say so in the handback).
  - `"size_bounds_1d"`: sizes 0, 1 and 65 537 give `OutOfRange { size, min: 2, max: 65536 }`; 2 and 65 536 are accepted.
  - `"identity_layout_red_fastest"`: the size-2 table above; `identity(3)` entry 1 is `[0.5,0,0]`, entry 3 is `[0,0.5,0]`, entry 9 is `[0,0,0.5]`.
  - `"identity_node_bits"`: size 7 entry 1 channel 0 has bits `0x3E2AAAAB`; size 17 entry 5 has `0x3EA00000`.
  - `"bake_pins_end_nodes"`: `Lut1d::bake(5, Domain::new([-0.7;3],[0.9;3]), |c| c)` has channel-0 bits `[0xBF333333, 0xBE99999A, 0x3DCCCCC8, 0x3EFFFFFE, 0x3F666666]` (the last is `hi`, not the unpinned `0x3F666665`).
  - `"bake_uses_per_channel_domain"`: domain lo `[0,-1,2]`, hi `[1,1,4]`, size 3 identity-closure: entry 1 of `Lut1d` is `[0.5, 0.0, 3.0]`; the first and last 3D nodes are exactly `lo` and `hi`.
  - `"bake_call_order_and_count"`: a size-2 `Lut3d::bake` with a recording closure sees the eight inputs in red-fastest order, once each.
  - `"bake_gamma_square"`: `Lut1d::bake(5, UNIT, |c| [c[0]*c[0], c[1]*c[1], c[2]*c[2]])` equals `[0, 0.0625, 0.25, 0.5625, 1]` per channel (all exact in `f32`).
  - `"bake_stops_at_first_non_finite"`: a closure returning NaN in channel 1 on its fifth call gives `NonFinite { index: 4, channel: 1 }`, and the closure was called exactly five times; infinity is rejected the same way.
  - `"from_table_accepts_and_preserves"`: a valid 8-entry table containing `-5.0`, `1e30`, `-0.0` and a subnormal is stored bit for bit; `table()` and `into_table()` return it; `size()` and `domain()` agree.
  - `"from_table_rejections_and_order"`: length 7 for size 2 gives `Length { expected: 8, found: 7 }`; empty gives `Length { expected: 8, found: 0 }`; size 1 with a wrong-length table gives `Size`, not `Length`; a wrong length with a NaN inside gives `Length`; two bad entries report the lower index; a bad channel 2 and a bad channel 0 in the same entry report channel 0.
  - `"identity_equals_bake_identity"`: for sizes 2, 3, 7, 17, 33 and 65, `Lut3d::identity(n) == Lut3d::bake(n, UNIT, |c| c)`, and the same for `Lut1d`.
  - `"send_sync_and_error_traits"`: a `const fn assert_send_sync::<T>()` for all six types; each error coerces to `&dyn core::error::Error`.
  - `"display_is_one_line"`: every error's `Display` has no `\n`, is not empty, and contains the numbers it reports (for example `257`, `2` and `256` for a 3D size error).
  - `"clone_and_eq"`: a clone of each table compares equal, and tables with one differing bit compare unequal.

Adversarial check for the build agent to run and report (not a committed test): remove the end-node pin and confirm `bake_pins_end_nodes` fails; remove the non-finite check in `from_table` and confirm `from_table_rejections_and_order` fails. Say in the handback that both went red and were restored.

## Non-Goals

- No `Cube`, `Body`, `Encoding`, `Dialect`, parsing, writing or evaluation (STAGE-002 and STAGE-003).
- No GPU export and no encoding metadata.
- No in-place mutation API and no `with_table` helper (DEC-004 leaves it for a later spec if a user needs it).
- No `get(r, g, b)` accessor; callers index with the documented layout.
- No error for allocation failure.
- No change to `ParseOptions` (it does not exist yet).
- No dependency, no `unsafe`, no `std`-only code.

## Notes for the Implementer

- Lints are deny-level for indexing, `unwrap`, `expect`, `panic` and unchecked arithmetic. Use `checked_mul`, `get`, iterators, `chunks_exact` and `u32`/`usize` conversions with `try_from` or `From`; the size cap (256) makes overflow impossible, but the lint cannot know that, so write the arithmetic so it is visibly safe.
- `f32::floor`, `round`, `trunc` and `mul_add` are unavailable and not wanted. The node formula uses only `+`, `-`, `*` and `/`; convert `k` and `n - 1` with `as f32` (or `f32::from` where lossless) and keep the exact operation order, because the last bit depends on it.
- Reject a non-finite entry with `f32::is_finite`; do not rely on comparisons or NaN payloads.
- Keep the check order exactly as written; the tests pin it.
- Document each public item (`#![deny(missing_docs)]` is not set, but the acceptance criterion asks for no warnings from `cargo doc`).
- Test style: no dependencies; tests may use `assert_eq!` and indexing (clippy allows them in tests).
- If anything here is ambiguous or a probed bit pattern does not reproduce, stop and ask; do not adjust the expectation.
- Branch `feat/spec-003-table-types`, one PR, description from `just pr-body SPEC-003 build`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback and the two verify rounds; edit if you disagree.*

1. **What would I do differently next time?**
   — At design, ask for each rule "which input separates this from the nearest wrong rule?" and probe that input, not just a typical one. Round 1 found four mutations that survived (check order, operation order, a `Display` needle, a domain-blind `PartialEq`), and each survived because the test input could not tell the right rule from a wrong one. The probe fixed the bit patterns but not ones that distinguish `(hi - lo) * (k / (n - 1))` from `(hi - lo) * k / (n - 1)`.

2. **Does any template, constraint, or decision need updating?**
   — Recorded as signals, not edited now: (a) a cost taken live during a turn is a floor and came out about ten times low for the rework turn (320,622 against 3,181,158); the rule is to re-sum from the complete transcript after the turn, never mid-turn; (b) `cost.totals.estimated_usd` reads `0.00` beside sessions whose cost is unknown, which looks free. The one-writer cost rule from SPEC-002 worked: the builder left `cost.sessions` alone and `handback-sync` wrote the build and verify entries without a duplicate.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. The `identity` length-overflow branch (a 16-bit `usize`, which no supported target has) returns `OutOfRange` with an in-range size and is unreachable; leave it unless a 16-bit target is ever added. Next in the stage is SPEC-004, which does not depend on this spec's code.

4. **Where was the worst defect caught?** — verify (test gaps, found by mutation; and a rework cost figure that was ten times low).

5. **What can a user do now that they couldn't before?**
   — none; this spec delivers the validated `Domain`, `Lut1d` and `Lut3d` types and their typed errors, with no user-visible behaviour until the parser and evaluators build on them.
