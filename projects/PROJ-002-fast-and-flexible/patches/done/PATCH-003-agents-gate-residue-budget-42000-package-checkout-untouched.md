---
# A PATCH is a lightweight fix to ALREADY-SHIPPED behavior (a bug or UX
# papercut) that adds NO new feature/command and doesn't warrant a full
# spec + stage. See AGENTS.md "Patch lane" and docs/decisions/DEC-003.
#
# Collapsed cycle: patch -> verify -> ship (design+build fused into one
# test-first pass; the INDEPENDENT verify is KEPT). It uses the same task.*
# schema as a spec, so `just validate`, `just cost-audit`, and `just status`
# treat a patch as first-class.

task:
  id: PATCH-003
  type: patch                      # epic | story | task | bug | chore | patch
  cycle: ship  # patch | verify | ship  (collapsed from a spec's 5)
  blocked: false
  priority: medium
  complexity: S                    # S | M  (an L fix is probably a spec, not a patch)
  verify_verdict: punch-list  # one test case, added at ship (user decision 2026-12-20), no second round
  verify_rounds: [punch-list]

project:
  id: PROJ-002
  # No `stage:` — a patch attaches to the PROJECT, not a stage.
repo:
  id: lut-rs

agents:
  implementer: claude-sonnet-5-5  # the patch pass (tier_map.build; DEC-005)
  verifier: claude-opus-5-5        # independent verify — KEPT (tier_map.verify; a separate session/agent)
  created_at: 2026-12-20

references:
  decisions: [DEC-012]            # the gates; no new DEC (the budget is the gate's own, user decision 2026-12-20)

# Cost: patch + verify are the metered cycles — `just cost-audit` requires a
# real tokens_total on both for a shipped patch. ship is main-loop (null-with-note).
cost:
  sessions:
    - cycle: patch
      handoff: HANDOFF-088
      agent: claude-sonnet-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 5078060
      estimated_usd: 1.03
      duration_minutes: 38
      recorded_at: 2026-12-20
      notes: "re-summed by the orchestrator from the builder transcript (41 message ids, largest output_tokens each: input 84, cache creation 114,965 (all 5m), cache read 4,938,204, output 24,807) at claude-sonnet-5-5 list rates; duration from the harness (2,297,202 ms). The builder estimated about 330,000. Orchestrator reconciled: 403231b pushed, self-test log 85 passed 0 failed 0 skipped, agents pass line 36165 and 36693."
    - cycle: verify
      handoff: HANDOFF-089
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 7295927
      estimated_usd: 3.00
      duration_minutes: 38
      recorded_at: 2026-12-20
      notes: "re-summed by the orchestrator from the verifier transcript (57 message ids, largest output_tokens each: input 114, cache creation 160,890 (all 5m), cache read 7,096,163, output 38,760) at claude-opus-5-5 list rates; duration from the harness (2,260,882 ms). Verdict PUNCH LIST at 0238242 (code at 403231b), one item in tests: no case pins 'every mention must equal the expected name' while the real name is present; the orchestrator reproduced the input against 403231b (the gate fails it correctly)."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-20
      notes: "orchestrator ship session, main-loop, not separately metered. Includes the HANDOFF-089 punch-list fix (user decision 2026-12-20, fixed at ship, no second round): the agents-stale-file-name-extra self-test case, shown red against a name check that reads other mentions only when the real name is missing and green against the real gate; REQUIRE_ALL self-test 86 of 86."
  totals:
    tokens_total: 12373987
    estimated_usd: 4.03
    session_count: 3
---

# PATCH-003: Agents gate residue, budget 42000, package checkout untouched

## Problem

Three gaps in gates that already shipped (SPEC-028, SPEC-030), carried from the STAGE-005 close.
The signals are `agents-gate-residue`, `cold-read-budget-margin` and `gate-copy-checkout-untouched`, all scheduled for this patch.

1. **The `agents` gate passes three wrong cycle files** (SPEC-030 verify rounds 1 and 2, HANDOFF-085 and HANDOFF-087; each fault was rebuilt in a copy):
   - **An empty rules body.** The gate checks that `AGENTS.md` §15 holds only pointers, but not that `guidance/cycles/<cycle>.md` still holds the rules that were moved into it.
   - **A decoy sections line.** `agents_cycle` takes the *first* line matching `^just agents-section( [0-9]+)+$` (`head -n 1`). An earlier, different line makes the gate measure one read while the session follows another.
   - **A stale file name in the prose.** The cycle file tells the session to read `target/agents-section-<n>-<n>.md`. Nothing checks that this name matches the sections line, so after a change to the line the session can be sent to a file that does not exist or is stale.

   **Two self-test gaps:**
   - **No verify twin of `agents-pointer-removed`.** That case edits only the build pointer, so a path check made for build only passes the self-test.
   - **The budget is pinned on one side only.** `agents-over-budget` pads the read to exactly one byte over the budget. No case pads it to exactly the budget, so `-ge` in place of `-gt` survives.
2. **The budget has no headroom.** The reads are 36,165 bytes (build) and 36,693 (verify) against `AGENTS_READ_BUDGET=38000`. The next constraint entry or brief section over about 1.3 KB fails the gate, even though the read would still be well under SPEC-030's bar of 20,000 tokens.
3. **The `package` gate can edit the checkout unseen.** Since SPEC-028, the `package` gate rewrites `Cargo.toml` in a copy of the tree (`copy_tree`, `package_files_no_readme`). No self-test case checks that the checkout's `Cargo.toml` is unchanged afterwards. The deny gate has had that case since SPEC-029: `run_deny_dev_checkout_untouched` in `ci/gates-selftest.sh`.

## Decision

**User decision, 2026-12-20: raise the budget to 42,000 bytes. Do not trim `AGENTS.md` §13.**

The reason: SPEC-030's ship probe measured 16,295 and 16,385 tokens for 36,165 and 36,693 bytes, about 2.2 bytes per token. At that rate 42,000 bytes is about 19,000 tokens, still under the 20,000-token bar. That leaves about 5.3 KB of headroom. `AGENTS.md` is not touched.

No new DEC is needed. The budget belongs to the gate, and the gate's comment records it with this reason.

## Fix

The change is bounded to `ci/gates.sh` (`gate_agents`, `agents_cycle`, the gate's header comment), `ci/gates-selftest.sh`, and every live mention of the old budget. Live mentions are those outside `specs/done/`, `handoffs/`, `CHANGELOG.md` and git history. The fix adds no recipe, gate or flag.

**In `agents_cycle`, in this order** (after the existing strict-line check, which keeps its message):

- **Exactly one sections line.**
  - Count the lines matching `^[[:space:]]*just agents-section` in any form.
  - If the count is not 1, fail with:
    `agents: <file> has <n> "just agents-section" lines; a session follows one, so it must have exactly one`.
- **The file name in the prose matches.**
  - Derive the expected name from the sections line: `target/agents-section-<n1>-<n2>-….md`, the same rule `ci/agents-section.sh --write` uses. Reuse its output where you can rather than re-deriving it.
  - The cycle file must mention the expected name.
  - Every mention matching `target/agents-section-[0-9-]*\.md` must equal it.
  - Otherwise fail with:
    `agents: <file> names <found> but its sections line writes <expected>`.
    When the expected name is missing altogether, `<found>` is `none`.
- **A rules body.**
  - The cycle file must have the heading line `## Build rules (moved from AGENTS.md §15, SPEC-030)`, or the same with `Verify` for verify.
  - At least **20** non-blank lines must follow it before the next `^## ` line or the end of the file. Today build has 29 and verify has 45.
  - Otherwise fail with:
    `agents: <file> has <n> rule lines under its rules heading; at least 20 (the rules moved from AGENTS.md §15)`.
    A missing heading gives `<n>` = 0.
- **The budget.** Set `AGENTS_READ_BUDGET=42000`. Keep the comparison `-gt`, so exactly 42,000 passes. Update the header comment to state the budget and the reason above, and list the three new failure causes in the gate's comment.

**In `ci/gates-selftest.sh`: six new cases, written first.** That makes 85 cases, up from 79. Every fixture edits a copy, as every case does.

| Case | Setup | Must fail with |
|---|---|---|
| `agents-decoy-line` | in `guidance/cycles/build.md`, insert `just agents-section 6` as a line above the real one | `has 2 "just agents-section" lines` |
| `agents-stale-file-name` | in `guidance/cycles/verify.md`, rewrite the prose name to `target/agents-section-6-12-13.md` | `names target/agents-section-6-12-13\.md but its sections line writes` |
| `agents-rules-body-short` | cut `guidance/cycles/build.md`'s rules body to exactly 19 non-blank lines | `has 19 rule lines under its rules heading` |
| `agents-pointer-removed-verify` | the twin of `agents-pointer-removed` for the verify pointer | `"During verify" holds rules again` |
| `agents-at-budget` | pad the toolchain brief so the larger read is exactly 42,000 bytes, computed from the gate's own pass line as `agents-over-budget` does | **passes** (pass line printed) |
| `package-checkout-untouched` | run the `package` gate in a fresh copy; then the copy's `Cargo.toml` must be byte-identical to the one before the run, modelled on `run_deny_dev_checkout_untouched` | (pass-and-compare case; red when the gate edits the checkout) |

- **`agents-over-budget`:** move its pad target from 38,001 to 42,001, and its expected message to `over its 42000-byte budget`.
- **Pass cases:** if the harness has no helper for a pass case with a setup function, add the smallest one next to `run_control`. `agents-at-budget` and `package-checkout-untouched` both need it.

## Failing Tests

Write the six cases first. Show each one red against the current gate, with the cause named in the table, before changing `ci/gates.sh`:

- **The four `agents-*` failure cases** pass the current gate: that is the gap. Each must fail once the gate is fixed. Record the before and after.
- **`agents-at-budget`** cannot be shown red against today's gate, because 42,000 is over today's 38,000-byte budget. Show it red against a scratch copy of the fixed gate with `-ge` in place of `-gt`.
- **`package-checkout-untouched`** passes today's gate, which does not edit the checkout. Show it red against a scratch copy of the `package` gate that also rewrites the checkout's `Cargo.toml`.

**Margins to pin**, each a scratch mutant of the fixed gate that the named case must catch:
- a rules floor of 19, caught by `agents-rules-body-short`;
- a gate that checks only that the expected name is present and ignores other mentions, caught by `agents-stale-file-name` (the fixture leaves the real name nowhere);
- a gate that counts only the strict regex, caught by `agents-decoy-line`;
- a budget of 42,001, caught by `agents-over-budget`.

List every existing self-test case you edit (signal `disclose-test-edits`).

## Verification (independent — KEPT)

Run in a separate session from the patch pass.

- `just gates` passes. `REQUIRE_ALL=1 just gates-selftest` passes 85 of 85, logged.
- The gate's pass line is unchanged at 36,165 and 36,693 bytes. `actionlint` passes.
- **Adversarial:** rebuild at least four of the wrong behaviours above in a copy, including the `-ge` budget and the checkout-editing `package` gate, and show the named case catches each one.
- **Find another way through.** Look for a cycle file the session would misread that still passes the gate, for example a sections line inside a fenced block that is not the one the header names.
- **Text against code:** read every live budget mention against the code, and confirm no live `38000` or `38,000` remains.
- **Output:** ✅ APPROVED / ⚠ PUNCH LIST / ❌ REJECTED.

## Patch Completion

*Filled at the end of the patch pass, before verify.*

- **Branch / PR:** `patch/patch-003-gates`; PR opened by the orchestrator.
- **Fix summary:** `agents_cycle` now fails on a second `just agents-section` line of any form, a stale or missing sections file name in the prose, and a rules body under 20 lines; the budget is 42,000 bytes with the reason in the gate's comment. Six self-test cases added (85 in all); `agents-over-budget` moved to 42,001.
- **New decision emitted:** none.
- **Reflection (1 line):** a margin mutant list needs each fixture checked against the mutant it names before build: the specified decoy (`just agents-section 6`, strict form) could not catch a strict-only count, so the fixture is indented.
- **Defect-catch-stage:** verify

## Verify punch list, fixed at ship

HANDOFF-089 (verify at `0238242`, code at `403231b`) returned one item, in the tests. No case pinned "every mention must equal the expected name" while the real name is present. A check that reads other mentions only when the real name is missing passed all 85 cases. The gate itself was right: the verifier's input (a second, stale name beside the real one in `verify.md`) fails it with the names message.

User decision, 2026-12-20: fix at ship, with no second verify round. The ship adds `agents-stale-file-name-extra`, which appends ``If it is missing, read `target/agents-section-6-12-13.md` from the last run.`` to `verify.md` and expects `names target/agents-section-6-12-13\.md but its sections line writes`:
- **Against the weaker check:** the gate passes, with a verify read of 36,771 bytes, so the case is red.
- **Against the real gate:** it fails with the expected message.

`REQUIRE_ALL=1 just gates-selftest` passes 86 of 86.

**Residue, recorded as follow-ups and not fixed (HANDOFF-089):**
- an inline `` `just agents-section 6` `` in the prose is not counted as a second line;
- a rules body padded with 20 meaningless lines passes;
- a sections line inside a fence other than the one the header names passes;
- a name with a suffix (`.md.old`) or another directory passes;
- `run_control`'s failure wording for setup cases still says "unmodified copy".

## Ship

- **CHANGELOG** `[Unreleased] → Fixed`: the agents check now catches an empty rules body, a decoy sections line and a stale file name, with a budget of 42,000 bytes. The `package` check is shown to leave the checkout alone.
- **Signals:** `agents-gate-residue`, `cold-read-budget-margin` and `gate-copy-checkout-untouched` move to `done` with this patch's ID.
- **Cost:** append the cost sessions (patch and verify metered; ship null-with-note), compute `cost.totals`, and run `just cost-audit`.
- **Advance and archive:** `just advance-cycle PATCH-003 ship`, then `just archive-patch PATCH-003`.
