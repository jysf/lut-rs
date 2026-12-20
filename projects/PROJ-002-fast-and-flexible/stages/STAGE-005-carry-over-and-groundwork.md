---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-005                     # stable, zero-padded, continuous across the repo
  status: active                    # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-002                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-16
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
#
# FLAGGED: infrastructure-only. No user-visible library change ships here.
value_contribution:
  advances: >-
    The "without giving up any v0.1 guarantee" half of the thesis: the gates that
    stand behind each guarantee (the bench slowdown gate, the package and docs
    gates, the deny gate) stop raising false alarms and stop missing the faults
    found at the v0.1 release, before STAGE-006 and STAGE-007 lean on them, and
    the context an implementer reads cold gets smaller before the feature specs.
  delivers:
    - "A bench gate whose self-test shows why it failed, and `parse_65` speed report-only, recorded in DEC-010 (user decision 2026-12-17)"
    - "A `package` gate that fails when `/README.md` leaves `include`, and a `docs` gate that fails on a repo-relative link in crate docs"
    - "A deny gate that checks dev-dependencies, so any dev-dependency proposed in STAGE-006 to STAGE-008 meets the licence policy in CI"
    - "A smaller cold read for build and verify sessions, with every rule still in one findable place"
    - "DEC-013 (native oracle mode) moved out of `proposed`, and question `native-oracle-dec` closed"
  explicitly_does_not:
    - "Change anything in `src/` or the public API"
    - "Add `lut-cube`, `ocio` or any other dev-dependency (the gate lands first; a spec that needs one proposes it later)"
    - "Change the bench gate's threshold or method for any path other than `parse_65`"
    - "Start v0.2 features (`resample`, `compose`, `lut_from_hald`, fast paths, `compare`, `canonical_bytes`)"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-005: Carry-over and groundwork

## What This Stage Is

The items PROJ-001's close sent forward, closed before any v0.2 feature lands. The bench
gate's self-test stops failing without a reason, and `parse_65`'s known false alarm (the
same parser machine code measured slower when unrelated code moves beside it) gets a
rule in DEC-010. The two release-gate gaps SPEC-026 found are closed: the `package` gate
sees `/README.md` dropped from `include`, and the `docs` gate sees a repo-relative link
in crate docs. The deny gate learns to check dev-dependencies. The context a fresh build
or verify session must read gets smaller. DEC-013 is decided. The library itself does
not change.

## Why Now

Every v0.2 spec runs through these gates. A bench gate that fails on unrelated changes
(three events in PROJ-001: SPEC-024, PATCH-001, SPEC-027) costs a re-run and an
investigation each time, and STAGE-007's fast paths are exactly the change that moves
code around the parser. The deny-gate check must exist before any dev-dependency is
proposed (signal `deny-gate-dev-dependencies`), and STAGE-006 is where `compose` and
`resample` may want a reference implementation. The cold-read cost (signal
`context-coldread-cost`, accepted for this frame) is paid by every build and verify
session in the project, so cutting it first pays back across STAGE-006 to STAGE-008.

## Success Criteria

- **Bench gate:** the `bench-bit-moved` self-test passes when both `u16` paths report "output changed", whatever the other paths do, and prints the comparison table when it fails; shown red against a run where one `u16` path does not change and green on the existing control. `parse_65`'s speed is report-only per a DEC-010 amendment (user decision 2026-12-17) while its output stays gated, and the self-test covers both.
- **Release gates:** the `package` gate fails when `/README.md` is removed from `include` in `Cargo.toml`, and the `docs` gate fails on a repo-relative link in a crate doc comment; each shown red in `ci/gates-selftest.sh` with a passing control.
- **Deny gate:** CI runs the licence policy over dev-dependencies (for example on a manifest copy with dev-dependencies promoted), shown red against a dev-dependency under a disallowed licence and green on today's manifest.
- **Cold read:** the text a build session and a verify session must read before work is measured before and after (lines and tokens, method recorded), it shrinks by an amount the design sets, and no rule is lost: each rule removed from `AGENTS.md` is listed with its new location.
- **DEC-013:** accepted, amended or superseded by the user, and question `native-oracle-dec` answered.

## Scope

### In scope
- PATCH-002 (patch lane, attached to the project): the `bench-bit-moved` self-test fix and the DEC-010 amendment for `parse_65` (signals `bench-placement-false-alarm`, `bench-selftest-exact-count`).
- The two release-gate gaps from SPEC-026's ship record.
- The deny gate's dev-dependency check.
- Cutting the cold-read context: moving cycle-specific rules out of `AGENTS.md` into files a handoff points at, and the stack's gotchas into `guidance/toolchain-brief.md`, or whatever the design finds cheaper.
- The DEC-013 decision.

### Explicitly out of scope
- Any change to `src/`, the public API, or the numeric contract.
- Adding a dev-dependency.
- Re-tuning the bench gate beyond `parse_65`, or link-order pinning (judged in PROJ-001 to tie the bench to one linker).
- Template-level process changes raised at the PROJ-001 close (`lightweight-verify-lane`, `collapse-build-completion-and-reflection`); they go to the template repository.
- The provenance questions still open (Resolve, Adobe and IEEE 754 documents, the CLF terms, tier-3 authorship); they are answered when a spec needs the fact.

## Spec Backlog

Ordered. IDs are assigned by `just frame-stage STAGE-005` once you confirm the list.

**Patch lane (not a spec, no stage bookkeeping): PATCH-002 shipped 2026-12-17** (PR #144):
the `bench-bit-moved` self-test fix and the `parse_65` DEC-010 amendment. User decision
2026-12-17: `parse_65`'s speed is report-only (its output is still gated). Verify: punch
list (three stale statements of the gate rule), fixed at ship. Signals
`bench-placement-false-alarm` and `bench-selftest-exact-count` are done.

- [x] SPEC-028 (shipped on 2026-12-17) [S] Release-gate gaps: the `package` gate fails on any published path `include` does not name (a second listing with `readme = false` and no `license-file`), and the `docs` gate rejects doc link targets that are not `http(s)`, `#fragment` or rustdoc paths; 12 new self-test cases (59 in all); two verify rounds
- [x] SPEC-029 (shipped on 2026-12-18) [S] Deny gate checks dev-dependency licences: the `deny` gate also runs cargo-deny on a copy with `dev-dependencies` tables renamed to `build-dependencies`, and fails closed on forms it cannot rename; DEC-001 amended (carve-out ends); 11 new self-test cases (70 in all); two verify rounds
- [x] SPEC-030 (shipped on 2026-12-19) [M] Cold-read context cut for build and verify sessions: build and verify sessions read `guidance/cycles/<cycle>.md` and the `AGENTS.md` sections it names (about 16,300 tokens, down from 36,529); new `agents` gate and CI job; 9 new self-test cases (79 in all); two verify rounds

**Count:** 3 shipped / 0 active / 0 pending

**Decision, no spec:** DEC-013 (native oracle mode, `proposed` since 2026-12-03, confidence
0.7). The open point is whether the container job must stay a required check or the
native job may replace it. The user decides at this frame's review or during the stage;
the decision PR updates DEC-013 and closes `native-oracle-dec`.

The stage is thin (three specs) on purpose: it is a clean-up, and the three specs touch
different files (`ci/`, `deny.toml` and CI, `AGENTS.md` and templates), so they can run
in parallel after PATCH-002.

## Design Notes

- Every gate change follows the PROJ-001 pattern: a red self-test case against a deliberate fault and a passing control, in `ci/gates-selftest.sh`.
- The cold-read spec edits `AGENTS.md`, which `just template-update` may later touch. The design checks how template updates treat a moved section and records the answer, so the cut survives an update.
- The cold-read spec measures with the transcript method from `docs/cost-tracking.md` where it can, and states which method it used (`basis:`).
- The deny-gate design starts from the signal's candidate (a manifest copy with dev-dependencies promoted) and checks that cargo-deny's output still names the real dependency kind, so a failure message is not misleading.
- PATCH-002 keeps the same-job A/B method of DEC-010; only `parse_65`'s handling changes.

## Dependencies

### Depends on
- PROJ-001: the CI gates and `ci/gates-selftest.sh`, the bench crate and its gate (DEC-010), the deny gate (DEC-001), SPEC-026's ship record of the gate gaps.
- User decisions: `parse_65` speed report-only (PATCH-002, decided 2026-12-17); DEC-013 (open).

### Enables
- STAGE-006 and STAGE-007: trustworthy gates for the new numerics and the fast paths, a cleared path for any dev-dependency, and a smaller cold read for their build and verify sessions.
- STAGE-008: the release gates the v0.2 release spec relies on.

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1c (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m — only if this stage was
  framed with `just frame-stage`. Counts outlines whose scope held from frame to
  ship. A low number means framing ran ahead of what was knowable; a high one
  means it's paying for itself.>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** (Prompt 1d step 7) Every
  `type: lesson` signal in `/guidance/signals.yaml` owned by this stage close
  was walked — codified (at its bar), left `watch`, or dropped. No silent carry.
  The 14 below-bar lessons carried from PROJ-001 are walked at this close.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items — record below-bar ones as `watch` signals; don't codify yet>
