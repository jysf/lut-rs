---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-002
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: punch-list  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [punch-list, punch-list]  # every verify outcome, oldest first, appended by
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
  decisions: [DEC-009]                    # [DEC-NNN, DEC-MMM]
  constraints: [provenance-and-clean-room, public-friendly-content]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-001]                # [SPEC-NNN]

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
value_link: "Infrastructure enabling STAGE-001's audit trail: every algorithm and format fact has a recorded, non-copyleft source and terms."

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
  tokens_estimate: 2000000
  sessions:
    - cycle: design
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: estimate
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-02
      notes: "main-loop design cycle, not separately metered"
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 4196879
      estimated_usd: null
      duration_minutes: 6
      recorded_at: 2026-12-02
      notes: "Verify-corrected re-sum of the build transcript (34 messages, 22:21:04 to 22:26:33 UTC); estimated_usd null as list rates were not available to the agent"
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 798728
      estimated_usd: null
      duration_minutes: 1
      recorded_at: 2026-12-02
      notes: "Rework round after the verify punch list: 5 messages, 22:35:51 to 22:36:21 UTC. Transcript total after the rework push was 4,995,607 over 39 messages, minus the verify re-sum 4,196,879."
    - cycle: build
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 1331012
      estimated_usd: null
      duration_minutes: 1
      recorded_at: 2026-12-02
      notes: "Cost-correction turn: 8 messages, 22:53:14 to 22:53:59 UTC, each message.id counted once. Excludes the later correction turns that record this entry."
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 3709797
      estimated_usd: null
      duration_minutes: 5
      recorded_at: 2026-12-02
      notes: "Round 1, punch list. Floor: verify subagent transcript deduped by message.id, summed before the final commit; estimated_usd null, no list rates for the model"
    - cycle: verify
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 2241946
      estimated_usd: null
      duration_minutes: 3
      recorded_at: 2026-12-02
      notes: "Verify round 2 (HANDOFF-008), punch list. Floor: transcript summed before the final edits and commit; estimated_usd null as list rates were not available to the agent"
    - cycle: ship
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-02
      notes: "main-loop, not separately metered"
  totals:
    tokens_total: 12278362
    estimated_usd: 0.00
    session_count: 7
shipped_at: 2026-12-02
---

# SPEC-002: Provenance ledger

## Context

DEC-009 and the constraint `provenance-and-clean-room` require a ledger of the published source and terms behind every algorithm and format fact. The corpus spec (SPEC-005) needs it for tier-3 attribution, and every later spec cites its rows. The brief's provenance table is the starting point, but three of its rows were found wrong or unproven while this spec was designed (see "Verified at design time"). The ledger therefore has to record what was actually read and when, not what was assumed.

This spec is independent of SPEC-001 and writes documentation plus one test file; it adds no library code and no dependency.

## Goal

`docs/provenance.md` exists with one row per algorithm, format fact, oracle tool and planned reference crate. Each row gives a source, terms, a status and when and how it was checked. A test in `tests/provenance_ledger.rs` enforces the ledger's structure and a handful of rules, and is shown failing on deliberately broken ledgers with a passing control (DEC-009).

## Verified at design time (AGENTS.md section 12 probe)

Found by web search on 2026-12-02; search summaries only, no source page was read in full, so the build agent re-reads every source itself. Nothing below is copied into the ledger without that re-read.

- **Luxen.** The brief cites "Luxen, arXiv:2610.00203 (2026)" without a title. The arXiv entry is titled *Implementation Note 2: Approximating a Smooth Three-Dimensional Function on a Coarse Lattice*, by Dennis Luxen, submitted 20 September 2026 (date from a secondary listing). It describes tetrahedral interpolation of a lookup table. It is cited as background only, under its real title.
- **Vandenberg and Andriani.** The SMPTE Motion Imaging Journal listing for volume 129, issue 2 (March 2020) is titled *A Review of 3D-LUT Performance in 10-bit and 12-bit HDR BT.2100 PQ*. The 2018 conference version is titled *A survey on 3D-LUT performance in 10-bit and 12-bit HDR BT.2100 PQ*. The brief and DEC-009 give no title. Its finding (tetrahedral beats trilinear at equal table size) is used as background only.
- **ACES CLF terms are not confirmed.** The brief and DEC-009 say the CLF specification is CC BY 4.0. No search result supported that. The Academy's sample code on GitHub carries a separate, code-only licence; the specification drafts say only that notices must be retained; the ACES documentation says CLF is being standardised through SMPTE and that the standard will supersede the specification; SMPTE ST 2136-1:2026 exists and lists interpolation (linear, trilinear, tetrahedral) as Annex A (informative). In older drafts the interpolation text sits in a different appendix, so "Appendix A" depends on the version. The ledger must record the version, the section and the terms exactly as the document states them. If the terms cannot be confirmed, the row says `unverified` and DEC-009 is amended by the architect (not by the build agent).
- **Not probed.** The Adobe document's licence line, the Resolve documentation shipped with the application (not available in this environment), the Steenberg Hald CLUT page, the IEEE 754-2019 text, and which secondary copy of the Resolve documentation the brief used.

## Inputs

- **Files to read:** `docs/brief/lut-rs-technical-brief.md` (section "Provenance" and the open questions), `decisions/DEC-009-*.md`, `decisions/DEC-001-*.md` (what the licence rule says about dev-dependencies), `guidance/constraints.yaml` (`provenance-and-clean-room`, `public-friendly-content`), `tests/platform_canary.rs` (test style), `AGENTS.md`.
- **External sources to read, the pages themselves:** Adobe *Cube LUT Specification* 1.0; the ACES Common LUT Format specification (and SMPTE ST 2136-1 if reachable); the arXiv entry 2610.00203; the SMPTE journal page for volume 129, issue 2; the Hald CLUT description by Eskil Steenberg; the Resolve developer documentation as found today.
- **Web access:** needed. If the build agent has none, it writes the ledger with `unverified` for every row that needs a page read, says so in the handback, and the architect finishes the checks. It must not mark anything `verified` from memory.

## Outputs

- **Files created:**
  - `docs/provenance.md`: the ledger (format below).
  - `tests/provenance_ledger.rs`: the checker and its tests (see Failing Tests). Standard library only, no dependencies.
- **Files modified:**
  - `docs/brief/lut-rs-technical-brief.md`: in the Provenance table only, give the Luxen and Vandenberg rows their real titles and point the heading at `docs/provenance.md` as the maintained copy. Nothing else in the brief changes.
  - `guidance/questions.yaml`: one entry per fact that stayed `unverified` or contradicts DEC-009, so the architect sees it.
- **Ledger format.**
  - Intro: what the ledger is, the clean-room rule (facts only; never copy text, illustrations or sample code; no copyleft implementation is read; external tools are run, never read or linked), and the status vocabulary.
  - One table, columns exactly: `ID | Fact or algorithm | Used by | Source | Terms | Status | Checked`.
  - `ID` is `P-01`, `P-02`, and so on, never renumbered. `Used by` names the spec ids or areas that rely on the row. `Checked` is `YYYY-MM-DD, how` (for example `2026-12-03, read the PDF`), or `-` for `planned` rows.
  - Status vocabulary: `verified` (the primary source was read on the date given), `secondary` (facts taken from a copy or summary, primary not yet read), `unverified` (named but not read), `planned` (a source for a later spec, not yet used).
- **Required rows**, by fact (the IDs are fixed so other specs can cite them):
  - `P-01` `.cube` format facts: Adobe *Cube LUT Specification* 1.0 (2013); terms as the document states them (the brief says CC BY-NC-SA 3.0, facts only; confirm); status `verified`.
  - `P-02` Resolve extensions (`*_INPUT_RANGE`, shaper, video-range flags): source names the exact page or copy used; status `secondary`, or `unverified` if no copy can be named. It must not be `verified` until the documentation shipped with Resolve has been read.
  - `P-03` Trilinear interpolation: CLF specification interpolation section, with version and section.
  - `P-04` Tetrahedral interpolation and its case table: the same.
  - `P-05` Tetrahedral background: Luxen, under the real title above; "background only".
  - `P-06` Interpolation size trade-offs: Vandenberg and Andriani, journal title and conference title both recorded; "background only".
  - `P-07` Hald CLUT layout: Steenberg's description; `planned` (v0.2, PROJ-002) unless read now.
  - `P-08` binary16 conversion: IEEE 754-2019.
  - `P-09` Basic operation rounding and the half-up integer rounding rule used by the numeric contract: IEEE 754-2019 for the former; for the latter the DEC-006 contract itself (write "defined by DEC-006, no external source").
  - `P-10` ffmpeg `lut3d` and `lut1d` as an oracle: run in a pinned container, never read or linked; version pinned by the oracle spec; `planned`.
  - `P-11` OpenColorIO tools as an oracle: the same.
  - `P-12` `lut-cube` and `ocio` as dev-dependencies: each needs its own licence audit and DEC before use; not read; `planned`.
- **No new functions or flags** in the library.

## Acceptance Criteria

- [ ] `docs/provenance.md` exists with the table above, rows `P-01` to `P-12` present, no cell empty.
- [ ] Every status is one of the four values; every `verified` row has a `Checked` date and says how; every `planned` row has `-`.
- [ ] The Luxen row carries the title *Implementation Note 2: Approximating a Smooth Three-Dimensional Function on a Coarse Lattice* and the id `2610.00203`.
- [ ] The Vandenberg and Andriani row names the journal (SMPTE Motion Imaging Journal, 129(2), 2020) and the paper's title as the journal prints it.
- [ ] The CLF rows state the document version and section and the terms exactly as the document states them. The string `CC BY 4.0` appears in a row only if the row is `verified` and the document says so.
- [ ] `P-02` is not `verified`.
- [ ] No row's source is a copyleft implementation of a LUT library or colour pipeline.
- [ ] `cargo test --locked` passes, including the red-shown cases, on the host and on the MSRV toolchain; `just gates` still passes.
- [ ] Everything committed is public-friendly (DEC-011).

## Failing Tests

Written now, before the ledger exists, so the build agent starts red (`include_str!` of the missing ledger is a compile error, which is the red state).

- **`tests/provenance_ledger.rs`**
  - Contains one function `check_ledger(text: &str) -> Vec<String>` returning one message per violated rule (empty = passes). It parses the pipe table whose header is `| ID | Fact or algorithm | Used by | Source | Terms | Status | Checked |`.
  - `"real_ledger_passes"`: `check_ledger(include_str!("../docs/provenance.md"))` is empty. (The control.)
  - `"minimal_valid_ledger_passes"`: an inline ledger of twelve compact rows, one per required id, shortened to the minimum, passes. (A second control that does not depend on the real file.)
  - `"red_missing_required_row"`: removing `P-07` from the control makes the result mention `P-07`.
  - `"red_empty_cell"`: blanking one `Source` cell makes the result mention that id.
  - `"red_unknown_status"`: status `done` is rejected.
  - `"red_verified_without_date"`: `verified` with `Checked` of `-` is rejected.
  - `"red_planned_with_date"`: `planned` with a date is rejected.
  - `"red_resolve_row_verified"`: `P-02` set to `verified` is rejected.
  - `"red_cc_by_claim_unverified"`: `CC BY 4.0` in the Terms cell of a row whose status is `unverified` or `secondary` is rejected.
  - `"red_luxen_without_real_title"`: a `P-05` row lacking the exact title or the id `2610.00203` is rejected.
  - `"red_copyleft_marker"`: a `Source` cell containing `GPL` (which also catches `LGPL` and `AGPL`) is rejected; the control rows contain none.
  - Each red case asserts the message names the rule that fired, so a case cannot pass for the wrong reason (the lesson of SPEC-001 verify rounds 1 to 3).

## Non-Goals

- No copying of text, illustrations or sample code from any source; facts only.
- No reading of copyleft implementations.
- No corpus files; SPEC-005 owns `tests/corpus/NOTICE`.
- No edit to DEC-009 or DEC-006 by the build agent; contradictions go to `guidance/questions.yaml` and the handback.
- No CI job: the ledger test runs with `cargo test` and `just gates` already covers it.
- No change to library code.

## Notes for the Implementer

- Read the primary pages. A search summary or this spec is not a source. Record the URL or document identifier in the `Source` cell and the date you read it in `Checked`.
- If a page cannot be reached or its terms are unclear, write `unverified` and say what you tried; an honest `unverified` passes the test, a guessed `verified` does not help anyone.
- The terms column quotes the licence name or the document's own notice, never your paraphrase of what it allows. Facts-only reuse is the ledger's rule, stated once in the intro.
- Keep the ledger short: one line per row, no prose in cells beyond a short note. Longer findings go in the handback.
- Test style: no dependencies, no `unsafe`, no panics lints violated in non-test code (tests may use `assert!`; clippy allows in tests is already set). The checker must not index or slice in a way that can panic on a malformed ledger (use `get`, `split`, iterators); it is itself tested on malformed input.
- Do not put the ledger under `src/`; it is documentation.
- A branch `feat/spec-002-provenance-ledger`, one PR, description from `just pr-body SPEC-002 build`.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`: `type: lesson` (with its N-count) for a recurring
   coding pattern, `type: process-debt` for tooling/process friction. A close
   then forces the decision. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — <answer | none>

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback and the two verify rounds; edit if you disagree.*

1. **What would I do differently next time?**
   — Record cost once, after the final commit, from a re-sum of the transcript, and say in the prompt that a figure taken earlier is a floor. Three of the four problems found in verify were cost figures (3,750,000 and 40 minutes, 636,437, then 798,728), and each correction turn cost tokens of its own. Also quote third-party notices by copying the exact string from the source, not from memory.

2. **Does any template, constraint, or decision need updating?**
   — Yes, recorded as signals rather than edited now: (a) the build prompt tells the builder to append its own build session to `cost.sessions`, while AGENTS.md leaves that to `handback-sync`, and the two must agree on one writer; (b) DEC-009 states the CLF terms as CC BY 4.0 without a version, and the standard that supersedes the specification is all-rights-reserved (question `provenance-clf-terms-note`, for the architect).

3. **Is there a follow-up spec I should write now before I forget?**
   — No new spec. Four ledger rows still need a person with the documents: P-01 (Adobe PDF returned 404), P-02 (Resolve documentation), P-08 and P-09 (IEEE 754-2019, paid). They are in `guidance/questions.yaml` and must be settled before the specs that cite them rely on them.

4. **Where was the worst defect caught?** — verify (wrong SMPTE notice wording and a wrong cost figure; the test and gates never caught either).

5. **What can a user do now that they couldn't before?**
   — none; this spec delivers the provenance ledger and its structural test, with no user-visible behaviour until the library specs.

Note: verify returned PUNCH LIST in both rounds. The last item (the rework cost figure) was fixed in 97b23dd and merged without a third verify, on the user's decision; the coordinator checked the fix from the builder's report only.
