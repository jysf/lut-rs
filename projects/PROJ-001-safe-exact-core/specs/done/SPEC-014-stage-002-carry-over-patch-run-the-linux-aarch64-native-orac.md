---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-014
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
  stage: STAGE-003
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-005, DEC-006, DEC-009, DEC-011, DEC-012, DEC-013, DEC-014, DEC-015]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-unsafe-no-panics, zero-runtime-dependencies, test-before-implementation, oracles-shown-red, provenance-and-clean-room, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-002, SPEC-005, SPEC-013]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-003's <capability>". Optional; null is acceptable.
value_link: "infrastructure enabling STAGE-003's oracle evidence: the native oracle on every CI platform, expected outcomes tied to their sources, and the rounding sources evaluation relies on"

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
    - cycle: build
      handoff: HANDOFF-044
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 38114811
      estimated_usd: 6.19
      duration_minutes: 150
      recorded_at: 2026-12-07
      notes: "Re-summed by the orchestrator after the PR merged from the build subagent's full transcript (173 messages, each message.id once at its largest output_tokens): build plus the verify round 1 rework, including the CI waits. Priced 2026-12-10 per component at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $4 1h-write / $0.10 cache-read per MTok) from transcript agent-a96ed36f806ef710c (each message.id once): input 368, output 103,492, cache write 5m 572,207 / 1h 0, cache read 37,438,744."
    - cycle: verify
      handoff: HANDOFF-045
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 14301440
      estimated_usd: 5.20
      duration_minutes: 75
      recorded_at: 2026-12-07
      notes: "Re-summed by the orchestrator from the verify subagent's transcript, messages before the round 2 instruction (84 messages, each message.id once at its largest output_tokens). Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-af574b7b6921b2069 (each message.id once): input 168, output 61,935, cache write 5m 231,345 / 1h 0, cache read 14,007,992."
    - cycle: verify
      handoff: HANDOFF-046
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5240597
      estimated_usd: 2.63
      duration_minutes: 30
      recorded_at: 2026-12-07
      notes: "Re-summed by the orchestrator from the same verify subagent transcript, messages from the round 2 instruction on (21 messages, each message.id once at its largest output_tokens). Rounds 1 and 2 sum to the whole transcript, 19542037. Priced 2026-12-10 per component at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $8 1h-write / $0.20 cache-read per MTok) from transcript agent-af574b7b6921b2069 (each message.id once): input 44, output 16,166, cache write 5m 263,696 / 1h 0, cache read 4,960,691."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-07
      notes: "orchestrator ship session, main-loop, not separately metered"
  totals:
    tokens_total: 57656848
    estimated_usd: 14.02
    session_count: 4
shipped_at: 2026-12-07
---

# SPEC-014: STAGE-002 carry-over patch: run the Linux aarch64 native oracle once, pin the corpus expected outcomes to the brief's cells and DEC-005, verify provenance rows P-01, P-02, P-08 and P-09, and the three SPEC-013 tidy-ups

## Context

Part of STAGE-003 (Evaluation) in PROJ-001. STAGE-002's close carried four items to this stage's first patch:
- the Linux aarch64 native oracle run;
- pinning the corpus expected outcomes to the brief's cells and DEC-005;
- provenance rows P-01, P-02, P-08 and P-09;
- three SPEC-013 tidy-ups.

They touch the oracle, the corpus tests, the ledger and CI. None of them changes library behaviour. Evaluation specs (SPEC-015 onward) rely on the oracle running on every platform CI uses, and on P-09, which names the rounding rules DEC-006 builds on.

## Goal

Close the STAGE-002 carry-over so STAGE-003 starts with no open I/O debt. Each item ends either done with evidence, or, for a document nobody can reach, recorded with what was tried and handed to the user.

## Verified at design time (AGENTS.md section 15 probe)

Read on 2026-12-07 against `main` at `27ed19a`. Nothing was run that changes the repository.

1. **aarch64 native mode.**
   - `oracle/native.sh` line 97 maps `linux aarch64` to `PLAT=AARCH64`, and `oracle/PINS` holds the aarch64 wheel hashes (lines 30, 40, 43, 46).
   - `.github/workflows/oracle.yml`'s `native` job runs a matrix of `ubuntu-24.04` and `macos-15` only (line 41). The aarch64 path has never run.
   - `oracle/FINDINGS.md` line 5 and line 127 record aarch64 only in the **container** (a local Docker build), not native mode.
   - `ubuntu-24.04-arm` is a GitHub-hosted runner, free for public repositories.
2. **The expected outcomes.**
   - `tests/corpus/tier1/MANIFEST.tsv` has 70 rows: `file`, `row`, `lenient`, `strict`, then `ocio` and `notes`. Outcomes are `accept`, `accept+warn` or `error`.
   - Row names are either a brief row (a cell of the brief's "Reader behaviour" table), a variant `<brief row> / <variant>`, or `DEC-005 / ...`, `DEC-015 / ...` and `Synthetic / ...`.
   - `brief_table_matches_row_list` (`tests/corpus.rs` line 2318) pins the brief's first column to `READER_ROWS`. Nothing pins a row's **outcome** to the brief's Lenient and Strict cells, or the DEC rows to their decision. SPEC-005 verify item 10 (HANDOFF-017) showed that changing the generator and the manifest together survives (R4b and R4c: `blank_lines` strict, `number_nan` lenient).
3. **Provenance** (`docs/provenance.md` lines 24, 25, 31, 32; questions `provenance-adobe-cube-spec-unread` and `provenance-resolve-and-ieee-unread`).
   - **P-01.** The Adobe-hosted PDF returned 404 in SPEC-002. A design-time search found two leads: a Wayback Machine snapshot dated 2022-02-20 (`web.archive.org/web/20220220033515/` followed by the Adobe URL, linked from three.js's `LUTCubeLoader` docs), and a copy the `colour` library's docs cite.
   - **P-02.** The forum thread `viewtopic.php?p=232958` returned 403. The same thread is also reachable as `p=232952`. A mirror of the Resolve 18 manual exists, but it only says Resolve reads `.cube` files and shaper LUTs.
   - **P-08 and P-09.** IEEE 754-2019 is paid. P-09 has two parts: half-up integer rounding, defined by DEC-006 (this repository's own decision), and IEEE operation rounding.
4. **The three tidy-ups.**
   - `tests/corpus/observe_ocio.sh`'s self-test holds literal tab characters inside `printf` and `awk` strings (lines 70, 78, 116, 117, 186) and a literal newline inside `printf` strings (lines 87, 90).
   - `ci/gates-selftest.sh` line 317: `fuzz-control` pins the literal `-malloc_limit_mb=2` in its expected command. Nothing stops `ci/gates.sh` from gaining a second literal `-malloc_limit_mb=` that bypasses `FUZZ_MALLOC_LIMIT_MB`.
   - `tests/corpus/regen_tier2.sh` lines 387 to 397: each checksum case's label `$mname` is derived from the same `$assume` that selects the mode, so a case that ran in the wrong mode is still labelled with the intended one.

## Inputs

- **Decisions:** DEC-005 (reader rules), DEC-006 (numeric contract, half-up rounding), DEC-009 (oracle and corpus), DEC-011 (provenance and public content), DEC-012 (gates), DEC-013 (native mode), DEC-014 (fuzz flags), DEC-015 (encoding comment).
- **Brief:** `docs/brief/lut-rs-technical-brief.md`, "Reader behaviour".
- **Code and docs:**
  - `oracle/native.sh`, `oracle/PINS`, `oracle/FINDINGS.md`, `.github/workflows/oracle.yml`;
  - `tests/corpus.rs`, `tests/corpus/tier1/MANIFEST.tsv`, `tests/corpus/README.md`;
  - `docs/provenance.md`, `guidance/questions.yaml`;
  - `tests/corpus/observe_ocio.sh`, `tests/corpus/regen_tier2.sh`, `ci/gates.sh`, `ci/gates-selftest.sh`.

## Outputs

Files modified: each item names its own. No library change, no public API, no dependency, no new gate or fuzz target.

## Behaviour

### Item 1: aarch64 native mode runs in CI

- **The matrix.** `.github/workflows/oracle.yml`'s `native` job runs on `ubuntu-24.04`, `ubuntu-24.04-arm` and `macos-15`. Every step the other legs run, the arm leg runs too.
- **The cache key** includes the runner's architecture, so x86_64 and aarch64 never share a cached venv or ffmpeg build.
- **The result is recorded.** `oracle/FINDINGS.md` gains a "native, Linux aarch64" row next to the existing ones, from the arm leg's printed measurements, with the run's date and job id.
- **If a pinned aarch64 hash is wrong** or a step fails on arm, do not change any pin to make it pass. Stop, set the timeline to `[?]`, and report the step, its log and the hash seen. A pin change needs the user.
- **The tier-2 check** (`regen_tier2.sh --check`) runs in default native mode on the arm leg. Record whether all five files match, or which listed files differ (host-differs leniency applies, as on macOS).

### Item 2: expected outcomes are pinned to their sources

- **A literal cell map.** `tests/corpus.rs` gains `BRIEF_CELLS`: one entry per `READER_ROWS` row, holding the brief's Lenient cell text and Strict cell text **literally**, and the outcome pair each cell means (`accept`, `accept+warn` or `error`).
- **Against the brief.** A test, `brief_cells_match_outcomes`, reads the brief's table and asserts each row's two cells equal `BRIEF_CELLS`'s text exactly. A reworded cell fails until the map is reviewed.
- **Against the manifest.** The same test asserts that each **primary** row of `MANIFEST.tsv` (a row whose name is exactly a brief row, with no ` / ` variant) has the lenient and strict outcomes `BRIEF_CELLS` gives.
- **DEC rows.** `DEC_ROWS` is a literal list of every `DEC-005 / ...` and `DEC-015 / ...` row with its two outcomes, each with a comment naming the decision line it comes from. The test asserts the manifest's DEC rows and `DEC_ROWS` are the same set with the same outcomes, in both directions.
- **Variants and synthetic rows** stay tied to the generator only. Say so in a comment on the test.
- **Red cases**, each with its own cause:
  - a primary row's outcome changed in the manifest and the generator together (HANDOFF-017's R4b: `blank_lines` strict) fails `brief_cells_match_outcomes`;
  - a DEC row changed in both (R4c: `number_nan` lenient) fails it;
  - a reworded brief cell fails it;
  - a DEC row present in the manifest but missing from `DEC_ROWS` fails it.
  Show each as a mutant in the handback, with the failing assertion's message.

### Item 3: provenance rows are retried

The user asked for a retry, and for any document an agent cannot read to be reported back so they can try to get it.

- **P-01.** Try the Wayback snapshot and the copy the `colour` docs cite. If a complete copy of *Cube LUT Specification* 1.0 is read:
  - check the brief's "Facts from the specification" against it, fact by fact, and record each as agrees or differs;
  - record the terms the document states (the brief says CC BY-NC-SA 3.0);
  - set the row to `secondary` (an archived or third-party copy, named exactly), not `verified`, which needs Adobe's own copy.
  A fact that differs is not fixed here: raise it in `guidance/questions.yaml` and stop that item.
- **P-02.** Try `viewtopic.php?p=232952` and any copy of the Resolve developer LUT documentation that names its source. Read the same way: record which Resolve facts it confirms (the two input ranges, the shaper, the video-range flags). Leave the row `unverified` unless a named copy was read.
- **P-08.** Leave `unverified`. Its only user is STAGE-004.
- **P-09.** Split the evidence in the row: the half-up integer rounding cites DEC-006 as this repository's own rule. The IEEE operation rounding stays `unverified` unless the text is read.
- **The ledger's own checks** (`docs/provenance.md` and its tests from SPEC-002) still pass. Do not weaken them; P-02 must not become `verified`.
- **What could not be read** goes in the handback as a list: the row, every URL tried, and the HTTP status or reason. The orchestrator passes that list to the user.
- **Questions.** Update the two provenance questions' notes with the outcome. Close a question only if every row it names is settled.

### Item 4: the three SPEC-013 tidy-ups

- **Literal tabs and newlines.** In `observe_ocio.sh`, write tabs as `\t` (in `printf` formats and `awk -F '\t'`) and end `printf` lines with `\n`. The self-test's output is byte-identical before and after. Show that by diffing the two outputs.
- **One `-malloc_limit_mb`.** A new gate self-test case, `fuzz-limit-literal`, copies `ci/gates.sh`, adds a second hard-coded `-malloc_limit_mb=2` to the fuzz command, and expects a failure naming the line. The check lives in `ci/gates.sh`: it fails if `-malloc_limit_mb=` appears with anything but `$FUZZ_MALLOC_LIMIT_MB` after it. Its control is today's script.
- **Labels from the run.** In `regen_tier2.sh --selftest`, each checksum case checks the mode the run actually reports, not the variable it set. If `regen_tier2.sh` does not print its resolved leniency, add one line to standard error, `regen_tier2: mode <host|container|native>, host-differs <lenient|strict>`, and make the case assert it against its label.

## Nearest wrong behaviour, per item

1. **aarch64:**
   - the arm leg added but a step skipped on it;
   - a cache key without the architecture;
   - a failing hash "fixed" by updating the pin.
2. **The outcome pins:**
   - `BRIEF_CELLS` built by reading the brief, so it can never disagree;
   - a variant row treated as primary;
   - the DEC check in one direction only;
   - a cell compared after trimming or case-folding.
3. **Provenance:**
   - a row marked `verified` from an archived or third-party copy;
   - a fact that differs fixed silently in the brief;
   - a URL that failed left out of the handback.
4. **Tidy-ups:**
   - a `\t` that is not expanded (`awk -F '\\t'`);
   - the literal check matching only `=2`;
   - the label check reading the label it set.

## Acceptance Criteria

- [ ] Items 1 to 4 behave as specified, each red case or mutant shown in the handback with its command and output.
- [ ] The oracle workflow is green on the PR with three native legs. The arm leg's measurements are in `oracle/FINDINGS.md`.
- [ ] `brief_cells_match_outcomes` passes, and its four mutants fail for their own reasons.
- [ ] `docs/provenance.md` records the retry for P-01, P-02, P-08 and P-09. The handback lists every unreadable source.
- [ ] `observe_ocio.sh --selftest` output is byte-identical before and after. `fuzz-limit-literal` is red with its control green. The checksum cases assert the reported mode.
- [ ] `cargo test --locked` passes on the host, MSRV 1.90 and wasmtime. `REQUIRE_ALL=1 ./ci/gates-selftest.sh`, `just gates`, `just validate` and `just decisions-index --check` pass.
- [ ] No dependency, no library change, no decision edited.

## Failing Tests

Written before build and watched failing first.

- **`tests/corpus.rs`:** `brief_cells_match_outcomes`, with its four mutants.
- **`ci/gates-selftest.sh`:** `fuzz-limit-literal` and its control.
- **`regen_tier2.sh --selftest`:** the checksum cases asserting the reported mode. Show one run in the wrong mode failing.
- **The oracle workflow:** the arm leg, shown running every step.

## Verify plan (for the first verify round)

- **Mutants.** Build every item in "Nearest wrong behaviour" in round 1.
- **CI.** Read the arm leg's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`. Confirm it ran on aarch64 and ran every step.
- **Provenance.** Open one URL the handback says failed and one it says was read. Check that the row's status follows the rules in item 3.
- **Stop rule:** a survivor is punch-listed only if it lets a test, a self-test or the ledger check pass on a real fault it is meant to catch.

## Non-Goals

- Fixing any brief fact that a provenance read contradicts. That is a decision change, for the user.
- Changing any oracle pin or DEC-009 bound.
- Evaluation code. That starts in SPEC-015.

## Notes for the Implementer

- **Network.** Item 3 needs web access. Item 1 needs a push and the CI run.
- **Shell style.** Keep the scripts POSIX `sh`. Exit 0 for pass, 1 for a finding, 2 for "could not run".
- **Constraints to tick in the PR:** `no-unsafe-no-panics`, `zero-runtime-dependencies`, `test-before-implementation`, `oracles-shown-red`, `provenance-and-clean-room`, `public-friendly-content`.

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-044 and its rework section) and the two verify rounds (HANDOFF-045, HANDOFF-046); edit if you disagree.*

1. **What would I do differently next time?**
   — Ask, in the design, for one red case per side of every comparison and per prefix of every filter. Item 2's test had one in-test mutant per check, so the side or prefix each mutant did not change stayed unpinned. Round 1 found three such gaps (the DEC-015 prefix, the DEC strict side, the primary lenient side), each letting a real outcome change pass. This is `red-case-both-sides` again, now at N=2. The spec came in at 57.66M against a 55M estimate, the closest estimate yet.

2. **Does any template, constraint, or decision need updating?**
   — No decision or template changed. **Signals** in `guidance/signals.yaml`:
   - `red-case-both-sides` moves to N=2 with this spec's evidence.
   - A new lesson, `grep-tab-bsd-vs-gnu` (N=1): BSD grep and ugrep on macOS expand `\t` in a pattern and GNU grep does not, so a tab mutant in a grep pattern can only be shown red on the Linux CI legs.
   - SPEC-014 evidence is added to `estimate-low-by-half` (55M estimated, 57.66M actual).
   **For the user:** the Adobe licence citation (the text says Attribution Non-Commercial 3.0, the link is by-nc-sa 3.0) and the still-unreadable sources: Adobe's own PDF, Resolve's shipped developer documentation for the video-range flags, and the IEEE 754-2019 text. Both provenance questions stay open.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Three optional follow-ups go to the STAGE-003 close list:
   - nothing in `tests/provenance_ledger.rs` stops a row being marked `verified` from an archived copy; only review does;
   - the `ci_check` leg rules in `oracle/native-selftest.sh` match literals, so a matrix `exclude:`, `continue-on-error` or a skip inside a step's shell passes them;
   - the container job has no equivalent of those leg rules.

4. **Where was the worst defect caught?** — verify

5. **What can a user do now that they couldn't before?**
   — `none`: this is test, oracle and ledger work. The oracle now runs natively on Linux aarch64 in CI (tetrahedral exact fractions identical to x86_64), every primary and DEC corpus outcome is pinned to the brief's cell text or its decision, and provenance rows P-01 and P-02 are `secondary` from archived copies, with every brief fact checked against the Adobe text agreeing.
