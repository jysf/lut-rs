---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-029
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
  decisions: [DEC-001, DEC-012]   # [DEC-NNN, DEC-MMM]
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
value_link: "infrastructure enabling STAGE-005's deny gate for dev-dependencies, so a dev-dependency proposed in STAGE-006 to STAGE-008 meets the licence policy in CI."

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
      handoff: HANDOFF-080
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 4717093
      estimated_usd: 1.02
      duration_minutes: 37
      recorded_at: 2026-12-17
      notes: "Re-summed by the orchestrator from the builder transcript per docs/cost-tracking.md (42 messages deduped by message.id, max output each: input 86, cache creation 134,602 (all 5m), cache read 4,559,748, output 22,657), priced at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $0.10 cache-read per MTok); subagent_tokens (134,682) not used; duration from the Agent result (2,247,262 ms). PR opened by the orchestrator. Orchestrator reran the deny and package gates on rustc 1.100.1 and cargo-deny 0.19.9: both pass, deny logs (0 tables)."
    - cycle: verify
      handoff: HANDOFF-081
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5791322
      estimated_usd: 2.59
      duration_minutes: 34
      recorded_at: 2026-12-18
      notes: "Verify round 1 at bb41240: PUNCH LIST, 3 items (1 code+tests, 2 tests). tokens_total is null here: the verify session cannot read its own transcript totals, and the orchestrator re-sums it from the transcript per docs/cost-tracking.md. just gates exit 0; just gates-selftest 66 passed, 0 failed, 0 skipped; just validate, decisions-index --check and decisions-audit --changed main exit 0; CI deny job logs (0 tables). Orchestrator re-sum from the verifier transcript (49 messages deduped by message.id, max output each: input 98, cache creation 150,702 (all 5m), cache read 5,604,908, output 35,614), priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok); subagent_tokens (152,586) not used; duration from the Agent result (2,047,850 ms). Orchestrator reproduced punch item 1 (an all-MIT manifest with `[build-dependencies] # for build.rs` and `[dev-dependencies]`: duplicate key, gate blames a dev-dependency)."
    - cycle: build
      handoff: HANDOFF-082
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 3284657
      estimated_usd: 0.73
      duration_minutes: 31
      recorded_at: 2026-12-18
      notes: "Round-2 rework for the verify round-1 punch list. Re-summed by the orchestrator from the builder transcript per docs/cost-tracking.md (35 messages deduped by message.id, max output each: input 72, cache creation 108,141 (all 5m), cache read 3,161,844, output 14,600), priced at claude-sonnet-5-5 list rates ($2 in / $10 out / $2.50 5m-write / $0.10 cache-read per MTok); subagent_tokens (109,158) not used; duration from the Agent result (1,865,233 ms). licence-dev-two-tables and deny-dev-checkout-untouched were green against the round-1 gate and shown red against scratch mutants (first-header-only rename; a gate that rewrites the checkout). gates-selftest 70 passed. Orchestrator reran punch item 1 input: the refusal now fires."
    - cycle: verify
      handoff: HANDOFF-083
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5680625
      estimated_usd: 3.05
      duration_minutes: 29
      recorded_at: 2026-12-18
      notes: "Verify round 2 at 2d238b4 (ci/ identical to 1fd22ae): APPROVED. tokens_total is null here: the verify session cannot read its own transcript totals, and the orchestrator re-sums it from the transcript per docs/cost-tracking.md. just gates exit 0 (0 tables); just gates-selftest 70 passed, 0 failed, 0 skipped, exit 0 (27 min); just validate, decisions-index --check and decisions-audit --changed main exit 0. Round-1 items: item 1 input now refused by name (round-1 gate: duplicate key blamed on a dev-dependency); the 12 deny cases kill the round-1 gate (2 fail), a first-header-only rename (licence-dev-two-tables fails) and a checkout-rewriting gate (deny-dev-checkout-untouched fails). Residue: the build refusal also fires on build-dependencies in a description or trailing comment, and on a target-scoped inline build table that would not collide; all fail closed with the named message. Orchestrator re-sum from the verifier transcript (50 messages deduped by message.id, max output each: input 104, cache creation 280,312 (all 5m), cache read 5,371,499, output 28,710), priced at claude-opus-5-5 list rates ($4 in / $20 out / $5 5m-write / $0.20 cache-read per MTok); subagent_tokens (147,259) not used; duration from the Agent result (1,743,189 ms)."
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-18
      notes: "orchestrator design session, main-loop, not separately metered (the design, round-2 amendment and the four handoffs)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-18
      notes: "orchestrator ship session, main-loop, not separately metered."
  totals:
    tokens_total: 19473697
    estimated_usd: 7.39
    session_count: 6
shipped_at: 2026-12-18
---

# SPEC-029: Deny gate checks dev-dependency licences

## Context

STAGE-005 (PROJ-002), second of three backlog specs. The `deny` gate runs cargo-deny 0.19.9,
which does not check dev-dependencies (signal `deny-gate-dev-dependencies`, open since SPEC-001,
recorded in DEC-001's amendment trail). The main crate has had no dev-dependency so far (`fuzz/`
is a separate crate, DEC-014), so the gap has not mattered. PROJ-002 is where it may: `compose`
and `resample` in STAGE-006 may want a reference implementation, such as `lut-cube` or `ocio`.
The signal's trigger is "before the first dev-dependency is proposed". This spec adds no
dev-dependency; it makes the gate ready for one.

## Goal

CI applies the licence policy (and the bans and sources checks, if the design finds that cheap)
to the main crate's dev-dependencies. It is shown red against a dev-dependency under a disallowed
licence, green on today's manifest, and the failure names the dependency so it is not misleading.

## Inputs

- **Files to read:**
  - `ci/gates.sh`: the `deny)` line in `run_gate`, and `package_files_no_readme` (SPEC-028), whose tar copy this check can share.
  - `ci/gates-selftest.sh`: `add_tiny_crate`, `refresh_lock`, `v_licence`, `run_case`, and `run_control` with its setup argument (SPEC-028).
  - `deny.toml`: the comment block on dev-dependencies.
  - `DEC-001`'s Consequences.
  - `guidance/constraints.yaml`: `license-policy`.
  - `guidance/toolchain-brief.md`: lines on dev-dependencies.
  - `guidance/questions.yaml`: `dev-dependency-licence-coverage`.
  - The signal `deny-gate-dev-dependencies`.
- **External APIs:** none. `cargo deny check licenses bans sources` runs offline: no advisories, and the probe crates are path crates.

### What the design probe found (2026-12-17, cargo-deny 0.19.9, rustc 1.100.1)

All runs were on a scratch copy of the tree, with a path crate `gpl` (`license = "GPL-3.0-only"`, version `0.0.0`) and the lockfile regenerated offline:

1. **`gpl = { path = "gpl", version = "0.0.0" }` under `[dev-dependencies]`:** `cargo deny check licenses bans sources` exits **0**. The output is `bans ok, licenses ok, sources ok`, so the copyleft dev-dependency is invisible to `licenses`. Without `version`, `bans` fails it as a wildcard, so the `bans` check does see dev-dependencies; only `licenses` does not.
2. **The same manifest, with the header renamed to `[build-dependencies]` in a copy:** exits **4**, with `error[rejected]: failed to satisfy license requirements` on `GPL-3.0-only`. The tree line reads `gpl v0.0.0 └── (build) lut-rs v0.1.0`, which names the dependency as a *build* dependency. That is misleading, so the gate must say it was a dev-dependency.
3. **`[target.'cfg(unix)'.dev-dependencies]` renamed to `[target.'cfg(unix)'.build-dependencies]`:** exits 4.
4. **`[dev-dependencies.gpl]` (a dotted table) renamed to `[build-dependencies.gpl]`:** exits 4.
5. **The rename leaves `Cargo.lock` valid:** `--locked` commands still work, because the lockfile records packages, not dependency kinds.

6. **Dev-dependencies that are not table headers:**
   - Both forms below are valid. `cargo metadata --offline` exits 0 on each, and `cargo deny check licenses` passes each unchanged:
     - a root dotted key on the manifest's first line, `dev-dependencies.gpl = { path = "gpl", version = "0.0.0" }`;
     - `[target.'cfg(unix)']` followed by `dev-dependencies = { gpl = { ... } }`.
   - A header-only rewrite would miss both.

Promoting to `[dependencies]` instead, the signal's first candidate, would collide with the existing empty `[dependencies]` table, which TOML forbids twice. Build dependencies are checked like normal ones (DEC-001), so promoting to build dependencies needs no merge.

## Outputs

- **Files modified:**
  - **`ci/gates.sh`:** the `deny` gate becomes a function, `gate_deny`.
    1. It runs `cargo deny check licenses bans sources` as today, unchanged.
    2. Then it runs the **dev-dependency check** in a copy of the working tree. Copy the tree the way `package_files_no_readme` does (tar with the same excludes) into a `mktemp -d` directory that is removed on pass and on fail. Factoring a shared copy helper out of both is allowed if the `package` gate's behaviour and messages do not change.
       - **Promote:** in the copy's `Cargo.toml`, rewrite every table header matching the ERE `^\[(target\.[^]]*\.)?dev-dependencies(\.[^]]*)?\]$` to the same header with `build-dependencies` in place of `dev-dependencies`. Count the headers rewritten (`<N>`).
       - **Refuse what it cannot promote**, failing closed:
         - If any line of the original manifest that is not a comment (first non-blank character `#`) contains `build-dependencies`, the gate prints `deny: cannot check dev-dependencies: the manifest already has build-dependencies` and fails. Two `[build-dependencies]` tables would not parse, and merging is left to the spec that first adds a build dependency. (Round 2, verify round 1 punch item 1: the round-1 rule matched only the exact header, so `[build-dependencies] # comment`, an indented header or a root `build-dependencies.x = ...` key reached cargo-deny as a duplicate key, and the gate blamed a dev-dependency.)
         - If, after the rewrite, any line of the copy's `Cargo.toml` that is not a comment (first non-blank character `#`) still contains `dev-dependencies`, the gate prints `deny: cannot check dev-dependencies: a form the check does not promote: <line>` and fails. This covers dotted keys and inline tables.
       - **Check:** run `cargo deny check licenses bans sources` in the copy.
         - If it fails, its output is shown and the gate also prints `deny: the failure above is in a dev-dependency (checked as a build-dependency in a copy, so cargo-deny shows it as "(build)")`, then fails.
         - If it passes, the gate prints `deny: dev-dependencies checked as build-dependencies in a copy (<N> tables)`.
       - **Run it even when `<N>` is 0** (today). The second `cargo deny` run takes seconds, and the log line shows the check ran.
    3. Update the comment above `gate_deny` to say what the copy adds and why, citing finding 1.
  - **`ci/gates-selftest.sh`:** eleven new cases (Failing Tests): seven from round 1 and four from the round-1 punch list, plus a helper that adds a path crate with a given licence and a `version`, so `bans` does not fail it as a wildcard. The existing `add_tiny_crate` makes an unlicensed, unversioned crate; leave it as it is.
  - **`deny.toml`:** rewrite the dev-dependency comment block. Dev-dependencies are now checked by the `deny` gate through a promoted copy. Keep the probe facts: `licenses` alone does not see them, and `lut-cube` has no `license` field.
  - **`decisions/DEC-001-dependencies-and-licence.md`:** a dated amendment (2026-12-17, SPEC-029) to the Neutral consequence. The carve-out ends: the gate now checks dev-dependencies, so a dev-dependency's DEC no longer has to review licences by hand. It still records why the dependency is needed (the `zero-runtime-dependencies` constraint).
  - **`guidance/constraints.yaml`:** `license-policy`'s rule and rationale drop the dev-dependency carve-out.
  - **`guidance/toolchain-brief.md`:** the line saying cargo-deny does not check dev-dependency licences now says the gate checks them through a promoted copy (SPEC-029).
  - **`guidance/questions.yaml`:** `dev-dependency-licence-coverage` gains a dated note that the gate now covers it.
- **Files created:** none.
- **New flags / options:** none. No environment variables, no test-only hooks.
- **CI:** the `deny` job in `.github/workflows/ci.yml` is not renamed, and it needs nothing new, since cargo-deny is already installed.

## Acceptance Criteria

- [ ] **A copyleft dev-dependency fails:** a `GPL-3.0-only` path crate as a dev-dependency fails the `deny` gate, naming `GPL-3.0-only` and printing the dev-dependency note. This holds in each of the three header forms: `[dev-dependencies]`, `[target.'cfg(...)'.dev-dependencies]` and `[dev-dependencies.<name>]`.
- [ ] **A permissive dev-dependency passes:** an `MIT` path crate (with a version) as a dev-dependency passes the gate, logging `(1 tables)`.
- [ ] **Today's tree passes:** the gate passes on today's tree, logging `deny: dev-dependencies checked as build-dependencies in a copy (0 tables)`.
- [ ] **Fails closed on what it cannot promote:** the gate fails with its own named message when the manifest already has build-dependencies, and when a `dev-dependencies` form survives the rewrite.
- [ ] **No regressions:** the existing `licence` case still fails for its own reason, and `just gates` and `just gates-selftest` pass (70 cases: 59 before this spec, 7 from round 1, 4 from round 2).
- [ ] **Claims updated everywhere:** every claim that dev-dependencies are not covered is updated, in `deny.toml`, DEC-001, `constraints.yaml`, `toolchain-brief.md` and `questions.yaml` (from a grep for `dev-dependenc`, outside `projects/` and `feedback/`).

## Failing Tests

Write these first in `ci/gates-selftest.sh` and see each fail against today's gate: the red cases because the gate passes on the violation, the controls because their pattern does not match.

- **`ci/gates-selftest.sh`**:
  - **`licence-dev`** (`deny`). Adds a path crate `copyleft` (`license = "GPL-3.0-only"`, `version = "0.0.0"`) and `copyleft = { path = "copyleft", version = "0.0.0" }` under a new `[dev-dependencies]`, then `refresh_lock`.
    - Pattern: `deny: the failure above is in a dev-dependency`.
    - Nearest wrong behaviour: today's gate passes (probe 1).
  - **`licence-dev-target`** (`deny`). The same crate under `[target.'cfg(unix)'.dev-dependencies]`.
    - Pattern: the same.
    - Nearest wrong behaviour: a rewrite that matches only the exact `[dev-dependencies]` header.
  - **`licence-dev-dotted`** (`deny`). The same crate as a `[dev-dependencies.copyleft]` table, with `path` and `version` on their own lines.
    - Pattern: the same.
    - Nearest wrong behaviour: a rewrite that leaves a `.<name>` suffix unmatched.
  - **`deny-dev-with-build-deps`** (`deny`). Adds a permissive path crate (`MIT`, with a version) under `[build-dependencies]` and the copyleft one under `[dev-dependencies]`.
    - Pattern: `deny: cannot check dev-dependencies: the manifest already has build-dependencies`.
    - Nearest wrong behaviour: a rewrite that creates a second `[build-dependencies]` table. Cargo then fails to parse the copy, for a reason that is not the gate's.
  - **`deny-dev-unhandled-form`** (`deny`). Inserts `dev-dependencies.copyleft = { path = "copyleft", version = "0.0.0" }` as the **first line** of the copy's `Cargo.toml`, a dotted key in the root table, above `[package]` (probe 6).
    - Pattern: `deny: cannot check dev-dependencies: a form the check does not promote`.
    - Nearest wrong behaviour: a check that only rewrites headers and then passes, because the copy still has the dependency as dev.
  - **`deny-dev-control`** (`run_control deny`).
    - Pattern: `^deny: dev-dependencies checked as build-dependencies in a copy \(0 tables\)$`.
  - **`deny-dev-permissive`** (`run_control deny` with a setup that adds an `MIT` path crate, with a version, under `[dev-dependencies]`, then `refresh_lock`).
    - Pattern: `\(1 tables\)$`.
    - Nearest wrong behaviour: a check that fails on any dev-dependency.
- **Round-1 punch list: four more cases** (written first, then made to pass). The two build-dependencies cases were seen failing against the round-1 gate. `licence-dev-two-tables` and `deny-dev-checkout-untouched` guard faults the round-1 gate did not have, so they were seen failing against scratch mutants of it (a first-header-only rename, a gate that also rewrites the checkout):
  - **`deny-dev-build-header-comment`** (`deny`). Adds an `MIT` crate under `[build-dependencies] # for build.rs` and another `MIT` crate under `[dev-dependencies]`.
    - Pattern: `deny: cannot check dev-dependencies: the manifest already has build-dependencies`.
    - Nearest wrong behaviour: the round-1 exact-header rule. It lets the copy reach cargo-deny with a duplicate key, and then blames a dev-dependency.
  - **`deny-dev-build-dotted-key`** (`deny`). Inserts `build-dependencies.<mit crate> = { path = ..., version = "0.0.0" }` as the first line of `Cargo.toml`, and adds another `MIT` crate under `[dev-dependencies]`.
    - Pattern: the same.
    - Nearest wrong behaviour: a rule that only looks at table headers.
  - **`licence-dev-two-tables`** (`deny`). Adds an `MIT` crate under `[dev-dependencies]` and the `GPL-3.0-only` crate under `[target.'cfg(unix)'.dev-dependencies]`, in that order.
    - Pattern: `deny: the failure above is in a dev-dependency`.
    - Nearest wrong behaviour: a rewrite that renames only the first header (verify round 1, punch item 2).
  - **`deny-dev-checkout-untouched`**: a new self-test function, not `run_case` or `run_control`.
    - **Steps:** in a fresh copy, apply the `deny-dev-permissive` setup and save `Cargo.toml` to a file outside the copy. Run `sh ci/gates.sh deny`; it must pass. Then check that `Cargo.toml` is byte-identical to the saved file (`cmp`).
    - **Outcome:** `PASS deny-dev-checkout-untouched` on success. On a mismatch, print `FAIL deny-dev-checkout-untouched: the gate changed the checkout's Cargo.toml`.
    - **Nearest wrong behaviour:** a gate that also rewrites the checkout's manifest (verify round 1, punch item 3).
    - **Missing prerequisite:** it counts as passed/failed/skipped like the other cases, and skips when `cargo-deny` is missing (`missing_prereq deny`).
- **Where they run:** all eleven run on the host and in CI, offline, with path crates only. They need `cargo-deny`, as the existing `licence` case does (`missing_prereq deny`). There are no test-only hooks.

## Non-Goals

- Adding a dev-dependency, `lut-cube` and `ocio` included.
- The `fuzz/` and `bench/` crates. They are separate packages that the `deny` gate has never run on. DEC-014 reviewed `fuzz/`'s licences by hand, and `bench/` depends only on `lut-rs`. Record a signal at ship if this should change.
- Merging dev-dependencies into existing build-dependencies. The gate fails closed instead.
- `cargo deny check advisories`, which needs the network.
- Renaming the CI job, or upgrading cargo-deny.

## Notes for the Implementer

- **Toolchain:** `export PATH=$HOME/.cargo/bin:$PATH` for every command. Homebrew rustc 1.99.1 otherwise comes first.
- **Path crates and bans:** a path crate without `version` is a wildcard to `bans` (probe 1), so every probe crate gets `version = "0.0.0"`. A crate without `license` fails `licenses` as unlicensed, so the permissive crate needs `license = "MIT"`.
- **The lockfile:** `refresh_lock` (`cargo generate-lockfile --offline`) is how the existing cases keep `--locked` happy. Use it after adding any crate.
- **`sed` portability:** write to a new file and `mv` it, as the self-test does. POSIX sh and ERE only.
- **Running the self-test:** the whole run takes about 30 minutes. Iterate on single cases against scratch copies, and run it once at the end.

---

## Reflection

*Appended during **ship** by the coordinator, from the builds (HANDOFF-080, HANDOFF-082) and the two verify rounds (HANDOFF-081, HANDOFF-083). Edit it if you disagree.*

1. **What would I do differently next time?**
   — **Give every member of the set a case, for the refusal too.** The design probed every form of `dev-dependencies` that cargo accepts and gave each a case. The build-dependencies refusal got none of that: it matched only the exact header. Verify round 1 found that a commented, indented or dotted `build-dependencies` reached cargo-deny as a duplicate key, and the gate then blamed a dev-dependency. This is the same lesson as SPEC-028's `license-file`, now at N=2.
   — **Name the structural faults the gate must not have.** Two of the round-2 cases (two dev tables, an untouched checkout) guard faults the round-1 gate did not have, so they could only be shown red against mutants. The design could have listed "renames every table" and "never edits the checkout" as criteria from the start.
   — **What worked:** probing cargo-deny on scratch copies at design (the dev-dependency blind spot, the `(build)` label, the forms cargo accepts). Nothing in either build surprised anyone.
   — **Cost:** 19.47M tokens over two builds and two verify rounds.

2. **Does any template, constraint, or decision need updating?**
   — **Done here:** DEC-001 is amended (the dev-dependency carve-out ends), along with `license-policy` and `deny.toml`. Signal `deny-gate-dev-dependencies` is done.
   — **Recorded as signals, not fixed here:**
     - `general-claim-one-member-test` goes to N=2.
     - `gate-copy-checkout-untouched` (process-debt): the `package` gate (SPEC-028) also edits a manifest in a copy, and no self-test case checks that it leaves the checkout alone.

3. **Is there a follow-up spec I should write now before I forget?**
   — **None.** The first spec that adds a build dependency must relax or replace the refusal, and the gate's comment and this spec say so. The accepted residue (HANDOFF-081, HANDOFF-083) all fails closed:
     - a `description` or trailing comment that mentions either table name;
     - an inline `build-dependencies` table under a target;
     - one surviving mutant (a refusal that also reads comment lines).

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — none (CI gates only; the published crate is unchanged).
     Technical:
     - **What the `deny` gate checks:** after the usual check, it also checks dev-dependencies (licences, bans, sources) by running cargo-deny 0.19.9 again in a tar copy whose `dev-dependencies` table headers (plain, target and dotted-table forms) are renamed to `build-dependencies`. Today it logs `(0 tables)`.
     - **Where it fails closed:** on any non-comment `build-dependencies` line, and on any `dev-dependencies` form it cannot rename.
     - **Self-test:** 70 cases, 11 of them new. Run on BSD sed and bsdtar locally, and on Ubuntu in CI.
