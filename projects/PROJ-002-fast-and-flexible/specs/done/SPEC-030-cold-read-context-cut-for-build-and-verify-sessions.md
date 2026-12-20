---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-030
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  id: PROJ-002
  stage: STAGE-005
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-5-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-sonnet-5-5      # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-004, DEC-012]    # [DEC-NNN, DEC-MMM]
  constraints: [test-before-implementation, public-friendly-content]
  related_specs: [SPEC-028, SPEC-029]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-005's <capability>". Optional; null is acceptable.
value_link: "STAGE-005's smaller cold read: every build and verify session in STAGE-006 to STAGE-008 reads less before it starts."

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
  tokens_estimate: 16000000
  sessions:
    - cycle: build
      handoff: HANDOFF-084
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 4451329
      estimated_usd: 1.01
      duration_minutes: 29
      recorded_at: 2026-12-19
      notes: "Build done; tokens_total re-summed by the orchestrator from the subagent transcript (dedupe by message id). Edited docs/decisions/DEC-004-subagent-execution-mode.md, the delegation DEC, because decisions/DEC-004 is the public data model. After the handback the orchestrator changed just agents-section to write its sections to a file (rtk cut its printed output) and added two self-test cases: 78 of 78 pass."
    - cycle: verify
      handoff: HANDOFF-085
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 6367519
      estimated_usd: 3.64
      duration_minutes: 28
      recorded_at: 2026-12-19
      notes: "Verify round 1 at 0bd6b3d: PUNCH LIST, 5 items. tokens_total re-summed by the orchestrator from the transcript; duration from the harness (28 minutes). Main finding: the agents gate has no CI job and the self-test that holds its only CI run is skipped on docs-only PRs, which is every PR that touches AGENTS.md or guidance/ alone. Verify's read also misses AGENTS.md section 16 (confidence below 0.6) and section 9 (timeline markers)."
    - cycle: build
      handoff: HANDOFF-086
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 6489340
      estimated_usd: 1.24
      duration_minutes: 35
      recorded_at: 2026-12-19
      notes: "Round 2 build. tokens_total re-summed by the orchestrator from the full transcript (the builder reported a 5,928,769 floor); duration from the harness. Self-test 79 of 79. The orchestrator then fixed the app.just recipe comment example to 5 6 9 11 12 13."
    - cycle: verify
      handoff: HANDOFF-087
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4476109
      estimated_usd: 2.63
      duration_minutes: 27
      recorded_at: 2026-12-19
      notes: "Verify round 2 at 9e6ab42: APPROVED. Orchestrator re-summed the full subagent transcript (40 message ids, largest output_tokens each; the verifier reported a 3,924,192 floor taken before its handback commit) at Opus 5.5 rates. Duration is the harness figure (1,607,657 ms)."
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-19
      notes: "orchestrator design session, main-loop, not separately metered (the design, the write-to-file change, the round-2 design and the four handoffs)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-19
      notes: "orchestrator ship session, main-loop, not separately metered; the ship token probe ran in a Sonnet 5.5 subagent (86,204 tokens)."
  totals:
    tokens_total: 21784297
    estimated_usd: 8.52
    session_count: 6
shipped_at: 2026-12-19
---

# SPEC-030: Cold-read context cut for build and verify sessions

## Context

STAGE-005 (PROJ-002), third of three backlog specs. A fresh build or verify session reads
`AGENTS.md` (887 lines; section 15, "Cycle-Specific Agent Rules", starts at line 652 and runs about
200 lines), its handoff, the spec, and `guidance/toolchain-brief.md` before it does any work. That
cost is paid on every delegated cycle (signal `context-coldread-cost`, accepted for PROJ-002's
frame by the user at the PROJ-001 close). Sub-agent reflections in PROJ-001 also show what it costs
when a rule is hard to find: the local Homebrew toolchain trap in PATCH-002's build was in no file
the builder read.

`AGENTS.md` is also a template file: `just template-update` may later touch it, so where moved text
lands has to survive an update.

## Goal

What a build session and a verify session must read before work is measured before and after,
with the method recorded, and shrinks by an amount the design sets. No rule is lost: each rule moved
out of `AGENTS.md` is listed with its new home, and a handoff names that home where the cycle needs it.

## What the design probe found

**1. Sessions do not read `AGENTS.md` whole today.** All ten delegated build and verify sessions
of SPEC-028 and SPEC-029 were checked through their transcripts. None read `AGENTS.md` whole,
though every prompt told it to. Each one grepped or `awk`ed it for one or two sections, which
cost 1–5k tokens; one Sonnet builder grepped only for the digit "15". So the prescribed read is
not paid today, and rules outside the grepped sections are not seen. The PATCH-002 toolchain trap
is that failure.

**2. Measured cost of the fixed read.** Method (basis: transcript):
- A Sonnet 5.5 session (the build model) read each file whole with the Read tool, one file per
  message, and nothing else.
- Each file's cost is the growth of the prompt (input + cache creation + cache read) to the next
  message, minus that message's output.
- The session's first message was 54,865 tokens: the harness's system prompt and tools, which this
  spec cannot change.

| File | Lines | Bytes | Tokens | Bytes per token |
|---|---|---|---|---|
| `AGENTS.md` | 887 | 49,535 | 28,039 | 1.77 |
| `guidance/toolchain-brief.md` | 142 | 11,710 | 5,457 | 2.15 |
| `guidance/constraints.yaml` | 115 | 6,991 | 3,033 | 2.30 |
| **Fixed read today (build and verify)** | 1,144 | 68,236 | **36,529** | |
| Per spec (for scale): STAGE-005 | 172 | 11,558 | 4,761 | |
| HANDOFF-080 (a build handoff) | 207 | 11,579 | 4,998 | |
| SPEC-029 (shipped) | 311 | 27,332 | 11,521 | |

The Read tool adds a line-number prefix, so markdown costs about 1.8–2.4 bytes per token.

**3. Where the sections go.** `AGENTS.md` by section, in bytes:

| § | Bytes | § | Bytes |
|---|---|---|---|
| 1 Overview | 549 | 10 Cross-reference | 550 |
| 2 Hierarchy | 1,952 | 11 Coding | 2,623 |
| 3 Value | 975 | 12 Testing | 3,037 |
| 4 Cost | 2,950 | 13 Git and PR | 5,088 |
| 5 Stack | 1,238 | 14 Glossary | 1,105 |
| 6 Commands | 1,631 | 15 Cycle rules | 11,272 (design 3,457 · build 1,935 · verify 2,929 · ship 2,916) |
| 7 Directories | 2,767 | 16 Confidence | 766 |
| 8 Cycle model | 10,080 | 17 Pointers | 1,152 |
| 9 Timeline | 1,454 | | |

- **What a build session needs:** §15's build rules, the stack, commands, coding, testing and git
  conventions (§5, §6, §11, §12, §13), the toolchain brief and the constraints.
- **What a verify session needs:** §15's verify rules, commands, testing and git (§6, §12, §13),
  the toolchain brief and the constraints.
- **What neither needs:** the cycle model, the hierarchy, cost discipline (§4 is the
  orchestrator's: `handback-sync` writes the spec's cost), directories, the glossary and the other
  three cycles' rules. These are about 31 KB of the 49.5 KB.

**4. Template updates do not touch the moved text.** `scripts/template-update.sh` (it runs from
the template repository) classes these files as the instance's own:
- `AGENTS.md`, `CLAUDE.md`, `FIRST_SESSION_PROMPTS.md` and `guidance/constraints.yaml`: never
  written. A template change to one of them is printed as a notice with the command that shows it.
- The rest of `guidance/`, `app.just` and `ci/`: not managed at all.

So text moved from `AGENTS.md` into `guidance/cycles/` survives an update. The one cost: a later
template change to §15's build or verify text shows up as a notice against `AGENTS.md`, and has to
be carried into `guidance/cycles/` by hand. The pointer left in §15 (Outputs) says so.

## Outputs

**New files:**
- **`guidance/cycles/build.md`**, read whole by every build session, first. It holds:
  1. one sentence: "Read this file whole before anything else; it replaces reading `AGENTS.md`";
  2. the AGENTS.md sections to read, as one line in a fenced code block, exactly
     `just agents-section 5 6 11 12 13`;
  3. `guidance/toolchain-brief.md` and `guidance/constraints.yaml` named as the next two reads;
  4. the body of `AGENTS.md` §15 "During **build**", moved verbatim under the heading
     `## Build rules (moved from AGENTS.md §15, SPEC-030)`.
- **`guidance/cycles/verify.md`**, the same shape for verify: the line
  `just agents-section 6 12 13`, the same two reads, and §15 "During **verify**" moved verbatim
  under `## Verify rules (moved from AGENTS.md §15, SPEC-030)`.

**`AGENTS.md`:**
- **§15:** the bodies of "During **build**" and "During **verify**" are removed. Each heading
  stays, followed by one pointer paragraph of at most 4 lines. The pointer names its file
  (`guidance/cycles/build.md` or `guidance/cycles/verify.md`) and says: "a template update that
  changes this section's upstream text arrives as a notice on AGENTS.md; carry it into that file".
  Design and ship stay in `AGENTS.md`, because the orchestrator runs them and reads `AGENTS.md`
  anyway.
- **§17 Pointers:** gains one line, `Cycle read files for build and verify sessions:
  /guidance/cycles/ (SPEC-030)`.
- No other section changes.

**`app.just`:** a new recipe, `agents-section *SECTIONS`.
- It writes each named `## N.` section of `AGENTS.md` whole, in the order given (from its heading
  through the line before the next `## ` heading, or to end of file), to
  `target/agents-section-N-N.md`, and prints one line naming that file. The cycle files tell the
  session to read that file with its file tool. *Amended at build, 2026-12-19:* the design had the
  recipe print the sections, but the probe found a shell output filter (rtk, on the user's machine)
  cut `just agents-section 5 6 11 12 13` to its first lines, so a session would miss rules. A file
  read is not filtered. `ci/agents-section.sh` without `--write` still prints, for the gate.
- **No arguments:** prints `usage: just agents-section N [N ...]` to stderr and exits 2.
- **A number with no section:** prints `agents-section: AGENTS.md has no section N` to stderr and
  exits 1. Sections before it are still printed.
- POSIX sh and awk, in a new script `ci/agents-section.sh` that the recipe calls, so the gate below
  can share it.

**`ci/gates.sh`:** a new gate, `agents`, appended to `GATES`. It fails with a named message when:
- **A cycle file is missing:** `guidance/cycles/build.md` or `guidance/cycles/verify.md` is
  missing or unreadable. Message: `agents: missing guidance/cycles/<cycle>.md`.
- **The sections line is missing:** a cycle file has no line matching
  `^just agents-section( [0-9]+)+$`. Message:
  `agents: guidance/cycles/<cycle>.md has no "just agents-section" line`. The first such line is
  the one used.
- **A named section does not exist:** that line names a section `AGENTS.md` lacks. Message:
  `agents: guidance/cycles/<cycle>.md names section N, which AGENTS.md does not have`.
- **The rules grew back:** the §15 "During **<cycle>**" subsection of `AGENTS.md`, from its
  heading to the next `### ` or `## ` heading, has more than 4 non-blank lines after the heading,
  or does not contain `guidance/cycles/<cycle>.md`. Message:
  `agents: AGENTS.md "During <cycle>" holds rules again; they belong in guidance/cycles/<cycle>.md`.
  The check also fails, with the same message, if the heading itself is missing.
- **The read is over budget:** a cycle's fixed read is over 38,000 bytes. The fixed read is the
  cycle file, plus the output of `ci/agents-section.sh` for its named sections, plus
  `guidance/toolchain-brief.md`, plus `guidance/constraints.yaml`. Message:
  `agents: the <cycle> cold read is N bytes, over its 38000-byte budget (SPEC-030)`.
- **The recipe prints (added at build):** the `agents-section` recipe in `app.just` is not the
  line `sh ci/agents-section.sh --write {{SECTIONS}}`. Message:
  `agents: the agents-section recipe does not write the sections to a file (SPEC-030)`.
- **The written file differs (added at build):** the file `--write` produces is not byte for byte
  the sections the gate measured. Message:
  `agents: the <cycle> sections file is not the sections read (SPEC-030)`.

On a pass it prints
`agents: build cold read N bytes in 4 files; verify cold read N bytes in 4 files`. The two cycles
are checked in the order build, then verify. The gate stops at the first failure.

- **Why the budget is 38,000 bytes:** today the same files total 68,236 bytes. The expected
  result is about 35 KB for build and 33 KB for verify. 38,000 leaves room for small edits, and
  fails long before the read doubles back.
- **What the gate cannot check:** bytes are a proxy, and the real measure is tokens. Tokens are
  measured by the transcript probe at verify and ship (Acceptance Criteria). The gate only stops
  the read from growing back unnoticed.

**Text that points sessions at the new files:**
- **`CLAUDE.md`:** "Please read `/AGENTS.md` now" becomes: a build or verify session reads the
  cycle file its prompt names (`guidance/cycles/build.md` or `guidance/cycles/verify.md`)
  instead; every other session reads `AGENTS.md`.
- **`FIRST_SESSION_PROMPTS.md`:** Prompt 3 (BUILD), 3h (DELEGATED) and 4 (VERIFY) open their
  read order with the cycle file, and drop "/AGENTS.md — conventions you must follow".
- **DEC-004:** a dated amendment under rule 5. The coordinator's build and verify prompts name
  `guidance/cycles/<cycle>.md` as the first read, and the toolchain brief is a read that file names.

**The template's handoff file is not edited.** `projects/_templates/handoff.md` is a
template-managed file, so editing it here would make every later template update a merge. The
coordinator's cycle prompt carries the read order instead, as it does today. A signal records that
the template itself should ship per-cycle read files (Notes).

## Acceptance Criteria

- [ ] **Moved verbatim.** The body of §15 "During **build**" at `origin/main` (the lines after its
  heading, up to the next `###`) appears unchanged, in one block, in `guidance/cycles/build.md`.
  The same holds for verify. The verifier shows it with `diff`; the only allowed difference is
  surrounding blank lines.
- [ ] **No rule lost.** Every bullet and numbered item of the two moved bodies is in a cycle file,
  and `AGENTS.md` has no other text change beyond §15's two pointers and the §17 line
  (`git diff origin/main -- AGENTS.md` shows only those).
- [ ] **`just agents-section`:** writes each named section whole to the file it names, exits 2
  with usage and no arguments, and exits 1 naming an unknown section, leaving no file.
- [ ] **The `agents` gate** passes on the tree and fails for each named cause (Failing Tests).
- [ ] **Measured token cut (basis: transcript).** After the build, the orchestrator repeats the
  probe: a fresh Sonnet 5.5 session reads, whole and one per message, `guidance/cycles/build.md`,
  the file `just agents-section 5 6 9 11 12 13` writes (amended at ship: round 2 added §9), `guidance/toolchain-brief.md` and
  `guidance/constraints.yaml`; then the same for verify. Each cycle's fixed read must be at most
  **20,000 tokens**, down from 36,529 (at least 45% less). The figures go into this spec's
  Reflection and the build PR.
- [ ] **No regressions:** `just gates` passes with the new gate, `just gates-selftest` passes (79
  cases: 70 before this spec, 6 new, 2 added at build for the written file and 1 in round 2), `just validate` passes, and
  `just decisions-index --check` is up to date.

## Failing Tests

Write these first, in `ci/gates-selftest.sh`, and run them against the unchanged tree and
`ci/gates.sh`, which has no `agents` gate yet. Record each case's result and its reason: an
unknown gate, or a log that does not match. Then add the gate before the move. Each red case
whose setup needs `guidance/cycles/` cannot run yet, and the control fails on
`agents: missing guidance/cycles/build.md`. Record that too. Finally, make the move, and see all
six pass.

- **`agents-missing-cycle-file`** (`agents`): removes `guidance/cycles/verify.md`.
  - Pattern: `agents: missing guidance/cycles/verify.md`.
  - Nearest wrong behaviour: a gate that checks only the build file.
- **`agents-no-sections-line`** (`agents`): replaces the `just agents-section` line in
  `guidance/cycles/build.md` with `just agents-section` (no numbers).
  - Pattern: `has no "just agents-section" line`.
  - Nearest wrong behaviour: a line regex that accepts no numbers, so the read silently names
    nothing.
- **`agents-unknown-section`** (`agents`): appends ` 99` to the sections line in
  `guidance/cycles/verify.md`.
  - Pattern: `names section 99, which AGENTS.md does not have`.
  - Nearest wrong behaviour: a gate that checks only the first number.
- **`agents-rules-regrown`** (`agents`): inserts two non-blank lines (`- a rule`) after the
  pointer under §15 "During **build**" in `AGENTS.md`: the pointer's three lines plus two is five,
  one over the limit of four (round 2; round 1 inserted five).
  - Pattern: `"During build" holds rules again`.
  - Nearest wrong behaviour: a gate that only checks the pointer path is present, or a limit of 5
    to 7.
- **`agents-pointer-removed`** (`agents`, added in round 2): deletes `guidance/cycles/build.md`
  from the "During **build**" pointer line, leaving the line.
  - Pattern: `"During build" holds rules again`.
  - Nearest wrong behaviour: a gate that counts lines and never looks for the path.
- **`agents-over-budget`** (`agents`): appends to `guidance/toolchain-brief.md` exactly the bytes
  that take the larger cycle read to 38,001, computed in the setup from the unchanged tree (round 2;
  round 1 padded 40,000 bytes).
  - Pattern: `cold read is [0-9]+ bytes, over its 38000-byte budget`.
  - Nearest wrong behaviour: a budget that counts the cycle file alone.
- **`agents-recipe-prints`** (`agents`, added at build): the recipe calls the script without
  `--write`, so the sections go through the output filter again.
  - Pattern: `the agents-section recipe does not write the sections to a file`.
- **`agents-write-differs`** (`agents`, added at build): the written file drops its last line.
  - Pattern: `the build sections file is not the sections read`.
  - Nearest wrong behaviour: a gate that measures stdout and never looks at the file.
- **`agents-control`** (`run_control`, `agents`): the unchanged tree.
  - Pattern: `^agents: build cold read [0-9]+ bytes in 4 files; verify cold read [0-9]+ bytes in 4 files$`.

**Not self-test cases, run by the builder and recorded in the handback:**
- `just agents-section` with no arguments exits 2.
- `just agents-section 6 99` prints the `no section 99` error, removes the partial file, writes
  nothing and exits 1.
- `just agents-section 15` writes `target/agents-section-15.md`, which holds §15 including the
  two pointers, and prints one line naming it.

**Where they run:** all the cases run on the host and in CI, offline. They need only sh, awk and
the repository, with no prerequisite to skip on.

## Round 2 (verify round-1 punch list, HANDOFF-085)

Verify round 1 returned five items. The user chose to fix all five (2026-12-19). Each item, its
input and its fix:

1. **The `agents` gate has no CI job** (code, CI). `.github/workflows/ci.yml` runs every other
   `all` gate as its own job; `agents` runs only inside the self-test, which
   `ci/slow-gates-needed.sh` skips on docs-only pull requests. Input: a pull request that adds two
   rule lines under §15 "During build", or 4 KB to `guidance/toolchain-brief.md`, goes green
   without the gate running.
   - **Fix:** a job `agents` named `gate agents (build and verify cold reads)`, `runs-on:
     ubuntu-latest`, with a pinned checkout like the other jobs and one step,
     `./ci/gates.sh agents`. It needs no Rust toolchain and no `needs:`, and runs on every change
     (DEC-012: one definition, run the same way locally and in CI).
   - The user adds the check name to the `main` ruleset's required checks after merge; the
     builder does not touch repository settings.
   - The Non-Goals line on workflows is narrowed: this one job is in scope.
2. **Two rules the reads miss** (text). §16's verify-phase rule (a referenced decision below
   confidence 0.6 is a yellow flag) and §9's timeline markers (`[~]`, `[x]`, `[?]`).
   - **Fix:** build's sections line becomes `just agents-section 5 6 9 11 12 13`; verify's
     becomes `just agents-section 6 9 11 12 13 16` (with item 3). The file name in each cycle
     file's prose changes to match: `target/agents-section-5-6-9-11-12-13.md` and
     `target/agents-section-6-9-11-12-13-16.md`.
3. **§11 for verify** (text). A verifier checks code against the coding conventions, so verify
   reads §11 too (in item 2's line). Measured at design time of this round: build about 36,164
   bytes, verify about 36,680, both under the 38,000-byte budget. The budget is not raised.
4. **Three gate faults the self-test misses** (tests).
   - `agents-rules-regrown` inserts five lines; a limit of 5 to 7 still passes. **Fix:** insert
     two `- a rule` lines (the pointer's three plus two is five, one over the limit of four).
   - No case removes the pointer path. **Fix:** a new case `agents-pointer-removed` that deletes
     `guidance/cycles/build.md` from the "During **build**" pointer line, leaving the line.
     Pattern: `"During build" holds rules again`. Nearest wrong behaviour: a gate that counts
     lines and never looks for the path.
   - `agents-over-budget` pads 40,000 bytes; a limit of 70,000 still passes. **Fix:** pad
     `guidance/toolchain-brief.md` by exactly the bytes that take the larger cycle read to
     38,001, computed in the setup from the unchanged tree, so a limit one byte higher passes.
   - The self-test becomes 79 cases.
5. **Stale text** (text).
   - This spec's "Not self-test cases" say `6 99` prints §6 and `15` prints §15; the recipe now
     writes a file. "Where they run" says "all six cases". The Outputs list of the gate's
     failure causes leaves out the two causes added at build. Fix all three.
   - DEC-004's amendment says rule 5's text sat in the verify body too; only the build body had
     it. Correct the sentence (a dated correction is not needed: the amendment is unmerged).
   - `guidance/toolchain-brief.md`'s header points at "AGENTS.md §15 'During build'"; point it
     at `guidance/cycles/build.md`.

**Acceptance for round 2:** each item's input above now fails, or reads as fixed; `just gates`
passes with the new sections lines; `REQUIRE_ALL=1 just gates-selftest` passes 79 of 79;
`actionlint .github/workflows/ci.yml` passes; `just validate` and `just decisions-index --check`
pass.

**Not in round 2 (verify's follow-ups, recorded at ship):** the gate passes when `build.md`'s
rules body is deleted, when a decoy `just agents-section` line comes earlier in a cycle file, and
when the prose's file name is stale.

## Non-Goals

- **Cutting the harness's own prompt** (about 55k tokens): not this repository's.
- **Moving design or ship rules:** the orchestrator runs those cycles with `AGENTS.md` in context.
- **Shortening `AGENTS.md`'s other sections** or rewording any moved rule: this spec moves text,
  it does not edit it.
- **Editing template-managed files** (`projects/_templates/`, `justfile`, `scripts/`, workflows),
  except the one `agents` CI job added in round 2.
- **Per-spec reads** (handoff, spec, stage): they are already scoped to the work.

## Notes for the Implementer

- **POSIX sh and awk** for `ci/agents-section.sh` and the gate, as in the rest of `ci/`. Test on
  BSD awk here; CI runs Ubuntu's mawk or gawk.
- **Section matching:** a section starts at a line matching `^## N\. ` and ends before the next
  line matching `^## `. `### ` lines are inside it. §15's subsection check matches the heading
  `^### During \*\*build\*\*` (and verify) and ends at the next `^### ` or `^## `.
- **Byte counts:** use `wc -c`, and strip its padding (BSD `wc` pads with spaces).
- **Self-test copies:** each case edits a copy, as every other case does. Never edit the checkout.
- **For the coordinator, not the builder:** at ship, record the signal
  `template-per-cycle-read-files` (process-debt, template-level): the template's handoff and phase
  prompts should name per-cycle read files, so instances do not each carry the move.

---

## Reflection

*Appended during **ship** by the coordinator, from the builds (HANDOFF-084, HANDOFF-086), the two verify rounds (HANDOFF-085, HANDOFF-087) and the token probes. Edit it if you disagree.*

**Measured token cut (basis: transcript).** A fresh Sonnet 5.5 session read each file whole, one per message, after a first dummy call that absorbs about 7,500 tokens of harness reminders. Each figure is the growth of the prompt after the read. Re-run at ship with the round-2 section sets:

| Read | Build | Verify |
|---|---|---|
| Cycle file | 1,189 | 1,564 |
| Sections file | 6,373 (`5 6 9 11 12 13`) | 6,088 (`6 9 11 12 13 16`) |
| `guidance/toolchain-brief.md` | 5,579 | 5,579 |
| `guidance/constraints.yaml` | 3,154 | 3,154 |
| **Total** | **16,295** | **16,385** |

Both are under the 20,000-token bar, down from 36,529 (about 55% less). The round-1 reads were 15,320 and 14,040. Round 2 added §9 to both and §11 and §16 to verify, at about 1,000 and 2,300 tokens. The design's baseline of 36,529 included the first-call overhead, so the true cut is a little smaller, about 45%.

1. **What would I do differently next time?**
   — **Run the new gate in CI from the first build.** The design added a gate but no CI job. `ci/slow-gates-needed.sh` treats `guidance/*` and `*.md` as docs-only, so the self-test that held its only CI run was skipped on exactly the PRs the gate guards. Verify round 1 found it. A spec that adds a gate should name the CI job that runs it, and check that job's path filter.
   — **Derive the section sets from the rules, not the headings.** The design chose sections by their titles and missed §9 (timeline markers) for both cycles and §16 (confidence below 0.6) for verify. A list of every rule a session acts on, each mapped to its section, would have caught both.
   — **Probe the read the way a session reads it.** The user's rtk hook shortened `just agents-section`'s printed output to three lines. The probe found it only because it checked the read's size. The recipe now writes a file that the session reads with its file tool.
   — **What worked:** the verbatim move, checked with `diff`, and the byte budget in a gate, which turns the next edit that grows the read into a loud failure.
   — **Cost:** 21.78M tokens over two builds and two verify rounds, against an estimate of 16M.

2. **Does any template, constraint, or decision need updating?**
   — **Done here:** DEC-004 is amended (the build and verify prompts name `guidance/cycles/<cycle>.md` first), as are `CLAUDE.md`, `FIRST_SESSION_PROMPTS.md` and `AGENTS.md` §15 and §17. Signal `context-coldread-cost` is done for build and verify.
   — **Recorded as signals, not fixed here:**
     - `template-per-cycle-read-files` (process-debt, template-level): the template's handoff and phase prompts should name per-cycle read files, so each instance does not carry the move.
     - `agents-gate-residue` (process-debt): the gate passes when `build.md`'s rules body is empty, when a decoy sections line comes earlier in a cycle file, and when the file name in the prose is stale. There is no verify twin of `agents-pointer-removed`, and `-ge` for `-gt` survives at exactly 38,000 bytes.
     - `cold-read-budget-margin` (process-debt): the reads are 36,165 and 36,693 bytes against a 38,000 budget. The next constraint or brief section over about 1.3 KB fails the gate. Options: trim §13's coordinator-only text (about 3 KB), or raise the budget with a reason.
     - `output-filter-truncates-reads` (lesson, N=1): a shell output filter shortened text a session had to read whole. Text a session must read whole goes to a file read with the file tool.

3. **Is there a follow-up spec I should write now before I forget?**
   — **None now.** The gate residue and the margin are small, and can go in a patch or a later gates spec. Whether §14 (the glossary that §11 points to, 1,105 bytes) joins the reads depends on the margin decision.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — none (contributor process only; the published crate is unchanged).
     Technical:
     - **What a session reads first:** a delegated build or verify session reads `guidance/cycles/<cycle>.md` and the sections file it names, then the toolchain brief and constraints. That is about 16,300 tokens per cycle, against 36,529 for `AGENTS.md` whole.
     - **What the `agents` gate checks:** the cycle files, their sections lines, the §15 pointers, the written file against the sections, and a 38,000-byte budget per read. It runs as its own CI job on every PR.
     - **Self-test:** 79 cases, 9 of them new. Run locally and on Ubuntu in CI.
