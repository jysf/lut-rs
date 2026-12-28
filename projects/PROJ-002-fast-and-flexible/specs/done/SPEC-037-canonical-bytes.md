---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-037
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: high                   # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  id: PROJ-002
  stage: STAGE-008
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-016, DEC-015, DEC-004, DEC-006, DEC-003, DEC-014]  # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-011, SPEC-012, SPEC-022, SPEC-038, SPEC-039]  # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-008's <capability>". Optional; null is acceptable.
value_link: "Delivers STAGE-008's versioned `canonical_bytes`: one byte form per look for hashing and caching, its format recorded in DEC-016."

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
  tokens_estimate: 30000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-27
      notes: "orchestrator design session, main-loop, not separately metered (a canonical_bytes prototype and T1 to T5 in a scratch copy: the corpus probe, the -0.0 apply_f32 probe, the round trip, size and time, twelve mutants run against it; DEC-016, the design and HANDOFF-107)."
    - cycle: build
      handoff: HANDOFF-107
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 8229816
      estimated_usd: 1.65
      duration_minutes: 32
      recorded_at: 2026-12-27
      notes: "tokens_total re-summed by the orchestrator from the subagent transcript (55 messages). No STOP rule fired. Two files outside the spec outputs changed, ci/package-files.txt and the timeline: see Handback deviations."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 4892208
      estimated_usd: 2.16
      duration_minutes: 14
      recorded_at: 2026-12-27
      notes: "re-summed by the orchestrator from the subagent transcript (38 messages). Verify of 1fc0475..44b4fea, verdict approved at 44b4fea: just gates exit 0 (test 1,819 passed, msrv 542, wasm-test 576; canonical 5 of 5 on the wasm32 release line); T1 to T5 printed lines and digest reproduced in debug and release; M1 to M12 re-run, each failing at least its named tests, plus four own mutants (flag bits swapped, domain hi before lo, Shaped kind 2, token length byte dropped) caught; fuzz parse_write_parse 60 s with LUT_RS_FUZZ_FAULT=canonical exit 1 (K3), 60 s clean (424,925 runs), 20 s with a real title-bytes fault and no hook exit 1 (K3)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-27
      notes: "orchestrator ship session, main-loop, not separately metered: the build and verify costs re-summed, verify's two doc gaps fixed, the build PR opened, reflection, signals, archive."
  totals:
    tokens_total: 13122024
    estimated_usd: 3.81
    session_count: 4
shipped_at: 2026-12-27
---

# SPEC-037: `Cube::canonical_bytes` and its DEC

## Context

STAGE-008 (PROJ-002), first backlog spec. The project brief promises a versioned
`canonical_bytes` for hashing, so caches and asset pipelines can key LUTs by content; its risk
list names the format as a compatibility promise that is expensive to undo once published, so it
comes first in the stage. By user decision (2026-12-27) the body (kind, sizes, domains, entries)
and DEC-015's encoding are the content; `TITLE`, comments, unknown keywords and the dialect are
not. The stage left the video-range flags to this design: they are content (DEC-016).

## Goal

`Cube::canonical_bytes()` returns one versioned byte form per cube: equal content gives equal
bytes and different content different bytes, bit-identical on x86_64, aarch64 and wasm32, with its
format, version tag, content split, `-0.0` and NaN rules and change policy recorded in DEC-016.

## What the design probe found

A prototype of `src/canonical.rs` and of T1 to T5 below ran in a scratch copy of `main` at
`81459d3` on 2026-12-27 (Apple M4 Pro). The figures here are from it.

1. **`-0.0` is content.** Identity tables (`D1` 9, `D3` 5, `Shaped` of both) with every `0.0` entry
   flipped to `-0.0`, applied with `apply_f32` to a 20 x 20 x 20 grid (0 to 1 in sixteenths, `-0.0`,
   `-0.25`, `1.5`): 871 to 1,200 of 24,000 outputs differ in their sign bit at strength 1, for both
   interpolations; none at strength 0.5. `Lut3d`'s `PartialEq` calls the two tables equal. So the
   bytes keep every entry's bit pattern (DEC-016); canonicalising `-0.0` is mutant M2.
2. **NaN cannot occur.** Every entry is finite (`TableError::NonFinite`) and every domain bound is
   finite (`DomainError`), so no NaN rule is needed; the rustdoc says why.
3. **The corpus.** 58 accepted tables. One has `-0.0` entries (`tier1/number_negative_zero.cube`),
   none has a `-0.0` domain bound, one sets both video-range flags (`tier1/video_range.cube`), three
   carry an encoding comment, three a title, 15 comments, one an unknown keyword.
4. **Round trip.** Each of the 58, with its comments cleared, written with `Precision::RoundTrip`
   in its own dialect and read back, gives the same bytes (58 of 58). Four of the 58 cannot be
   written with their comments, because the writer refuses a comment that looks like the encoding
   comment or makes a line over 250 bytes; clearing comments is right, since they are not content.
   `Precision::Fixed(6)` changes 3 of the 58, because it rounds values.
5. **Size and time** (release build, host). `D3` 33: 431,295 bytes in 38 µs; `D3` 65: 3.30 MB in
   0.47 ms; `D3` 129: 25.8 MB in 3.7 ms; `D3` 256: 201.3 MB in 34 ms; `D1` 65,536: 786,483 bytes in
   66 µs. Over the corpus the bytes are 1.42 MB against 2.83 MB of `RoundTrip` text.
6. **The kind byte is redundant for injectivity.** A `D1` and a `D3` (or a `Shaped`) cannot collide
   even with one kind code, because the size field fixes the entry count; so M8 (one code for `D1`
   and `D3`) is caught by the decoder (T2) and the digest (T5), not by a collision in T4.
7. **The fuzz limits hold, by arithmetic** (signal `fuzz-limits-by-arithmetic`). Every fuzz
   target runs with `-malloc_limit_mb=2` and `-max_len=65536` (`ci/gates.sh`). A `Shaped` cube's
   bytes hold both tables in one `Vec`, so the bound is on the sum. The cube route
   (`generate_cube`) makes 1D tables of at most 64 entries and 3D tables of at most 9^3 = 729, so at
   most 9,334 bytes. The text route parses at most 65,536 bytes, and every entry takes at least 6
   (`0 0 0` and LF), so fewer than 10,923 entries in all tables together: at most 9 + 2 x 24 + 2 x 28
   + 12 x 10,922 = 131,177 bytes. Both are far under 2 MiB.
8. **Every mutant M1 to M12 below ran against the prototype** and failed the tests its row names
   (design checklist line 13); the prototype's `src/canonical.rs` passed clippy with the crate's
   lints and built `no_std`.

## The API

```rust
impl Cube {
    /// The format version `canonical_bytes` writes in byte 4.
    pub const CANONICAL_VERSION: u8 = 1;

    /// The versioned byte form of this cube's content (DEC-016).
    pub fn canonical_bytes(&self) -> Vec<u8>;
}
```

The layout is DEC-016's table, exactly: magic `LRCB`, version `1`, kind (`1` `D1`, `2` `D3`,
`3` `Shaped`), the input and output DEC-015 token texts each as a length byte then ASCII, the
video-range byte (bit 0 input, bit 1 output), then each table (shaper first) as its size `u32`, six
domain `f32` bit patterns (lower red, green, blue, then upper) and its entries in stored order, all
little-endian. The token text is `Space`'s `Display`. The bytes are built in one `Vec` with its
capacity set to the exact length, computed with saturating arithmetic (the capacity is a hint, so an
overflow cannot make the output wrong; no table the crate accepts comes near `usize::MAX` on a
32-bit target). A token length that did not fit a byte is impossible (the longest of the 53 v1
tokens is `log/davinci-intermediate`, 24 bytes); the code must not panic on it all the same.

## Inputs

- **Files to read:** `decisions/DEC-016-canonical-bytes-format-v1.md` (the format, normative);
  `src/model/cube.rs`, `src/model/lut1d.rs`, `src/model/lut3d.rs`, `src/model/domain.rs` (the
  accessors `size`, `domain`, `table`, `lo`, `hi`); `src/encoding.rs` (`Space`'s `Display`);
  `src/gpu.rs` (`to_rgba_f32`, the allocation precedent); `tests/compose.rs` T5 (the FNV-1a digest
  pattern); `tests/apply_u16_corpus.rs` (the corpus loader with its MANIFEST checks);
  `fuzz/fuzz_targets/parse_write_parse.rs` and `fuzz/src/check.rs` (W1 to W4).
- **Related code paths:** `src/lib.rs` (module list), `ci/gates.sh` (the `wasm-test` release line).

## Outputs

- **Files created:**
  - `src/canonical.rs`: `Cube::CANONICAL_VERSION` and `Cube::canonical_bytes`, with rustdoc that
    states the content split, the `-0.0` rule, why NaN cannot occur, the allocation (about the size
    of the table, up to 201 MB for a 256-point table) and the change policy, pointing at DEC-016; a
    doctest that checks the first five bytes are `LRCB` and `1` and that a retitled cube gives the
    same bytes.
  - `tests/canonical.rs`: T1 to T5.
- **Files modified:**
  - `src/lib.rs`: `mod canonical;`.
  - `ci/gates.sh`: `--test canonical` added to the `wasm-test` gate's release line.
  - `fuzz/src/check.rs` and `fuzz/fuzz_targets/parse_write_parse.rs`: properties K1 to K4 and the
    `LUT_RS_FUZZ_FAULT=canonical` hook (below).
  - `docs/api-contract.md`: a section "Canonical bytes (SPEC-037)" under "v0.2 additions": the
    signature, the content split, the layout by reference to DEC-016 with the byte-count formula,
    the `-0.0` rule and the change policy.
  - `docs/data-model.md`: the "Schema Evolution" sentence names DEC-016.
  - `README.md`: a Features bullet ("Hash a look").
  - `CHANGELOG.md`: Unreleased, Added.
  - `decisions/INDEX.md`: already regenerated at design for DEC-016; regenerate if DEC-016 changes.
- **New functions:** `Cube::canonical_bytes`; **new constant:** `Cube::CANONICAL_VERSION = 1`. No
  new error type, flag or option.

## Acceptance Criteria

- [ ] `canonical_bytes` gives DEC-016's layout exactly: T1's 99 bytes for its cube, and T2's
  decoder reconstructs the kind, both tokens, the flags, every size and every domain and entry bit
  pattern of all 58 corpus tables and 60 built cubes, with no trailing byte.
- [ ] Title, comments, unknown keywords and the dialect do not change the bytes, and a `RoundTrip`
  write read back gives the same bytes for all 58 corpus tables (T3).
- [ ] A change of one entry by one ULP, `0.0` to `-0.0`, a domain bound, either encoding side or
  either video-range flag changes the bytes, and every pair of corpus or built cubes with different
  content has different bytes (T4).
- [ ] The corpus digest is the one literal `0xD956_A0C2_6BDD_B988` on x86_64, aarch64 and wasm32
  (T5, in the debug runs and the `wasm-test` release line).
- [ ] The `parse_write_parse` fuzz target checks K1 to K4 on every cube; a 60-second run with
  `LUT_RS_FUZZ_FAULT=canonical` fails with `canonical property failed:`, and a 60-second run
  without it is clean.
- [ ] No `unsafe`, no panic path, no dependency; `no_std + alloc` builds; every gate green.
- [ ] DEC-016, the rustdoc, `docs/api-contract.md`, `docs/data-model.md`, the README and the
  CHANGELOG say the same thing about the content, `-0.0` and the change policy.

## Failing Tests

All in `tests/canonical.rs`. "Corpus" is every table the lenient reader accepts under
`tests/corpus/tier1` to `tier3`, loaded and checked against the tier-1 MANIFEST as
`tests/apply_u16_corpus.rs` does (58 tables; assert the count). "Built" is 60 cubes: the bodies
`D1` identity 5, `D3` identity 3, `D3` identity 3 entries over the domain
`[-0.5, 0, 0.25]..[1.5, 2, 1]`, `D3` identity 3 with entry 0's green set to `-0.0`, and `Shaped`
(`D1` 5 then `D3` 3); each with three encodings (`UNKNOWN`; `display/srgb/srgb` to
`scene-linear/aces-ap1`; `log/arri-logc4` to `unknown`) and the four video-range flag pairs.

- **T1 `canonical_golden`:** the cube `D1` identity 2, encoding `display/srgb/srgb` to
  `scene-linear/aces-ap1`, video range input only, gives exactly these 99 bytes, and
  `Cube::CANONICAL_VERSION == 1`:
  ```
  4C 52 43 42 01 01 11 64 69 73 70 6C 61 79 2F 73
  72 67 62 2F 73 72 67 62 15 73 63 65 6E 65 2D 6C
  69 6E 65 61 72 2F 61 63 65 73 2D 61 70 31 01 02
  00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
  00 80 3F 00 00 80 3F 00 00 80 3F 00 00 00 00 00
  00 00 00 00 00 00 00 00 00 80 3F 00 00 80 3F 00
  00 80 3F
  ```
- **T2 `canonical_decodes`:** a decoder written in the test from DEC-016's table (not from
  `src/canonical.rs`) reads each corpus and built cube's bytes: the magic, version 1, the kind code
  for its body, the input and output tokens equal to `Space`'s `Display`, the flags byte, then each
  table's size, six domain bit patterns and `entries * 3` entry bit patterns, equal to the cube's
  own; the read ends exactly at the last byte. Prints `CANONICAL decoded=118`.
- **T3 `canonical_ignores_file_text`:** for each corpus and built cube, a copy with another title,
  another comment list and another unknown keyword gives the same bytes; for a cube that is not
  `Shaped` and has no video-range flag, a copy with the other dialect gives the same bytes; and the
  cube with its comments cleared (and its dialect set to Resolve if a flag is set), written with
  `Precision::RoundTrip` and read back, gives the same bytes. Every corpus table must be writable
  that way; a built cube the writer refuses (a per-channel domain in Resolve) is counted as
  skipped. Prints `CANONICAL roundtrip=109 skipped=9`.
- **T4 `canonical_sees_content`:** every pair of corpus or built cubes whose body, encoding or
  video range differ has different bytes (bodies compared by kind, sizes and the bit patterns of
  every domain bound and entry, not by `PartialEq`, which calls `-0.0` equal to `0.0`); and against `D3` identity 3, each of these changes gives
  different bytes, and the changes differ from each other: entry 13's blue one ULP up; entry 0's
  green `-0.0`; the domain's lower blue bound `-0.0`; the input encoding `log/arri-logc4`; the
  output encoding `log/arri-logc4`; the input flag; the output flag.
- **T5 `canonical_digest`:** FNV-1a 64 (offset `0xCBF2_9CE4_8422_2325`, prime
  `0x0000_0100_0000_01B3`) over the corpus cubes' bytes in corpus order equals
  `0xD956_A0C2_6BDD_B988`, one literal for every target; prints `T5 digest = 0xD956A0C26BDDB988`.

**Nearest wrong behaviours** (design checklist lines 1 and 13). Each ran against the prototype as
a scratch edit of `src/canonical.rs`, with `cargo test --release --test canonical`; the build runs
each again and restores it.

| # | Edit | Fails |
|---|---|---|
| M1 | entries written big-endian | T1, T2, T5 |
| M2 | entries written as `(v + 0.0).to_bits()` (`-0.0` canonicalised) | T2, T4, T5 |
| M3 | the title's bytes written after the flags byte | T2, T3, T5 |
| M4 | both tokens left out | T1, T2, T4, T5 |
| M5 | the flags byte always 0 | T1, T2, T4, T5 |
| M6 | `Shaped`'s 3D table written before its shaper | T2, T5 |
| M7 | the domain's lower bound left out | T1, T2, T4, T5 |
| M8 | `D3`'s kind code 1, as `D1`'s | T2, T5 |
| M9 | the size written as a `u16` | T1, T2, T5 |
| M10 | the version byte left out | T1, T2, T5 |
| M11 | the dialect written as a byte after the flags | T1, T2, T3, T5 |
| M12 | the output token written in place of the input token | T1, T2, T4, T5 |

**Fuzz properties** (in `fuzz/src/check.rs`, called by `parse_write_parse` for every cube it builds
on both routes, after the W checks):
- **K1:** the bytes start with `LRCB` and `Cube::CANONICAL_VERSION`.
- **K2:** the length is DEC-016's formula for the cube.
- **K3:** a clone with its title, comments and unknown keywords replaced gives the same bytes.
- **K4:** when the cube, with comments cleared, writes in its own dialect with
  `Precision::RoundTrip`, the read-back gives the same bytes.

A failed K property panics with `canonical property failed: <K-name and reason>`. The test-only
hook `LUT_RS_FUZZ_FAULT=canonical` (read by the target, never by `check.rs`, as the `write` hook is)
makes the target compare K3 against the clone's bytes with their last byte flipped, so K3 must
fire. Show it red with a 60-second host run (exit 1, the message), and a 60-second run without it
clean (design checklist line 7). No gate self-test case is added, as for SPEC-036's hook.

Before the handoff, the design checklist in AGENTS.md §15 was walked: line 1 and 13 (the table
above, run against the prototype); 3 (the corpus probe, finding 3); 5 (the corpus count asserted,
the MANIFEST checked); 7 (the hook); 9 (the claim appears in DEC-016, the rustdoc, the contract,
`docs/data-model.md`, the README and the CHANGELOG, and the technical brief's signature line
(`docs/brief/lut-rs-technical-brief.md`, already right); a grep for `canonical` finds no other use); 11
(every content field has a T4 change and every file-text field a T3 change); 12 (every figure above
is from the probe). Line 14 does not apply: there is no speed criterion.

## Non-Goals

- A hash function or any dependency for one: the caller hashes the bytes.
- A parser for the canonical form; the test decoder in T2 is test code only.
- A streaming or non-allocating form (DEC-016 names it as a revisit trigger).
- Any change to `write`, the text format or an existing output bit.

## Notes for the Implementer

- DEC-016 is normative. If the code and DEC-016 disagree, stop and report; do not change either.
- The prototype is gone; the figures and the 99 bytes above are what it gave. If T1, T2's count,
  T3's counts or T5's digest come out different, stop (`[?]`): the format must not move to fit a
  test.
- `Space`'s `Display` writes the token; in `no_std` use `alloc::string::ToString` (the prototype
  did, and built).
- Keep `canonical_bytes` free of float arithmetic: only `to_bits` and byte copies.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — List every file the gates touch in the Outputs, not only the code, tests and docs.
   `ci/package-files.txt` was missing, and so was how the wasm32 run gets the corpus (wasmtime reads
   no files). The builder solved both correctly, but the design should have named them. Otherwise,
   the design's prototype and mutant runs (checklist line 13) meant every pinned figure and every
   mutant matched at build and verify on the first try.

2. **Does any template, constraint, or decision need updating?**
   — Not changed now; recorded in `guidance/signals.yaml`:
   - `outputs-gate-side-files` (lesson, N=1, new): a spec that adds a `src/` file should list
     `ci/package-files.txt`, and a spec whose tests read files on wasm32 should say they embed them.
   - `signed-zero-in-exactness-claims`: applied, not a new case. The design probed `-0.0` first,
     and DEC-016 keeps it distinct because it changes `apply_f32` output bits.

   DEC-016 is new with this spec, and nothing else needs changing.

3. **Is there a follow-up spec I should write now before I forget?**
   — Possibly, at the stage close: destructure `Cube` exhaustively in `src/canonical.rs`, so a new
   `Cube` field fails to compile there until someone decides whether it is content (DEC-016's change
   policy names that case). Not urgent: `Cube` gains fields only by a spec, which would read DEC-016.

4. **Where was the worst defect caught?**
   — none
   *(No defect at build or verify. The build's two deviations, the package list and the embedded
   corpus, were gaps in the spec's Outputs, and verify accepted both. Verify found two small doc
   gaps (unknown keywords in the README, the release rule in the rustdoc), fixed at ship.)*

5. **What can a user do now that they couldn't before?**
   — A cache or asset pipeline can key LUTs by what they do, not by their file text: two files with
   the same table, encoding and video-range flags get the same key, even if their title, comments or
   dialect differ, on every platform.
     Technical: `Cube::canonical_bytes() -> Vec<u8>` and `Cube::CANONICAL_VERSION = 1`, format v1
     in DEC-016. It is little-endian: magic `LRCB`, the version, the body kind, the DEC-015 tokens,
     the flags, then each table's size, domain and entry bit patterns, with `-0.0` kept. A 33-point
     table gives 431,295 bytes in about 38 µs on an Apple M4 Pro. The corpus digest
     `0xD956A0C26BDDB988` is pinned on x86_64, aarch64 and wasm32, and `parse_write_parse` checks
     K1 to K4 on every fuzz cube.
