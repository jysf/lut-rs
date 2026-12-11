---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-007
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list, punch-list, punch-list, approved]  # every verify outcome, oldest first, appended by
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
  decisions: [DEC-003, DEC-005, DEC-010, DEC-011, DEC-012]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, oracles-shown-red, public-friendly-content]
  related_specs: [SPEC-003, SPEC-005, SPEC-008]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-002's <capability>". Optional; null is acceptable.
value_link: "the line, token and number layer every parser spec in STAGE-002 builds on, with hostile sizes refused before any allocation"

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
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "orchestrator session (design, handoffs, prompts), not separately metered; ran as Sonnet 5.5 although tier_map.design is Opus"
    - cycle: build
      handoff: HANDOFF-022
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 9782508
      estimated_usd: 2.40
      duration_minutes: 11
      recorded_at: 2026-12-04
      notes: "First build turn, re-summed from the complete build subagent transcript (57 messages, each message.id counted once at its largest output), replacing the 7,365,594 floor. Reworks 1 to 4 after verify rounds 1 to 4 are recorded as separate build sessions below. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a4a08941c0b9fb6c2 (each message.id once): input 111, output 91,298, cache write 5m 223,147 / 1h 0, cache read 9,240,363. The transcript splits into the same rounds with boundaries a few messages apart (same total), so tokens_total is kept as recorded."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 4099660
      estimated_usd: 1.16
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "Rework 1 after verify round 1 (17 messages in this turn, each message.id counted once at its largest output, from the complete builder transcript). Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a4a08941c0b9fb6c2 (each message.id once): input 36, output 16,160, cache write 5m 248,553 / 1h 0, cache read 3,810,378. The transcript splits into the same rounds with boundaries a few messages apart (same total), so tokens_total is kept as recorded."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 2317591
      estimated_usd: 0.92
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "Rework 2 after verify round 2 (9 messages in this turn, from the complete builder transcript). Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a4a08941c0b9fb6c2 (each message.id once): input 20, output 6,770, cache write 5m 258,258 / 1h 0, cache read 2,042,369. The transcript splits into the same rounds with boundaries a few messages apart (same total), so tokens_total is kept as recorded."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 1861602
      estimated_usd: 0.88
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "Rework 3 after verify round 3 (7 messages in this turn, from the complete builder transcript). Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a4a08941c0b9fb6c2 (each message.id once): input 16, output 5,755, cache write 5m 266,381 / 1h 0, cache read 1,581,380. The transcript splits into the same rounds with boundaries a few messages apart (same total), so tokens_total is kept as recorded."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 1639959
      estimated_usd: 0.91
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "Rework 4 after verify round 4 (6 messages in this turn, from the complete builder transcript). Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a4a08941c0b9fb6c2 (each message.id once): input 16, output 5,675, cache write 5m 274,529 / 1h 0, cache read 1,630,105. The transcript splits into the same rounds with boundaries a few messages apart (same total), so tokens_total is kept as recorded."
    - cycle: verify
      handoff: HANDOFF-023
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 7192204
      estimated_usd: 3.23
      duration_minutes: 75
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (46 messages, each message.id counted once at its largest output), replacing the floor. Verdict punch list at a10942c. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-aad32320fc4f073f5 (each message.id once): input 95, output 43,161, cache write 5m 195,631 / 1h 0, cache read 6,953,317."
    - cycle: verify
      handoff: HANDOFF-024
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4543411
      estimated_usd: 2.24
      duration_minutes: 15
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (37 messages, each message.id counted once at its largest output), replacing the floor. Verdict punch list at 758dfac. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-ab222506fced83cd8 (each message.id once): input 77, output 29,149, cache write 5m 156,748 / 1h 0, cache read 4,357,437."
    - cycle: verify
      handoff: HANDOFF-025
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4436165
      estimated_usd: 2.10
      duration_minutes: 35
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 3 subagent transcript (38 messages, each message.id counted once at its largest output), replacing the floor. Verdict punch list at 0d415a3. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a823f18a677b23e37 (each message.id once): input 79, output 25,706, cache write 5m 148,050 / 1h 0, cache read 4,262,330."
    - cycle: verify
      handoff: HANDOFF-026
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4743397
      estimated_usd: 2.11
      duration_minutes: 10
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 4 subagent transcript (42 messages, each message.id counted once at its largest output), replacing the floor. Verdict punch list at 4f73bfe. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a01a2b1de63972c15 (each message.id once): input 101, output 23,842, cache write 5m 141,307 / 1h 0, cache read 4,578,147."
    - cycle: verify
      handoff: HANDOFF-027
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3862141
      estimated_usd: 2.47
      duration_minutes: 12
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 5 subagent transcript (36 messages, each message.id counted once at its largest output), replacing the floor. Verdict approved at 2edf4bc. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a3a457c58776e0175 (each message.id once): input 75, output 23,644, cache write 5m 256,846 / 1h 0, cache read 3,581,576."
    - cycle: ship
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-04
      notes: "orchestrator ship session, not separately metered"
  totals:
    tokens_total: 44478638
    estimated_usd: 18.42
    session_count: 12
shipped_at: 2026-12-04
---

# SPEC-007: Reader core: tokenizer, own number grammar, `ParseOptions` and size limits checked before allocation, `ParseError` and `Warning` types with line and column

## Context

STAGE-002 adds `parse` and `write`. The brief's LUT-001 was too large for one spec, so it is split: this spec builds the layer that sees bytes, lines, tokens and numbers; SPEC-008 builds the Adobe parser on top of it and constructs the `Cube`. Nothing here builds a `LUT`, a `Cube` or the public `parse` function. DEC-005 fixes the rules; the STAGE-001 corpus (`tests/corpus/tier1/MANIFEST.tsv`) holds one file per rule and is the oracle the later spec runs end to end. This spec tests the same rules at unit level.

Decided on 2026-12-04 and recorded in `guidance/questions.yaml`: the brief and DEC-005 agree on every row below (the brief's table now follows DEC-005), and the 250-byte line limit does not count the line terminator.

The rows covered here are the ones decided by looking at one line or one token: byte-order mark, line terminators, line length, non-ASCII bytes, comment shape, blank lines, padding, keyword case, number grammar, and the size limits. Rows that need file-level state (repeated keyword, keyword after data, row count against data, domain order, dialect detection, shaper) belong to SPEC-008 and SPEC-009.

## Goal

An internal `parse` module turns a `&[u8]` into a stream of classified lines and tokens with positions, converts number tokens by the crate's own grammar, and checks declared sizes with checked arithmetic before anything is allocated. The public error, warning and options types exist, are `#[non_exhaustive]` where DEC-004 says so, and have one-line `Display` output. Every outcome is decided by one rule table that mirrors the manifest's lenient and strict columns.

## Verified at design time (AGENTS.md section 12 probe)

- Probed on the host toolchain (rustc 1.99 nightly) on 2026-12-04: `str::parse::<f32>` accepts `5.`, `.5`, `+5`, `007`, `-0` (as negative zero), `nan`, `NaN`, `inf` and `infinity`; rejects `0x1p3`, `1_0` and the empty string; turns `1e99999999999` and `1e39` into infinity, `1e-50` into `0.0`, `-1e-50` into `-0.0` and `1e-40` into a subnormal; and parses `1.00000001e37` to exactly the `f32` for `1e37`. The grammar must therefore reject `nan`, `inf` and `infinity` itself, and the magnitude test must treat infinity as too large. Build re-runs this probe on the MSRV toolchain first; if any line differs, stop and ask.
- OCIO 2.6.0 disagrees with DEC-005 on 14 rows (`corpus-ocio-accept-reject`). Those are not this spec's concern; the manifest's lenient and strict columns are the contract.

## Inputs

- **Files to read:** `decisions/DEC-005-reader-dialects-grammar-limits.md` (the rules), `decisions/DEC-003-safety-and-lint-policy.md` (panic lints), `decisions/DEC-010-fuzzing-benchmarks-portability-evidence.md` (the fuzz target arrives in SPEC-010; leave room for it), `docs/brief/lut-rs-technical-brief.md` (sections "Facts from the specification" and "Reader behaviour"), `tests/corpus/tier1/MANIFEST.tsv` and `tests/corpus/README.md` (rows and file names), `src/error.rs` and `src/model/mod.rs` (style, `check_size`), `docs/api-contract.md`.
- **Related code paths:** `src/lib.rs`, `src/error.rs`, `src/model/`.

## Outputs

- **Files created:**
  - `src/parse/mod.rs`: module wiring and the re-exports below.
  - `src/parse/options.rs`: `ParseOptions`.
  - `src/parse/diag.rs`: `ParseError`, `ParseErrorKind`, `Warning`, `WarningKind`, and the `Rule` table (see Behaviour).
  - `src/parse/lines.rs`: the line scanner.
  - `src/parse/number.rs`: the number grammar and conversion.
  - `src/parse/keyword.rs`: the keyword set and case handling.
  - `src/parse/limits.rs`: the size checks.
  - Unit tests in each file under `#[cfg(test)]`, and `tests/parse_core.rs` for the public surface.
- **Files modified:** `src/lib.rs` (declare `mod parse`, re-export the public types), `docs/api-contract.md` (the new types), `tests/corpus/README.md` only if a row's wording needs a pointer to the new rule names (otherwise untouched).
- **Public surface** (all new):
  - `ParseOptions { strict: bool, max_3d_size: u16, max_1d_size: u32 }`, `Default` = `false, 65, 65536`, `Clone, Debug, PartialEq, Eq`. Fields public (brief's API sketch). `#[non_exhaustive]` is not applied so the struct literal and `..Default::default()` both work; a field added later is a major-version change, noted in the api contract.
  - `ParseError { line: u32, column: u32, kind: ParseErrorKind }` and `Warning { line: u32, column: u32, kind: WarningKind }`, both `Clone, Debug, PartialEq, Eq`, `Display` (one line, no trailing newline), and `core::error::Error` for `ParseError`. `line` and `column` are 1-based; `column` is a byte offset into the line. `line: 0, column: 0` is not used.
  - `ParseErrorKind` (`#[non_exhaustive]`): `BadNumber { reason: NumberError }`, `SizeOutOfRange { size: u64, min: u32, max: u32 }`, `TooLarge { size: u32, limit: u32 }`, `NonAscii`, `InvalidUtf8`, `LineTooLong { len: usize }`, and `Strict(WarningKind)` (a strictness error that names the lenient warning it replaces).
  - `NumberError` (`#[non_exhaustive]`): `Empty`, `BadCharacter`, `NoDigits`, `BadExponent`, `TooLarge`.
  - `WarningKind` (`#[non_exhaustive]`): `Bom`, `Crlf`, `LoneCr`, `LineTooLong`, `IndentedComment`, `TrailingComment`, `BlankLine`, `KeywordCase`, `NumberTrailingDot`, `NonAsciiText`.
- **Crate-internal items** (not public; tests reach them from inside the crate): `scan_lines`, `parse_number`, `classify_keyword`, `declared_3d_rows`, `declared_1d_rows`, the `Rule` table, the `Sink` (see Behaviour).
- **No new dependencies, no `unsafe`, no panics.** Indexing and slicing use `get`, iterators and `split` as DEC-003 requires.

## Behaviour

**One rule table.** Each decision is a `Rule` variant. `fn outcome(rule: Rule, strict: bool) -> Outcome` returns `Accept`, `Warn(WarningKind)` or `Error(ParseErrorKind)` and is the only place that knows lenient from strict. A reviewer can read the table against the manifest line by line. "Strict turns warnings into errors" is not universally true (a blank line warns in both modes; `+5` accepts silently in lenient mode and errors in strict), which is why the table is per rule and not a global switch.

| Rule | Lenient | Strict |
|---|---|---|
| leading UTF-8 BOM | strip, `Bom` | `Strict(Bom)` |
| CRLF terminator | accept, `Crlf` | `Strict(Crlf)` |
| lone CR terminator | treat as terminator, `LoneCr` | `Strict(LoneCr)` |
| line over 250 bytes (terminator not counted) | accept, `LineTooLong` | `LineTooLong { len }` |
| non-ASCII byte outside a comment or `TITLE` | `NonAscii` | `NonAscii` |
| comment line with leading space or tab | accept, `IndentedComment` | `Strict(IndentedComment)` |
| trailing comment after data | strip, `TrailingComment` | `Strict(TrailingComment)` |
| blank line | accept | accept, `BlankLine` |
| leading or trailing spaces or tabs | accept | accept |
| lowercase or mixed-case keyword | accept, `KeywordCase` | `Strict(KeywordCase)` |
| number with a leading `+` | accept | `BadNumber { BadCharacter }` |
| number with a trailing dot (`5.`) | accept, `NumberTrailingDot` | `Strict(NumberTrailingDot)` |
| valid non-ASCII in a comment | accept, `NonAsciiText` | `Strict(NonAsciiText)` |
| invalid UTF-8 in a comment | `InvalidUtf8` | `InvalidUtf8` |

**Line scanner.** `scan_lines(src, &opts, &mut sink)` yields lines in order with their 1-based number, the byte offset of the line start, the content without the terminator, and the content class: `Blank`, `Comment`, `Keyword`, `Data`. A line's terminator is LF, CRLF, or a lone CR. A BOM is removed only at byte 0 of the input. A final line without a terminator is a line. An empty input yields no lines. Classification: after removing leading spaces and tabs, empty is `Blank`; first byte `#` is `Comment` (indented if anything was removed); first byte an ASCII letter is `Keyword`; first byte a digit, `-`, `+` or `.` is `Data`; anything else is a `BadNumber { BadCharacter }` at that column (SPEC-008 decides whether a stray word is an unknown keyword; the scanner does not guess). A `#` after non-blank content is a trailing comment: the scanner strips it and reports `TrailingComment`, except on a `TITLE` line (next paragraph).

**`TITLE` lines.** On a line whose first token is the keyword `TITLE` (matched ignoring case), the rest of the line is text, not a field list. The scanner applies `check_text` to everything after the keyword token and does not strip a `#` anywhere on the line, so `TITLE "a # b"` keeps its full content and gives no `TrailingComment`. Quoting and anything after the closing quote are SPEC-008's. A keyword that merely starts with the letters (`TITLEX`) is not `TITLE`.

**Warnings are bounded.** Each `WarningKind` is reported once per input, at its first occurrence. A hostile file of a million blank lines cannot produce a million warnings. The scanner still applies the rule to every line; only the report is deduplicated. In strict mode the first strict error stops the scan.

**Positions.** `line` counts terminators seen so far plus one, so a lone CR advances the line number as well as LF and CRLF do. `column` is the byte offset of the first offending byte within the line plus one, counted after any BOM.

**Non-ASCII.** Outside a comment or the `TITLE` text, any byte at or above 0x80 is `NonAscii` at that byte's column, in both modes; so non-ASCII on any other keyword line is still `NonAscii`. Inside a comment or the text of a `TITLE` line: well-formed UTF-8 follows the table (lenient warns `NonAsciiText`, strict errors); ill-formed UTF-8 is `InvalidUtf8` in both modes; the column points at the offending byte. The helper `check_text(bytes, line, column, strict, sink)` applies these two rules and the scanner calls it for comments, trailing comments and `TITLE` text. In a comment line the text check runs before the indentation rule, so in strict mode ` # caf\xC3\xA9` reports `Strict(NonAsciiText)` at column 7, not the indentation at column 1.

**Number grammar** (`parse_number(token: &[u8], strict: bool, sink) -> Result<f32, ParseError>`): `[-|+] ( digits [. digits?] | . digits ) [ (e|E) [-|+] digits ]`, digits being ASCII `0-9`. Accepted and notable: `007` (leading zeros), `.75`, `-0` (keeps its sign bit), `1e-50` (a signed zero or subnormal by the standard conversion), `5.` (trailing dot; the row above). Rejected with a named reason: the empty token, any other character (`nan`, `inf`, `0x10`, `1,5`, a second dot, a second sign) as `BadCharacter`, a sign or dot with no digit as `NoDigits`, `e` with no digits as `BadExponent`. After validation the token is converted with `str::parse::<f32>`; a result that is infinite (the token overflows `f32`, as `1e39` and `1e99999999999` do) or whose magnitude is above `1e37` (the `f32` nearest to 10^37) is `TooLarge`. There is no separate not-finite reason: a validated token cannot be NaN. The magnitude test is on the converted value, so `1.00000001e37` which rounds to the `f32` for 1e37 is accepted. The token is validated before conversion, so a token the grammar rejects never reaches `str::parse`.

**Keywords.** `classify_keyword(token) -> (Option<Keyword>, Case)`. `Keyword` is the closed set `TITLE`, `DOMAIN_MIN`, `DOMAIN_MAX`, `LUT_1D_SIZE`, `LUT_3D_SIZE`, `LUT_1D_INPUT_RANGE`, `LUT_3D_INPUT_RANGE`, `LUT_IN_VIDEO_RANGE`, `LUT_OUT_VIDEO_RANGE`. Matching is ASCII case-insensitive; `Case::Upper` when the token is already upper case, `Case::Other` otherwise, and the caller applies the `KeywordCase` rule when it is `Other`. An unrecognised token returns `None`; SPEC-008 decides what that means.

**Size limits.** `declared_3d_rows(size: &[u8], opts) -> Result<usize, ParseError>` parses the size token (number grammar not used; plain unsigned decimal digits only, so `3.0` and `+3` are `BadNumber`), then checks: below 2 or above 256 is `SizeOutOfRange` (min 2, max 256); above `opts.max_3d_size` is `TooLarge`; then the row count `n * n * n` is computed with `checked_mul` and returned as `usize`, and the byte cost `rows * 12` is also computed with `checked_mul`; any overflow is `TooLarge`. `declared_1d_rows` does the same with range 2 to 65536 and `max_1d_size`. Nothing is allocated before these return. A size token longer than 10 digits is `SizeOutOfRange` without conversion overflow (`size: u64` in the error is saturated). Order of checks: range first, then the caller's limit.

## Acceptance Criteria

- [ ] `ParseOptions::default()` equals `{ strict: false, max_3d_size: 65, max_1d_size: 65536 }`.
- [ ] Every row of the rule table above has a unit test that feeds the minimal input in both modes and asserts the exact outcome, line and column.
- [ ] The number grammar accepts and rejects exactly as listed, with the exact `NumberError`; `-0` keeps its sign bit; `1e37` accepts and `1.1e37` is `TooLarge`; `1e-50` converts to a zero or subnormal without error.
- [ ] The conversion is shown not to depend on the host's tolerance: the tokens `nan`, `inf`, `infinity`, `NaN`, `0x1p3`, `1_0`, `١` (Arabic digit) are rejected with `BadCharacter` by the grammar itself (the standard parser accepts three of them, so a `BadCharacter` result proves the token never reached it).
- [ ] `declared_3d_rows` and `declared_1d_rows` return the counts for the boundary sizes (2, 17, 65, 256 and 2, 65536 with the limit raised), and refuse 1, 257, `u32::MAX` and a 40-digit token without allocating (a test with a counting global allocator is not possible under `forbid(unsafe_code)`; instead the functions have no allocating call path and the test asserts they return before touching the input beyond the size token).
- [ ] Each warning kind is reported once per input; a 100 000-line blank-line input yields one warning in strict mode.
- [ ] No input makes any function panic: a loop over every byte value as a one-byte input, every pair of bytes from a set of significant bytes (`\r`, `\n`, `#`, space, tab, `-`, `.`, `e`, `0x80`, `0xEF`), and a handful of generated lengths returns without panic.
- [ ] `Display` of every error and warning is one line with no trailing newline and names the line and column.
- [ ] `cargo test --locked` passes on the host and on the MSRV toolchain and under the wasm test strategy; `just gates` passes; `docs/api-contract.md` lists the new types.

## Failing Tests

Written before build and watched failing first. Test names are the contract; inputs are small literals, not corpus files (the corpus runs in SPEC-008).

- **`tests/parse_core.rs`** (public surface)
  - `"options_default"`: the defaults above.
  - `"display_is_one_line"`: for one value of each error and warning kind, `to_string()` contains no `\n` and contains the line number.
  - `"errors_are_send_sync_error"`: `ParseError` is `Send + Sync` and implements `core::error::Error`.
- **`src/parse/lines.rs`** unit tests
  - `"bom_lenient_warns_strict_errors"`, `"bom_only_at_start"` (a BOM at byte 3 is `NonAscii`).
  - `"crlf_lenient_warns_strict_errors"`, `"lone_cr_is_a_terminator"` with the next line numbered 2.
  - `"line_250_accepts"`, `"line_251_lenient_warns_strict_errors"`, `"crlf_does_not_count_toward_250"` (a 250-byte line plus CRLF accepts).
  - `"non_ascii_outside_comment_errors_both_modes"` with column.
  - `"comment_non_ascii_valid"` (lenient warn, strict error) and `"comment_invalid_utf8_errors_both_modes"`.
  - `"indented_comment"` with a space and with a tab, both modes.
  - `"trailing_comment_is_stripped"` (the data content excludes it) in lenient and strict.
  - `"blank_line_strict_warns_not_errors"`.
  - `"padding_is_free"` on keyword and data lines in both modes.
  - `"no_trailing_newline_is_a_line"`, `"empty_input_no_lines"`.
  - `"warning_once_per_kind"`: 100 000 blank lines in strict mode yield exactly one warning.
  - `"strict_stops_at_first_error"`.
  - `"title_text_valid_non_ascii"`, `"title_text_keeps_hash"`, `"title_text_invalid_utf8_errors_both_modes"`, `"title_rule_is_only_for_the_title_keyword"`: the `TITLE` rule above, with columns.
  - `"title_after_a_tab"`, `"title_text_column_counts_padding"`, `"title_hash_near_the_closing_quote"`, `"title_after_line_one"`, `"title_rule_needs_title_as_the_first_token"`, `"title_text_check_covers_text_after_a_hash"`, `"title_keyword_in_any_case"`, `"title_must_be_a_whole_token"`, `"title_as_another_keywords_value_is_not_the_keyword"`: the `TITLE` rule at the edges (tab after the keyword, padding, a `#` next to a closing quote, later lines, `TITLE` as a later token, text after a `#`, any keyword case), with exact columns.
  - `"lone_cr_after_250_bytes_only_warns_lone_cr"`, `"final_251_byte_line_without_terminator"`, `"columns_count_leading_padding"`: terminator and padding columns.
- **`src/parse/number.rs`** unit tests
  - One test per accepted and rejected form in the grammar paragraph with the exact `NumberError`, in both modes where the mode matters (`+5`, `5.`).
  - `"negative_zero_keeps_sign"` (`to_bits()` is `0x8000_0000`), `"leading_zeros"`, `"leading_dot"`.
  - `"magnitude_bound"`: `1e37` ok, `1.1e37` `TooLarge`, `1e39` and `1e99999999999` `TooLarge` (both convert to infinity).
  - `"underflow_is_not_an_error"`: `1e-50` is `+0.0` bits, `-1e-50` is `-0.0` bits, `1e-40` is a subnormal.
  - `"grammar_rejects_before_conversion"`: `nan`, `inf`, `infinity`, `0x1p3`, `1_0`, a non-ASCII digit each give `BadCharacter`.
  - `"std_parser_accepts_what_we_reject"`: asserts `"nan".parse::<f32>().is_ok()` and likewise `inf` and `infinity` on the running toolchain, so a standard-library change that makes the reason for the rule vanish is noticed.
- **`src/parse/keyword.rs`** unit tests: each keyword upper case is `Upper`; `lut_3d_size` and `Lut_3D_Size` are `Other`; `LUT_3D_SIZES` and `LUT_3D` are `None`.
- **`src/parse/limits.rs`** unit tests: the boundary and refusal cases above; `"size_token_forms"` (`17`, `017` accepted as 17; `3.0`, `+3`, `0x11`, the empty token, a 40-digit token refused); `"checked_arithmetic"` with a limit raised to 256 and 256 giving 16 777 216 rows and 201 326 592 bytes without overflow on a 32-bit `usize` (computed in `u64`, then converted with `try_from`; on a 32-bit target the conversion error is `TooLarge`).
- **Never-panic loop** in `tests/parse_core.rs` over the byte sets named in the criteria, driven through `scan_lines` and `parse_number` via a `#[doc(hidden)] pub mod __test_support` re-export that is not part of the documented surface and is listed in `docs/api-contract.md` as unstable. (If the build agent finds a cleaner way to reach crate-internal items from an integration test, it may use it and say so in the handback.)
- **Shown red:** each rule-table row has a test that fails when that row's outcome is swapped (mutate `outcome` for one rule, see exactly that rule's test fail, restore). The build handback lists the rows it mutated.

## Non-Goals

- No `Cube`, no `Body`, no `Dialect`, no `parse` function: SPEC-008 constructs them.
- No file-level rules: repeated keyword, keyword after data, row count against data, domain order, unknown keyword handling, `TITLE` quoting, dialect detection, shaper (SPEC-008 and SPEC-009).
- No fuzz target (SPEC-010) and no writer (SPEC-011).
- No `std` I/O helpers.
- No change to DEC-005; no edit to the corpus or the manifest.
- No attempt to match OpenColorIO where it disagrees (`corpus-ocio-accept-reject`).

## Notes for the Implementer

- The rule table is the point. Put the one `match` in `diag.rs`, keep every other file free of `if strict`, and have each caller name a `Rule`. The verifier will mutate rows; a rule decided in two places fails that check.
- A 250-byte limit that counts the terminator is the most likely off-by-one: test the 250 plus LF, 250 plus CRLF and 251 cases separately.
- Lone CR: a file whose only terminators are CR is one line to a naive LF splitter. The scanner must split on it and number lines accordingly.
- Do not call `str::parse::<f32>` on anything the grammar has not validated. Do not use `char::is_numeric` or `is_ascii_digit` on non-ASCII bytes without a prior ASCII check.
- Dedup of warnings is by kind, not by position. Keep the first.
- Keep `Display` text plain and stable; SPEC-010 owns the final taxonomy and may add kinds (the enums are `#[non_exhaustive]`).
- Constraints to tick in the PR: `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

---

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback and the five verify rounds; edit if you disagree.*

1. **What would I do differently next time?**
   — Settle where a token ends and which layer owns a rule when the spec is written. The spec said the scanner rejects non-ASCII outside a comment or `TITLE`, but gave the scanner no way to know it was on a `TITLE` line; round 1 found `TITLE "café"` refused, and the fix put the rule in the scanner after the fact. The same gap, "the first token ends at a space or tab", produced the neighbouring mutants of rounds 2 to 4 (a tab separator, padded columns, `#` and a quote touching the keyword, `TITLE` as another keyword's value). I also ran the orchestrator on Sonnet although the tier map says Opus for design.

2. **Does any template, constraint, or decision need updating?**
   — Recorded as signals, not edited now: (a) list every edge of a parsing rule as one mutant family in the first verify round; (b) give verify rounds a stop rule, so a survivor goes on a punch list only if it changes output on input a real file could contain; (c) a spec paragraph for a token rule should say where the token ends; (d) the orchestrator should run on the tier the tier map names for design. The brief's reader table and `guidance/questions.yaml` were updated at design for the two decisions (DEC-005 wins on the two open rows; the 250-byte limit does not count the terminator).

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Carried into SPEC-008 (section "Carried from SPEC-007"): `TITLE` quoting and the text after the closing quote; size tokens over 10 digits are refused even when small; the `TooLarge` row-count and byte-cost branch is unreachable for sizes up to 256 and untested (S07). Optional: one test for a `TITLE` line over 250 bytes (T32).

4. **Where was the worst defect caught?** — verify (round 1: `TITLE` with non-ASCII refused by the scanner, a design gap, plus five untested column and boundary rules; rounds 2 to 4: test-only gaps on the `TITLE` first-token rule, found by mutation).

5. **What can a user do now that they couldn't before?**
   — none. The reader core is internal plumbing; `parse` arrives with SPEC-008. What now exists is the line, token and number layer with every lenient and strict rule in one table, and hostile sizes refused before any allocation.
