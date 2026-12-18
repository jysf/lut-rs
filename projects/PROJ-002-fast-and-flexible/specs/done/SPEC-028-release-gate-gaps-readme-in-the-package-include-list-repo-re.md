---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-028
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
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
  created_at: 2026-12-17

references:
  decisions: [DEC-012]            # [DEC-NNN, DEC-MMM]
  constraints: []                  # [constraint-id-1, constraint-id-2]
  related_specs: []                # [SPEC-NNN]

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
value_link: "infrastructure enabling STAGE-005's release gates: the package and docs gates catch the two faults SPEC-026 found by hand."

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
  tokens_estimate: null
  sessions:
    - cycle: build
      handoff: HANDOFF-076
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 3820388
      estimated_usd: 0.92
      duration_minutes: 36
      recorded_at: 2026-12-17
      notes: "re-summed by the orchestrator from the builder transcript per docs/cost-tracking.md (37 messages deduped by message.id, max output each: input 76, cache creation 123,459 (all 5m), cache read 3,672,410, output 24,443). Priced at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $0.10 cache-read per MTok). The Agent result's subagent_tokens (124,703) is a different quantity and is not used. Duration from the Agent result (2,141,968 ms). PR opened by the orchestrator against design/spec-028 (#146 unmerged). Orchestrator reran the package and docs gates on rustc 1.100.1: both pass with the new log lines."
    - cycle: verify
      handoff: HANDOFF-077
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 8183552
      estimated_usd: 3.29
      duration_minutes: 32
      recorded_at: 2026-12-17
      notes: "Verified at d39014c. tokens_total is null here: this session cannot read its own transcript totals; the orchestrator re-sums it from the verifier transcript per docs/cost-tracking.md. Four punch-list items, all low severity; none affects today's tree. Orchestrator re-sum from the verifier transcript (69 messages deduped by message.id, max output each: input 140, cache creation 159,292 (all 5m), cache read 7,979,488, output 44,632), priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok); subagent_tokens (161,271) not used; duration from the Agent result (1,918,466 ms). Orchestrator reproduced punch items 1, 2 and 4 in a scratch copy."
    - cycle: build
      handoff: HANDOFF-078
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 3778923
      estimated_usd: 0.73
      duration_minutes: 34
      recorded_at: 2026-12-17
      notes: "Round-2 rework for the verify round-1 punch list. Re-summed by the orchestrator from the builder transcript per docs/cost-tracking.md (38 messages deduped by message.id, max output each: input 78, cache creation 85,884 (all 5m), cache read 3,678,025, output 14,936), priced at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $0.10 cache-read per MTok); subagent_tokens (116,366) not used; duration from the Agent result (2,044,418 ms). docs-second-link-same-line was green against the round-1 gate (it already checked every link on a line); it guards against a first-link-only regression. gates-selftest 59 passed, 0 failed, 0 skipped."
    - cycle: verify
      handoff: HANDOFF-079
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4942490
      estimated_usd: 3.94
      duration_minutes: 32
      recorded_at: 2026-12-17
      notes: "Verified at d5cda06 (code identical to a779b22). tokens_total is null: this session cannot read its own transcript totals; the orchestrator re-sums it from the verifier transcript (basis: transcript). No punch items; residue listed in the Handback. Orchestrator re-sum from the verifier transcript (46 messages deduped by message.id, max output each: input 98, cache creation 500,134 (all 5m), cache read 4,414,397, output 27,861), priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok); subagent_tokens (134,436) not used; duration from the Agent result (1,947,676 ms)."
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-17
      notes: "orchestrator design session, main-loop, not separately metered (the design, round-2 amendment and the four handoffs)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-17
      notes: "orchestrator ship session, main-loop, not separately metered."
  totals:
    tokens_total: 20725353
    estimated_usd: 8.88
    session_count: 6
shipped_at: 2026-12-17
---

# SPEC-028: Release-gate gaps: README in the package include list, repo-relative links in crate docs

## Context

STAGE-005 (PROJ-002), first of three backlog specs. At the v0.1 release (SPEC-026, PROJ-001), two
faults were found by hand that no gate would have caught:

- **`/README.md` leaving `include`.** Cargo always packages the file named by `readme`, so the
  `package` gate's listing (`ci/package-files.txt`) still shows `README.md` when `/README.md` is
  dropped from `include` in `Cargo.toml`. The gate cannot see the change. SPEC-026 also found that
  unanchored `include` patterns pulled in every `README.md` in the tree.
- **A repo-relative link in crate docs.** A link like `](docs/x.md)` in a `//!` or `///` comment
  works on GitHub but breaks on docs.rs. Rustdoc treats it as a plain URL, so `RUSTDOCFLAGS=-D
  warnings` passes. Only a grep finds it. README links may stay repo-relative, because crates.io
  resolves them against `repository`.

Both are recorded as residue in SPEC-026's ship record.

## Goal

The `package` gate fails when `/README.md` is missing from `include` in `Cargo.toml`. The `docs`
gate fails on a link in a crate doc comment that is neither `http(s)` nor a rustdoc path. Each
check is shown red in `ci/gates-selftest.sh` against a deliberate fault, with a passing control.

## Inputs

- **Files to read:**
  - `ci/gates.sh`: `package_files`, `gate_package`, `gate_package_in`, `gate_docs`.
  - `ci/gates-selftest.sh`: `run_case`, `run_control`, `append_lib`, and the `package-*` and `docs-broken-link` cases.
  - `Cargo.toml`: `readme`, `include` and the comment above `include`.
  - `ci/package-files.txt`.
  - DEC-012.
  - SPEC-026's ship record (`projects/PROJ-001-safe-exact-core/specs/done/SPEC-026-*.md`, the residue note), for the history.
- **External APIs:** none. Both checks run offline, like today's `package` and `docs` gates.

### What the design probe found (2026-12-17, rustc 1.100.1, cargo 1.100)

These were run on scratch copies of the tree, not the checkout:

1. **Removing `/README.md` from `include`:** the `package` gate passes. The output is `package: 29 paths, as in ci/package-files.txt`, and `README.md` is still listed. Cargo adds the `readme` file whatever `include` says. Removing the `readme` key changes nothing either, because cargo then finds `README.md` by default.
2. **With `readme = false`:** the listing follows `include` alone. Without `/README.md` in `include`, `README.md` is not listed. With it, `README.md` is listed.
3. **`/// See [the guide](docs/benchmarks.md).` appended to `src/lib.rs`:** `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked` exits 0. Rustdoc does not object to the link.
4. **Links in the published `.rs` files today:** I ran a prototype of the token rule below over the 22 published `.rs` files. It found 14 link targets and no reference definitions, and all 14 are allowed. One is an `https://github.com/...` URL; the others are rustdoc paths (`crate::parse`, `Lut3d::table`, `super::diag::NumberError`, ...). The same prototype rejects `docs/benchmarks.md`, `CHANGELOG.md#unreleased`, `../README.md`, the empty target, `HTTPS://...` and `mailto:...`. It accepts every form the `docs-valid-links` case uses, and `Vec<u8>` too. The new docs check therefore passes on today's tree.

Finding 1 means that today, dropping `/README.md` changes nothing in the published crate. The risk is that `include`, which `Cargo.toml` describes as exactly what is published, stops saying so. Then the next change to `readme` (to `false`, or to another file) silently drops the README. The check below is general: it fails for **any** published path that `include` does not name, not only `README.md`.

## Outputs

- **Files modified:**
  - `ci/gates.sh`: two new checks.
    - **The `package` gate's include check.** After today's comparison with `ci/package-files.txt` passes, the gate lists the package a second time with `readme` disabled. It copies the working tree into the gate's temporary directory, using `tar` with `--exclude` for `./.git`, `./target`, `./.claude`, `./bench/target` and `./fuzz/target`. In the copy's `Cargo.toml` it deletes every line matching `^readme[[:space:]]*=` or `^license-file[[:space:]]*=` (cargo adds both files whatever `include` says; verify round 1, punch item 3) and inserts `readme = false` on the line after `[package]`. It confirms the copy has exactly one `readme = false` line, and otherwise fails with `package: could not set readme = false in the copy`. It then runs `cargo package --list --locked --allow-dirty` in the copy and sorts the result like `package_files` does.
      - A path in the real listing that is missing from this one prints `package: published but not named by include: <path>`, one line per path, and the gate fails.
      - A path only in this listing prints `package: listed only with readme = false: <path>`, and the gate fails.
      - When the listings are equal, it prints `package: every published path is named by include`.
      - Then `cargo package --locked --allow-dirty` runs as today, on the real tree.
    - **The `docs` gate's link check**, run before the two `cargo doc` runs. It scans each path in `ci/package-files.txt` that ends in `.rs` (today `src/**` and `examples/raw_video.rs`), reading from the working tree. Before scanning, each listed path must exist as a readable file; each one that does not prints `docs: listed in ci/package-files.txt but not readable: <path>`, and the gate fails. The scan's own exit status is checked too: if `awk` fails, the gate fails with `docs: the link scan failed` (verify round 1, punch item 2). Lines whose first non-blank characters are `//!` or `///` are doc lines. In each doc line it finds the link targets (token rule below) and checks each against the allowed forms.
      - Each target that is not allowed prints `docs: link target is neither http(s) nor a rustdoc path: <file>:<line>: <target>`, and the gate fails once all files are scanned.
      - Otherwise it prints `docs: <N> links in <M> published .rs files, all http(s), #fragment or rustdoc paths`.
    - Update the comment above `gate_docs` and the one above the `package` functions to say what each check adds and why: rustdoc passes a repo-relative link, and cargo adds the `readme` and `license-file` files whatever `include` says.
  - `ci/gates-selftest.sh`:
    - `run_control` gains an optional fourth argument, a setup function applied to the copy before the gate runs. It is used by the pass case below, and existing calls are unchanged.
    - Twelve new cases (Failing Tests): eight from round 1, four from the round-1 punch list.
  - `Cargo.toml`: the comment above `include` also says that every published path must be named here, and that the `package` gate lists the package again with `readme = false` to check this. `include` and `readme` are unchanged.
- **Files created:** none.
- **New functions:** in `ci/gates.sh`, one function per check, named by the builder. Each is POSIX sh, with no bashisms, and captures command output to a file before inspecting it, as the rest of the script does.
- **New flags / options:** none. There are no new environment variables and no test-only hooks.
- **CI job names in `.github/workflows/ci.yml` are not renamed.** They are check names that branch protection may require.

### Token rule: a doc link target (owned by the `docs` gate)

- **Doc line:** a line of a published `.rs` file whose first non-blank characters are `//!` or `///`. Block doc comments (`/** */`, `/*! */`) and `#[doc = ...]` attributes are not scanned. Neither is used in the published files today, and the only `#[doc = include_str!("../README.md")]` is behind `#[cfg(doctest)]`, so docs.rs does not render it.
- **Inline link:** the target starts right after `](`. It ends before the first `)`, `(`, space or tab. If the next two characters are then `()`, they belong to the target, so `Lut3d::table()` is one target. As an extended regular expression: `\]\(([^ \t()]*(\(\))?)`. Text after a space, such as a link title, is not part of the target. Every match on a line is checked.
- **Reference definition:** a doc line whose text after `//!` or `///` and optional blanks starts with `[label]:` followed by zero or more blanks (verify round 1, punch item 4: CommonMark needs none). The target is the first run of non-blank characters after the colon; it runs from there to the next blank or the end of the line.
- **Allowed targets:** a target is allowed when any one of these holds:
  1. It starts with `http://` or `https://` (lower case).
  2. It starts with `#`, a fragment on the same page.
  3. It is a rustdoc path, matching the whole of `^([a-z]+@)?[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*(<[A-Za-z0-9_:<>,]*>)?(!|\(\))?$`. The optional prefix is a disambiguator, as in `fn@` or `struct@`.
- **Everything else fails**, the empty target included. That covers `docs/x.md`, `./x.md`, `../README.md`, `CHANGELOG.md`, `x.md#frag`, `mailto:...` and `HTTPS://...`.

## Acceptance Criteria

- [ ] **README dropped from `include`:** the `package` gate fails with `package: published but not named by include: README.md` when `"/README.md"` is removed from `include`, and when the `readme` key is removed as well.
- [ ] **License file dropped from `include`:** with `license` replaced by `license-file = "LICENSE-MIT"` and `"/LICENSE-MIT"` removed from `include`, the `package` gate fails with `package: published but not named by include: LICENSE-MIT`.
- [ ] **Any implicitly added path:** the include check names every published path that `include` does not name, not only `README.md`. Pinning `README.md` as a literal does not meet this criterion.
- [ ] **Package gate on today's tree:** the `package` gate passes on today's tree, and its log contains `package: every published path is named by include`. The existing package cases (`package-extra-file`, `package-missing-file`, `package-unanchored`) still fail with their existing messages.
- [ ] **Bad doc link targets:** the `docs` gate fails on a target that is not allowed, naming the file, line and target. This holds in a `///` or a `//!` line, in an inline link or a reference definition (with or without a blank after the colon), in `src/` or in `examples/raw_video.rs`, for a target without a `/`, and for a bad link after a good one on the same line.
- [ ] **Listed file missing:** the `docs` gate fails, naming the path, when a `.rs` file listed in `ci/package-files.txt` is missing, and it still reports a bad link in another file only if it scans; it never passes with an empty count.
- [ ] **Allowed doc link targets:** the `docs` gate passes on today's tree, logging a link count of at least 1. It also passes on a copy with added links of each allowed form: `https://`, `#fragment`, `crate::` path, `Type::method()`, a disambiguator, and a macro `!`.
- [ ] **Existing docs case:** `docs-broken-link` still fails for its existing reason.
- [ ] **Self-test totals:** `just gates-selftest` passes every case, with the twelve new ones included. `just gates` passes.

## Failing Tests

Write these first, in `ci/gates-selftest.sh`, and see the new red cases fail before the gates change. A red case "fails" before the fix in one of two ways: because the gate passed on the violation, or because its log does not match the pattern.

- **`ci/gates-selftest.sh`**: new cases, each `run_case <id> <gate> <pattern> <setup>` unless marked.
  - **`package-readme-not-included`** (`package`). Deletes the `"/README.md",` line from the copy's `include`.
    - Pattern: `package: published but not named by include: README\.md`.
    - The control is the unmodified copy (passes).
    - Nearest wrong behaviour: a gate that only compares the listing with `ci/package-files.txt` passes here. That is today's gate, as the probe found.
  - **`package-readme-key-removed`** (`package`). Deletes the `readme = ` line **and** the `"/README.md",` line.
    - Pattern: the same as above.
    - Nearest wrong behaviour: a gate that only rewrites an existing `readme =` line. Cargo then finds `README.md` by default, so that gate would pass.
  - **`package-include-control`** (`run_control package`).
    - Pattern: `^package: every published path is named by include$`.
    - This shows the new check ran and was green on today's tree.
  - **`docs-relative-link`** (`docs`). `append_lib '/// See [the guide](docs/benchmarks.md).'` followed by a `pub fn` it documents.
    - Pattern: `docs: link target is neither http\(s\) nor a rustdoc path: src/lib\.rs:[0-9]+: docs/benchmarks\.md`.
  - **`docs-relative-no-slash`** (`docs`). Appends `/// See [the log](CHANGELOG.md#unreleased).` the same way.
    - Pattern: `...: src/lib\.rs:[0-9]+: CHANGELOG\.md#unreleased`.
    - Nearest wrong behaviour: a check that only rejects targets containing `/`, or that accepts any target containing `#`.
  - **`docs-relative-reference`** (`docs`). Appends a reference-style link: `//! See [the guide].` and then `//! [the guide]: ../README.md` as the next line. The crate-level `//!` text has to go where `//!` is valid, so put both lines at the **top** of the copy's `src/lib.rs`, above every item, with `sed '1i\'` or by writing a new file.
    - Pattern: `...: src/lib\.rs:[0-9]+: \.\./README\.md`.
    - Nearest wrong behaviour: a check that scans only `///` lines, or only inline links.
  - **`docs-relative-example`** (`docs`). Inserts a `//! See [the docs](docs/x.md).` line at the top of the copy's `examples/raw_video.rs`.
    - Pattern: `...: examples/raw_video\.rs:[0-9]+: docs/x\.md`.
    - Nearest wrong behaviour: a check that scans `src/` only, instead of the published `.rs` files.
  - **`docs-valid-links`** (`run_control docs` with a setup function, the new fourth argument).
    - Setup: appends one documented `pub fn` whose `///` lines hold an inline link of each allowed form: `https://example.com/a.md`, `#errors`, `crate::parse`, `Lut3d::table()`, `fn@crate::parse`, and `core::write!`. Every one must resolve, so the two existing `cargo doc` runs stay green. If an item does not resolve on this toolchain, use another target of the same form that does.
    - Pattern: `^docs: [1-9][0-9]* links in [1-9][0-9]* published \.rs files`.
    - Nearest wrong behaviour: an allow-list too narrow for the forms rustdoc accepts.
- **Round-1 punch list: four more cases** (written first, seen failing against the round-1 gates, then made to pass):
  - **`package-license-file-not-included`** (`package`). In the copy's `Cargo.toml`, replaces the `license = ` line with `license-file = "LICENSE-MIT"` and deletes the `"/LICENSE-MIT",` line.
    - Pattern: `package: published but not named by include: LICENSE-MIT`.
    - Nearest wrong behaviour: an override that drops only `readme`, which is the round-1 gate.
  - **`docs-second-link-same-line`** (`docs`). Appends `/// [a](crate::parse) and [b](docs/two.md).` and a `pub fn` it documents.
    - Pattern: `...: src/lib\.rs:[0-9]+: docs/two\.md`.
    - Nearest wrong behaviour: a scan that checks only the first link on a line.
  - **`docs-reference-no-blank`** (`docs`). Inserts `//! [r3]:docs/r3.md` at the top of the copy's `src/lib.rs`.
    - Pattern: `...: src/lib\.rs:[0-9]+: docs/r3\.md`.
    - Nearest wrong behaviour: the round-1 rule, which needs a blank after the colon.
  - **`docs-listed-file-missing`** (`docs`). Deletes the copy's `examples/raw_video.rs`.
    - Pattern: `docs: listed in ci/package-files\.txt but not readable: examples/raw_video\.rs`.
    - Nearest wrong behaviour: the round-1 gate, which ignores `awk`'s status and passes with an empty count.
- **Where they run:** all twelve run on the host and in CI, offline, with no container. There are no test-only hooks.

## Non-Goals

- **Other link checks:** checking that `http(s)` links resolve (it needs the network), and checking links in `README.md`, which crates.io resolves against `repository`.
- **Other doc forms:** scanning `/** */` doc blocks, `#[doc = ...]` attributes, or autolinks like `<docs/x.md>`. None is used in the published files.
- **Changing what is published:** no change to `include`, `readme` or `ci/package-files.txt`.
- **CI jobs:** no new CI job, and no renamed CI job.
- **Other gates and the library:** no change to the other gates or to `src/`, beyond the self-test's throwaway copies.

## Notes for the Implementer

- **Toolchain:** on the design machine, Homebrew `rustc` 1.99.1 comes before rustup on PATH. Run everything with `export PATH=$HOME/.cargo/bin:$PATH`.
- **Running the cases:** `just gates-selftest` copies the tree once per case, and the full run takes a long time. While iterating, run the gates directly against a scratch copy. Run the whole self-test once at the end.
- **The include check's temporary copy:** put it under the gate's existing `mktemp -d` directory, so the existing `rm -rf` cleans it up. A self-test case runs the gate inside a copy that has no `.git`, and the include check must work there too: `cargo package --list --allow-dirty` works without VCS.
- **`sed` portability:** `sed -i` differs between BSD and GNU. Write to a new file and `mv` it, as the self-test does.

---

## Reflection

*Appended during **ship** by the coordinator, from the builds (HANDOFF-076, HANDOFF-078) and the two verify rounds (HANDOFF-077, HANDOFF-079). Edit it if you disagree.*

1. **What would I do differently next time?**
   — **Test the claim at its full width.** The design said the include check catches "any implicitly added path", but its tests used only `README.md`. Verify round 1 found `license-file`, which cargo also adds on its own, so the claim was untrue until round 2. When a criterion says "any X", the design should list every member of X it can find (here, every manifest key cargo packages on its own) and give each a case.
   — **Same-line links:** the round-1 cases never put a second link on one line, so a first-link-only scan would have passed them all.
   — **What worked:** probing the faults on scratch copies at design (the package listing, `cargo doc -D warnings`, a prototype of the token rule over all 22 files). Nothing in the build surprised anyone.
   — **Cost:** the spec took 20.73M tokens over two builds and two verify rounds.

2. **Does any template, constraint, or decision need updating?**
   — **No decision changes.** DEC-012 covers both checks.
   — **Recorded as signals, not fixed here:**
     - `general-claim-one-member-test` (lesson, N=1): a "catches any X" criterion tested on one member of X.
     - `patch-ids-in-handback-sync-pr-body` (process-debt): `just handback-sync` and `just pr-body` reject PATCH IDs, found on PATCH-002. It is template-level.

3. **Is there a follow-up spec I should write now before I forget?**
   — **None.** The accepted residue is recorded in HANDOFF-077 and HANDOFF-079. All of it fails safe or is redundant: `////` and `v[0](1)` false positives, an empty `[x]:` target, the tar exclude depth, a misplaced comment, and the log line that is loose about `Cargo.toml` and `Cargo.lock`.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — none (CI gates only; the published crate is unchanged).
     Technical:
     - **`package` gate:** a second listing with `readme = false` and no `license-file` fails on any published path that `include` does not name.
     - **`docs` gate:** it scans the `//!` and `///` lines of the 22 published `.rs` files (14 links today) and rejects targets that are not `http(s)`, `#fragment` or rustdoc paths. It fails on an unreadable listed file or a failed scan.
     - **Self-test:** 59 cases, 12 of them new. Run on BSD awk and bsdtar locally, and on Ubuntu in CI.
