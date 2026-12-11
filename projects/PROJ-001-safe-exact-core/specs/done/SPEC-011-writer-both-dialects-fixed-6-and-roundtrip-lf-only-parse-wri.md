---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-011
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
  decisions: [DEC-003, DEC-004, DEC-005, DEC-006, DEC-007, DEC-009, DEC-010, DEC-012, DEC-013, DEC-014]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, numeric-contract-operations, test-before-implementation, oracles-shown-red, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-008, SPEC-009, SPEC-010, SPEC-012]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-010]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-002's <capability>". Optional; null is acceptable.
value_link: "a Cube can be written as a .cube file in either dialect, byte-identical on every platform, that the crate reads back bitwise-equal and OCIO and ffmpeg load where they support the features used"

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
  tokens_estimate: 55000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-05
      notes: "orchestrator session (design, design probe including the exhaustive f32 round trip and the OCIO and ffmpeg table, handoff, build prompt), main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-036
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 65490676
      estimated_usd: 9.78
      duration_minutes: 95
      recorded_at: 2026-12-05
      notes: "First build turn, re-summed by the orchestrator from the complete build subagent transcript (196 messages, each message.id counted once at its largest output), replacing the 53,476,691 floor. Rework 1 is the next session. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a7ad3f6a22ecf20ac (each message.id once): input 394, output 209,821, cache write 5m 478,211 / 1h 0, cache read 64,802,250."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 14359360
      estimated_usd: 2.83
      duration_minutes: 41
      recorded_at: 2026-12-05
      notes: "Rework 1 after verify round 1 (29 messages in this turn, split at the SendMessage resume, from the complete builder transcript), replacing the 12,836,548 the builder reported. Tests and oracle self-test cases only; src unchanged. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a7ad3f6a22ecf20ac (each message.id once): input 62, output 16,935, cache write 5m 511,028 / 1h 0, cache read 13,831,335."
    - cycle: verify
      handoff: HANDOFF-037
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 21444183
      estimated_usd: 7.55
      duration_minutes: 27
      recorded_at: 2026-12-05
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (101 messages, each message.id counted once at its largest output), replacing the 19,772,180 floor. Verdict punch list at 1339ed8: 3 test gaps; 156 mutants, 142 killed, 8 residue. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-a035092f18bbbd2db (each message.id once): input 204, output 97,013, cache write 5m 278,906 / 1h 0, cache read 21,068,060."
    - cycle: verify
      handoff: HANDOFF-038
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 7455973
      estimated_usd: 2.95
      duration_minutes: 10
      recorded_at: 2026-12-05
      notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (62 messages, each message.id counted once at its largest output), replacing the 6,693,850 floor. Verdict approved at 7561196. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-af7159a3b6e04cb7e (each message.id once): input 124, output 36,623, cache write 5m 152,645 / 1h 0, cache read 7,266,581."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-05
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 108750192
    estimated_usd: 23.11
    session_count: 6
shipped_at: 2026-12-05
---

# SPEC-011: Writer: both dialects, `Fixed(6)` and `RoundTrip`, LF only, `parse(write(c)) == c`, OCIO and ffmpeg load every written file, parse-write-parse fuzz target

## Context

SPEC-007 to SPEC-010 shipped the reader. `parse` reads both dialects into one `Cube`, every outcome comes from the rule table in `src/parse/diag.rs`, and fuzzing, security fixtures and a measured memory bound show that hostile input cannot panic it. The crate still cannot write a file.

DEC-007 fixes the writer's contract:
- one explicit dialect per write;
- LF line endings only;
- bytes identical on every platform;
- `Fixed(6)` and `RoundTrip` precision;
- `parse(write(c)) == c`, bitwise, when the write dialect equals `c.dialect`;
- an error, never a lossy collapse, for what a dialect cannot hold.

The brief adds that unknown keywords round-trip (`Cube::extra`). DEC-010 asks for a parse, write and parse fuzz target.

## Goal

Add `write(&Cube, &WriteOptions) -> Result<String, WriteError>`. For every `Cube` it accepts, writing with `RoundTrip` in `c.dialect` and reading back gives a bitwise-equal `Cube`. Each refusal has a named reason that a test shows. OpenColorIO and ffmpeg are run on a pinned set of written files, and each loads or rejects it exactly as the table below says.

## Verified at design time (AGENTS.md section 12 probe)

Probed on 2026-12-04 on the host (macOS arm64, Rust 1.90 toolchain as pinned) against `main` at `fecaaed`, in a scratch crate that depends on `lut-rs` by path. Nothing from the probe is committed.

**Digits.** `core::fmt` formats with integer arithmetic only (no float operations), so its output does not depend on the platform.
- `format!("{}", v)` (shortest digits, never an exponent):
  - Every one of the 4,192,304,006 finite `f32` values with `|v| <= MAX_MAGNITUDE` round-trips bitwise through the crate's own `parse_number`. That is every bit pattern, in 10 slices, taking 245 s on 10 cores in release.
  - The longest output is 48 bytes: `-0.000000000000000000000000000000000000011754944` (subnormal-adjacent values).
  - `-0.0` prints `-0`.
  - `MAX_MAGNITUDE` (the `f32` nearest 1e37) prints `10000000000000000000000000000000000000`.
- `format!("{:.6}", v)` (fixed decimals):
  - It rounds the exact binary value half to even: `0.0078125` gives `0.007812`, and `0.0234375` gives `0.023438`.
  - `-1e-7` gives `-0.000000`.
  - Every one of the same 4.19 billion outputs parses.
- **The reader's magnitude limit.** The reader refuses any value above `MAX_MAGNITUDE` (`src/parse/number.rs`, `TooLarge`), while `Lut1d`, `Lut3d` and `Domain` accept any finite `f32`. So `f32::MAX` written as `340282350000000000000000000000000000000` does not read back. The writer must refuse it.

**What the reader keeps** (`parse`, both modes, on literal headers):
- **Comments.** The text after `#` is kept exactly: leading and trailing spaces, tabs, control bytes, and an empty comment `#`. A CR inside a comment ends the line (`LoneCr`). Non-ASCII text warns `NonAsciiText`, and strict mode refuses it.
- **`TITLE "..."`.** The text between the quotes is kept exactly: spaces at both ends, `#`, tabs and control bytes. It cannot hold `"`. Non-ASCII text warns, and strict mode refuses it.
- **Unknown keyword lines.**
  - The reader keeps `(key, rest)`. `rest` has the padding at both ends dropped and inner spaces and tabs kept.
  - A `#` anywhere on the line starts a trailing comment, both inside the key (`FO#O` gives `FO`) and in the rest (`a#b` gives `a`).
  - A key that starts with a digit or `_`, or that is `nan`, `inf` or `infinity` in any case, is read as a data row.
  - A key that is a known keyword in any case is read as that keyword (`Title`).
  - Control bytes and `"` in a key or rest are kept. Non-ASCII in either is the error `NonAscii`.
  - Strict mode refuses every unknown keyword.
- **Long lines.** A line over 250 bytes warns `LineTooLong` and is kept whole in lenient mode. Strict mode refuses it.

**OpenColorIO 2.6.0 (`ociochecklut`) and ffmpeg 9.0.2 (`lut1d`, `lut3d`) on hand-written files:**

| File content | OCIO | ffmpeg |
|---|---|---|
| Adobe 3D or 1D, with `TITLE`, comments, `DOMAIN_*` (including `-0` and values to 1e37), subnormal and `-0` values written in full | load | load |
| Any unknown keyword line (either dialect) | reject | reject |
| Resolve 1D with `LUT_1D_INPUT_RANGE` | load | load |
| Resolve 1D with `TITLE` | reject (its Resolve reader: `Unsupported tag: 'TITLE'`) | load |
| Resolve 3D with `LUT_3D_INPUT_RANGE` (unit or wide) | load | reject (`lut3d` does not know the keyword) |
| Resolve 3D with `TITLE` | reject | reject |
| Resolve shaper plus 3D | load | reject |
| `LUT_IN_VIDEO_RANGE` or `LUT_OUT_VIDEO_RANGE` | reject | reject |
| Truncated rows, or a bad value | reject | reject |

OCIO evaluated the `DOMAIN_*` and input-range files at 0.5 with the expected normalisation (for example 0.4 for the range -0.5 to 2), so the tools read the keywords and do not merely skip them.

## Inputs

- **Decisions:** DEC-007 (the writer's contract, read in full), DEC-004 (`Cube`, `Body`), DEC-005 (dialects, keywords, the number grammar), DEC-006 and the constraint `numeric-contract-operations` (`src/write.rs` is on its path list), DEC-003, DEC-009 (oracles; tools run, never read), DEC-010 and DEC-014 (fuzzing), DEC-012 (MSRV and wasm), DEC-013 (oracle modes).
- **Brief:** `docs/brief/lut-rs-technical-brief.md`, the dialect table, "Reader behaviour", the API sketch, and the "Writer" paragraph.
- **Code:**
  - `src/parse/number.rs`: `MAX_MAGNITUDE`. Reuse it; do not copy the number.
  - `src/parse/keyword.rs`: `classify_keyword`, `check_keyword`.
  - `src/parse/lines.rs`: the line classifier and padding rule.
  - `src/parse/reader.rs`.
  - `src/model/`.
  - `fuzz/src/check.rs`, `fuzz/src/generate.rs`, `fuzz/fuzz_targets/`.
  - `ci/gates.sh`, `ci/gates-selftest.sh`.
  - `oracle/run.sh` and `oracle/oracle.py` (`ocio-eval`, `ffmpeg-apply`).
  - `tests/corpus/observe_ocio.sh`: the pattern for a tool script.

## Outputs

- **Files created:**
  - `src/write.rs`: `write`, `WriteOptions`, `Precision`, `WriteError`, `TextField`, `TextError`, `WriteTable`.
  - `tests/write.rs`.
  - `tests/corpus/written/` with one committed golden file (below).
  - `examples/write_samples.rs`: writes the pinned sample set into a directory.
  - `tests/write_oracle.sh` and `tests/write_oracle.tsv`.
  - `fuzz/fuzz_targets/parse_write_parse.rs`.
- **Files modified:**
  - `src/lib.rs`: the re-exports.
  - `fuzz/src/check.rs`: the write properties.
  - `fuzz/src/generate.rs`: a cube generator.
  - `fuzz/Cargo.toml`: the new `[[bin]]`.
  - `tests/properties.rs`.
  - `ci/gates.sh` (fuzz targets) and `ci/gates-selftest.sh`.
  - `app.just`: `just write-oracle`, `just write-exhaustive`.
  - `docs/api-contract.md`: the Writing section.
  - `docs/data-model.md`.
  - `guidance/toolchain-brief.md`.
- **New public items:**
  - `pub fn write(cube: &Cube, opts: &WriteOptions) -> Result<String, WriteError>`
  - `pub struct WriteOptions { pub dialect: Dialect, pub precision: Precision }`: `Clone, Copy, Debug, PartialEq, Eq`. It is not `#[non_exhaustive]`, so a struct literal works, and it has no `Default`, because the dialect is always explicit (brief).
  - `pub enum Precision { Fixed(u8), RoundTrip }`: `Clone, Copy, Debug, PartialEq, Eq`. `Default` is `Fixed(6)`. It is not `#[non_exhaustive]`. `Fixed(n)` accepts `n` from 0 to 9.
  - `WriteError`, `TextField`, `TextError`, `WriteTable`: `#[non_exhaustive]`, `Clone, Debug, PartialEq, Eq`, one-line `Display` with no trailing newline. `WriteError` also implements `core::error::Error` and is `Send + Sync`.
- **No new options on `ParseOptions`, and no dependency.**

## Behaviour

### The format (pinned bytes)

Every line ends in LF, including the last; no CR is ever written. Separators are one space. Lines appear in this order, and only the ones that apply:

| # | Adobe | Resolve |
|---|---|---|
| 1 | `#<text>` for each comment, in order | same |
| 2 | `TITLE "<text>"` if `title` is `Some` | same |
| 3 | `LUT_1D_SIZE n` or `LUT_3D_SIZE n` | `LUT_1D_SIZE n` (1D or shaper) |
| 4 | `DOMAIN_MIN r g b`, then `DOMAIN_MAX r g b`, only if the domain differs from `Domain::UNIT` in any bit | `LUT_1D_INPUT_RANGE lo hi` (1D or shaper), **always** |
| 5 | | `LUT_3D_SIZE n`, then `LUT_3D_INPUT_RANGE lo hi`, **always**, for a 3D or shaped body |
| 6 | | `LUT_IN_VIDEO_RANGE` if `video_range.input`; `LUT_OUT_VIDEO_RANGE` if `video_range.output` |
| 7 | `<key>` or `<key> <rest>` for each `extra` entry, in order (no space when `rest` is empty) | same |
| 8 | data rows `r g b`, in table order | shaper rows, then 3D rows |

- **Comments:** `#` and the text exactly, with no space added. SPEC-012 will add the encoding comment; this spec writes `comments` verbatim.
- **The comparison with `UNIT` is by bits.** A domain whose `lo` is `[-0.0, 0.0, 0.0]` is written, as `DOMAIN_MIN -0 0 0`, because `-0.0 == 0.0` would lose the sign.
- **The Resolve input range is always written,** even for the unit domain. Otherwise a Resolve `D1` or `D3` cube with no flags writes the same bytes as Adobe, and the reader detects it as `Adobe`, so `c.dialect` would not round-trip. The cost is that ffmpeg's `lut3d` rejects every Resolve 3D file (the table above). A caller who wants ffmpeg reads writes the Adobe dialect.
- **Numbers.**
  - Table rows use the precision: `RoundTrip` is `format!("{}", v)`, and `Fixed(n)` is `format!("{:.n$}", v)`.
  - Domains and input ranges are written with `RoundTrip` digits whatever the precision. They are a few numbers. `Fixed` could merge `lo` and `hi`: `1e-7` and `2e-7` both print `0.000000`, and that file would be a `BadDomain` error on reading.
  - Sizes are plain decimal integers.

### Refusals and their order

`write` builds the whole text and returns it, or returns the first error. It never returns partial text. It checks in this order:

1. **Precision:** `Fixed(n)` with `n > 9` gives `WriteError::Precision { decimals: n }`.
2. **Dialect against the cube:**
   - Adobe with a `Shaped` body gives `ShaperNeedsResolve`.
   - Adobe with either video-range flag set gives `VideoRangeNeedsResolve`.
   - Writing Resolve from an Adobe cube is allowed: it is a conversion, and the result reads back as `Resolve`.
3. **Then each line in output order,** stopping at the first problem:
   - **comments**, each in turn, then the **title**:

| Field | Refused when | Error |
|---|---|---|
| comment `i` | contains LF or CR | `Text { field: Comment { index: i }, reason: LineBreak }` |
| comment `i` | `1 + len > 250` | `Text { .., reason: TooLong { len } }`, with `len` the line's byte length |
| title | contains `"` | `Text { field: Title, reason: Quote }` |
| title | contains LF or CR | `.. LineBreak` |
| title | `8 + len > 250` | `.. TooLong { len }` |

   - **the Resolve input ranges:** a table whose `lo` channels, or whose `hi` channels, are not bit-identical gives `PerChannelDomain { table: WriteTable::Lut1d | Lut3d }`. `-0.0` and `0.0` differ here.
   - **domain and range values:** any `|v| > MAX_MAGNITUDE` gives `DomainTooLarge { table }`.
   - **extra entries,** in order. For each, the key first, then the rest:

| Part | Refused when | Reason |
|---|---|---|
| key | it would not read back as this unknown key: empty, contains a space, tab, `#`, LF or CR, starts with a byte that does not start a keyword, is `nan`, `inf` or `infinity` in any case, or is a known keyword in any case | `NotUnknownKeyword` |
| key | non-ASCII | `NonAscii` |
| rest | contains LF or CR | `LineBreak` |
| rest | contains `#` | `Hash` |
| rest | starts or ends with a space or tab | `Padding` |
| rest | non-ASCII | `NonAscii` |
| the line | over 250 bytes | `TooLong { len }` |

     The fields are `ExtraKey { index }` and `ExtraRest { index }`, with `TooLong` reported on `ExtraRest`. The key's validity is decided by the reader's own functions (the line classifier and `classify_keyword`), not by a copy of their rules. The checks run in the order the table lists them.

   - **table values,** in output order (the shaper before the 3D table): the first `|v| > MAX_MAGNITUDE` gives `ValueTooLarge { table, index, channel }`. `index` is the entry index in that table, and `channel` is 0, 1 or 2.

**Allowed, and read back exactly:** tabs, control bytes and non-ASCII text in comments and the title; `#` in the title; `"` and control bytes in extra keys and rests; an empty title `TITLE ""`; an empty comment `#`. The reader warns `NonAsciiText` for non-ASCII text, and `UnknownKeyword` for extra lines, and refuses both in strict mode. That is the reader's rule, not the writer's.

### The round-trip guarantee

For every `c` that `write` accepts with `RoundTrip` in `c.dialect`, `parse` with `ParseOptions { strict: false, max_3d_size: 256, max_1d_size: 65536 }` returns `Ok`, and the parsed `Cube` equals `c` field by field, with floats compared by bits. The warnings are a subset of `{ NonAsciiText, UnknownKeyword }`, and they are empty when every text is ASCII and `extra` is empty. In that case strict mode also returns `Ok` with no warnings.

With `Fixed(n)`, the write is accepted exactly when the `RoundTrip` write is, and the result parses in both modes under the same conditions. Every field except the table values equals `c` bitwise. Each value `v'` read back lies within `0.5 × 10^-n + ulp(v')` of `v`, compared in `f64`.

### The OCIO and ffmpeg check (`tests/write_oracle.sh`)

- **The sample set.** `examples/write_samples.rs <dir>` writes the files named in `tests/write_oracle.tsv`, each built in code from a fixed recipe. Each row of the TSV holds:
  - the file name;
  - the dialect and precision;
  - the ffmpeg filter, `lut1d` or `lut3d`;
  - the expected OCIO result, `load` or `reject`;
  - the expected ffmpeg result;
  - the reason for each `reject`, quoting the tool.
- **Running the tools.** The script runs both tools through `oracle/run.sh`, so the default is native mode, and `ORACLE_HOST=1` is for development:
  - OCIO: `oracle.py ocio-eval` with `linear` interpolation, on the 8 corners of the unit cube.
  - ffmpeg: `oracle.py ffmpeg-apply` with `interp` omitted, on a 2×2 `rgb48le` image.
- **Pass and fail.** It prints one line per file and tool, `file<TAB>tool<TAB>load|reject<TAB>expected`. It exits 0 when every result matches its row, 1 on any mismatch, and 2 when a tool cannot be run at all.
- **The red case.** `WRITE_ORACLE_FAULT=truncate` drops the last data row of every written file before the tools run. Every `load` row must then mismatch, and the script exits 1. `tests/write_oracle.sh --selftest` runs the control (exit 0) and the fault (exit 1) and prints both.
- **Where it runs.** It runs the way the manifest's OCIO column does: by the builder, by the verifier, and with `just write-oracle`. It is not in CI, because the oracle is not.

The sample set (`ffmpeg` uses `lut1d` for 1D files and `lut3d` otherwise):

| File | Cube | Write | OCIO | ffmpeg |
|---|---|---|---|---|
| `adobe_3d_identity_fixed6.cube` | `Lut3d::identity(17)` | Adobe, `Fixed(6)` | load | load |
| `adobe_3d_random_roundtrip.cube` | 9³ values from the golden generator below | Adobe, `RoundTrip` | load | load |
| `adobe_3d_domain_roundtrip.cube` | identity 5, domain lo `[-0.0, -0.5, 0]`, hi `[1, 2, 1e37]` | Adobe, `RoundTrip` | load | load |
| `adobe_3d_title_comments.cube` | identity 2, title `t # x`, comments `" made by lut-rs"`, `""` | Adobe, `Fixed(6)` | load | load |
| `adobe_1d_identity_fixed6.cube` | `Lut1d::identity(1024)` | Adobe, `Fixed(6)` | load | load |
| `adobe_1d_domain_roundtrip.cube` | identity 4, domain lo `[0,0,0]`, hi `[2,2,2]` | Adobe, `RoundTrip` | load | load |
| `adobe_3d_extra.cube` | identity 2, extra `("FOO", "a b")` | Adobe, `RoundTrip` | reject | reject |
| `resolve_1d_roundtrip.cube` | identity 16, domain -0.5 to 2 | Resolve, `RoundTrip` | load | load |
| `resolve_1d_title.cube` | identity 4, title `t` | Resolve, `RoundTrip` | reject | load |
| `resolve_3d_roundtrip.cube` | identity 5 | Resolve, `RoundTrip` | load | reject |
| `resolve_shaped_roundtrip.cube` | shaper identity 16 (domain 0 to 2), 3D identity 5 | Resolve, `RoundTrip` | load | reject |
| `resolve_3d_video_in.cube` | identity 2, `video_range.input` | Resolve, `RoundTrip` | reject | reject |
| `resolve_3d_video_out.cube` | identity 2, `video_range.output` | Resolve, `RoundTrip` | reject | reject |

If a tool's result differs from this table, STOP and report the file and the tool's message. Do not edit the expected column to match.

### The golden file (byte identity)

`tests/corpus/written/random9_roundtrip.cube` is a 9³ Adobe file written with `RoundTrip`, committed. Its values come from a fixed generator in `tests/write.rs`:
- a 32-bit xorshift seeded with `0x2545F491`;
- each bit pattern is kept if finite and at most `MAX_MAGNITUDE`, and otherwise its sign and exponent bits are cleared;
- every 16th value is replaced, cycling through `-0.0`, the smallest subnormal, `f32::MIN_POSITIVE`, `MAX_MAGNITUDE` and `-MAX_MAGNITUDE`.

The test `golden_bytes_match` writes it and compares bytes. It runs on the host (aarch64), the CI test job (x86_64 Linux), MSRV and wasmtime, which shows byte identity across platforms. The file is generated once by the test (`LUT_RS_BLESS=1`), reviewed, and committed. A missing file is a failure, not a bless.

### The fuzz target `parse_write_parse`

The input's first byte chooses the route.
- **Even: the text route.** `generate(rest)` (SPEC-010) produces a file, which is parsed lenient with sizes up to 256 and 65536. If it parses, `check_write(&cube, cube.dialect, RoundTrip)` and `check_write(&cube, cube.dialect, Fixed(6))` run.
- **Odd: the cube route.** `generate_cube(rest)`, a new hand-written generator in `fuzz/src/generate.rs`, returns a `Cube` and `WriteOptions`. It draws:
  - sizes 2 to 9 (3D) and 2 to 64 (1D), each body kind;
  - values from raw bits, finite only. About one in 64 is above `MAX_MAGNITUDE`;
  - domains, uniform or per-channel, with `-0.0`;
  - texts from a menu with `"`, LF, CR, `#`, tab, edge padding, non-ASCII, control bytes, and 245 to 260-byte lengths;
  - extra keys from a menu with known keywords in other cases, `nan`, `Inf`, a leading digit and `_`;
  - both dialects, both video flags, and `Fixed(0..=10)`.
  It then runs `check_write`.

`check_write` lives in `fuzz/src/check.rs`, which `tests/properties.rs` shares. It panics on:
- **W1:** an accepted `RoundTrip` write that does not read back as specified ("The round-trip guarantee"), or that has a CR, a line over 250 bytes, or no final LF;
- **W2:** a refusal that `explain_refusal(cube, opts)` does not predict. `explain_refusal` is the spec's refusal table, written out as a pure function: the first refusal in check order, or none. So a writer that refuses too much fails W2, and one that refuses too little fails W1 or W2;
- **W3:** a `Fixed(n)` result that breaks the `Fixed` guarantee;
- **W4:** two writes of the same cube that give different bytes.

The target runs in the `fuzz` gate next to the two SPEC-010 targets, with the same flags and 10 minutes. The gate self-test gets one new red case, `fuzz-write`. Its hook is `LUT_RS_FUZZ_FAULT=write`, which makes the target change one byte of the written text before reading it back, so W1 must fire.

## Nearest wrong behaviour, per item

- **Format:**
  - CRLF, or no final LF;
  - two spaces, or a leading space on rows;
  - `# ` with an added space;
  - `DOMAIN_*` written for every Adobe cube, or skipped by `==` when `lo` has `-0.0`;
  - the Resolve range skipped for the unit domain, so the dialect reads back as `Adobe`;
  - the shaper rows after the 3D rows;
  - extra lines before the size keyword. They still read back, but the pinned bytes differ, and `golden_bytes_match` and the pinned-text tests must catch it.
- **Numbers:**
  - `{:e}`, or `{:?}`;
  - `Fixed` applied to domains;
  - `Fixed(n)` rounding half away from zero (`0.0078125` must give `0.007812`);
  - the magnitude check against `f32::MAX`, or `>=` instead of `>` (`MAX_MAGNITUDE` itself must be accepted).
- **Refusals:**
  - each reason not checked;
  - `Quote` checked on comments (a `"` in a comment is fine);
  - `Hash` checked on the title (`t # x` is fine);
  - a key accepted because it is upper case although it is `TITLE` in another case;
  - `NotUnknownKeyword` decided by a copied character class that differs from the reader's (`F"OO` and `FOO\x7f` must be accepted, `_FOO` and `2FOO` refused);
  - `TooLong` off by one: a comment of exactly 249 bytes makes a 250-byte line and is accepted, and 250 bytes is refused;
  - `PerChannelDomain` compared with `==`.
- **Order:**
  - a later line's error reported before an earlier one's (a bad comment and a bad title: the comment wins);
  - the value check before the text checks;
  - the dialect check after the text checks;
  - `Precision` reported after anything.
  Write each with the two faults on adjacent lines.
- **Round trip:**
  - `same_cube_bits` not comparing `dialect`, `video_range`, `title`, `comments` and `extra`. SPEC-010 compares them; reuse that, do not rewrite it;
  - W2's predicate copied from the writer's code instead of written from the spec table.
- **Oracle script:**
  - the fault applied after the tools run;
  - `reject` matched against any non-zero exit, including "tool missing" (exit 2 must stay 2);
  - the expected column read from the same run's output.

## Acceptance Criteria

- [ ] **API.** `write`, `WriteOptions`, `Precision` and the error types exist as specified, are exported from `lib.rs`, and are documented in `docs/api-contract.md` ("Writing"). `Precision::default()` is `Fixed(6)`.
- [ ] **Pinned bytes.** The literal outputs in "Failing Tests" match exactly. `golden_bytes_match` passes on the host, MSRV 1.90, wasmtime and CI's x86_64 test job.
- [ ] **Round trip.** Every tier-1 corpus file that parses in lenient mode, written in its own dialect with `RoundTrip`, reads back bitwise-equal or is refused with the reason `explain_refusal` predicts. The 2,000 generated files and 2,000 generated cubes in `tests/properties.rs` pass W1 to W4, and every new generator choice is reached.
- [ ] **Digits.** `roundtrip_digits_sample` passes in `cargo test`. `just write-exhaustive` runs `roundtrip_digits_every_f32` (ignored by default, release, threaded) and reports 4,192,304,006 values, 0 failures.
- [ ] **Refusals.** Every row of both refusal tables has a test with the exact `WriteError`, and so does each order rule.
- [ ] **Tools.** `tests/write_oracle.sh` matches every row of `tests/write_oracle.tsv` in native mode, and `--selftest` shows the fault red.
- [ ] **Fuzz.** `parse_write_parse` runs 10 minutes clean in the `fuzz` CI job. `fuzz-write` is red in the gate self-test, and `REQUIRE_ALL=1` skips nothing.
- [ ] **Nearest wrong behaviour.** Each item fails a test, or is recorded as equivalent.
- [ ] **Hygiene.** There is no dependency, and no `unsafe` in the main crate. `src/write.rs` uses no float arithmetic besides comparisons and `abs`. `cargo test --locked` passes on the host, MSRV and wasmtime. `just gates`, `just validate` and `just decisions-index --check` pass.

## Failing Tests

Written before build and watched failing first.

### `tests/write.rs` (host, MSRV, wasmtime unless noted)

- **Pinned bytes (exact strings):**
  - `adobe_3d_identity_fixed6`: `Cube::new(D3(identity(2)))`, Adobe, `Fixed(6)`, gives
    `LUT_3D_SIZE 2\n0.000000 0.000000 0.000000\n1.000000 0.000000 0.000000\n0.000000 1.000000 0.000000\n1.000000 1.000000 0.000000\n0.000000 0.000000 1.000000\n1.000000 0.000000 1.000000\n0.000000 1.000000 1.000000\n1.000000 1.000000 1.000000\n`
  - `adobe_3d_identity_roundtrip`: the same cube with `RoundTrip`. The rows are `0 0 0` and so on.
  - `adobe_1d_domain_extra_fixed6`: `Lut1d::from_table(3, Domain::new([-0.0,0,0],[1,2,1]), [[0;3],[0.5;3],[1;3]])`, extra `[("FOO","a b")]`, Adobe, `Fixed(6)`, gives
    `LUT_1D_SIZE 3\nDOMAIN_MIN -0 0 0\nDOMAIN_MAX 1 2 1\nFOO a b\n0.000000 0.000000 0.000000\n0.500000 0.500000 0.500000\n1.000000 1.000000 1.000000\n`
  - `resolve_shaped_roundtrip`: shaper `identity(2)`, 3D `identity(2)`, comments `[" made"]`, title `t`, both video flags, Resolve, `RoundTrip`, gives
    `# made\nTITLE "t"\nLUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\nLUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\nLUT_IN_VIDEO_RANGE\nLUT_OUT_VIDEO_RANGE\n0 0 0\n1 1 1\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n`
  - `resolve_unit_d3_reads_back_resolve`: identity 2, Resolve. The text contains `LUT_3D_INPUT_RANGE 0 1`, and it reads back with `dialect == Resolve`.
  - `golden_bytes_match`: as above.
- **Digits:**
  - `roundtrip_digits_pinned`: `0.1` gives `0.1`, `1/3` gives `0.33333334`, `-0.0` gives `-0`, `1e-45` gives the 47-byte string, and `MAX_MAGNITUDE` gives the 38-digit string.
  - `fixed_rounds_half_even`: `Fixed(6)` writes `0.0078125` as `0.007812` and `0.0234375` as `0.023438`, and `Fixed(1)` writes `0.25` as `0.2`.
  - `fixed_zero_and_nine`: `Fixed(0)` writes `0.5` as `0` and `1.5` as `2`; `Fixed(9)` writes `1/3` as `0.333333343`.
  - `fixed_negative_tiny`: `-1e-7` with `Fixed(6)` gives `-0.000000`, which reads back as `-0.0`.
  - `domain_uses_roundtrip_digits_under_fixed`: domain `[1e-7; 3]` to `[2e-7; 3]` with `Fixed(6)` writes `DOMAIN_MIN 0.0000001 ...` and reads back bitwise.
  - `roundtrip_digits_sample`: every 65,521st bit pattern, plus the edge values. Both `RoundTrip` round-trip bitwise and the `Fixed` error bound are checked.
  - `roundtrip_digits_every_f32`: `#[ignore]`, release only, and threaded. Its count and failures are asserted.
- **Refusals,** one test per row, asserting the exact `WriteError`:
  - `precision_ten_refused`
  - `adobe_refuses_shaper`, `adobe_refuses_video_input`, `adobe_refuses_video_output`
  - `comment_line_break_refused` (LF and CR), `comment_too_long_refused_at_250`, `comment_249_accepted`
  - `title_quote_refused`, `title_line_break_refused`, `title_too_long`
  - `resolve_per_channel_lo_refused`, `resolve_per_channel_hi_refused`, `resolve_negative_zero_mix_refused`
  - `domain_too_large_refused`
  - `extra_key_cases`: a table of keys and the reason each must give:

| Key | Result |
|---|---|
| `""`, `FO O`, `FO#O`, `TITLE`, `Title`, `lut_3d_size`, `nan`, `Inf`, `INFINITY`, `2FOO`, `_FOO` | refused |
| `F"OO`, `FOO\x7f`, `foo`, `NANA`, `INFO`, `FOO-BAR` | accepted |
| `FOÖ` | `NonAscii` |

  - `extra_rest_cases`: `a\nb` gives `LineBreak`, `a#b` gives `Hash`, `" a"` and `"a\t"` give `Padding`, and `é` gives `NonAscii`. `""`, `a  b`, `a\tb`, `"x"` and `a\x01b` are accepted and read back exactly.
  - `value_too_large_at_index_and_channel`: the next `f32` above `MAX_MAGNITUDE` at entry 5, channel 2, gives `ValueTooLarge { Lut3d, 5, 2 }`, and `MAX_MAGNITUDE` itself is accepted.
  - `shaper_value_reported_before_lut_value`.
- **Order** (each with two faults on adjacent lines or checks):
  - `precision_before_dialect`
  - `dialect_before_text`
  - `comment_before_title`
  - `title_before_range`
  - `range_before_extra`
  - `extra_key_before_its_rest`
  - `extra_before_values`
  - `domain_before_values`
- **Accepted text read back:** `text_accepted_round_trips` covers a tab, control bytes, non-ASCII, `#` in the title, an empty title and an empty comment. The warnings asserted exactly.
- **The corpus:** `tier1_parse_write_parse`, for every tier-1 file, as in Acceptance.
- **Errors:** `write_error_display_is_pinned` gives one line per variant and reason, with the exact text.

### `tests/properties.rs`

- `write_properties_on_generated_files`
- `write_properties_on_generated_cubes`
- `cube_generator_reaches_every_choice`
- `check_write_red`: `check_write`'s decision is a pure function, as SPEC-010 does with `check_results`. A synthetic writer result breaking W1, W2, W3 and W4 in turn must be rejected, and a correct one accepted.

### Shown red

- **The gate self-test:** `fuzz-write`.
- **The oracle script:** `tests/write_oracle.sh --selftest`.
- **The builder's own mutants:** each "Nearest wrong behaviour" item, listed in the handback with the test that killed it.

## Verify plan (for the first verify round)

Run every family as one mutant family in round 1:
- each format line, its order and its separator;
- digits and precision;
- each refusal row, including both directions of the extra-key class;
- the order rules;
- W1 to W4, including the wrong-checker direction;
- the cube generator's reach;
- the oracle script's fault;
- the gate's new case.

For each "X before Y" in "Refusals and their order", build the order mutant.

Also check:
- **The tools by hand.** Run `tests/write_oracle.sh` and `--selftest` in native mode, and read three of the written files by eye.
- **A real writer fault** in a copy of `src/write.rs`, for example `Padding` not checked on the trailing side. Confirm that `tests/properties.rs` or a short `parse_write_parse` run finds it.
- **Byte identity across platforms:** the golden test's result in CI's x86_64 job and on wasmtime.

Stop rule as before: a survivor is punch-listed only if it changes the written bytes, the result or an error for a `Cube` a caller can build, or what the oracle script reports.

## Non-Goals

- **The encoding comment and an `encoding` field:** SPEC-012. This spec writes `comments` verbatim.
- **`std::io::Write` streaming:** STAGE-004, if at all. `write` returns a `String`. A 256³ `RoundTrip` table can reach about 2.4 GB, and this is documented, not limited.
- **Per-sample OCIO or ffmpeg agreement:** STAGE-003. This spec checks load and reject only. The values are checked by the round trip through the reader, which SPEC-008 and SPEC-009 verified against the corpus and OCIO.
- **Matching what the tools accept.** The writer writes what DEC-007 and the brief say. Where OCIO or ffmpeg reject a correct file, the table records it.
- **New reader rules, new `ParseOptions` fields, or a change to DEC-007.**

## Notes for the Implementer

- **Reuse, do not copy.** Use the reader's `MAX_MAGNITUDE`, padding rule, line classifier and `classify_keyword`. When the writer and the reader disagree on what a key is, the round trip breaks silently for the keys nobody tested.
- **`numeric-contract-operations`.** Format with `core::fmt` (`write!` into the `String`). Compare with `to_bits` and `abs`. Do not round in `f32` yourself.
- **Write `explain_refusal` from the spec tables**, not from `src/write.rs`. It is the oracle for W2.
- **Build the whole `String`, then return it.** Do not reserve by declared size without a cap; `n³ × 148` bytes is the true worst case.
- **The `[[bin]]` name** in `fuzz/Cargo.toml` is `parse_write_parse`. Add it to `ci/gates.sh`'s target list, and keep the corpus directory order: `fuzz/corpus/parse_write_parse` first.
- **Constraints to tick in the PR:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `numeric-contract-operations`, `test-before-implementation`, `oracles-shown-red`, `public-friendly-content`.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-036 and its "Rework 1" section) and the two verify rounds (HANDOFF-037, HANDOFF-038); edit if you disagree.*

1. **What would I do differently next time?**
   — I would ask, in the design, for a red case for every rule of every oracle and checker, not only for the code under test. The writer was right on every input both verifiers tried. All three punch items were checks that could not fail:
   - the reason for a key with two faults;
   - the script telling a tool's refusal from a tool that cannot run;
   - the script's match on each rejection message.
   The design probe paid for itself: the 1e37 reader limit, the Resolve range needed to keep the dialect, and the OCIO and ffmpeg table were all settled before build. The builder's tools matched all 26 cells. My estimate was again about half the actual: 55M against 108.75M.

2. **Does any template, constraint, or decision need updating?**
   — No decision changed; DEC-007 held as written. The STAGE-002 success criterion on tool loading was reworded in the design PR, with your approval. Recorded in `guidance/signals.yaml`:
   - `harness-red-end-to-end` and `design-probe-corpus` gain SPEC-011 evidence; they are now N=2 and N=3;
   - SPEC-011 evidence is added to `mutant-family-first-round`, `verify-stop-rule` and `verifier-own-worktree`;
   - new: `equivalence-needs-two-faults` (N=1), and `estimate-low-by-half` (process debt, N=2).
   The template edits remain yours to approve at stage close.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Two small items for SPEC-013 or a patch:
   - the `ffmpeg-missing` self-test case depends on the `control` case to provision the native venv; a `native.sh check venv` first would make it stand alone;
   - the title's non-ASCII error text says "in a comment" (seen in the design probe). It is a reader message, so it is outside this spec.
   SPEC-012 adds the encoding comment and the `encoding` field to both the reader and this writer. `same_cube_bits` and `explain_refusal` must learn the new field.

4. **Where was the worst defect caught?** — verify. There was no writer defect; round 1 found three checks that could not fail.

5. **What can a user do now that they couldn't before?**
   — Before, the crate could read `.cube` files but not write them. Now `write` produces Adobe or Resolve files with `Fixed(0..=9)` or `RoundTrip` digits:
   - the bytes are identical on aarch64, x86_64, MSRV 1.90 and wasm32;
   - written in the cube's own dialect with `RoundTrip`, every accepted file reads back bitwise-equal;
   - the digit check covers all 4,192,304,006 finite `f32` values the reader accepts;
   - OCIO and ffmpeg load or reject each of 13 sample files exactly as the pinned table says;
   - the `parse_write_parse` fuzz target runs 10 minutes clean in CI.
