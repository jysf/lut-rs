---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-009
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: L                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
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
  stage: STAGE-002
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-003, DEC-004, DEC-005, DEC-009, DEC-010, DEC-011, DEC-012]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, oracles-shown-red, public-friendly-content]
  related_specs: [SPEC-005, SPEC-007, SPEC-008, SPEC-010, SPEC-011]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-008]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-002's <capability>". Optional; null is acceptable.
value_link: "Resolve .cube files (input ranges, a 1D shaper before the 3D table, video-range flags) read into the same Cube, with the dialect recorded"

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
      notes: "orchestrator session (design, OCIO probe, handoff, build prompt), main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-031
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 33173185
      estimated_usd: 5.78
      duration_minutes: 33
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete build subagent transcript (119 messages, each message.id counted once at its largest output), replacing the 30,462,681 floor. No rework. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-aae09892008cc936c (each message.id once): input 238, output 154,177, cache write 5m 389,088 / 1h 0, cache read 32,629,682."
    - cycle: verify
      handoff: HANDOFF-032
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11390190
      estimated_usd: 4.31
      duration_minutes: 10
      recorded_at: 2026-12-04
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (70 messages, each message.id counted once at its largest output), replacing the 9,495,096 floor. Verdict approved at 3c3b030 in round 1; 30 mutants, 25 killed, 5 equivalent residue. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a0e3bcc1cbffa9176 (each message.id once): input 140, output 50,923, cache write 5m 213,550 / 1h 0, cache read 11,125,577."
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
    tokens_total: 44563375
    estimated_usd: 10.09
    session_count: 4
shipped_at: 2026-12-04
---


# SPEC-009: Resolve dialect and shaper: dialect detection rule, `*_INPUT_RANGE`, shaper plus 3D, video-range flags, dialect recorded, OCIO per-sample agreement

## Context

SPEC-008 shipped the public `parse` for the Adobe dialect. It refuses the four Resolve keywords (`LUT_1D_INPUT_RANGE`, `LUT_3D_INPUT_RANGE`, `LUT_IN_VIDEO_RANGE`, `LUT_OUT_VIDEO_RANGE`), and a file with both size keywords, with a temporary `ParseErrorKind::Unsupported`. Three tier-1 files (`shaper_3d`, `input_range_only`, `domain_and_range`) and one tier-2 file (`resolve_shaper_3d_17`) are listed as this spec's in `PENDING_SPEC_009`. This spec reads them.

DEC-005 fixes the detection rule. Any of the four Resolve keywords, or both size keywords, means Resolve. Otherwise the file is Adobe, whether it has `DOMAIN_*` or no dialect keyword at all. A mix of the two key sets is a lenient warning (the Resolve keywords win) and a strict error. DEC-004 fixes the model: `Body::Shaped { shaper, lut }`, plus `dialect` and `video_range` on `Cube`.

**Unverified sources.** The Resolve facts (the two input ranges, a 1D shaper before the 3D table, the video-range flags) rest on provenance row P-02, a secondary copy of the Resolve developer documentation. That row is still unverified (`resolve-official-docs`, `provenance-resolve-and-ieee-unread`). OpenColorIO 2.6.0 confirms the input ranges and the shaper (below), but it **rejects** both video-range flags. So the flags rest on the secondary copy alone. This spec reads them because DEC-005 and the brief name them; if the official documentation contradicts that, the fix is a decision change.

**Per-sample agreement with OCIO is not possible in this spec.** The stage's success criterion asks that the Resolve rows "agree with OCIO per sample within the bound the architect sets in `identity-baseline`". A per-sample comparison needs evaluation code, which arrives in STAGE-003, and a bound that `identity-baseline` has not set. This spec compares what it can compare now: OCIO's accept or reject decision for every new fixture (the manifest's `ocio` column), and the operator structure OCIO builds for each accepted Resolve fixture (input-range matrix, table lengths and order), recorded at design below. The design PR proposes rewording the stage criterion to match (decision 1 in the PR).

## Goal

`parse` reads Resolve-dialect `.cube` files into the same `Cube`, which gains three things:
- a `Body::Shaped` for a 1D shaper followed by a 3D table;
- per-table domains taken from the input ranges;
- the recorded `dialect` and `video_range`.

`Unsupported` is gone. Every tier-1 file, including eight new Resolve fixtures, gives its pinned outcome in both modes, and the pinned outcomes agree with the manifest.

## Verified at design time (AGENTS.md section 12 probe)

Probed on 2026-12-04 with the host's OpenColorIO 2.6.0 (`ociochecklut`, version printed by `-v`). The files were throwaway, built from the 2-point identity rows; the eight that become fixtures are the ones listed under "New tier-1 fixtures".

- **Input range.** `LUT_3D_INPUT_RANGE -0.5 1.5` in a 3D file: OCIO builds a matrix with scale 0.5 and offset 0.25 per channel (it maps `[-0.5, 1.5]` onto `[0, 1]`), then the 3D table. The 1D range in a 1D file does the same in front of the 1D table. One pair applies to all three channels.
- **Shaper.** With `LUT_1D_SIZE 2` and `LUT_3D_SIZE 2`, OCIO builds the 1D table from the **first** `N1` rows and the 3D table from the next `N3^3`. That holds when `LUT_3D_SIZE` comes before `LUT_1D_SIZE` too: the 1D table's maximum was the second row's value. With both ranges the order is: the 1D range matrix, the 1D table, the 3D range matrix, the 3D table. A range keyword may come before the size keyword.
- **A range for a table the file does not have** (`LUT_1D_INPUT_RANGE` in a 3D-only file, or `LUT_3D_INPUT_RANGE` in a 1D-only file): OCIO accepts the file and ignores the range (no matrix; `0.75 0.75 0.75` maps to itself).
- **Range with lo ≥ hi:** OCIO accepts an inverted range (matrix scale -0.5) and rejects equal bounds ("from_min and from_max must not be equal"). DEC-005 and the brief treat min ≥ max as an error; the inverted case is a recorded divergence.
- **A range with three values:** OCIO rejects it ("Malformed LUT_3D_INPUT_RANGE tag").
- **`LUT_IN_VIDEO_RANGE`, `LUT_OUT_VIDEO_RANGE`:** OCIO rejects both, with or without a value ("Malformed color triples"), in both of its cube readers.
- **A repeated range:** OCIO accepts it and uses the last value. The brief's "Repeated keyword: error" applies, as it does to OCIO's accepted repeated `LUT_3D_SIZE`.
- **A comment between data rows in a Resolve file:** OCIO's Resolve reader rejects it ("Comments not allowed after header"). DEC-005 and the brief's reader table have no dialect-specific comment rule; this spec adds none (decision 4 in the PR), and the divergence is recorded.
- **`DOMAIN_*` with a shaper:** OCIO rejects the file in both readers, the same as for `domain_and_range.cube`.

## Inputs

- **Files to read:**
  - `decisions/DEC-005-reader-dialects-grammar-limits.md` (detection, the mix rule), `decisions/DEC-004-public-data-model.md` (`Body::Shaped`, `dialect`, `video_range`), `decisions/DEC-003-safety-and-lint-policy.md`, `decisions/DEC-009-oracles-provenance-corpus.md`, `decisions/DEC-012-ci-gates-and-wasm-test-strategy.md`.
  - `docs/brief/lut-rs-technical-brief.md` (sections "Dialects" and "Reader behaviour").
  - The shipped SPEC-008 in `specs/done/`, its "Behaviour" section above all. This spec changes only what it names.
  - `src/parse/reader.rs`, `src/parse/diag.rs`, `src/parse/keyword.rs`, `src/model/cube.rs`.
  - `tests/parse.rs`, `tests/corpus.rs` (the generator, `PENDING_SPEC_009`, the pinned table, `check_property`), `tests/corpus/tier1/MANIFEST.tsv`, `tests/corpus/README.md`, `tests/corpus/observe_ocio.sh`.
- **Related code paths:** `src/parse/`, `src/model/`, `src/lib.rs`.

## Outputs

- **Files modified:**
  - `src/model/cube.rs`: `Body::Shaped`, `Dialect`, `VideoRange`, the new `Cube` fields and `Cube::new`.
  - `src/model/mod.rs`, `src/lib.rs`: wiring, re-exports, the crate-level status paragraph.
  - `src/parse/reader.rs`: detection, the mix rule, ranges, the shaper, the flags.
  - `src/parse/diag.rs`: the two new rule-table rows and warning kinds; `Unsupported` removed.
  - `tests/parse.rs`, `tests/parse_core.rs`, `tests/corpus.rs`.
  - `tests/corpus/tier1/`: eight new files, and the MANIFEST rows for them.
  - `tests/corpus/README.md`, `docs/api-contract.md`, `docs/data-model.md`.
- **Public surface:**
  - `Body` gains `Shaped { shaper: Lut1d, lut: Lut3d }` (still exhaustive, DEC-004).
  - `Dialect { Adobe, Resolve }`: `#[non_exhaustive]`, `Clone, Copy, Debug, PartialEq, Eq`.
  - `VideoRange { pub input: bool, pub output: bool }`: `Clone, Copy, Debug, Default, PartialEq, Eq`. It is not `#[non_exhaustive]`: the format has exactly these two flags, and callers build it with a struct literal. `Default` is both false.
  - `Cube` gains `pub dialect: Dialect` and `pub video_range: VideoRange`. `Cube::new(body)` sets `dialect` to `Resolve` for a `Shaped` body and to `Adobe` otherwise, and `video_range` to the default.
  - `WarningKind` gains `DialectMix` and `UnusedRange`.
  - `ParseErrorKind::Unsupported` is removed. The crate is unreleased (0.0.0), so this breaks nobody.
  - `Body`, `Dialect`, `VideoRange` and `Cube` stay `Send + Sync`; extend the assertion.
- **No new dependencies, no `unsafe`, no panics.** `ParseOptions` is unchanged.

## Behaviour

Everything in SPEC-008's "Behaviour" stands except where this section changes it. The token-end and rule-owner table stands unchanged. The two new rules are decided in `diag.rs`; everything else in this section belongs to `reader.rs`.

### Detection

The dialect is a fact about the header, found as the header is read:

- **Resolve:** a `LUT_1D_INPUT_RANGE`, `LUT_3D_INPUT_RANGE`, `LUT_IN_VIDEO_RANGE` or `LUT_OUT_VIDEO_RANGE` keyword was seen in the header, or both `LUT_1D_SIZE` and `LUT_3D_SIZE` were.
- **Adobe:** otherwise. That includes a file with neither `DOMAIN_*` nor any Resolve keyword. `resolve_3d_acescg_to_srgb_17.cube` and `resolve_1d_srgb_to_g22_17.cube` therefore read as Adobe; this follows DEC-005 literally and is the answer the spec gives to `corpus-resolve-3d-only-identical` (decision 3 in the PR).

A keyword after the first data row never counts: it is a keyword after data (SPEC-008), whatever it is.

### The mix rule

The Adobe key set is `DOMAIN_MIN` and `DOMAIN_MAX`. The Resolve key set is the four Resolve keywords plus "both size keywords". A file mixes the two when its header holds a keyword from each set.

- **Where it is reported:** `Rule::DialectMix` fires on the keyword line that completes the mix, at that line's keyword token. That is either:
  - a `DOMAIN_*` line when a Resolve keyword, or both sizes, were already seen; or
  - a Resolve keyword, or the second size keyword, when a `DOMAIN_*` line was already seen.
- **Outcome:** lenient warns `DialectMix`, strict errors with `Strict(DialectMix)`. The warning is reported once per input, as every warning is.
- **Resolve wins:**
  - At the end of the header a Resolve file ignores every `DOMAIN_*` value. Domain inversion is not checked on ignored values.
  - A `DOMAIN_*` line's three values are still read and converted on their line, so a bad number there is still that `BadNumber`.
  - The repeat rule still applies to `DOMAIN_*`.

### Order on a header keyword line (replaces SPEC-008's list)

1. The case rule (`check_keyword`).
2. Unknown keyword: unchanged.
3. Repeat: every known keyword, now including the four Resolve keywords, any case.
4. The mix rule (above).
5. Values, then the value count.

The four Resolve keywords are no longer refused, and neither is the second size keyword.

### Values

| Keyword | Values | Conversion |
|---|---|---|
| `LUT_1D_INPUT_RANGE`, `LUT_3D_INPUT_RANGE` | 2 (`lo hi`) | `parse_number` |
| `LUT_IN_VIDEO_RANGE`, `LUT_OUT_VIDEO_RANGE` | 0 | none |

A video-range flag with any token after it is `ValueCount { expected: 0, found }` at the first token. A range line with one or three values is `ValueCount { 2, found }`, positioned as in SPEC-008.

**A range is checked on its own line**, because nothing later can fix it. After its two values are converted, the parser calls `Domain::new([lo; 3], [hi; 3])`. An inverted or equal range becomes `Rule::DomainInverted { channel: 0 }`, kind `BadDomain { Inverted { channel: 0 } }`, positioned at the **`hi` token**. The range is checked even if the file turns out not to use it.

### End of the header (extends SPEC-008)

The checks run in this order:

1. **A size keyword was seen**, else `MissingSize`, as before.
2. **The body**, from the size keywords:
   - only `LUT_1D_SIZE`: `D1`;
   - only `LUT_3D_SIZE`: `D3`;
   - both, in either keyword order: `Shaped`.
3. **The domains:**
   - **Adobe file:** the `DOMAIN_*` pair and check, exactly as SPEC-008.
   - **Resolve file:** `DOMAIN_*` values are ignored, and each table gets its own domain:
     - a 1D table (the `D1` body or the shaper) takes `LUT_1D_INPUT_RANGE`, or `Domain::UNIT` if there is none;
     - a 3D table (the `D3` body or the `Shaped` lut) takes `LUT_3D_INPUT_RANGE`, or `UNIT`.
4. **An unused range:** a range keyword for a table the body does not have is `Rule::UnusedRange`, at that range keyword's token. Lenient warns `UnusedRange` and ignores the range; strict errors with `Strict(UnusedRange)`. That is `LUT_3D_INPUT_RANGE` with a `D1` body, or `LUT_1D_INPUT_RANGE` with a `D3` body. A `Shaped` body uses both ranges. OCIO ignores such a range silently; DEC-005 has no row for it, so this is decision 2 in the PR.
5. **`video_range`:** `input` is true if `LUT_IN_VIDEO_RANGE` was seen, and `output` if `LUT_OUT_VIDEO_RANGE` was. Metadata only.

### Data rows and the row count (extends SPEC-008)

- **The shaper's rows come first.** For a `Shaped` body the declared row count is `N1 + N3^3`, computed with `checked_add`; an overflow is `TooLarge` at the `LUT_3D_SIZE` value token, which is unreachable and untested residue. The first `N1` rows are the shaper's and the next `N3^3` are the lut's, whatever order the size keywords came in.
- **Nothing separates the two tables.** A keyword between the shaper rows and the lut rows is a keyword after data. A comment there is dropped, as any comment after the first data row is.
- **The reserve** stays `min(declared rows, remaining / 6 + 1)`, with the total as the declared rows.
- **The row count** stays one `RowCount { expected, found }`, `expected` being the total.
  - **Too many:** at the first extra row, as before.
  - **Too few:** at the value token of the size keyword whose table is incomplete. That is `LUT_1D_SIZE` if `found < N1`, otherwise `LUT_3D_SIZE`.
- **The tables:** `Lut1d::from_table(N1, shaper domain, first N1 rows)` and `Lut3d::from_table(N3, lut domain, the rest)`, with errors mapped as in SPEC-008.

### Rule table (additions to `diag.rs`)

| Rule | Lenient | Strict |
|---|---|---|
| `DialectMix` | warn `DialectMix` (Resolve wins, `DOMAIN_*` ignored) | `Strict(DialectMix)` |
| `UnusedRange` | warn `UnusedRange` (range ignored) | `Strict(UnusedRange)` |

`DomainInverted { channel }` and `RowCount` are reused unchanged.

### Nearest wrong behaviour, per rule

Each item is a mutant the builder runs before opening the PR, and the verifier lists them as families in round 1. For every "X before Y" or "checked at A, not at B" below, the test puts the two events on adjacent lines (signal `order-mutants-first-round`).

- **Detection:** a `DOMAIN_*` line making the file Adobe even with a Resolve keyword present; one size keyword alone making the file Resolve; the dialect decided from the first dialect keyword only; a keyword after data changing the dialect; `Cube::new(Shaped)` giving `Adobe`.
- **Mix rule:**
  - the mix reported at the first keyword of the pair instead of the one that completes it, in both orders;
  - "both sizes" left out of the Resolve set, so `DOMAIN_*` with a shaper is not a mix;
  - `DOMAIN_*` values applied in a Resolve file;
  - the inversion check run on ignored `DOMAIN_*` values;
  - `DOMAIN_*` values not converted in a mix;
  - the mix rule left out of the order, so it fires again on a later `DOMAIN_*` line;
  - the mix warned once per line instead of once per input.
- **Ranges:**
  - the range applied per channel from three values;
  - the 1D range applied to the 3D table, or the reverse;
  - the inverted check positioned at `lo` or at the keyword, or skipped for an unused range;
  - equal bounds accepted;
  - the range checked at the end of the header instead of on its line (an inverted range followed by a bad row reports the row);
  - a range before the size keyword ignored.
- **Unused range:**
  - silently ignored;
  - an error in lenient mode;
  - reported at the first data row instead of the range keyword;
  - a shaped file's ranges treated as unused.
- **Video-range flags:**
  - a value accepted;
  - `input` and `output` swapped;
  - a flag not making the file Resolve;
  - a flag after data setting the field.
- **Shaper:**
  - the 3D rows taken first when `LUT_3D_SIZE` precedes `LUT_1D_SIZE`;
  - `expected` taken as `N3^3` only;
  - too-few positioned always at `LUT_3D_SIZE`, or always at `LUT_1D_SIZE`, so the boundary `found == N1` comes out wrong;
  - the second size keyword still treated as a repeat;
  - the shaper's domain taken from the 3D range.
- **Removal:** any path still returning `Unsupported`; `PENDING_SPEC_009` left non-empty.

## New tier-1 fixtures

Each is a minimal file built from the 2-point identity rows (`NODES`, eight rows), generated by `reader_cases()` in `tests/corpus.rs` and blessed. Each also needs a `check_property` predicate and a manifest row. Row labels must pass `row_name_allowed`; reuse the brief's row names exactly (`brief_table_matches_row_list` pins them).

| File | Lines before the rows | Rows | Row label | Lenient | Strict | OCIO 2.6.0 |
|---|---|---|---|---|---|---|
| `shaper_3d_reversed.cube` | `LUT_3D_SIZE 2`, `LUT_1D_SIZE 2` | `0 0 0`, `1 1 1`, NODES | `1D shaper + 3D / size keywords in the other order` | accept | accept | accept |
| `shaper_ranges.cube` | `LUT_1D_SIZE 2`, `LUT_3D_SIZE 2`, `LUT_1D_INPUT_RANGE -0.5 1.5`, `LUT_3D_INPUT_RANGE 0 2` | `0 0 0`, `2 2 2`, NODES | `1D shaper + 3D / with both input ranges` | accept | accept | accept |
| `input_range_1d.cube` | `LUT_1D_SIZE 2`, `LUT_1D_INPUT_RANGE -0.5 1.5` | `0 0 0`, `1 1 1` | `` `DOMAIN_*` and `*_INPUT_RANGE` / Resolve 1D range alone `` | accept | accept | accept |
| `input_range_inverted.cube` | `LUT_3D_SIZE 2`, `LUT_3D_INPUT_RANGE 1.5 -0.5` | NODES | `min ≥ max in a domain / inverted input range` | error | error | accept |
| `input_range_unused.cube` | `LUT_3D_SIZE 2`, `LUT_1D_INPUT_RANGE -0.5 1.5` | NODES | `` `DOMAIN_*` and `*_INPUT_RANGE` / range for a table the file does not have `` | accept+warn | error | accept |
| `video_range.cube` | `LUT_3D_SIZE 2`, `LUT_IN_VIDEO_RANGE`, `LUT_OUT_VIDEO_RANGE` | NODES | `DEC-005 / dialect: video-range flags` | accept | accept | reject |
| `domain_and_shaper.cube` | `DOMAIN_MIN 0 0 0`, `DOMAIN_MAX 1 1 1`, `LUT_1D_SIZE 2`, `LUT_3D_SIZE 2` | `0 0 0`, `1 1 1`, NODES | `` `DOMAIN_*` and `*_INPUT_RANGE` / `DOMAIN_*` with a shaper `` | accept+warn | error | reject |
| `rows_shaper_short.cube` | `LUT_1D_SIZE 2`, `LUT_3D_SIZE 2` | `0 0 0`, `1 1 1`, the first seven NODES | `Row count ≠ N or N³ / shaper plus 3D, one row short` | error | error | reject |

**The `ocio` column.** The builder runs `ORACLE_HOST=1 tests/corpus/observe_ocio.sh --update` (host OCIO 2.6.0; the pinned container gives the same version). Then `git diff` on the manifest must show changes only in the eight new rows; if an existing cell changes, restore it and report. OCIO disagrees with the lenient column on four rows, and each needs a note, written once and never edited to make the two agree. Exact text:

- `input_range_inverted.cube`: `OCIO accepts an inverted input range (its matrix scale is negative); the brief says min ≥ max is an error.`
- `input_range_unused.cube`: `OCIO accepts and ignores a range for a table the file does not have; this spec warns (strict: error).`
- `video_range.cube`: `OCIO rejects both video-range flags (Malformed color triples); the flags rest on the secondary copy of the Resolve documentation (P-02, unverified).`
- `domain_and_shaper.cube`: `OCIO rejects DOMAIN_* in a shaper file; DEC-005 makes a mix a lenient warning and a strict error.`

The `domain_and_range.cube` note (SPEC-008's text) stays.

**Structure recorded from OCIO at design** (for the verifier to re-check by hand with `ociochecklut <file>`):
- `input_range_only`: matrix scale 0.5, offset 0.25, then a 3D table of grid 2.
- `input_range_1d`: the same matrix, then a 1D table of length 2.
- `shaper_3d`, `shaper_3d_reversed`: a 1D table of length 2 (maximum 1), then a 3D table of grid 2.
- `shaper_ranges`: matrix 0.5/0.25, a 1D table (maximum 2), matrix 0.5/0, then the 3D table.
- `resolve_shaper_3d_17` (tier 2): a 1D range matrix, a 1D table of length 1024, then a 3D table of grid 17.

## Acceptance Criteria

- [ ] `Body::Shaped`, `Dialect`, `VideoRange` and the two `Cube` fields exist as specified, `Cube::new` sets the dialect from the body, `Send + Sync` holds, and `Unsupported` exists nowhere in `src/` or `tests/`.
- [ ] Detection, the mix rule, ranges, unused ranges, the video-range flags and the shaper behave as in "Behaviour", in both modes, with exact kinds, lines, columns and warnings.
- [ ] Every tier-1 file gives its pinned outcome in both modes, the 54 existing files and the eight new ones. `PENDING_SPEC_009` and its special case are gone. The pinned-vs-manifest class check covers every row.
- [ ] Parsed tables are exact, and the domains, dialect and `video_range` are as pinned. For `resolve_shaper_3d_17.cube` (tier 2): the shaper is 1024 entries over `[-0.006917, 222.860901]`, the lut is 17 over `UNIT`, `dialect` is `Resolve`, and its first and last shaper and lut entries equal the file's tokens. Every other tier-2 and tier-3 file is `Adobe`.
- [ ] The eight new rows are in the manifest with generated lenient and strict columns, the observed `ocio` cells and the four notes, and each new file has a property predicate. No existing manifest cell changes.
- [ ] Each new rule-table row is mutated once and seen to fail; every item in "Nearest wrong behaviour" is killed by a test or recorded as equivalent.
- [ ] `cargo test --locked` passes on the host, on MSRV 1.90 and under wasmtime; `just gates` and `just validate` pass. `docs/api-contract.md`, `docs/data-model.md` and `tests/corpus/README.md` describe what landed.

## Failing Tests

Written before build and watched failing first. Test names are the contract.

### `tests/corpus.rs`

- **`parse_matches_manifest`** and **`parse_matches_pinned_outcomes`**: `PENDING_SPEC_009` is removed, and every file is compared with the manifest. The pinned table changes these rows and adds the eight new ones:

| File | L | S |
|---|---|---|
| `shaper_3d`, `shaper_3d_reversed`, `shaper_ranges`, `input_range_only`, `input_range_1d`, `video_range` | ok | ok |
| `domain_and_range` | ok [DialectMix (4, 1)] | Strict(DialectMix) (4, 1) |
| `domain_and_shaper` | ok [DialectMix (4, 1)] | Strict(DialectMix) (4, 1) |
| `input_range_inverted` | BadDomain Inverted ch 0 (2, 24) | same |
| `input_range_unused` | ok [UnusedRange (2, 1)] | Strict(UnusedRange) (2, 1) |
| `rows_shaper_short` | RowCount {10, 9} (2, 13) | same |

- **`parse_matches_manifest_red`**: its second red case (`rows_short` gets its eighth row back) stays. The first case doctored `keyword_repeated`; it stays too. Add a third: `input_range_only.cube`'s strict cell flipped to `error` gives exactly one failure naming that file. This replaces the old red case that relied on `Unsupported`.
- **`pinned_classes_match_manifest_red`**: add a strict-column doctored cell and a manifest row with no pinned entry, each giving exactly one failure (closes SPEC-008's X3c and X4 residue).
- **`parsed_tables_are_exact`**, extended:
  - `shaper_3d` and `shaper_3d_reversed`: `Shaped`; the shaper is `[[0,0,0],[1,1,1]]` with `UNIT`; the lut equals `Lut3d::identity(2)`; `dialect == Resolve`.
  - `shaper_ranges`: shaper `[[0,0,0],[2,2,2]]` over `[-0.5; 3]..[1.5; 3]`, lut identity over `[0; 3]..[2; 3]`.
  - `input_range_only`: `D3` over `[-0.5; 3]..[1.5; 3]`, `Resolve`.
  - `input_range_1d`: `D1` over the same, `Resolve`.
  - `domain_and_range` (lenient): `D3` over `UNIT` (the range `0 1`), `Resolve`.
  - `domain_and_shaper` (lenient): `Shaped` with both domains `UNIT`, `Resolve`.
  - `input_range_unused` (lenient): `D3` over `UNIT`, `Resolve`.
  - `video_range`: `VideoRange { input: true, output: true }`, `Resolve`.
  - Every SPEC-008 file that parses: `Adobe` and `VideoRange::default()`.
- **`other_tiers_parse`**: `resolve_shaper_3d_17.cube` parses in both modes with no warnings, as pinned in the criteria. The other tier-2 files and both tier-3 files are `Adobe`.

### `tests/parse.rs` (literal inputs; replaces the four `Unsupported` tests)

Each test runs both modes unless the name says otherwise, and asserts exact values.

- **Detection:**
  - `detect_each_resolve_keyword`: each of the four alone makes the file Resolve.
  - `detect_both_sizes`: in both keyword orders.
  - `one_size_is_adobe`.
  - `no_dialect_keyword_is_adobe`.
  - `keyword_after_data_does_not_change_dialect`: a `LUT_IN_VIDEO_RANGE` after the rows warns `KeywordAfterData`, and the file stays `Adobe` with `video_range` default.
  - `cube_new_dialect`.
- **Mix:**
  - `mix_domain_then_range` and `mix_range_then_domain`: the position is the second line in each.
  - `mix_domain_then_second_size` and `mix_both_sizes_then_domain`.
  - `mix_domain_values_ignored`: an inverted `DOMAIN_MIN` with a range in lenient mode gives `Ok`, with the range's domain.
  - `mix_domain_value_still_converted`: `DOMAIN_MIN 0 nan 0` in a Resolve header gives `BadNumber`.
  - `mix_then_repeat`: `LUT_3D_INPUT_RANGE 0 1`, `DOMAIN_MIN 0 0 0`, `DOMAIN_MIN 0 0 0` in strict mode gives `Strict(DialectMix)` at line 2. In lenient mode it warns at line 2, then gives `RepeatedKeyword` at line 3.
  - `mix_warned_once`.
- **Ranges:**
  - `range_3d_applies_to_all_channels`, `range_1d_on_d1`, `range_before_size`.
  - `range_value_count` (1 and 3 values).
  - `range_inverted_at_hi_token`, `range_equal_bounds`.
  - `range_inverted_checked_on_its_line`: an inverted range on line 2 and a `nan` row on line 3 give `BadDomain` at line 2.
  - `range_inverted_even_if_unused`.
  - `range_repeated`.
- **Unused range:** `unused_3d_range_on_d1`, `unused_1d_range_on_d3`, `shaped_uses_both_ranges`, `unused_range_position_is_the_keyword`.
- **Video range:** `video_flags_set_fields` (each alone, and both), `video_flag_with_value_is_value_count`, `video_flag_repeated`, `video_flag_any_case` (lenient warns `KeywordCase`).
- **Shaper:**
  - `shaper_rows_first_in_both_keyword_orders`.
  - `shaper_row_count_total`.
  - `shaper_too_few_in_shaper_points_at_1d_size`, `shaper_too_few_in_lut_points_at_3d_size`, `shaper_too_few_at_boundary` (`found == N1`, so the error points at `LUT_3D_SIZE`).
  - `shaper_too_many`.
  - `keyword_between_shaper_and_lut_rows`.
  - `shaper_limits_each_size` (each size against its own `max_*`).
- **Rule table:** `rule_table_new_rows` pins the two new rows in both modes.

### Other test changes

- `tests/parse_core.rs`: `WARNING_KINDS` lists 16 kinds; drop `Unsupported` from the `Display` test; the never-panic loop adds a shaper header (`LUT_1D_SIZE 2`, `LUT_3D_SIZE 2`) followed by each byte pair.
- `src/parse/diag.rs`: `rule_table_rows` gains the two rows.

### Shown red

- Each new rule-table row: swap its outcome, see `rule_table_new_rows` and that rule's behaviour tests fail, then restore.
- The new red cases in `parse_matches_manifest_red` and `pinned_classes_match_manifest_red`.
- The builder runs every "Nearest wrong behaviour" mutant and lists each with the test that killed it, or why it is equivalent.

## Verify plan (for the first verify round)

Round 1 runs every family below as one mutant family. For each: where the token starts and ends, its spelling and case, its position on the line and in the file (header, first data row, after data, the shaper and lut boundary), and both modes. Every "X before Y" in this spec gets an order mutant whose test puts X and Y on adjacent lines. The stop rule applies: a survivor goes on the punch list only if it changes output on input a real `.cube` file could contain.

Families:
- detection;
- the mix rule (both orders, both completions);
- ranges (on-line check, position, unused);
- video-range flags;
- shaper rows and row count;
- the removal of `Unsupported`;
- the corpus additions (generator, properties, manifest cells, `ocio` cells and notes);
- the pinned table.

The verifier also re-checks the OCIO structure listed above by hand.

## Non-Goals

- Per-sample agreement with OCIO. It needs STAGE-003's evaluation code and the `identity-baseline` bound; the stage criterion is to be reworded (decision 1 in the PR).
- Evaluating a shaped cube (STAGE-003); writing either dialect (SPEC-011); encoding metadata (SPEC-012).
- A dialect-specific comment rule (OCIO's Resolve reader refuses comments after the header; DEC-005 has no such row).
- Any change to DEC-004 or DEC-005, or to any existing manifest cell.
- Settling `resolve-official-docs` or `identity-baseline` (architect questions).

## Notes for the Implementer

- **The detection state is a few booleans in `Seen`.** The rest follows from them; there is no separate pass.
- **Keep the rule order in "Order on a header keyword line"** exactly as listed. The mix check sits between the repeat and the values.
- **A range is checked on its line; a `DOMAIN_*` pair at the end of the header.** These two different times are deliberate (see the Behaviour sections).
- **`observe_ocio.sh --update` rewrites the whole `ocio` column.** Check the diff, and keep only the eight new rows' cells.
- **Constraints to tick in the PR:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-031) and verify round 1 (HANDOFF-032); edit if you disagree.*

1. **What would I do differently next time?**
   — Name the mode in every Failing Tests line whose two modes differ. `mix_domain_value_still_converted` said `BadNumber`. In strict mode the spec's own keyword-line order (the mix rule before the values) gives `Strict(DialectMix)` instead, and both the builder and the verifier had to stop and judge it. Otherwise this spec went as designed. Probing OCIO at design settled the shaper row order, the input ranges, and the flags OCIO rejects before build. The order-mutant rule meant the builder's tests already killed every ordering mutant that changes output.

2. **Does any template, constraint, or decision need updating?**
   — Not edited here; recorded in `guidance/signals.yaml`.
   - These signals now stand at N=3: `mutant-family-first-round`, `verify-stop-rule`, `spec-token-end-delimiter`, `orchestrator-tier`.
   - These stand at N=2: `order-mutants-first-round`, `design-probe-corpus`.
   - `verifier-own-worktree` is applied, and is a candidate to close at stage close.
   - New: `spec-test-names-mode`.
   - The edits these propose to the spec template and the verify and build prompts are the user's to approve.
   - The STAGE-002 success criterion was reworded in the design PR: per-sample OCIO agreement moves to STAGE-003.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec.
   - **SPEC-010:** consider a combined limit for a shaper plus a 3D table. Each is bounded only by its own `max_*`.
   - **Architect questions:** `resolve-official-docs` stays open. The video-range flags rest on P-02 alone, and OCIO rejects them. `corpus-resolve-3d-only-identical` is answered by this spec (Adobe, by DEC-005's rule) and can be closed.

4. **Where was the worst defect caught?** — design. The only issue was a wording slip in one test line, and verify found no code defect.

5. **What can a user do now that they couldn't before?**
   — Before, `parse` refused every Resolve keyword and every shaper file. Now it reads Resolve `.cube` files into the same `Cube`: input ranges become per-table domains, a 1D shaper becomes `Body::Shaped`, the video-range flags are kept as metadata, and the dialect is recorded. All 62 tier-1 corpus files give the manifest's outcome in both modes.
