---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-001
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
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
  decisions: [DEC-001, DEC-002, DEC-003, DEC-009, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [zero-runtime-dependencies, no-unsafe-no-panics, license-policy, oracles-shown-red, no-new-top-level-deps-without-decision, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: []                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-001's <capability>". Optional; null is acceptable.
value_link: "Infrastructure enabling STAGE-001's enforced small-and-safe rules: CI proves MSRV, no_std, wasm32 and licence policy before any numerics exist."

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
  tokens_estimate: null
  sessions:
    - cycle: design
      agent: claude-sonnet-5-5
      interface: claude-code
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-02
      notes: "main-loop design cycle, not separately metered"
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 10412069
      estimated_usd: 2.08
      duration_minutes: 14
      recorded_at: 2026-12-02
      notes: "first build round; verify re-sum per docs/cost-tracking.md: input 151, cache creation 182057, cache read 10168851, output 61010. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-ae7337f1850c250c4 (each message.id once): input 151, output 61,010, cache write 5m 182,057 / 1h 0, cache read 10,168,851."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 3758510
      estimated_usd: 1.00
      duration_minutes: 7
      recorded_at: 2026-12-02
      notes: "rework round 1 after verify punch list (items 1 to 5); coordinator re-sum of this transcript 17:46:35 to 17:53:11 UTC per docs/cost-tracking.md: input 42, cache creation 204551, cache read 3540210, output 13707 (the earlier 949202 was a delta of a live total and is withdrawn). Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-ae7337f1850c250c4 (each message.id once): input 42, output 13,707, cache write 5m 204,551 / 1h 0, cache read 3,540,210."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 4557774
      estimated_usd: 1.16
      duration_minutes: 9
      recorded_at: 2026-12-02
      notes: "rework round 2 (verify round 2 punch list plus non-blocking items), re-summed per docs/cost-tracking.md for messages after 17:53:11 UTC up to the end of that round: input 48, cache creation 227168, cache read 4314728, output 15830, 21 messages. It contains 823724 tokens for four calls at 18:19:57 to 18:20:15 (a wake-up on a background notification, no rework) and 3734050 for the rework proper (about 18:23 to 18:31). duration_minutes counts active time only: 18:23:15 to 18:31:17 plus the short wake-up, not the 26-minute idle gap before it. Replaces an earlier 3181114 / 36 minutes, which was wrong. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-ae7337f1850c250c4 (each message.id once): input 48, output 15,830, cache write 5m 227,168 / 1h 0, cache read 4,314,728."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 2616326
      estimated_usd: 0.95
      duration_minutes: 6
      recorded_at: 2026-12-02
      notes: "rework round 3 (verify round 3 punch list: cost bookkeeping and the test-fails-nostd case). Corrected at ship from the first-recorded 1,406,575, which was summed before the builder's commit, push, CI dispatch and wait and final report and so was a floor; verify round 4 re-summed the same transcript to its last message (18:53:18 UTC) as 2,616,326, one count per message.id. duration_minutes is about 6, mostly waiting on CI. The sum of the four build entries now equals the build transcript total. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-ae7337f1850c250c4 (each message.id once): input 24, output 10,874, cache write 5m 242,860 / 1h 0, cache read 2,362,568."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 5613316
      estimated_usd: 2.72
      duration_minutes: 9
      recorded_at: 2026-12-02
      notes: "transcript subagents/agent-a2c7ad45909f6722e.jsonl, deduplicated by message.id with max output per message: floor 4951042 at 17:41 UTC (input 79, cache creation 161774, cache read 4754299, output 34890; model claude-opus-5-5) plus about 0.5M for the final commit calls; re-sum after the session for the exact figure. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a2c7ad45909f6722e (each message.id once): input 87, output 40,453, cache write 5m 166,319 / 1h 0, cache read 5,406,457. tokens_total re-summed from the full transcript: was 5,450,000 (a floor)."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 4823867
      estimated_usd: 2.37
      duration_minutes: 10
      recorded_at: 2026-12-02
      notes: "verify round 2 (punch list), transcript subagents/agent-a8e99ff65123b5138.jsonl deduplicated by message.id: input 65, cache creation 151,103, cache read 3,849,813, output 26,356; taken before the commit, so a floor. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a8e99ff65123b5138 (each message.id once): input 75, output 32,214, cache write 5m 160,256 / 1h 0, cache read 4,631,322. tokens_total re-summed from the full transcript: was 4,027,337 (a floor)."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 5839159
      estimated_usd: 2.86
      duration_minutes: 11
      recorded_at: 2026-12-02
      handoff: HANDOFF-004
      notes: "verify round 3 (fresh reviewer, PR 10 at eaa816c), verdict punch-list; a floor taken just before the commit, subagents/agent-a9a07374e811180d6.jsonl deduplicated per docs/cost-tracking.md: input 81, cache creation 164076, cache read 5113195, output 38970, 41 messages. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a9a07374e811180d6 (each message.id once): input 87, output 43,231, cache write 5m 173,918 / 1h 0, cache read 5,621,923. tokens_total re-summed from the full transcript: was 5,316,322 (a floor)."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 3144768
      estimated_usd: 1.76
      duration_minutes: 3
      recorded_at: 2026-12-02
      notes: "verify round 4 (narrow) of PR 10 at 3b5bfb7, verdict approved. Own subagent transcript agent-a7e77f99daa911252, one count per message.id, largest output: input 51, cache creation 132803, cache read 2574839, output 19074, 26 messages, 2026-12-02T18:53:49.670Z to 2026-12-02T18:56:35.898Z. FLOOR: summed before the commit, so it excludes the commit call and the final report. duration_minutes is first to last counted message. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a7e77f99daa911252 (each message.id once): input 57, output 23,341, cache write 5m 139,247 / 1h 0, cache read 2,982,123. tokens_total re-summed from the full transcript: was 2,726,767 (a floor)."
    - cycle: ship
      agent: main-loop
      interface: claude-code
      basis: estimate
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-02
      notes: "main-loop, not separately metered"
  totals:
    tokens_total: 40765789
    estimated_usd: 14.90
    session_count: 10
shipped_at: 2026-12-02
---

# SPEC-001: Crate skeleton and CI gates

## Context

First spec of STAGE-001 (PROJ-001); SPEC-003 and SPEC-004 wait on it. Every later spec needs a crate to land in, and the `app.just` recipes (`build`, `test`, `lint`, `typecheck`) are still stubs. The release gate requires `no_std`, `wasm32-unknown-unknown`, MSRV and zero-runtime-dependency checks, so the jobs that enforce DEC-001 to DEC-003 must exist from the start and must be shown red (DEC-009, DEC-012).

## Goal

A publishable-in-shape (`publish = false` until the release spec) but empty `lut-rs` crate whose CI enforces the dependency, licence, MSRV, `no_std`, wasm32 and panic-lint rules. Each gate is one case of `ci/gates.sh`, and `ci/gates-selftest.sh` shows each red against a deliberate violation after a passing control.

## Verified at design time (AGENTS.md §12 probe)

Run on the author's machine against real tools, not recalled. The build agent re-checks the items marked *unprobed* first.

- **Toolchains.** rustup has `1.90.0` (the MSRV), `stable` (1.100.1 on 2026-12-02), and `nightly`. Homebrew `rustc`/`cargo` come first in `PATH`; `cargo +1.90.0` fails ("no such command") and `rustup run stable cargo build --target wasm32-unknown-unknown` failed with E0463. Putting the toolchain's own `bin` first (`PATH=~/.rustup/toolchains/<tc>/bin:$PATH`) works. In CI use rustup directly.
- **Lints on cargo 1.90.0.** With `[lints.clippy] unwrap_used, expect_used, indexing_slicing, panic, arithmetic_side_effects = "deny"` and `[lints.rust] unsafe_code = "forbid"`, `cargo clippy --all-targets -- -D warnings` passes on a clean `#![no_std]` crate and rejects each violation: `x.unwrap()` ("used `unwrap()` on an `Option` value"), `x.expect("e")`, `x[0]` ("indexing may panic"), `panic!` ("`panic` should not be present in production code"), `a + b` ("arithmetic operation that can potentially result in unexpected side-effects") and an `unsafe` block ("usage of an `unsafe` block"). `indexing`/`panic` hit the `lib test` target too, so test code needs `clippy.toml` keys `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-indexing-slicing-in-tests`, `allow-panic-in-tests` (accepted by clippy 1.90).
- **no_std floats.** Under `#![no_std]`, `x.floor()` fails to compile (E0599) on 1.90.0 and 1.99.1; so does `round`, `trunc` and `mul_add` (DEC-006).
- **Zero dependencies.** `cargo tree -e normal --prefix none` on a crate with an empty `[dependencies]` prints exactly one line, `lut-rs v0.0.0 (<path>)`; adding a path dependency under `[dependencies]` adds a second line.
- **cargo-deny 0.19.9.** `cargo deny check licenses bans sources` passes a clean crate with an allow-list of `MIT`, `Apache-2.0`, `BSD-3-Clause` (unused allowances only warn, silenced by `unused-allowed-license = "allow"`). Changing the root package licence to `GPL-3.0-only` exits 4; a GPL-3.0 path crate under `[dependencies]` exits 4. A GPL-3.0 path crate under `[dev-dependencies]` exits 0 (not flagged), and `lut-cube` 0.3.1 as a normal or dev dependency also exits 0 with no `clarify` entry. DEC-001 and the question `dev-dependency-licence-coverage` record this.
- **MSRV.** With `rust-version = "1.99"` cargo 1.90.0 refuses to build ("requires rustc 1.99").
- **wasm32-unknown-unknown.** Builds a `#![no_std]` crate on stable 1.100.1 with the target installed.
- **Float canary.** In IEEE f32, `0.1f32 + 0.2f32` has bits `0x3E99999A`.
- **Unprobed.** `wasm32-wasip1` and `thumbv7m-none-eabi` are not installed locally and wasmtime is not on the machine, so running tests under wasmtime (DEC-012) and the `no_std` bare-metal check are first verified in CI; GitHub Action commit SHAs are looked up at build time.

## Inputs

- **Files to read:** `AGENTS.md` (sections 5, 6, 11), `decisions/DEC-001`, `DEC-002`, `DEC-003`, `DEC-009`, `DEC-012`, `docs/license-policy.md` (cargo-deny worked example), `guidance/toolchain-brief.md`, `guidance/constraints.yaml`, `.github/workflows/ci.yml` (keep the existing `cost-data` job exactly as is), `app.just` and `justfile` (recipe names).
- **External tools:** rustup toolchains `1.90.0` and `stable`; targets `wasm32-unknown-unknown`, `wasm32-wasip1`, `thumbv7m-none-eabi`; `cargo-deny` 0.19.x; `wasmtime` (CI only).

## Outputs

- **Files created:**
  - `Cargo.toml`: package `lut-rs`, version `0.0.0`, `publish = false`, edition `2024`, `rust-version = "1.90"`, `license = "MIT OR Apache-2.0"`, description, `repository`, empty `[dependencies]`, `[features] default = []` and `std = []`, `[lints.rust] unsafe_code = "forbid"`, and `[lints.clippy]` with the five deny lints plus `cast_possible_truncation`, `cast_sign_loss` and `cast_possible_wrap` at `warn` (so `-D warnings` turns an unexplained cast into a failure that needs a reasoned `#[allow]`).
  - `Cargo.lock` (committed; every CI cargo call uses `--locked`).
  - `src/lib.rs`: `#![no_std]`, `#![forbid(unsafe_code)]`, `extern crate alloc;`, `#[cfg(feature = "std")] extern crate std;`, crate-level docs stating the zero-dependency, `no_std + alloc` and numeric-contract-pending status. No public items.
  - `rust-toolchain.toml`: channel `stable`, components `rustfmt` and `clippy`, targets `wasm32-unknown-unknown`.
  - `clippy.toml` with the four `allow-*-in-tests` keys.
  - `deny.toml`: `[graph] all-features = true`; `[licenses]` allow-list from `docs/license-policy.md`, `confidence-threshold = 0.9`, `unused-allowed-license = "allow"`; `[bans] multiple-versions = "deny"`, `wildcards = "deny"`; `[sources]` unknown registry and git denied. No `clarify` entries.
  - `ci/gates.sh`: one POSIX `sh` script with cases `fmt`, `clippy`, `test`, `msrv`, `nostd`, `wasm-build`, `wasm-test`, `deny`, `zero-deps`; each prints what it ran and exits non-zero on failure.
  - `ci/gates-selftest.sh`: for each case, a passing control then a deliberate violation applied to a temporary copy; see Failing Tests.
  - `tests/crate_metadata.rs`, `tests/platform_canary.rs`.
- **Files modified:**
  - `app.just`: `install`, `build`, `test`, `lint`, `typecheck` call cargo and `ci/gates.sh`; `dev` prints that a library has no dev server and points at `just test`; new `gates` (all gates), `gates-selftest` and `deny` recipes.
  - `.github/workflows/ci.yml`: add one job per gate calling `./ci/gates.sh <gate>`, a `gates-selftest` job with `REQUIRE_ALL=1`, `permissions: contents: read`, third-party actions pinned by full commit SHA with the version in a comment. Leave `cost-data` untouched.
  - `AGENTS.md` section 6: replace the target-commands note with the real recipe names.
- **Gate commands (the contract for `ci/gates.sh`):**
  - `fmt`: `cargo fmt --check`.
  - `clippy`: `cargo clippy --locked --all-targets -- -D warnings`.
  - `test`: `cargo test --locked` and `cargo test --locked --no-default-features` and `--features std`.
  - `msrv`: assert `rustc --version` starts with `rustc 1.90.0`, then `cargo build --locked` and `cargo test --locked` on that toolchain.
  - `nostd`: `cargo check --locked --no-default-features --target thumbv7m-none-eabi`.
  - `wasm-build`: `cargo build --locked --target wasm32-unknown-unknown --release`.
  - `wasm-test`: `cargo test --locked --target wasm32-wasip1` with `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime`.
  - `deny`: `cargo deny check licenses bans sources`.
  - `zero-deps`: `cargo tree --locked --all-features --target all -e normal --prefix none` must print exactly one line starting `lut-rs ` (so an optional or target-specific dependency cannot hide).
- **New flags / options:** `REQUIRE_ALL=1` makes the self-test fail instead of skip when a tool or target is absent (default: unset, skip with a printed `SKIP` line).

## Acceptance Criteria

- [x] `Cargo.toml` declares edition 2024, `rust-version = "1.90"`, `license = "MIT OR Apache-2.0"`, an empty `[dependencies]`, `publish = false`, and features `default = []`, `std = []`.
- [x] `src/lib.rs` is `#![no_std]` with `#![forbid(unsafe_code)]`; the `std` feature only adds `extern crate std`.
- [x] `./ci/gates.sh <gate>` passes on a clean checkout for every gate on a machine with the tools, and CI runs each as its own job.
- [x] Every violation listed under Failing Tests makes its gate fail, and its control passes; `just gates-selftest` is green, and in CI with `REQUIRE_ALL=1` no case is skipped.
- [x] The `msrv` gate fails if the running compiler is not exactly 1.90.0.
- [x] `zero-deps` passes with an empty `[dependencies]` and fails with any normal dependency.
- [x] `deny` fails for a disallowed root licence; whether it also covers dev-dependencies is determined and recorded (the answer, and any configuration needed, goes in `deny.toml` comments and in the answered question `dev-dependency-licence-coverage`).
- [x] The wasm32 test canary runs under wasmtime on `wasm32-wasip1` in CI and passes on host, MSRV and wasm32; changing its expected bits fails it.
- [x] `just build`, `just test`, `just lint` and `just typecheck` run and pass locally; `just --list` shows `gates`, `gates-selftest`, `deny`.
- [x] `ci.yml` keeps the `cost-data` job unchanged, scopes `permissions: contents: read`, pins every third-party action by full commit SHA, and passes `--locked` to cargo.
- [x] DEC-012's confidence is revisited: if wasmtime or wasip1 fail the probe, supersede it with a new DEC rather than editing silently.

## Failing Tests

Written first; they fail until the corresponding gate and files exist.

- **`ci/gates-selftest.sh`** (case id: violation applied to a temporary copy of the repo, gate expected to fail)
  - `lint-unsafe`: add `unsafe { core::hint::unreachable_unchecked() }` to `src/lib.rs` — `clippy` fails.
  - `lint-unwrap`: `pub fn f(x: Option<u32>) -> u32 { x.unwrap() }` — `clippy` fails.
  - `lint-expect`: same with `.expect("e")` — `clippy` fails.
  - `lint-indexing`: `pub fn f(x: &[u32]) -> u32 { x[0] }` — `clippy` fails.
  - `lint-panic`: `pub fn f() { panic!("p") }` — `clippy` fails.
  - `lint-arithmetic`: `pub fn f(a: u32, b: u32) -> u32 { a + b }` — `clippy` fails.
  - `format`: an unformatted function body — `fmt` fails.
  - `zero-deps`: a path dependency under `[dependencies]` on a tiny crate created in the temporary copy — `zero-deps` fails. `zero-deps-optional` (the same crate as `optional = true`) and `zero-deps-target` (under `[target.'cfg(target_arch = "wasm32")'.dependencies]`) also fail it.
  - `lint-cast`: `pub fn f(x: u32) -> u8 { x as u8 }` — `clippy` fails (a warn-level lint, so only `-D warnings` makes it fail).
  - `test-fails`: a `tests/` file with `assert_eq!(1, 2)` — `test` fails; `test-fails-std`: the same behind `#[cfg(feature = "std")]`, so only the gate's `--features std` run can fail on it.
  - `lint-tests-target`: a non-test helper `fn sum(a: u32, b: u32) -> u32 { a + b }` in a `tests/` file — `clippy` fails, which only happens under `--all-targets` (`#[test]` functions are exempt from the arithmetic lint).
  - `licence`: `license = "GPL-3.0-only"` in `Cargo.toml` — `deny` fails.
  - `msrv`: `rust-version = "1.99"` — `msrv` fails.
  - `nostd`: an unconditional `extern crate std;` in `src/lib.rs` — `nostd` fails with E0463 on `thumbv7m-none-eabi` (the host accepts it, so the case also proves the gate checks bare metal).
  - `wasm-build`: `#[cfg(all(target_arch = "wasm32", target_os = "unknown"))] compile_error!("x");` — `wasm-build` fails (pinned to the browser target; wasm32-wasip1 does not trip it).
  - `wasm-test`: change the expected bits in `tests/platform_canary.rs` — `wasm-test` fails.
  - `test-fails-nostd`: the mirror image, a failing test behind `#[cfg(not(feature = "std"))]`, so only the gate's default and `--no-default-features` runs can fail on it.
  - `msrv-wrong-compiler`: `MSRV_TOOLCHAIN=stable` — `msrv` fails with `expected rustc 1.90.0`.
  - There are 21 cases. Each case first runs its gate on the unmodified copy and requires exit 0 (the control), runs in a directory with a neutral name (`case-<n>`), and must fail with the gate's own message (for `zero-deps`, `expected exactly one line`), so a pattern cannot match a path. Cases whose tool or target is missing print `SKIP <case>` unless `REQUIRE_ALL=1`, in which case they fail.
- **`tests/crate_metadata.rs`**
  - `license_is_dual` — asserts `env!("CARGO_PKG_LICENSE") == "MIT OR Apache-2.0"`.
  - `msrv_is_1_90` — asserts `env!("CARGO_PKG_RUST_VERSION") == "1.90"`.
- **`tests/platform_canary.rs`**
  - `f32_sum_bits_are_identical_everywhere` — asserts `(core::hint::black_box(0.1f32) + core::hint::black_box(0.2f32)).to_bits() == 0x3E99_999A`.
  - `f32_division_bits_are_identical_everywhere` — asserts `(core::hint::black_box(1.0f32) / core::hint::black_box(3.0f32)).to_bits() == 0x3EAA_AAAB`.

## Non-Goals

- No library functionality: types, parsing and evaluation belong to later specs.
- No dev-dependencies; the self-test and canary use only the standard toolchain, `sh` and the tools the CI jobs install.
- No fuzz, benchmark or oracle jobs (they ship with the specs that add that code).
- No `clarify` entry for any crate (none is needed until a crate that needs one is added).
- No publishing: `publish = false` stays until the release spec.

## Notes for the Implementer

- Probe first: confirm `wasm32-wasip1`, `thumbv7m-none-eabi` and wasmtime work in CI before building the self-test around them, and tell the architect at once if they do not (DEC-012 is at 0.7 for that reason).
- On the author's machine put the toolchain's `bin` first in `PATH`; do not rely on `cargo +toolchain`.
- Resolve GitHub Action commit SHAs by looking them up at build time; do not copy a SHA from memory.
- Keep `ci/*.sh` POSIX `sh`, with no `head` pipelines under `set -e -o pipefail`-style shells and no bashisms; capture command output to a variable before inspecting it.
- The self-test must copy the repository without `.git` and `target/` and delete the copy on exit.
- Public-friendly content: file comments and docs describe the crate generically (DEC-011).

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the four verify rounds; edit if you disagree.*

1. **What would I do differently next time?**
   — Make the self-test prove each gate red for the right reason in the first build prompt, with a control per case; three of the four verify rounds were about gates that failed for a wrong reason or were never shown red. Also close the cost ledger after the final commit, not before: two build entries were floors and had to be re-summed twice.

2. **Does any template, constraint, or decision need updating?**
   — Yes, three, recorded as signals rather than edited now: (a) the build and verify prompt templates should say "sum cost after the last commit, or label it a floor"; (b) the `deny` gate does not cover dev-dependencies (cargo-deny 0.19.9), so a manifest check is needed before the first dev-dependency; (c) DEC-012 confidence is 0.7 and can be raised now that the wasm32-wasip1 and thumbv7m jobs have run green.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. The manifest-copy dev-dependency check is a small addition to the `deny` gate, to land with the first spec that adds a dev-dependency (SPEC-004 or SPEC-005); pinning the `cost-data` checkout by SHA is a chore.

4. **Where was the worst defect caught?** — verify

5. **What can a user do now that they couldn't before?**
   — none; this spec delivers the crate skeleton and CI gates, each shown red by 21 self-test cases, with no user-visible behaviour until SPEC-003 onward.
