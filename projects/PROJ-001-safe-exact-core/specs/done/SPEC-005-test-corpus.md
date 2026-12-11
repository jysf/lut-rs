---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-005
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: L             # stamped at ship: what it ACTUALLY took, same scale.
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
  decisions: [DEC-005, DEC-009, DEC-011, DEC-012]                    # [DEC-NNN, DEC-MMM]
  constraints: [oracles-shown-red, provenance-and-clean-room, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-001, SPEC-002, SPEC-003, SPEC-004]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-002, SPEC-003, SPEC-004]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-001's <capability>". Optional; null is acceptable.
value_link: "Advances STAGE-001's delivery of a corpus that the parsers and evaluators are checked against."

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
  tokens_estimate: 15000000
  sessions:
    - cycle: design
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-03
      notes: "main-loop, not separately metered"
    - cycle: build
      handoff: HANDOFF-015
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 41446740
      estimated_usd: 6.90
      duration_minutes: 37
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete build subagent transcript (140 messages before the rework turn, each message.id counted once at its largest output), replacing the 39,852,271 floor. The rework turn after verify round 1 (10,368,024) is recorded as a second build session in the spec; this handback.tokens_total is the first build session only. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a1fa20b5c8863bf0e (each message.id once): input 279, output 182,089, cache write 5m 398,797 / 1h 0, cache read 40,865,575."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 10368024
      estimated_usd: 2.38
      duration_minutes: 10
      recorded_at: 2026-12-03
      notes: "Rework after verify round 1 (PR 30). Re-summed by the orchestrator from the complete builder transcript: 24 unique message ids after the round 1 verdict, each counted once at its largest output, replacing the 9,475,626 the builder reported. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a1fa20b5c8863bf0e (each message.id once): input 50, output 27,610, cache write 5m 445,569 / 1h 0, cache read 9,894,795."
    - cycle: verify
      handoff: HANDOFF-017
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 9636982
      estimated_usd: 4.09
      duration_minutes: 9
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete verify round 1 subagent transcript (55 messages, each message.id counted once at its largest output), replacing the 8,487,253 floor. Reviewed merged PR 29 at fea208f; verdict punch list. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-aa1d9e509f19b854d (each message.id once): input 109, output 53,516, cache write 5m 230,312 / 1h 0, cache read 9,353,045."
    - cycle: verify
      handoff: HANDOFF-018
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 6207583
      estimated_usd: 2.98
      duration_minutes: 8
      recorded_at: 2026-12-03
      notes: "Re-summed by the orchestrator from the complete verify round 2 subagent transcript (46 messages, each message.id counted once at its largest output), replacing the 5,683,748 floor. Reviewed rework PR 30 at 241a252; verdict approved. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-ad06325ac6dc96791 (each message.id once): input 93, output 45,699, cache write 5m 173,951 / 1h 0, cache read 5,987,840."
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
    tokens_total: 67659329
    estimated_usd: 16.35
    session_count: 6
shipped_at: 2026-12-03
---

# SPEC-005: Test corpus

## Context

DEC-009 defines four corpus tiers and the rule that the suite passes without the fetched tier. Every later reader, writer and evaluation spec runs against these files. Three things shape this spec: there is no parser or writer yet (so the corpus cannot be validated by the reader, and tier 1 cannot use the crate's own writer); the oracle tool now exists (SPEC-004) and can bake tool-generated LUTs offline; and the design probe found that a 65-point identity file is about 7 MB of text, which is a decision for the architect (see "Verified at design time").

It adds test data, one integration test and small scripts. It adds no library code and no dependency. It depends on SPEC-002 (ledger and NOTICE rules), SPEC-003 (`bake`, `identity`) and SPEC-004 (`oracle/`).

## Goal

`tests/corpus/` holds tier 1 (synthetic, committed, regenerated and compared on every `cargo test`), tier 2 (tool-generated, committed, one sidecar per file recording the exact command and tool versions, and a `--check` that re-generates and compares), tier 3 (permissively licensed third-party files, each confirmed and listed in `NOTICE`, possibly none), and a tier-4 fetch script that verifies checksums and writes only to an ignored cache. A manifest maps every row of the brief's reader-behaviour table to a minimal file with the expected lenient and strict outcomes, and records what OCIO does with each. The tests are shown failing on deliberately broken corpora with passing controls.

## Verified at design time (AGENTS.md section 12 probe)

Run on 2026-12-03, host tools only (ffmpeg 9.0.2, OCIO 2.6.0 via the `opencolorio` wheel, which matches `oracle/PINS`). No Docker was needed or used.

- **`ociobakelut` bakes offline.** With `OCIO=ocio://default` (a built-in configuration), `ociobakelut --inputspace ACEScg --outputspace "sRGB - Texture" --cubesize 5 --format iridas_cube a.cube` wrote a 3D file starting `LUT_3D_SIZE 5`, and with `--shaperspace ACEScct --shapersize 8 --format resolve_cube` it wrote `LUT_1D_SIZE 8`, `LUT_1D_INPUT_RANGE <lo> <hi>`, `LUT_3D_SIZE 5` and the rows (the shaper rows follow the header, then the 3D rows). So tier 2's "both dialects, with and without a shaper" is reachable with the tools already pinned. Output values included negative and above-1 numbers for out-of-gamut input, which is useful for the "never clamp" row.
- **Not probed:** whether `resolve_cube` without `--shaperspace` writes a 3D-only file and which dialect keywords it then uses; whether the tool's text is byte-identical between macOS and Linux builds; the licence of the built-in configuration the values derive from (the sidecar and `NOTICE` must record it); tier-3 candidates were found by a web search summary only: `cybars69/lut-s` and `IRCGraphic/D-Cinelike-and-Normal-Blockbuster-LUTs` are reported as CC0-1.0 repositories, and two other collections reported as free are not redistributable (`RocketStock` and `FilterGrade` free packs, marked no redistribution) or need attribution only (CC BY 4.0). None of these pages was read; the build agent reads each licence file at a pinned commit.
- **Size.** A 65-point identity has 274,625 rows; at about 27 bytes a row that is about 7 MB, and 33 points is about 1 MB. DEC-009 and the brief list identities at 2, 17, 33 and 65 as committed. This spec commits 2, 17 and 33 and produces 65 in memory (the generator and `oracle.py gen-identity` already produce any size). That is a deviation from the wording of DEC-009 tier 1; it goes to `guidance/questions.yaml` for the architect, and the corpus manifest names the 65-point case so it is not forgotten.

## Inputs

- **Files to read:** `decisions/DEC-005-reader-dialects-grammar-limits.md`, `decisions/DEC-009-oracles-provenance-corpus.md`, `docs/brief/lut-rs-technical-brief.md` (sections "Reader behaviour", "Corpus", "Verification"), `docs/provenance.md`, `tests/provenance_ledger.rs` and `tests/table_types.rs` (test style), `oracle/oracle.py`, `oracle/run.sh`, `oracle/selftest.sh`, `oracle/FINDINGS.md`, `oracle/PINS`, `.gitignore`, `Cargo.toml`.
- **Tools, run only:** `ociobakelut`, `ociochecklut` (from the pinned OCIO wheel) and `curl` or `shasum` for the fetch script. Never read tool source.
- **Web access:** needed for tier 3 licence pages and file hashes.

## Outputs

- **Files created:**
  - `tests/corpus/README.md`: the layout, how each tier is produced and checked, and the rule that tier 4 is never needed.
  - `tests/corpus/NOTICE`: attribution and terms for every tier-2 file's configuration and every tier-3 file (source URL, commit, licence, file sha256, retrieval date). If tier 3 is empty, it says so in one line.
  - `tests/corpus/tier1/*.cube` and `tests/corpus/tier1/MANIFEST.tsv`: see "Tier 1".
  - `tests/corpus/tier2/*.cube`, one `<name>.cmd` sidecar each, and `tests/corpus/regen_tier2.sh`: see "Tier 2".
  - `tests/corpus/tier3/` with its files (zero allowed) and their entries in `NOTICE`.
  - `tests/corpus/fetch_tier4.sh`, `tests/corpus/tier4.list` (zero or more `name<TAB>url<TAB>sha256<TAB>note` lines), and `tests/corpus/fetch_selftest.sh`.
  - `tests/corpus.rs`: the generator, the checks and their red cases (below). Standard library only.
  - `tests/corpus/observe_ocio.sh`: runs `ociochecklut` on each tier-1 file via `oracle/run.sh` and prints `file<TAB>accept|reject<TAB>message`, to fill the manifest's `ocio` column.
- **Files modified:**
  - `.gitignore`: `tests/corpus/cache/`.
  - `oracle/selftest.sh`: tighten `compare_max_abs_just_over` and `compare_min_exact_just_over` so an added slack of 1e-5 (and, for `--max-abs`, 1e-6 on a bound of 1e-6) turns them red, per the SPEC-004 follow-up; show each with a mutant.
  - `docs/provenance.md`: a row for the tier-3 sources if any file is added (ID `P-13` onward, `verified` with the read date), otherwise none.
  - `guidance/questions.yaml`: the 65-point identity question; any finding that contradicts DEC-009 or DEC-005.
  - `.github/workflows/oracle.yml`: also run `tests/corpus/regen_tier2.sh --check` and `tests/corpus/fetch_selftest.sh` in the oracle job's environment (not in `cargo test`).
- **Tier 1** (`tests/corpus/tier1/`, generated by `tests/corpus.rs`, committed, compared byte for byte on every run):
  - Identities, 3D at sizes 2, 17 and 33 and 1D at sizes 2 and 17 (size 65 in memory only). Row text uses Rust's shortest round-trip `f32` formatting, `LUT_3D_SIZE N` or `LUT_1D_SIZE N` first, `\n` line ends, a trailing newline. The generator is test code (a `write_cube` helper), not the crate's writer, which does not exist yet; STAGE-002 adds a test that the real writer reproduces these bytes.
  - Analytic transforms baked with `Lut3d::bake` at size 17 using only basic `f32` operations (no `powf`, no `mul_add`): channel swap, invert, gamma 2 (`x * x`), and a saturation matrix with Rec.709 luma weights written as a fixed expression. Each has a one-line header comment naming the transform.
  - One minimal file per reader-behaviour row of the brief's table (about twenty; the manifest lists them). A file is the smallest valid `.cube` that exhibits only that row's condition: 2-point 3D, eight data rows (or a 2-point 1D). Two files for rows that depend on a pair (for example `DOMAIN_*` and `*_INPUT_RANGE`). The BOM file starts with `EF BB BF`; the CRLF file ends lines with `\r\n` and a separate file uses a lone `\r`; the long-line file has a line of exactly 251 bytes; the size-limit files declare `LUT_3D_SIZE 257` and a size that is huge but within `u32`, with no rows (they must never allocate).
  - `MANIFEST.tsv`: `file`, `row` (the brief's row name), `lenient`, `strict` (each `accept`, `accept+warn` or `error`, from the brief and DEC-005), `ocio` (what OCIO 2.6.0 did, from `observe_ocio.sh`), `note` (any divergence between OCIO and the brief, never edited to match).
- **Tier 2** (`tests/corpus/tier2/`): baked with `ociobakelut` and `OCIO=ocio://default` (or another built-in, named in the sidecar): an Adobe-dialect 3D file (`iridas_cube`), a Resolve-dialect file with a 1D shaper and a 3D table (`resolve_cube` with `--shaperspace`), a Resolve-dialect 3D-only file if the tool writes one, and a file with out-of-range values. Size 17 for 3D, 1024 for the shaper, so each file is about 150 KB or less. Each `.cmd` records the exact command line, the environment variable, the OCIO version and the file's sha256. `regen_tier2.sh --check` re-runs every command into a temp dir and compares bytes; `regen_tier2.sh` rewrites the files. If the macOS and Linux outputs differ, the committed bytes are the pinned container's and the host check prints the difference as informational; record which in `README.md`.
- **Tier 3** (`tests/corpus/tier3/`): at most three third-party files, each at most 1.5 MiB, only if the licence applying to that exact file at a pinned commit is read and confirmed to permit redistribution (CC0, MIT or Apache-2.0 or similar, no no-redistribution or share-alike or non-commercial term). Zero is a valid result; say why in `NOTICE`.
- **Tier 4** (`fetch_tier4.sh`): reads `tier4.list`, downloads each URL into `tests/corpus/cache/` (or `$LUT_RS_CORPUS_CACHE`), verifies its sha256, deletes a file whose checksum differs, and never writes outside the cache or touches the committed tree. With an empty or absent list or no network it exits 0 after saying so. `cargo test` never runs it and never needs the cache.
- **Tests in `tests/corpus.rs`** (function names are the contract):
  - `tier1_files_match_generator`: regenerates every tier-1 file in memory and compares bytes with the committed file, naming the first differing file and byte offset.
  - `tier1_manifest_complete`: every manifest row has a file, every `.cube` in `tier1/` has a row, every reader-row name in the brief's table appears once (the test holds the row names as a literal list), and `lenient`/`strict` use only the three allowed values.
  - `tier1_property_checks`: each reader-row file really has the property its row names (BOM bytes, `\r\n` or lone `\r`, a 251-byte line, a missing trailing newline, an indented `#`, a repeated keyword, a keyword after data, a row count that is not N or N cubed, and so on), checked by a small byte-level predicate per row.
  - `notice_matches_files`: every tier-3 file and every tier-2 sidecar has a `NOTICE` or sidecar entry, every entry has a file, and each recorded sha256 equals the file's (a small self-contained sha256 in the test, standard library only, or the recorded value compared via a length-and-checksum written by the generator; if a standard-library sha256 would exceed ~80 lines, use FNV-1a 64 recorded alongside and say so, and keep the sidecar sha256 checked in the shell script).
  - `corpus_size_budget`: total committed bytes under `tests/corpus/` at most 4 MiB.
  - `tier4_absent_is_fine`: the helper that lists cached tier-4 files returns an empty list when the cache directory is missing, and the suite does not otherwise depend on it.
  - `public_friendly_text`: no `NOTICE`, sidecar or README line contains an absolute home-directory path or a username.

## Acceptance Criteria

- [ ] All files in "Outputs" exist; `cargo test --locked` passes on the host and on the MSRV toolchain, `just gates` passes, and `tests/corpus.rs` runs under `wasm32-wasip1` or is gated off there with a stated reason (it reads files, which DEC-012's wasm test run may not allow; if so, gate it with `#[cfg(not(target_os = "wasi"))]` and say so in the handback).
- [ ] Tier 1 identities 2, 17 and 33 (3D) and 2 and 17 (1D) are committed; 65 is produced in memory; the question is in `guidance/questions.yaml`.
- [ ] The manifest covers every row of the brief's reader-behaviour table, each with a file whose property test passes and an `ocio` column filled from a real run.
- [ ] Every tier-2 file has a `.cmd` with command, config, OCIO version and sha256, and `regen_tier2.sh --check` passes in the oracle environment.
- [ ] Tier 3 has zero to three files, each with a `NOTICE` entry giving source URL, commit, licence text location and sha256, or `NOTICE` says none and why.
- [ ] Each red case in "Failing Tests" fails for its stated reason, with a passing control.
- [ ] The two `oracle/selftest.sh` margins are tightened and each is shown red against an added slack of 1e-5.
- [ ] No tool source was read; no file of unconfirmed licence is committed; everything committed is public-friendly (DEC-011).

## Failing Tests

Each red case asserts the failure message names the rule, so it cannot pass for the wrong reason.

- `tier1_files_match_generator`: control passes; a copy of the corpus with one byte changed in `identity_17.cube` makes the comparison fail with that file name and the byte offset; a copy with a trailing newline removed fails with the same file and `length`.
- `tier1_manifest_complete`: a manifest missing one reader row fails naming that row; an extra unlisted `.cube` fails naming the file; a `lenient` value `ok` fails naming the value.
- `tier1_property_checks`: the BOM file with its first byte changed fails naming `bom`; the CRLF file converted to LF fails naming `crlf`; the long-line file with a 250-byte line fails naming `long_line` (the threshold is 250, so 250 passes the row for "accept" files elsewhere and 251 is the failing-boundary case; use both 250 and 251 and show the 251 file is the one the row names).
- `notice_matches_files`: a tier-3 file with one changed byte fails on the checksum; a file with no `NOTICE` entry fails naming it; an entry with no file fails naming it.
- `corpus_size_budget`: a synthetic 5 MiB listing fails with the budget in the message; the real corpus passes.
- `fetch_selftest.sh` (shell): a `file://` URL with the right sha256 lands in a temp cache; the same URL with a wrong sha256 exits 1 and leaves no file; a missing list exits 0; a URL whose name contains `..` is refused and nothing is written outside the cache.
- `regen_tier2.sh --check`: control passes; a sidecar with an edited command line (different cube size) fails naming the file.

## Non-Goals

- No parser, writer or evaluator, and no test that the crate reads any of these files (STAGE-002 adds that). The expected outcomes in the manifest are the brief's and DEC-005's; nothing verifies them until the reader exists, except OCIO's recorded behaviour.
- No fuzz seeds, no benchmark inputs.
- No dev-dependency (no `sha2`, no `lut-cube`); a hash helper is standard library only.
- No third-party file without a read, confirmed licence; no file from a source marked no-redistribution or share-alike.
- No change to DEC-005 or DEC-009; contradictions go to `guidance/questions.yaml`.
- No Docker requirement: every script runs through `oracle/run.sh`, which uses the host tools when `ORACLE_HOST=1`.

## Notes for the Implementer

- Use `ORACLE_HOST=1` for development. The host's ffmpeg 9.0.2 and OCIO 2.6.0 match `oracle/PINS`; `oracle/run.sh` and the self-test check this. Do not start Docker. CI runs the pinned container; if tier-2 bytes differ between host and CI, regenerate from the CI output and record it.
- Row names in `tests/corpus.rs` come from the brief's table; copy them exactly and let the test compare against the manifest. If the brief's table and DEC-005 disagree on a row (for example keyword case, which is open), record the row as `open` in the manifest and a note, not a guess.
- Float text must come from one place (the generator) so the committed files and the in-memory comparison cannot disagree. Do not use `powf`, `exp`, `ln` or `mul_add` in tier-1 transforms: their results are not bit-stable across platforms.
- The tier-1 test reads files with `std::fs`. Gate it off under WASI if the wasmtime run has no file access, and say so; the host and MSRV runs still cover it.
- Tier 3: read the licence file of the repository at a pinned commit and any per-file notice; a repository-level CC0 is acceptable only if nothing in the repository says some files are different. Record the commit SHA, not a branch. If any doubt remains, commit nothing from that source.
- Branch `feat/spec-005-test-corpus`, one PR, description from `just pr-body SPEC-005 build`. Cost: sum your transcript after your last commit, push and CI wait, or label it a floor; do not append your own session to `cost.sessions`.

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback and the two verify rounds; edit if you disagree.*

1. **What would I do differently next time?**
   — Design the self-test for the host it will run on. The first build committed tier-2 bytes from a macOS host that the Linux container could not reproduce, so the container's bytes had to be adopted afterwards, and the strict path could then not be shown red on a host where three files really differ (a case is red with or without damage). Also settle the wording conflicts in the spec before build: "appears once" against "two files for pair rows", and "record as open" against the three allowed values, were resolved by the builder alone.

2. **Does any template, constraint, or decision need updating?**
   — Recorded as signals, not edited now: (a) a self-test that runs where some outputs really differ cannot show its strict path red there; a host-tools wrapper with `ORACLE_HOST` unset gives a cheap simulated container mode for mutation runs; (b) a list pinned by a literal in the same test file closes removal mutants but not a consistent edit of list and pin; (c) a self-reported cost is a floor again (build 39.9M reported, 41.4M re-summed). For the architect: DEC-005 against the brief on two rows (`corpus-brief-vs-dec005-rows`), the 14 files where OCIO and the expected outcome disagree (`corpus-ocio-accept-reject`), tier-3 authorship (`corpus-tier3-authorship`), and the 65-point identity (`corpus-identity-65-not-committed`).

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. SPEC-006 (native oracle mode) is already in the backlog and shares `oracle/run.sh`, `oracle/selftest.sh` and the workflow with this one. Non-blocking items for a later spec or STAGE-002: pin the `HOST_DIFFERS` list and loop its host-mode red case over both host-stable files, add a container-mode red case for the sidecar checksum, add an OCIO version guard to `observe_ocio.sh --update`, and punch item 10 (pin expected outcomes to the brief's cells and DEC-005).

4. **Where was the worst defect caught?** — verify (round 1: strict tier-2 byte check not testable, host `--check` too lenient and not tied to the sidecar checksum, found by mutation, not by the build's own tests).

5. **What can a user do now that they couldn't before?**
   — Later reader, writer and evaluation specs now have a corpus to run against: 54 synthetic files with their expected lenient and strict results, five tool-baked files with the exact command recorded, two CC0 third-party files, and a checksum-verified fetch script for larger sets. Every file is checked on each test run, and the corpus records where OCIO's behaviour differs from the expected one.
