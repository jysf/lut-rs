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
  id: HANDOFF-010
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-4-7           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-02
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-003

project:
  id: PROJ-001
  stage: STAGE-001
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
  tokens_total: 3063062            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 5
  branch: verify/spec-003
  pr: 19
  completed_at: 2026-12-02         # YYYY-MM-DD
  notes: "tokens_total is a FLOOR: summed from the verify subagent transcript (27 unique message ids; input 53, cache creation 141503, cache read 2900588, output 20918) before the records commit and final report. estimated_usd is null because list rates for claude-opus-5-5 are not in the repo. Build re-sum for the architect: 5523044 tokens (recorded floor 2908217)."  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-010: Table types and construction (verify, round 1)

## Delegation Summary

The orchestrator hands `SPEC-003` to a fresh reviewer for the **`verify`** cycle. Review PR #19 cold.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-003-table-types-and-construction.md`
- **Build handoff and its handback:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-009-build-table-types-and-construction.md`
- **Stage and brief:** `./projects/PROJ-001-safe-exact-core/stages/STAGE-001-foundations.md`, `./projects/PROJ-001-safe-exact-core/brief.md`
- **Toolchain brief:** `./guidance/toolchain-brief.md`
- **PR:** https://github.com/jysf/lut-rs/pull/19 (`gh pr diff 19`), head 9d83af4

### Decisions and constraints

`DEC-003`, `DEC-004`, `DEC-006`, `DEC-011`, `DEC-012`; constraints `no-unsafe-no-panics`, `numeric-contract-operations`, `zero-runtime-dependencies`, `public-friendly-content`.

### What to look at hard (earlier verify rounds in this repo found these classes)

1. **Red for the right reason.** For every rejection and ordering test in `tests/table_types.rs`, mutate the code to break exactly the rule it targets and confirm that test fails, and only for that reason. The builder reports two mutations (end-node pin, non-finite check in `Lut3d::from_table`); do those plus at least: the check order in `Domain::new` (swap non-finite and inverted), `from_table` length-before-size, `Lut1d::from_table` non-finite check (the builder only mutated the 3D one), `bake` continuing past the first non-finite result, and a per-channel domain mix-up in `bake`. Restore after each.
2. **Spec fidelity.** Compare the public surface (names, signatures, derives, constants, error variants, `Default`, `From<SizeError> for TableError`) and every row of the `Domain::new` table against the spec. Compare `Display` wording to the tests: one line, carries the numbers.
3. **Numerics.** The node formula uses only `+ - * /`, in the DEC-006 order; ends pinned; no `floor`/`round`/`trunc`/`mul_add`; values never clamped. Check the probed bit patterns yourself with an independent scratch program (do not copy the builder's).
4. **Safety.** No `unsafe`, no panic path in library code (indexing, unwrap, unchecked arithmetic, `as` casts that can truncate), size checked before any allocation. Check the `identity` overflow handling the builder reports (a `OutOfRange` on a length overflow that cannot occur on supported targets) is sound and not misleading.
5. **Docs.** `docs/api-contract.md` and `docs/data-model.md` match the code and list the deviations from the brief's sketch; nothing outside the spec's scope changed; everything is public-friendly (DEC-011).
6. **Cost bookkeeping.** The build session in the spec is 2,908,217 tokens, labelled a floor (summed before the handback and PR steps). Re-sum the builder transcript per `docs/cost-tracking.md` if you can find it and report the figure; do not edit the build entry. The orchestrator will run `just handback-sync` on this branch; check with `--dry-run` only what it would do.
7. Run `cargo test --locked` (host and MSRV 1.90.0), `just gates`, `just gates-selftest`, `just validate`, `just cost-audit` yourself. Also check CI on the PR (`gh pr checks 19`) and report anything red.

## Expected Deliverables

### If `cycle: verify` — the verify contract

You are **not** the agent that implemented this. Review it cold.

- Acceptance criteria met? Tests actually pass? Build reflection answered honestly?
- Decision drift: run `just decisions-audit --changed`.
- Constraint violations; non-trivial choices missing a `DEC-*`.
- Output exactly ONE of: APPROVED (at commit SHA) / PUNCH LIST (numbered, specific, do not rewrite code) / REJECTED (reason).
- Edits only on the local branch `verify/spec-003` (checked out). Do not push, do not merge, do not modify the PR branch.

## Out of Scope

- Fixing anything (punch list only), editing any decision, pushing or merging.

## Return Criteria — how to hand back

Fill the `handback:` front-matter (real `tokens_total` summed after your last commit and the basis; `verdict`) and the `## Handback` section. Do **not** append to the spec's `cost.sessions`: the orchestrator runs `just handback-sync SPEC-003` (one writer, signal `build-prompt-cost-writer`).

---

## Handback

*Filled in by the reviewer.*

### Verdict

PUNCH LIST (round 1, PR #19 at head 9d83af4). The library code is correct against the spec and DEC-006 as far as I could find; every item below is a test or doc gap, found by mutating the code and watching a rule survive.

### Findings

1. **`Domain::new` check order is not pinned (handoff item 1).** Swapping the non-finite and inverted checks (inverted first) leaves every test green. The spec's row `lo [NaN,0,0]`, `hi [-1,1,1]` cannot tell the orders apart because `NaN >= -1` is false, so the inverted check never fires on it. Add a row whose non-finite bound also compares inverted, for example `lo [inf,0,0]`, `hi [1,1,1]` (or `lo [0,0,0]`, `hi [-inf,1,1]`) expecting `NonFinite { channel: 0 }`; the mutation returns `Inverted { channel: 0 }`. The spec's table needs the same row (architect).
2. **DEC-006 operation order is not pinned.** Rewriting the node formula as `lo + (hi - lo) * k / (n - 1)` (multiply before divide) leaves every test green: all probed patterns happen to agree under both orders. My independent probe (rustc 1.100.1) separates them at domain [-0.7, 0.9]: n = 6, k = 3 gives `0x3E851EB8` for the DEC-006 order and `0x3E851EB6` for the other; n = 8, k = 2 gives `0xBE78AF8A` against `0xBE78AF8C`. Add one of these to a `bake` test (the PR code produces the DEC-006 value).
3. **`display_is_one_line` does not check `min`.** Removing `{min}` from `SizeError`'s `Display` leaves the test green, because the needle `"2"` is also found in `"257"` and `"256"`. Use numbers that are not substrings of each other (for example `OutOfRange { size: 1000, min: 3, max: 64 }`) or compare the exact string; the same applies to `"2"` against `"4321"` in the `NonFinite` case.
4. **`clone_and_eq` does not test what its comment says.** "Equal tables on different domains are different values" compares `identity(3)` with a bake over [0, 2], whose tables also differ, so a `PartialEq` that ignores the domain survives. Build both with `from_table` from the same table and two different domains.
5. **`docs/data-model.md`:** "each type exposes `size()`, `domain()`, `table()` and `into_table()`" includes `Domain`, which has `lo()` and `hi()`; say `Lut1d` and `Lut3d`.

Not blocking, recorded for the architect:

- `len_for` (and `Lut1d::from_table`'s `usize::try_from`) returns `SizeError::OutOfRange` with an in-range size if `size^3` overflows `usize`. That only happens with a 16-bit `usize`, which the crate does not target (thumbv7m and wasm32 are 32-bit); it is panic-free and the code comment says so. Sound; the error would mislead only on an unsupported target.
- The build entry's `totals.estimated_usd: 0.00` sits beside sessions whose `estimated_usd` is null; it reads as "free" rather than "unknown" (written by `handback-sync`, not the builder).
- **Build cost re-sum (handoff item 6).** The build transcript (`subagents/agent-aa6f33b60597a31c8.jsonl`, model claude-sonnet-5-5) re-summed per docs/cost-tracking.md (42 unique message ids; input 83, cache creation 157,223, cache read 5,322,417, output 43,321) is **5,523,044 tokens**, 1.9 times the recorded floor of 2,908,217; span 6.5 minutes. The build entry was not edited.

### Checks run

- `cargo test --locked`: host (rustc 1.100.1) 17/17 in `table_types`, all suites green; MSRV `cargo +1.90.0 test --locked` green.
- `just gates`: exit 0 (fmt, clippy with panic lints, test, msrv, nostd on thumbv7m-none-eabi, wasm-build, wasm-test under wasmtime 51.0.0, deny, zero-deps). `just gates-selftest`: 21 passed, 0 failed, 0 skipped. `just validate`, `just cost-audit`: pass. `RUSTDOCFLAGS="-D warnings -W missing-docs" cargo doc --no-deps`: no warnings.
- `just decisions-audit --changed d8f02cf`: advisory DEC-003 (`src/lib.rs`) and DEC-004 (`src/error.rs`, `src/model/*`); both re-read, code is consistent (private fields, validating constructors, `#[non_exhaustive]` errors, `Send + Sync` asserted at compile time). `gh pr checks 19`: all 12 checks pass; PR open and mergeable.
- Spec fidelity: public surface, derives, constants, error variants, `Default`, `From<SizeError> for TableError` and `source()` all match; every `Domain::new` table row is in the test. Builder edits to the spec are front-matter only (cycle and cost). No `unsafe`, no unwrap/expect/indexing in `src/`; sizes checked before any allocation; `as f32` casts are of values at most 65,535 (exact).
- Independent probe (scratch program, own code): all spec bit patterns reproduce (`0xBF333333 0xBE99999A 0x3DCCCCC8 0x3EFFFFFE`, pinned `0x3F666666` vs unpinned `0x3F666665`, `0x3E2AAAAB`, `0x3EA00000`, `0x3F000000`, `+0`), and `f32::MAX - (-f32::MAX)` is infinite.
- Mutations (each applied alone, tests run, file restored with `git checkout`; `git diff` clean of `src/` afterwards):
  - M1 end-node pin removed: red, `bake_pins_end_nodes` only.
  - M2 `Lut3d::from_table` non-finite check removed: red, `from_table_rejections_and_order` only.
  - M3 `Domain::new` inverted checked before non-finite: **survived** (finding 1).
  - M4 `Lut3d::from_table` length before size: red, `from_table_rejections_and_order` and `size_bounds_3d`.
  - M5 `Lut1d::from_table` non-finite check removed: red, `from_table_rejections_and_order`.
  - M6a/M6b `bake` (3D, 1D) keeps calling the closure after the first non-finite result, returning the first error: red, `bake_stops_at_first_non_finite` (call count).
  - M7a 3D green coordinate taken from channel 0 of the green node; M7b axis green computed from the red bounds; M7c 3D blue taken from channel 1: all red, `bake_uses_per_channel_domain`.
  - M8 node formula `(hi - lo) * k / (n - 1)`: **survived** (finding 2).
  - M9 equal bounds accepted (`>`): red, `domain_cases_table`. M10 span check removed: red, `domain_cases_table`.
  - M11 highest channel reported first: red, `bake_stops_at_first_non_finite`, `from_table_rejections_and_order`. M12 last bad entry reported: red, `from_table_rejections_and_order`.
  - M13 3D layout blue fastest: red, `identity_layout_red_fastest`, `identity_node_bits`, `bake_call_order_and_count`.
  - M14/M15 size limits made exclusive: red, size tests (and many others for M15). M16 `Lut1d` length check removed, M17 `Lut1d` size check removed from `from_table`, M18 `Lut1d::MAX_SIZE` 65,535: red.
  - M19 `Lut1d::identity` table built over a different domain: red, `identity_equals_bake_identity`.
  - M20 `Length` Display without numbers, M21 newline in a Display: red, `display_is_one_line`.
  - M22 `{min}` removed from `SizeError` Display: **survived** (finding 3).
  - M23 `Lut3d` `PartialEq` ignoring the domain: **survived** (finding 4).

### Cost self-report

- **Tokens (total):** 3,063,062, a FLOOR (27 unique message ids; input 53, cache creation 141,503, cache read 2,900,588, output 20,918), summed before the records commit; the commit and final report add a small tail
- **Duration (minutes):** 5 (transcript span, 4.6)
- **Source of the number:** transcript (`subagents/agent-a1c257d158ff37ce2.jsonl`, unique message ids, largest output each, input + cache creation + cache read + output), summed just before the records commit, so a floor.

### Reflection

1. **What was unclear in the spec or handoff?** — The spec's `Domain::new` order row uses NaN, which cannot distinguish the two check orders; the spec's own test list therefore could not pin the rule it states. The handoff was clear.
2. **Where was the worst defect caught?** — verify
