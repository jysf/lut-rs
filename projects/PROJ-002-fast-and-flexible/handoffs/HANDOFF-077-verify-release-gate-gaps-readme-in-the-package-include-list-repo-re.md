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
  id: HANDOFF-077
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
  status: completed                # completed | blocked | rejected
  agent: claude-opus-5-5           # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: punch-list              # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 8183552               # REAL combined count — what cost-audit reads
  estimated_usd: 3.29              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 32
  branch: feat/spec-028-release-gate-gaps
  pr: 147
  completed_at: 2026-12-17         # YYYY-MM-DD
  notes: "Verified at d39014c. tokens_total is null here: this session cannot read its own transcript totals; the orchestrator re-sums it from the verifier transcript per docs/cost-tracking.md. Four punch-list items, all low severity; none affects today's tree. Orchestrator re-sum from the verifier transcript (69 messages deduped by message.id, max output each: input 140, cache creation 159,292 (all 5m), cache read 7,979,488, output 44,632), priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok); subagent_tokens (161,271) not used; duration from the Agent result (1,918,466 ms). Orchestrator reproduced punch items 1, 2 and 4 in a scratch copy."
  synced_at: 2026-12-17
---

# HANDOFF-077: Release-gate gaps: README in the package include list, repo-relative links in crate docs

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-028` to `claude-opus-5-5` (acting as
verifier) for the **verify** cycle, round 1. A different agent built it (HANDOFF-076). Review it cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re.md`. Its Outputs, Token rule, Acceptance Criteria and Failing Tests are the contract.
- **Build handoff:** `./projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-076-build-release-gate-gaps-readme-in-the-package-include-list-repo-re.md`. Its handback (red evidence, nine nearest-wrong runs) gives claims, not evidence.
- **PR:** https://github.com/jysf/lut-rs/pull/147, based on `design/spec-028` (#146, not merged yet). The build diff is `git diff design/spec-028...feat/spec-028-release-gate-gaps`. Branch `feat/spec-028-release-gate-gaps` is checked out in this worktree.
- **Toolchain brief:** `./guidance/toolchain-brief.md`.
- **Code:** `ci/gates.sh` (`package_files_no_readme`, `package_include_check`, `gate_package_in`, `docs_link_check`, `gate_docs`), `ci/gates-selftest.sh` (`run_control` and the eight new cases), `Cargo.toml` (the comment above `include`).

### Toolchain: read this before running anything

Homebrew `rustc` 1.99.1 comes before rustup on this Mac's PATH. It gives false failures. Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH` (rustc 1.100.1), and check `rustc --version` first.

### Decisions that apply

- `DEC-012`: one gate script, and a self-test that shows each gate red after a passing control.
- `DEC-011`: public-friendly content. `DEC-001`: no dependencies.

### Constraints that apply

- `test-before-implementation`, `no-new-top-level-deps-without-decision`, `public-friendly-content`.

## Expected Deliverables — the verify contract

1. **Gates:**
   - Run `just gates`, `just gates-selftest` (every case; it is slow, so log it to a file in the scratchpad and wait for it) and `just validate`.
   - Report counts.
2. **Re-run the red evidence yourself.** For each of the eight new cases, in a scratch copy, show:
   - the red cases pass on the old gates (`design/spec-028`'s `ci/gates.sh`) and fail on the new ones, for their named reason;
   - the two pass cases fail their pattern on the old gates and pass on the new.
3. **Nearest wrong behaviour:** rebuild at least four of the builder's nine wrong versions and confirm the named case catches each. Then try ones of your own:
   - an allow-list that accepts `docs::x.md`, or anything containing `::`;
   - a target that ends at `(` and drops `()`;
   - a reference definition indented after `//!`;
   - a `////` line (not a doc comment; say whether the check should scan it).
4. **The token rule against the code:** read the `awk` in `docs_link_check` against the spec's Token rule. Check:
   - start and end delimiters;
   - every match on a line;
   - empty targets;
   - upper-case `HTTPS://`.

   Test it on **GNU awk and mawk** if you can (CI's Ubuntu runner defaults to mawk). The `[^]]` bracket expression and `match()` with `RSTART`/`RLENGTH` must behave the same there. If neither is installed, say so and judge the portability by reading.
5. **Known gap to judge:** if a file listed in `ci/package-files.txt` is missing, `awk` prints an error, the output is redirected, and its exit status is ignored. The docs check then passes. Say whether this is a defect, and show it with an input.
6. **The include check's copy.** Check these:
   - `tar --exclude=./target` and the other excludes behave the same with BSD tar (macOS) and GNU tar (CI);
   - the copy is removed on both pass and fail;
   - the check works without `.git`.
7. **Docs against code:** check the comments in `ci/gates.sh` and `Cargo.toml`. Also confirm the CI job names in `.github/workflows/ci.yml` are unchanged.
8. **Decision drift:** run `just decisions-audit --changed`.
9. **Verdict:** exactly one of ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST (numbered, each with the input that shows it, saying whether the defect is in code, tests or text) / ❌ REJECTED.

## Out of Scope

- Fixing anything. Report it. Revert every experiment, and end with `git status` clean apart from this handoff.
- Merging, editing or retargeting #146 or #147.
- STAGE-005's other specs, and DEC-013.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Commit only this handoff file to the branch, push it, and return your verdict. Do not merge, and do not change either PR.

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

- **Branch / PR:** `feat/spec-028-release-gate-gaps`, https://github.com/jysf/lut-rs/pull/147 (base `design/spec-028`, #146). Verified at `d39014cdd2bacbf472bc798a23477873d27b0ff4`.
- **Completed at:** 2026-12-17
- **All acceptance criteria met?** Yes, as the spec's Failing Tests define them. AC "Any implicitly added path" holds for the `readme` file only (punch item 3).
- **For `verify`:** ⚠ PUNCH LIST (4 items, all low severity, none affects today's tree).

All commands ran with `export PATH=$HOME/.cargo/bin:$PATH` (`rustc 1.100.1`). Scratch work was under `/private/tmp/claude-501/s/948065006017/scratchpad/verify028`. The checkout was never edited apart from this handoff and the timeline.

**1. Gates.**
- `just gates`: exit 0. Every gate in `all` passed. The log has `package: 29 paths, as in ci/package-files.txt`, `package: every published path is named by include` and `docs: 14 links in 22 published .rs files, all http(s), #fragment or rustdoc paths`.
- `just gates-selftest`: exit 0, `gates-selftest: 55 passed, 0 failed, 0 skipped` (17:44 to 18:13). All eight new cases and `docs-broken-link` print PASS.
- `just validate`: exit 0 (31 artifacts).
- CI on #147 at d39014c (ubuntu-26.04, GNU tar, the runner's default awk): `gate package` and `gate docs` succeeded. I read the job logs with `gh api .../actions/jobs/<id>/logs`. They show the same two package lines and `docs: 14 links in 22 published .rs files`. The CI self-test job was still in progress when I checked.

**2. Red evidence, re-run.** I made a scratch copy with `git archive HEAD`, which has no `.git`. Each case ran the full gate twice: once with `design/spec-028`'s `ci/gates.sh` (old) and once with HEAD's (new). The setup functions were extracted verbatim from `ci/gates-selftest.sh`.

| case | old gate | new gate |
|---|---|---|
| package-readme-not-included | exit 0, pattern absent | exit 1, `published but not named by include: README.md` |
| package-readme-key-removed | exit 0, pattern absent | exit 1, same line |
| package-include-control | exit 0, pattern absent | exit 0, pattern present |
| docs-relative-link | exit 0 | exit 1, `src/lib.rs:152: docs/benchmarks.md` |
| docs-relative-no-slash | exit 0 | exit 1, `src/lib.rs:152: CHANGELOG.md#unreleased` |
| docs-relative-reference | exit 0 | exit 1, `src/lib.rs:2: ../README.md` |
| docs-relative-example | exit 0 | exit 1, `examples/raw_video.rs:1: docs/x.md` |
| docs-valid-links | exit 0, pattern absent | exit 0, `docs: 20 links in 22 published .rs files` (both `cargo doc` runs green) |

**3. Nearest wrong behaviour.** I rebuilt all nine of the builder's versions as `sed` mutants of `ci/gates.sh`. The docs mutants ran through a harness that executes only `docs_link_check`. Every one was caught by its named case:
- rewrite-only `readme =`, keeping the sanity grep: `package-readme-key-removed` fails (`could not set readme = false`);
- rewrite-only without the grep: `package-readme-key-removed` fails (the gate passes);
- reject only `/`: `docs-relative-no-slash` fails;
- accept any `#`: `docs-relative-no-slash` fails;
- `///` only: `docs-relative-reference` and `docs-relative-example` fail;
- inline only: `docs-relative-reference` fails;
- `src/` only: `docs-relative-example` fails;
- no disambiguator, no `!`, no `()`: `docs-valid-links` fails each time.

My own mutants. Each survives all eight cases. The real code is correct on each input:
- **`while` changed to `if` (only the first link on a line):** survives. This is punch item 1.
- **allow anything containing `::`:** survives. On `[a](docs::x.md)` the real code rejects. Exotic input, so residue.
- **target ends at `(` and drops `()`:** survives. The verdict is unchanged for every input I tried. The message differs on `[a](docs/x.md())`, which prints `docs/x.md` instead of `docs/x.md()`. Second fault paired: `[a](Foo::bar()docs/x.md)` gives the same result under both. Residue.
- **reference definition with at most one space after `//!`:** survives. On `//!    [r2]: docs/r2.md` and `//!\t[r4]: docs/r4.md` the real code rejects; the mutant misses both. Indented definitions are rare. Residue.
- **case-insensitive `https?://`, and accepting the empty target:** both survive. The real code rejects `HTTPS://EXAMPLE.COM/x` and `[a]()`, but no case pins either. Residue.
- **`////` lines:** they are scanned, because `////` starts with `///`. `//// [a](docs/four.md)` fails the gate. Rustdoc does not render `////`, so this is a false positive. It fails closed and matches the spec's literal wording, so it is residue. I would not scan them, but it is harmless.

**4. Token rule against the `awk`.** Read and run on BSD awk 20200816. **Neither gawk nor mawk is installed here**, and I installed nothing, so I judged portability by reading.
- **Start delimiter:** `](`.
- **End:** the first `)`, `(`, space or tab, with a trailing `()` kept.
- **Every match on a line:** yes. The loop advances by `RSTART + RLENGTH`, and `RLENGTH >= 2`, so it always makes progress.
- **Empty target:** reported. `[a]()` gives `...:160: ` with an empty target. `[a]( docs/eight.md)` also reports an empty target: it fails closed, but the message is unhelpful.
- **Upper case:** `HTTPS://` is rejected. awk regexes are case-sensitive.
- **Other inputs:** with a title, `[a](docs/seven.md "title")` reports `docs/seven.md`. `<docs/eleven.md>`, `mailto:`, `./x.md` and `x.md#frag` are rejected. `Vec<u8>`, `struct@Lut3d`, `#frag` and `http://a` are allowed.
- **Portability:** the code uses only POSIX awk features: `match`, `RSTART`/`RLENGTH`, `FILENAME`/`FNR`, `sub`, `substr`, and ERE without interval expressions or character classes. `[^]]` is POSIX-literal, and mawk and gawk both accept it. CI's green docs job on ubuntu-26.04 shows the pass path there. The red paths in CI were not yet visible.
- **Doc code false positive:** a line like `/// let y = v[0](1);` is reported with target `1`. It fails closed, and no published file has such a line today. Residue.

**5. Known gap (missing listed file): yes, a defect.** This is punch item 2.

**6. The include check's copy.**
- **Clean-up:** with `TMPDIR` pointed at an empty scratch directory, a passing package run, a failing package run and a failing docs run each left it empty.
- **Without `.git`:** every package run above used a `git archive` copy with no `.git`, and the include check passed or failed as expected.
- **BSD vs GNU tar: they do not behave the same.**
  - bsdtar 3.5.3: `--exclude=./target` also drops `./src/target/` and `./bench/target/`. It matches a `target` directory at any depth; the same holds for `./.git` and `./.claude`.
  - GNU tar (default unanchored matching, names starting with `./`): drops only the top-level entries. Read, not run, since gtar is not installed.
  - The difference matters only for a published path under a directory named `target`, `.git` or `.claude`. None exists, and the check then fails closed on macOS. Correctness does not depend on the excludes, because `include` alone decides the listing. Residue.

**7. Docs against code.**
- The `gates.sh` comments above `package_files` and `docs_link_check` match the code.
- The spec's `^readme[[:space:]]*=` became `^readme[ \t]*=`. That is equivalent, and better for old mawk.
- The `Cargo.toml` comment's "Every published path must be named here" overclaims. See item 3.
- `git diff main...HEAD -- .github` is empty, so the CI job names are unchanged.

**8. Decision drift.** `just decisions-audit --changed main`, exit 0. It flags DEC-012 and DEC-014 on `ci/gates.sh` and `ci/gates-selftest.sh`.
- DEC-012 holds: one script, each new check shown red after a passing control.
- DEC-014 (fuzz) is untouched; the only fuzz-related change is excluding `./fuzz/target`.
- No new dependencies (DEC-001). The content is public-friendly (DEC-011).

**9. Verdict: ⚠ PUNCH LIST**

1. **(tests) No case puts a bad link after a good one on the same line.** The mutant `while (match(...))` → `if (match(...))` passes all 55 cases. Input: `/// L1 [a](crate::parse) and [b](docs/two.md).` The real code reports `docs/two.md`; the mutant passes it. A real doc line can easily contain this. Fix: add a case, or add a second link to an existing red case.
2. **(code) A `.rs` path in `ci/package-files.txt` that is missing from the tree makes the docs check pass without scanning.** awk's exit status is ignored, and only stdout is redirected.
   - Input: delete `examples/raw_video.rs` (the first `.rs` path) and append `/// [a](docs/bad.md)` plus `pub fn z() {}` to `src/lib.rs`.
   - Result on BSD awk: `awk: can't open file examples/raw_video.rs`, then `docs:  links in 22 published .rs files, ...` (empty count, wrong file count). The status is 0, and the bad link is not reported, because awk stopped at the first file. mawk also stops at an unreadable file; gawk warns and goes on.
   - The package gate still fails (`missing path`), so all-gates CI stays red. Low severity, but the docs gate's own result and log are wrong.
3. **(text, design-level) "every published path is named by include" is true only for the `readme` file.**
   - Input: `license = ...` replaced by `license-file = "LICENSE-MIT"`, and `"/LICENSE-MIT",` removed from `include`.
   - Result: the package gate exits 0 and logs `package: every published path is named by include`. Cargo adds `license-file` whatever `include` says, and the copy keeps it.
   - Fix: narrow the wording of the AC, the `Cargo.toml` comment and the log line to the `readme` file. Or, in code, also drop `license-file` in the copy. Not exposed today: the manifest uses `license`.
4. **(text and code, from the spec's Token rule) A reference definition with no blank after the colon is not checked.**
   - Input: `//! [r3]:docs/r3.md`. CommonMark accepts it as a reference definition; the check skips it.
   - The code follows the spec's "followed by one or more blanks". Fix: change it to "zero or more" in the Token rule and the regex.

Accepted residue, with the inputs tried, is listed under step 3 above: `docs::x.md`, `docs/x.md()`, indented reference definitions, `HTTPS://`, the empty target, `////`, `v[0](1)`, and bsdtar's nested excludes.

### Cost self-report

- **Tokens (total):** null. This session cannot read its own transcript totals; the orchestrator re-sums them from the verifier transcript (basis: transcript).
- **Estimated USD:** null (follows from the re-sum)
- **Duration (minutes):** about 45 (17:43 to 18:28), most of it the 30-minute self-test
- **Source of the number:** none available in-session; transcript re-sum by the orchestrator

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none in the build. `[[:space:]]` became `[ \t]` (equivalent).
- **Follow-up work identified:** the four punch items above. Items 3 and 4 come from the spec's own wording and may be better as a design note than a build fix.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Little. The handoff's checklist was precise. "Every published path" in AC2 reads more broadly than the mechanism the spec prescribes, and I had to decide which one to hold the build to.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No. A note that bsdtar's `--exclude` matches at any depth would have saved a probe.

3. **If you did this task again, what would you do differently?**
   — I would write the link-check-only harness first. It turned each docs mutant into a run of under a second, compared with a full gate run.

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   — clarity
