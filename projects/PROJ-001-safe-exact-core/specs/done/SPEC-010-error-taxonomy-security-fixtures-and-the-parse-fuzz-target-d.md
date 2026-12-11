---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-010
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: XL            # stamped at ship: what it ACTUALLY took, same scale.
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
  stage: STAGE-002
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-001, DEC-003, DEC-005, DEC-009, DEC-010, DEC-011, DEC-012, DEC-014]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, no-new-top-level-deps-without-decision, test-before-implementation, oracles-shown-red, public-friendly-content]
  related_specs: [SPEC-007, SPEC-008, SPEC-009, SPEC-011]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-009]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-002's <capability>". Optional; null is acceptable.
value_link: "untrusted .cube bytes cannot panic the parser or make it allocate beyond a stated bound, shown by fuzzing in CI, security fixtures and a measured memory bound"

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
  tokens_estimate: 35000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "orchestrator session (design, DEC-014, handoff, build prompt, design probe), main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-033
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 48492696
      estimated_usd: 7.52
      duration_minutes: 200
      recorded_at: 2026-12-04
      notes: "First build turn, re-summed by the orchestrator from the complete build subagent transcript (162 messages, each message.id counted once at its largest output), replacing the 43,969,194 floor. Rework 1 is the next session. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a1d74fc46b31a94fe (each message.id once): input 326, output 168,740, cache write 5m 415,009 / 1h 0, cache read 47,908,621."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 18990531
      estimated_usd: 3.47
      duration_minutes: 22
      recorded_at: 2026-12-04
      notes: "Rework 1 after verify round 1 (42 messages in this turn, split at the SendMessage resume, from the complete builder transcript), replacing the 17,080,972 floor the builder reported. Fuzz malloc limit to 2 MiB with a single-allocation check; check harness split and shown red. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a1d74fc46b31a94fe (each message.id once): input 86, output 42,769, cache write 5m 477,548 / 1h 0, cache read 18,470,128."
    - cycle: verify
      handoff: HANDOFF-034
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 18208512
      estimated_usd: 7.34
      duration_minutes: 150
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (98 messages, each message.id counted once at its largest output), replacing the 16,697,758 floor. Verdict punch list at f60edce: 2 items (fuzz malloc limit below the memory bound; check harness not shown red end to end). Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a09aeb88d720cc04a (each message.id once): input 204, output 66,925, cache write 5m 492,757 / 1h 0, cache read 17,648,626."
    - cycle: verify
      handoff: HANDOFF-035
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 9576180
      estimated_usd: 4.62
      duration_minutes: 21
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (69 messages, each message.id counted once at its largest output), replacing the 6,845,637 floor. Verdict approved at 4e26f2e; 4 single-allocation-check mutants accepted residue. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-aa35d7890cb35d0db (each message.id once): input 146, output 49,314, cache write 5m 357,983 / 1h 0, cache read 9,168,737."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 95267919
    estimated_usd: 22.95
    session_count: 6
shipped_at: 2026-12-04
---


# SPEC-010: Error taxonomy, security fixtures and the `parse` fuzz target (DEC-010)

## Context

SPEC-007 to SPEC-009 shipped the reader. `parse` reads both dialects in both modes, every outcome comes from one rule table, and all 62 tier-1 files match the manifest. Three things remain before the reader meets STAGE-002's safety criterion ("no input makes `parse` panic or allocate more than the configured limits allow; the security fixtures pass, and the `parse` fuzz target runs 10 minutes clean in CI"):

1. **The error taxonomy.** Each error and warning kind exists, but nothing pins its `Display` text, and nothing states which position rule each kind follows. No test shows that every reported position lies inside the input.
2. **Security fixtures.** The brief's "Security" list (huge and overflowing sizes, row counts, conflicting sizes, NaN and infinity, overlong lines, non-ASCII bytes, truncated files) is covered piecemeal across `tests/parse.rs` and `tests/parse_core.rs`. Nothing collects it, and nothing measures memory.
3. **Fuzzing.** No `fuzz/` crate exists. DEC-010 puts it in a separate crate, 10 minutes per target in CI, seeded from the corpus, with a structure-aware generator next to raw bytes.

Three items were carried into this spec:
- From SPEC-008: whether header comments and unknown keywords need a count limit.
- From SPEC-009: whether a shaper plus a 3D table needs a combined size limit.
- From SPEC-007: the final error wording.

## Goal

**Fuzz targets and gate.** Two `parse` fuzz targets, on raw bytes and on structure-aware generated files, run in a `fuzz` CI gate under the limits DEC-014 records. The gate is shown red three ways.

**Taxonomy and fixtures.** Every error and warning kind has pinned `Display` text and a documented position rule. A property check over the corpus, the generator and the fuzzer shows four things:
- every position lies inside the input;
- strict acceptance implies lenient acceptance of the same `Cube`;
- a strict warning means lenient mode is silent;
- peak heap stays within a measured bound per input byte, plus the declared table.

## Verified at design time (AGENTS.md section 12 probe)

Probed on 2026-12-04 on the host (macOS arm64) in a scratch copy of `main` at `36e5134`. Nothing from the probe is committed.

- **Toolchain.** `cargo-fuzz` 0.13.2 and `nightly` are installed; `rustc +nightly-2026-07-11 -vV` prints `rustc 1.99.0-nightly (375b1431b 2026-07-10)` (the `nightly` toolchain on the design host was `be8e82435 2026-07-11`). `cargo +nightly fuzz init -t parse` makes `fuzz/Cargo.toml` with `libfuzzer-sys = "0.4"`, which resolves to 0.4.13. The target built in 5.3 s.
- **Dependencies.** The full tree of the fuzz crate and its licences, read with `cargo metadata`, are listed in DEC-014. `libfuzzer-sys` is `(MIT OR Apache-2.0) AND NCSA`, and NCSA is not on `deny.toml`'s allow-list. DEC-014 accepts it for the fuzz crate only.
- **A clean run.** A `parse` target, both modes, asserting `line >= 1 && column >= 1`, seeded with `tests/corpus/tier1`:
  - flags: `-max_total_time=60 -max_len=65536 -malloc_limit_mb=1`;
  - result: 2,068,269 runs in 61 s (about 34k per second), coverage 1289, exit 0, peak RSS 722 MB (the in-memory corpus).
- **Red cases.** An environment hook in the target: `LUT_RS_FUZZ_FAULT=panic` panics on every input, and `LUT_RS_FUZZ_FAULT=alloc` allocates 2 MiB.
  - `panic`: `cargo fuzz run` exits 1, with `==ERROR: libFuzzer: deadly signal`.
  - `alloc`: exits 1, with `==ERROR: libFuzzer: out-of-memory (malloc(2097152))`.
  - cargo-fuzz builds with AddressSanitizer, debug assertions and overflow checks by default.
- **Peak heap per input byte.** Measured with a counting global allocator in the fuzz crate, default options, about 1 MiB of input each, followed by a valid 2-point table:

| Input | Peak heap / input bytes |
|---|---|
| `#` comment lines (`#\n` × 512 Ki) | 12.0 |
| unknown keywords (`A\n` × 512 Ki, lenient) | 24.5 |
| blank lines | 0.0 |
| extra rows after a full table | 0.0 |
| `LUT_3D_SIZE 65` then 1 MiB of rows | 2.0 |
| `LUT_1D_SIZE 65536`, short | 0.7 |

  Header metadata is the only part that grows faster than the table, and it is linear in the input. Unknown keywords cost the most, and only in lenient mode.

## Inputs

- **Files to read:**
  - **Decisions:** DEC-010 (fuzzing budgets), DEC-014 (the fuzz crate, written with this design), DEC-001 and `docs/license-policy.md`, DEC-003, DEC-005, DEC-009, DEC-012 (gates and their self-test).
  - **Brief:** `docs/brief/lut-rs-technical-brief.md`, the "Security" section.
  - **Shipped specs:** SPEC-008 and SPEC-009 in `specs/done/` (the error positions).
- **Related code paths:**
  - `src/parse/diag.rs` (every kind and its `Display`), `src/parse/reader.rs`, `src/parse/lines.rs`;
  - `tests/parse_core.rs`, `tests/parse.rs`, `tests/corpus.rs`;
  - `ci/gates.sh`, `ci/gates-selftest.sh`, `.github/workflows/ci.yml`, `app.just`, `.gitignore`, `guidance/toolchain-brief.md`.

## Outputs

- **Files created:**
  - `fuzz/Cargo.toml`, `fuzz/Cargo.lock`: package `lut-rs-fuzz`, `publish = false`, edition 2024. Dependencies are `lut-rs` (path `..`) and `libfuzzer-sys = "=0.4.13"`. Bins: `parse`, `parse_structured`, `memory_bound`.
  - `fuzz/src/check.rs`: the property check (below). It is std-only and plain Rust, and it is shared by path with the main tests.
  - `fuzz/src/generate.rs`: the structure-aware generator (below). It reads a byte slice through a small cursor and uses no `arbitrary`.
  - `fuzz/fuzz_targets/parse.rs`: runs `check` on the raw bytes.
  - `fuzz/fuzz_targets/parse_structured.rs`: runs `check` on `generate(bytes)`.
  - `fuzz/src/bin/memory_bound.rs` (or `fuzz/memory_bound.rs` with a `[[bin]]` entry): the memory check (below).
  - `tests/properties.rs` (main crate): runs `check` on every tier-1 file's bytes (`include_bytes!`, so it runs under wasmtime) and on 2,000 generated files from fixed seeds. It brings in `../fuzz/src/check.rs` and `../fuzz/src/generate.rs` with `#[path]`.
  - `tests/security.rs` (main crate, literal inputs): the brief's list (below).
- **Files modified:**
  - `ci/gates.sh`: a `fuzz` gate. It is not part of `all`, because it takes 20 minutes.
  - `ci/gates-selftest.sh`: the fuzz control and its three red cases, plus the gate's prerequisites.
  - `.github/workflows/ci.yml`: a `fuzz` job, and the self-test job's extra installs.
  - `app.just`: `just fuzz` runs `./ci/gates.sh fuzz`.
  - `.gitignore`: `fuzz/target/`, `fuzz/corpus/`, `fuzz/artifacts/`, `fuzz/coverage/`.
  - `src/parse/diag.rs`: one `Display` text changes (below).
  - `tests/parse_core.rs`: the pinned `Display` table.
  - `docs/api-contract.md`: the error table and the memory bound.
  - `guidance/toolchain-brief.md`: the fuzz toolchain facts.
  - `decisions/INDEX.md`: regenerated.
- **Public surface:** no new items. One `Display` string changes. `ParseOptions` is unchanged.
- **No dependency in the main crate, and no `unsafe` in it.** The only `unsafe` is the counting allocator in `fuzz/`'s `memory_bound` bin (DEC-014).

## Behaviour

### The property check (`fuzz/src/check.rs`)

`pub fn check(src: &[u8])` parses `src` in lenient and strict mode with default options, and panics if any property fails. The fuzzer turns a panic into a crash; the tests turn it into a failure. Each property follows from a rule already shipped; the check does not add rules.

- **P1 Positions are inside the input.** For every error and every warning, `line >= 1` and `column >= 1`. Split `src` into lines exactly as the scanner does:
  - the terminators are LF, CRLF and a lone CR;
  - a BOM at byte 0 is removed before line 1's columns are counted;
  - a final line without a terminator is a line;
  - an empty input has no lines.
  Let `n` be the number of lines. Then `line <= n + 1`. If `line <= n`, `column <= len(line) + 1`, where `len` excludes the terminator. If `line == n + 1`, `column == 1`. This holds for every position the reader reports, including `LineTooLong` at column 251, the "just past the end" positions, and the end-of-input position.
- **P2 Strict acceptance implies the same lenient result.** If strict gives `Ok(s)`, then lenient gives `Ok(l)` with `l.warnings` empty, and `l.cube == s.cube` bitwise: every table entry and domain bound is compared by `to_bits`, and every other field by `==`.
  - **Why it holds:** in the rule table, every rule that is silent or warns in strict mode is silent in lenient mode; `BlankLine` is the only rule that warns in strict mode.
  - **Corollary:** strict warnings are only ever `BlankLine`.
- **P3 A lenient error implies a strict error.** If lenient gives `Err`, strict gives `Err` too. The positions may differ, because strict can stop earlier.
- **P4 Warnings are deduplicated.** In either mode, no two warnings share a kind.
- **P5 The model is consistent.** For an `Ok` cube:
  - `Body::Shaped` implies `Dialect::Resolve`;
  - `Dialect::Adobe` implies `video_range == VideoRange::default()`;
  - each table's length equals its size (for 3D, the size cubed);
  - every table entry and domain bound is finite.
- **P6 Parsing is deterministic.** Parsing the same bytes twice gives equal results.

### The generator (`fuzz/src/generate.rs`)

`pub fn generate(bytes: &[u8]) -> Vec<u8>` turns any byte slice into a `.cube`-shaped file. A small `Cursor` takes one byte per choice; when the slice runs out, every later choice is 0. Choices, in this order:

1. **BOM:** optional.
2. **Header lines:** 0 to 8 of them, each chosen from:
   - a known keyword (all nine, each in upper, lower or mixed case);
   - `TITLE`, in each shape of SPEC-008's `TITLE` table;
   - an unknown keyword;
   - a comment, possibly indented;
   - a blank line.
   A keyword gets 0 to 4 value tokens.
3. **Value tokens:** drawn from a fixed menu:
   - the number edge cases: `0`, `1`, `-0`, `+1`, `5.`, `.5`, `007`, `1e37`, `1.1e37`, `1e-50`, `nan`, `inf`, `0x1`, `1e`;
   - the size values `1`, `2`, `3`, `17`, `65`, `66`, `256`, `257`, `4294967296`;
   - one random short digit string.
4. **Data rows:** the generator works out the row count the header declares (0 if it cannot), then emits that count plus or minus 0 to 2 rows. Each row has 2 to 4 tokens from the same menu. Sizes above 3 are capped at 3 rows' worth for 3D (27) and 8 for 1D, so a generated file stays under about 4 KiB.
5. **Scattered events:** occasionally a keyword after the data, a trailing comment, a line padded past 250 bytes, or a non-ASCII byte.
6. **Terminators:** each line ends in LF, CRLF or a lone CR. The file's final terminator may be missing.

Every branch must be reachable. The main-crate test also records how often each choice was taken over its 2,000 seeds, and fails if any choice was never taken.

### The fuzz targets

```rust
fuzz_target!(|data: &[u8]| { fault(); check(data) });                 // parse
fuzz_target!(|data: &[u8]| { fault(); check(&generate(data)) });       // parse_structured
```

`fault()` is the gate's test-only hook. It reads `LUT_RS_FUZZ_FAULT` once:
- `panic`: panics;
- `alloc`: allocates and keeps 4 MiB (over the 2 MiB limit; the legitimate worst case within `-max_len` is 1.5 MiB);
- anything else: does nothing.

It exists only in `fuzz/fuzz_targets/`; `check` and `generate` never read the environment.

### The memory bound (`memory_bound` bin)

A counting `#[global_allocator]` tracks current and peak heap. The bin parses six inputs in lenient mode with default options:
- the six rows of the design-time table;
- one input of 512 Ki unknown keywords, parsed in strict mode (it errors at the first one).

For each input it asserts that peak heap ≤ `RATIO × input length + table bytes`. `table bytes` is 12 × the declared rows the parse allocates. `RATIO` is 32 by default and can be overridden with `LUT_RS_MEMORY_RATIO`, which is the red case's hook. It prints each ratio and exits 1 on any breach, naming the input. It also tracks the largest single allocation and asserts it is under 2 MiB (the `-malloc_limit_mb=2` of the fuzz flags) on four 65,536-byte worst cases (`-max_len`), in both modes: 32,768 unknown-keyword lines (1,572,864 bytes, the `extra` list, the largest), 32,768 comment lines (786,432), and 3D and 1D rows to the end (about 131,000). `LUT_RS_SINGLE_ALLOC_LIMIT` (bytes) overrides the ceiling, which is a red case. The bound written into `docs/api-contract.md` is:

> `parse` allocates at most 32 bytes per input byte for the header and warnings, plus the table it builds. The table holds at most `max_3d_size³` (and `max_1d_size`) rows, and never more than the input has room for.

### The `fuzz` gate (`ci/gates.sh fuzz`)

- **Toolchain:** `FUZZ_TOOLCHAIN` (default `nightly-2026-07-11`) and `cargo-fuzz` 0.13.2. The gate checks `cargo fuzz --version` and fails on another version.
- **Per target** (`parse`, then `parse_structured`):
  1. `mkdir -p fuzz/corpus/<target>`;
  2. `cargo +$FUZZ_TOOLCHAIN fuzz run <target> fuzz/corpus/<target> tests/corpus/tier1 -- -max_total_time=$FUZZ_SECONDS -max_len=65536 -malloc_limit_mb=2 -rss_limit_mb=2048 -print_final_stats=1`.
  `FUZZ_SECONDS` defaults to 600.
- **Then the memory bound:** `cargo +$FUZZ_TOOLCHAIN run --manifest-path fuzz/Cargo.toml --release --bin memory_bound`.
- **Last, the lock check:** `fuzz/Cargo.lock` must be byte-identical to its content before the gate ran. The gate compares a checksum taken first, so a dependency drift fails the gate.
- **Not in `all`:** the gate is a case of `run_gate` but not in `GATES`, so `ci/gates.sh all` and `just gates` stay fast. The usage line lists it. `just fuzz` runs it.

### The gate self-test (`ci/gates-selftest.sh`)

- **Prerequisites:** `missing_prereq fuzz` reports the toolchain or `cargo-fuzz` when either is absent. That gives `SKIP` locally and a failure under `REQUIRE_ALL=1`.
- **The four cases.** Each runs with `FUZZ_SECONDS=10`; the control must pass and each red case must fail for the stated reason:

| Case | Environment | Expected |
|---|---|---|
| control | none | pass |
| `fuzz-panic` | `LUT_RS_FUZZ_FAULT=panic` | fail, with output containing `deadly signal` |
| `fuzz-alloc` | `LUT_RS_FUZZ_FAULT=alloc` | fail, with output containing `out-of-memory (malloc(` |
| `fuzz-memory` | `LUT_RS_MEMORY_RATIO=1` | fail, with output containing the `memory_bound` breach message |

### CI (`.github/workflows/ci.yml`)

- **The `fuzz` job:** `ubuntu-latest`, `timeout-minutes: 40`.
  - Installs `nightly-2026-07-11` (`rustup toolchain install nightly-2026-07-11 --profile minimal`).
  - Installs `cargo-fuzz` 0.13.2 (`cargo install cargo-fuzz --version 0.13.2 --locked`).
  - Runs `./ci/gates.sh fuzz`.
  - On failure, uploads `fuzz/artifacts/` as an artifact.
- **The `gates-selftest` job** gains the same two installs.
- **Pinning:** actions stay pinned by SHA, as the workflow already does.

### Error taxonomy

**Wording.** The `Display` texts stay as they are, with one change. `DialectMix` becomes `DOMAIN_* mixed with Resolve keywords or a shaper`; today's text names only the Resolve keywords, but both sizes also make a mix (SPEC-009). The test `display_text_is_pinned` asserts the exact full line of one value of every kind:
- every `NumberError`;
- every `WarningKind`, as a `Warning` at (2, 3);
- every `ParseErrorKind`, as a `ParseError` at (2, 3), with `Strict(Bom)` standing for all `Strict(_)`.

Any later wording change has to edit that table on purpose.

**The table in `docs/api-contract.md`.** One row per kind, with the condition, the modes, and the position rule. The rows come from the shipped specs (SPEC-007 to SPEC-009), and the builder copies each position rule from them, not from the code. For example:
- `RowCount`: too many, at the first extra row; too few, at the value token of the size keyword whose table is short.
- `MissingSize`: at the first data row, or at the end-of-input position.
- `BadDomain`: at the channel's token on the later `DOMAIN_*` line, or at the `hi` token of an input range.

The brief's kind list maps onto the shipped names, and the table says so:

| Brief | Shipped |
|---|---|
| `BadKeyword` | `UnknownKeyword` (warning), or `Strict(UnknownKeyword)` |
| `DomainInverted` | `BadDomain` |
| `ConflictingSize` | none: two sizes make a shaper, and a repeat is `RepeatedKeyword` |

### Decisions carried in, settled here

1. **No count limit on header comments or unknown keywords.** The measured cost is linear: at most 24.5 bytes per input byte, and only in lenient mode for unknown keywords. A caller that accepts untrusted input already bounds the input size. The bound is documented and enforced by `memory_bound`, not limited by a new option. `ParseOptions` keeps its three fields.
2. **No combined limit for a shaper plus a 3D table.** Each table is bounded by its own limit, and the reserve is bounded by the input. The api-contract states the worst case: `max_1d_size + max_3d_size³` rows, which is 340,161 rows, about 4.1 MB at the defaults (the 3D table alone is 3.3 MB).

## Nearest wrong behaviour, per item

- **P1 positions:**
  - the line split with LF only, so a CR file reports line 1;
  - the BOM counted in line 1's columns;
  - `n + 1` not allowed, so a real end-of-input position fails;
  - `column <= len` instead of `len + 1`, so "just past the end" fails;
  - a final unterminated line not counted.
  Each is a wrong checker that either rejects a correct parser or accepts a wrong one. Test both directions: the corpus passes, and a parser result with a deliberately wrong position fails the check. Feed `check`'s position function a synthetic `ParseError`.
- **P2:**
  - compared with `==` on floats, so `-0.0 == 0.0` slips through;
  - lenient warnings not required to be empty;
  - only the body compared, not the title, comments, extra, dialect and `video_range`.
- **P3:** implemented as "strict error implies lenient error". That direction is false: `+5` errors in strict mode only.
- **Generator:**
  - a choice that is never reachable;
  - a row count not tied to the declared size, so nearly every generated file is a `RowCount` error and the deep paths are never reached.
  The coverage test catches both.
- **Gate:**
  - the run without `-malloc_limit_mb=2`, so the alloc red case passes;
  - the corpus directory order swapped, so new units would be written into `tests/corpus/tier1`;
  - the lock check after the run compared with itself;
  - `FUZZ_SECONDS` ignored.
- **Memory bound:**
  - the table bytes left out, so the 65-size input breaches;
  - the bound applied to the final heap instead of the peak;
  - the ratio fixed instead of reading the override, so the red case cannot fail.
- **Taxonomy:**
  - a `Display` with a trailing newline;
  - the `Strict(_)` text not naming the warning;
  - the api-contract table drifting from the code. Add a test that every `ParseErrorKind` and `WarningKind` name appears in `docs/api-contract.md`'s table, by reading the file on the host only.

## Acceptance Criteria

- [ ] **Fuzz crate.** `fuzz/` builds with the pinned toolchain. Its dependencies are exactly those in DEC-014, and `fuzz/Cargo.lock` is committed. Both targets run 10 minutes clean in the `fuzz` CI job, and `memory_bound` passes.
- [ ] **Gate self-test.** It shows the fuzz gate red three ways, with their reasons, next to a passing control. Under `REQUIRE_ALL=1` in CI nothing is skipped.
- [ ] **Properties.** `tests/properties.rs` runs `check` on every tier-1 file and on 2,000 generated files, on the host, MSRV and wasmtime. Every generator choice is taken at least once.
- [ ] **Nearest wrong behaviour.** Each item fails a test, or is recorded as equivalent.
- [ ] **Security fixtures.** `tests/security.rs` covers each line of the brief's "Security" list with exact expected results.
- [ ] **Taxonomy.** `display_text_is_pinned` pins every kind. The api-contract table has one row per kind, and a host-only test checks every kind name appears in it. The `DialectMix` text changes as specified.
- [ ] **Docs.** `docs/api-contract.md` states the memory bound and the shaper worst case. `guidance/toolchain-brief.md` names the fuzz toolchain, the flags and `just fuzz`.
- [ ] **No dependency or `unsafe` in the main crate.** The `zero-deps` and `deny` gates stay green. `cargo test --locked` passes on the host, MSRV 1.90 and wasmtime. `just gates`, `just fuzz` (locally with `FUZZ_SECONDS=60`) and `just validate` pass.

## Failing Tests

Written before build and watched failing first.

### `tests/properties.rs` (host, MSRV, wasmtime)

- `corpus_satisfies_properties`: `check` on every tier-1 file's bytes. Embed them with `include_bytes!`, and check the list against the manifest's file column, which is embedded with `include_str!`.
- `generated_files_satisfy_properties`: `check(&generate(seed_bytes(i)))` for `i` in 0..2000, where `seed_bytes` is a fixed xorshift stream of 512 bytes per seed.
- `generator_reaches_every_choice`: the counters above, with every one nonzero.
- `position_check_rejects_wrong_positions`: the P1 function returns an error for each of these synthetic positions on a 3-line input:
  - `(0, 1)` and `(1, 0)`;
  - line 5, which is beyond `n + 1`;
  - line 2 at column `len + 2`;
  - line `n + 1` at column 2.
  It accepts these:
  - `(n + 1, 1)`;
  - line 1 at column `len + 1`;
  - after a BOM, line 1 at column `len_without_bom + 1`.
  For a lone-CR input it counts lines exactly as the scanner does.
- `strict_ok_implies_lenient_same_cube`: on `number_negative_zero.cube` and `blank_lines.cube` explicitly (strict warns `BlankLine`, lenient is silent), plus the comparison by bits.
- `lenient_error_implies_strict_error_not_conversely`: `+5` in a row errors in strict mode only, and the check accepts it.

### `tests/security.rs` (literal inputs; host, MSRV, wasmtime)

One test per line of the brief's list, each asserting exact results:
- `huge_sizes`: `LUT_3D_SIZE 1024` and `LUT_3D_SIZE 4194304` give `SizeOutOfRange` at `(1, 13)`, by default and with `max_3d_size: 256`. `LUT_1D_SIZE 4294967296` gives `SizeOutOfRange { size: 4294967296, min: 2, max: 65536 }`.
- `overflowing_size_cubed`: with `max_3d_size: 256`, `LUT_3D_SIZE 256` plus one row gives `RowCount { 16777216, 1 }` at the size token. With both sizes at their maxima and no rows, it gives `RowCount { 16842752, 0 }` (65536 + 16777216).
- `row_counts`: more and fewer rows than declared, for 1D, 3D and shaped files.
- `conflicting_and_repeated_sizes`: `LUT_3D_SIZE` twice, and `LUT_1D_SIZE` twice, give `RepeatedKeyword`. Both sizes give a shaper (accept). Both sizes plus `DOMAIN_*` give `DialectMix`.
- `nan_inf_and_out_of_range`: `nan`, `-nan`, `inf`, `-inf`, `infinity`, `1e38`, `-1e38` and `3.5e38` in a row each give the exact `BadNumber`.
- `index_feeding_values`: values far outside [0, 1] (`-1e37`, `1e37`) are kept bit for bit. This is the reader's part of the brief's item; the evaluation side is STAGE-003's.
- `overlong_lines`: a 1 MiB comment line, a 1 MiB data token of zeros, and a 1 MiB keyword line, in both modes, with exact results.
- `non_ascii_bytes`: each byte 0x80 to 0xFF placed in a data row gives `NonAscii` at its column, in both modes.
- `truncated_files`: every prefix of `shaper_ranges.cube` and of `identity_2.cube` (bytes embedded), in both modes, passes `check` (P1 to P6). The full file parses. Every prefix that ends just after a row, short of the last row, gives `RowCount` with `found` equal to the rows it keeps, at the position SPEC-009 gives for too few rows.

### Other tests

- `tests/parse_core.rs`:
  - `display_text_is_pinned` (above) replaces nothing; `display_is_one_line` stays.
  - `api_contract_lists_every_kind` is host-only (`#[cfg(not(target_os = "wasi"))]`) and reads `docs/api-contract.md`.
- **Gate self-test:** the four fuzz cases.

### Shown red

- **The gate self-test:** the three fuzz red cases.
- **The position check:** `position_check_rejects_wrong_positions`.
- **The builder's own mutants:** each "Nearest wrong behaviour" item, listed in the handback with the test that killed it.

## Verify plan (for the first verify round)

Run every family as one mutant family in round 1:
- P1 to P6, including the wrong-checker direction;
- the generator's reachability;
- each gate step (flags, order, lock check, seconds);
- the memory bound;
- the pinned texts and the api-contract table;
- the security fixtures.

Order mutants:
- the lock checksum taken after the run;
- the corpus directories swapped.

Also check:
- **Red cases by hand.** Run `./ci/gates.sh fuzz` with `FUZZ_SECONDS=30`, and the three red cases.
- **A deliberate parser fault.** Inject one into a copy, for example a column off by one in `ValueCount`, and confirm that the fuzzer or `tests/properties.rs` finds it within the 10-minute budget.

Stop rule as before: a survivor is punch-listed only if it changes what the gate, the tests or the docs would report for a real input or a real fault.

## Non-Goals

- Fuzzing parse, write and parse again (SPEC-011), and `eval` and `apply_*` (STAGE-003).
- The 24-hour pre-release fuzz run (STAGE-004's release spec).
- New reader rules or new `ParseOptions` fields. A count limit on metadata and a combined shaper limit are both declined above.
- Renaming error kinds.
- Any change to the main crate's dependencies or to `deny.toml`.

## Notes for the Implementer

- **Write the check before anything else.** Write `check.rs` and `tests/properties.rs` first, and watch `generator_reaches_every_choice` and the position test fail.
- **Keep shared code compiling on both toolchains.** `check.rs` and `generate.rs` are compiled twice: by the fuzz crate on nightly, and by the main tests on stable and MSRV 1.90. Use only stable std, with no `#![...]` attributes at the top.
- **Seed corpus directory order.** The first directory given to `cargo fuzz run` is where libFuzzer writes new inputs. It must be `fuzz/corpus/<target>`, never `tests/corpus/tier1`.
- **No `unsafe` outside the allocator.** The counting allocator is the only `unsafe`; keep it in the fuzz crate's `memory_bound` bin, with a comment pointing at DEC-014.
- **Constraints to tick in the PR:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `no-new-top-level-deps-without-decision` (DEC-014), `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-033 and its "Rework 1" section) and the two verify rounds (HANDOFF-034, HANDOFF-035); edit if you disagree.*

1. **What would I do differently next time?**
   — Check every fuzzer flag against the documented memory bound by arithmetic at design. I set `-malloc_limit_mb=1` from a 60-second probe that never grew an input far enough to trip it. Within `-max_len=65536` the parser legitimately makes one 1.5 MiB allocation (the `extra` list at 32,768 entries), so a longer run would have reported a false crash. No fuzzing was needed to find it, only multiplication. Second, I would have asked for the checker's own end-to-end red cases in the design. Seven mutants of `check.rs` survived round 1 because nothing showed `check` failing as a whole. Splitting the decision into a pure function over the parse results, with a test-only parser stand-in, made those cases cheap. I also underestimated the size: three pieces of work (taxonomy, security fixtures, fuzz crate and gate) took 95.27M tokens against a 35M estimate.

2. **Does any template, constraint, or decision need updating?**
   — DEC-014 is accepted with the user as decider, including rework 1's change to `-malloc_limit_mb=2` and the single-allocation check in its Validation. Template edits are not made here; they are recorded in `guidance/signals.yaml`:
   - New: `fuzz-limits-by-arithmetic` and `harness-red-end-to-end`, both N=1.
   - SPEC-010 evidence is added to `mutant-family-first-round`, `verify-stop-rule` and `verifier-own-worktree`.
   - The N=3 signals still wait on the user's decision to promote them into the templates.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Small follow-ups, none blocking, for SPEC-013 or a patch:
   - Change "red three ways" to four (adding `fuzz-single-alloc`) in DEC-014's Validation, `guidance/toolchain-brief.md`, the comment in `ci/gates-selftest.sh` and the spec. None of them misstates what is checked today.
   - Tie `SINGLE_ALLOC_CEILING` in `fuzz/src/bin/memory_bound.rs` to the `-malloc_limit_mb` in `ci/gates.sh`, so changing one without the other fails.
   - Make the api-contract test's error list fail on a new `ParseErrorKind`; today it is hand-written.
   The carried questions are settled here: no count limit on comments or unknown keywords, and no combined limit for a shaper plus a 3D table. Each is bounded and documented instead.

4. **Where was the worst defect caught?** — verify (a design error, the fuzz single-allocation limit below the parser's legitimate allocation, caught by verify round 1 before merge).

5. **What can a user do now that they couldn't before?**
   — Before, nothing showed that `parse` never panics or over-allocates on hostile input, and error positions and wording were unpinned. Now two fuzz targets (raw bytes and a structure-aware generator) run 10 minutes each in CI with no finding: 3.4M and 7.3M inputs on the first run. Every error and warning kind has pinned `Display` text and a position inside the input. The security fixtures pass, and peak memory is bounded and measured at no more than 24.5 bytes per input byte.
