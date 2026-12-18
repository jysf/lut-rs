---
# Maps to ContextCore handoff.* semantic conventions.
#
# ONE handoff per delegated CYCLE. With build and verify running on different
# agents you get TWO handoffs per spec (HANDOFF-N build, HANDOFF-M verify) —
# `handoff.cycle` is what distinguishes them.
#
# The `handback:` block below is the RETURN path and it is not optional: it is
# how cost gets into the spec without the orchestrator hand-counting anything.
# `just handback-sync SPEC-NNN` reads it and appends the cost session for you.
# Rationale + the full contract: docs/decisions/DEC-013-delegated-cost-handback.md

handoff:
  id: HANDOFF-079
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-17
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-028

project:
  id: PROJ-002
  stage: STAGE-005
repo:
  id: lut-rs

# ── THE HANDBACK ────────────────────────────────────────────────────────────
# Filled in by the EXECUTING AGENT before it reports done. This is a required
# part of completing the handoff, not a courtesy.
#
# `tokens_total` is the one field the cost gate reads. Report the REAL number,
# and say in `basis` how you got it:
#   Claude Code   → your session transcript, measured per docs/cost-tracking.md
#                   "Measuring a cycle": count each message.id once, take its
#                   largest output_tokens, include subagents/ (basis: transcript).
#                   Summing every line over-counts ~2×. `/cost` in the desktop
#                   Code tab reports context size, not spend.
#   API           → the `usage` objects, summed (basis: api-usage)
#   another agent → whatever your harness reports as total tokens
# If your platform genuinely exposes NO token count, set tokens_total: null AND
# write why in `notes` — then set `cost.metering_source: none` in
# .repo-context.yaml so the gate stops asking. Do not invent a number.
handback:
  status: completed                    # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 4942490               # REAL combined count — what cost-audit reads
  estimated_usd: 3.94              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 32
  branch: feat/spec-028-release-gate-gaps
  pr: 147
  completed_at: 2026-12-17         # YYYY-MM-DD
  notes: "Verified at d5cda06 (code identical to a779b22). tokens_total is null: this session cannot read its own transcript totals; the orchestrator re-sums it from the verifier transcript (basis: transcript). No punch items; residue listed in the Handback. Orchestrator re-sum from the verifier transcript (46 messages deduped by message.id, max output each: input 98, cache creation 500,134 (all 5m), cache read 4,414,397, output 27,861), priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok); subagent_tokens (134,436) not used; duration from the Agent result (1,947,676 ms)."
  synced_at: 2026-12-17
---

# HANDOFF-079: Release-gate gaps: README in the package include list, repo-relative links in crate docs (verify, round 2)

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-028` to `claude-opus-5-5` (acting as
verifier) for **verify round 2**. Round 1 (HANDOFF-077) returned a four-item punch list; a rework
build (HANDOFF-078) addressed it. You did not do either round; review cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re.md`. It was amended for round 2; search "punch item" and "Round-1 punch list".
- **Round-1 verify:** HANDOFF-077's `## Handback`. It has the punch list, each item's input, and the accepted residue.
- **Builds:** HANDOFF-076 (round 1) and HANDOFF-078 (round 2). Treat their claims as claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/147, based on `design/spec-028`. Round 2's code is `git diff 321aa57..a779b22 -- ci/ Cargo.toml`. The whole build is `git diff design/spec-028...HEAD -- ci/ Cargo.toml`.
- **Code:** `ci/gates.sh` (`package_files_no_readme`, `package_include_check`, `docs_link_check`, `gate_docs`), `ci/gates-selftest.sh`, the comment in `Cargo.toml`.

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1). Homebrew rustc 1.99.1 otherwise comes first and gives false failures.

### Decisions and constraints

- `DEC-012`, `DEC-011`, `DEC-001`. `test-before-implementation`, `public-friendly-content`.
- User decision 2026-12-17: punch item 3 is fixed in code (drop `license-file` in the copy), not by narrowing the wording.

## Expected Deliverables — the verify contract

1. **Each round-1 punch item, with its own input from HANDOFF-077:**
   - Show that each item is fixed.
   - Rebuild round 1's behaviour for each item and show that the new case catches it:
     - item 1: a version that checks only the first link on a line;
     - item 2: ignoring `awk`'s status, and skipping the readable-file check;
     - item 3: an override that drops only `readme`;
     - item 4: needing a blank after the colon.
2. **New edges introduced by round 2:**
   - A listed path that is a directory, or a symlink to a file.
   - A `license-file` key with spaces around `=`.
   - A `license-file` that points at a file `include` *does* name. The gate must pass.
   - A reference definition `[x]:` with nothing after it.
   - Does `docs: the link scan failed` ever fire on a normal tree?
3. **No regressions:**
   - `just gates` and `just gates-selftest` must pass with 59 of 59. The self-test is slow, so log it to the scratchpad and wait for it.
   - `just validate`.
   - CI on #147, if it has reported.
4. **Docs against code:** the comments in `ci/gates.sh` and `Cargo.toml` against the amended spec.
5. **Decision drift:** `just decisions-audit --changed main`.
6. **Verdict:** exactly one of:
   - ✅ APPROVED (at commit SHA);
   - ⚠ PUNCH LIST, numbered, each item with its input and whether it is code, tests or text;
   - ❌ REJECTED.

   Round-1 accepted residue stays accepted unless round 2 made it worse.

## Out of Scope

- Fixing anything, merging, or changing either PR.
- STAGE-005's other specs, and DEC-013.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Commit only this handoff and the timeline, push, and return your verdict. Do not merge or change either PR.

If you cannot complete the task:
1. Fill the `## Handback` section with what was done and what blocked you.
2. Set `handoff.status` → `rejected`, `handback.status` → `blocked`.
3. **Still report your token usage** — blocked work costs money too.
4. Set the spec's `task.blocked: true` and add a question to
   `/guidance/questions.yaml`.

---

## Handback

*Filled in by the receiving agent. The orchestrator does not reconstruct any of
this — it transcribes it. The reflection questions are part of completion.*

### Execution notes

- **Branch / PR:** `feat/spec-028-release-gate-gaps`, https://github.com/jysf/lut-rs/pull/147 (base `design/spec-028`). Verified at `d5cda06f1d3547d074cc729bb8aee8a6c0a8f62f`. Its `ci/` and `Cargo.toml` are identical to `a779b22`; `git diff a779b22 d5cda06` touches only the handoff and the timeline.
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** Yes. All four round-1 punch items are fixed, and each has a case that catches round 1's behaviour.
- **For `verify`:** ✅ APPROVED (at d5cda06).

All commands ran with `export PATH=$HOME/.cargo/bin:$PATH` (`rustc 1.100.1`), on BSD awk 20200816 and bsdtar 3.5.3. Scratch work was under `/private/tmp/claude-501/s/948065006017/scratchpad/verify028r2`, in a `git archive HEAD` copy with no `.git`. The checkout was not edited apart from this handoff and the timeline.

**Harness.** Docs mutants ran through a harness that extracts `docs_link_check` from a variant `gates.sh` and runs it on a fresh copy after one input is applied. Package mutants ran the full `sh ci/gates.sh package` in a fresh copy, with the variant copied to `ci/gates.sh`. The inputs are the bodies of the new self-test setup functions.

**1. Round-1 punch items: each one fixed, and each round-1 behaviour caught.**

| item | input | HEAD | round-1 behaviour rebuilt | caught by |
|---|---|---|---|---|
| 1 | `/// [a](crate::parse) and [b](docs/two.md).` | exit 1, `src/lib.rs:151: docs/two.md` | `while` → `if`: exit 0. On the unmodified tree it counts 13 links, not 14, but `docs-valid-links` only checks `[1-9]` | `docs-second-link-same-line` |
| 2 | `rm examples/raw_video.rs` (also with a bad link added to `src/lib.rs`) | exit 1, `not readable: examples/raw_video.rs` | awk status ignored **and** readable check skipped: exit 0, `awk: can't open file`, `docs:  links in 22` (empty count), as in round 1 | `docs-listed-file-missing` |
| 3 | `license-file = "LICENSE-MIT"`, `"/LICENSE-MIT",` dropped from `include` | exit 1, `published but not named by include: LICENSE-MIT` | override drops only `readme`: exit 0, `every published path is named by include`. Round 1's own `gates.sh` (321aa57) gives the same result | `package-license-file-not-included` |
| 4 | `//! [r3]:docs/r3.md` | exit 1, `src/lib.rs:1: docs/r3.md` | `[ \t]+` after the colon: exit 0, 14 links | `docs-reference-no-blank` |

Item 2, each half alone:
- Skipping only the readable check: awk fails, the gate exits 1 with `docs: the link scan failed`, but not with the `not readable` line. The case's pattern catches it.
- Ignoring only awk's status: exits 1 with `not readable` on every input I tried, so it survives the self-test. It is equivalent given the readable check. I paired it with a second fault, the skipped readable check, and that pair is caught (row above). I found no readable regular file that makes awk fail, so it stays as defence in depth. Residue.

**2. New edges from round 2.**
- **A listed path that is a directory** (`examples/raw_video.rs` replaced by a directory): exit 1, `not readable`. Round 1 passed with 14 links.
- **Symlinks:**
  - A symlink to a readable file passes (14 links).
  - A symlink to a file with `/// [a](docs/sym.md)` is reported at `examples/raw_video.rs:395: docs/sym.md`.
  - A dangling symlink or a `chmod 000` file gives exit 1, `not readable`. Round 1 passed both with an empty count.
- **Two missing files:** both are named, then the gate fails, as the spec says.
- **`license-file` with blanks around `=`:** `license-file   =   "LICENSE-MIT"`, `license-file="LICENSE-MIT"` and tab-separated forms, each with `/LICENSE-MIT` dropped from `include`, all exit 1 with `published but not named by include: LICENSE-MIT`.
- **A `license-file` that `include` does name:** `license-file = "LICENSE-MIT"`, and a tab variant, with `include` unchanged. The full `package` gate exits 0: 29 paths, `every published path is named by include`, and `cargo package` builds.
- **`[x]:` with nothing after it:** exit 1, reporting an empty target (`src/lib.rs:1: `). Round 1 skipped this line; with a trailing blank (`[x]: `), round 1 already reported the same empty target.
  - It fails closed, and no published file has such a line.
  - CommonMark allows the destination on the next line (`//! [x]:` then `//!     https://...`). There the gate would block a valid doc with an unhelpful message, and it never checks the continuation line in either round.
  - This is the same class as round 1's accepted empty-target residue (`[a]()`), so it is residue and not made materially worse.
  - `//! [x]:crate::parse` is allowed (15 links).
- **Does `docs: the link scan failed` fire on a normal tree?** No.
  - `just gates`, the harness on the unmodified copy, and CI on ubuntu-26.04 all print `docs: 14 links in 22 published .rs files`.
  - It fired only when I removed the readable check and a file was missing.

**3. No regressions.**
- `just gates`: exit 0. The log has `package: 29 paths, as in ci/package-files.txt`, `package: every published path is named by include` and `docs: 14 links in 22 published .rs files, all http(s), #fragment or rustdoc paths`.
- `just gates-selftest`: exit 0, `gates-selftest: 59 passed, 0 failed, 0 skipped`. All four new cases print PASS, as do the eight round-1 cases.
- `just validate`: exit 0 (31 artifacts).
- CI on #147 at d5cda06: `gate package` and `gate docs` succeeded on ubuntu-26.04. I read both job logs with `gh api repos/jysf/lut-rs/actions/jobs/<id>/logs` (jobs 154880627290 and 154880627318). They show the same two package lines and `docs: 14 links in 22 published .rs files`. All other completed gates were green. The self-test, fuzz and oracle jobs were still in progress when I checked.

**4. Docs against code.**
- The `Cargo.toml` comment now names both `readme` and `license-file`, and says both keys are removed with `readme = false` added. That matches `package_files_no_readme`.
- The `gates.sh` comments above `package_files` and `docs_link_check` match the code, and so does the amended spec (lines 159, 164, 181 and 191-194): the readable check, the `the link scan failed` message, and zero or more blanks after the colon.
- Cosmetic: "The file names hold no blanks, so word splitting is exact" now sits above the new readable loop rather than the `$(cat ...)` it refers to.
- `[[:space:]]` in the spec is `[ \t]` in the code, which is equivalent (noted in round 1).
- `git diff main...HEAD -- .github` is empty.

**5. Decision drift.** `just decisions-audit --changed main`: exit 0. It flags DEC-012 and DEC-014 on `ci/gates.sh` and `ci/gates-selftest.sh`.
- DEC-012 holds: one script, and every new check is shown red after a passing control.
- DEC-014 is untouched.
- No new dependencies (DEC-001), and the content is public-friendly (DEC-011).
- Item 3 was fixed in code, as the user decided.

**6. Verdict: ✅ APPROVED at d5cda06f1d3547d074cc729bb8aee8a6c0a8f62f.**

Round-1 residue is unchanged, and none of it is made worse. New residue:
- The awk-status check is redundant behind the readable check (paired as shown above).
- `[x]:` with nothing after it is reported as an empty target, as described above.
- The misplaced word-splitting comment.
- The gate's success line "every published path is named by include" is also loose for `Cargo.toml`, `Cargo.toml.orig` and `Cargo.lock`, which cargo always adds. They are in both listings, so the check is unaffected.

### Cost self-report

- **Tokens (total):** null. This session cannot read its own transcript totals; the orchestrator re-sums them from the verifier transcript (basis: transcript).
- **Estimated USD:** null (follows from the re-sum)
- **Duration (minutes):** about 45, most of it the 30-minute self-test (19:38 to 20:09)
- **Source of the number:** none available in-session; transcript re-sum by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** none required. Optional: skip an empty reference-definition target, or make its message clearer; move the word-splitting comment.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. The handoff named each round-1 behaviour to rebuild, which made the mutants direct.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — Start the 30-minute self-test before anything else, as I did. I would also run the package-gate edges in parallel copies to save a few minutes.

4. **Which kind of context problem was the worst one above?**
   — none
