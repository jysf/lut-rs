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
  id: HANDOFF-107
  cycle: build                 # build | verify — which cycle is delegated
  from_agent: claude-opus-5-5       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-sonnet-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: implementer             # implementer | verifier
  created_at: 2026-12-27
  status: pending                  # pending | accepted | completed | rejected

task:
  spec_id: SPEC-037

project:
  id: PROJ-002
  stage: STAGE-008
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
  status: null                     # completed | blocked | rejected
  agent: null                      # the model that ACTUALLY ran (message.model) —
                                   #   to_agent above is a prediction from tier_map
  verdict: null                    # verify handoffs: approved | punch-list | rejected
  basis: null                      # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: null               # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: null
  branch: null
  pr: null
  completed_at: null               # YYYY-MM-DD
  notes: null                      # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: null                  # stamped by `just handback-sync` — do not edit
---

# HANDOFF-107: <Task Title — same as the spec's title>

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-037` to `claude-sonnet-5-5` (acting as
implementer) for the **build** cycle. The work:
- `Cube::CANONICAL_VERSION` and `Cube::canonical_bytes` in a new `src/canonical.rs`, exactly as
  DEC-016's layout says;
- T1 to T5 in `tests/canonical.rs`, written first;
- the nearest wrong behaviours M1 to M12;
- fuzz properties K1 to K4 in `parse_write_parse` and the `LUT_RS_FUZZ_FAULT=canonical` hook;
- `--test canonical` on the `wasm-test` gate's release line;
- rustdoc with a doctest, api-contract, `docs/data-model.md`, the README and the CHANGELOG.

Branch: `feat/spec-037-canonical-bytes`, cut from `origin/main` after the design PR merges.

## Context the Receiving Agent Needs

### Primary

- **Cycle file:** `guidance/cycles/build.md`. Read it whole first; it names the `AGENTS.md`
  sections to read and the toolchain brief and constraints.
- **Decision:** `decisions/DEC-016-canonical-bytes-format-v1.md`. It is normative: the content
  split, the layout table, the `-0.0` rule and the change policy. Do not change it.
- **Spec:** `./projects/PROJ-002-fast-and-flexible/specs/SPEC-037-canonical-bytes.md`. Read "What
  the design probe found", "The API", "Outputs", "Failing Tests" and "Notes for the Implementer"
  twice. T1's 99 bytes, T2's and T3's printed counts, T5's digest and the mutant table are fixed
  there; if one comes out different, stop.
- **Stage:** `./projects/PROJ-002-fast-and-flexible/stages/STAGE-008-compare-canonical-bytes-and-release.md`.
- **The code you read:** `src/model/cube.rs` (`Cube`, `Body`, `VideoRange`, `Dialect`),
  `src/model/lut1d.rs`, `src/model/lut3d.rs`, `src/model/domain.rs` (accessors), `src/encoding.rs`
  (`Space`'s `Display`, `Encoding`), `src/gpu.rs` (`to_rgba_f32`, the allocation precedent),
  `src/lib.rs`.
- **Tests to copy from:** `tests/apply_u16_corpus.rs` (the corpus loader with its MANIFEST
  checks); `tests/compose.rs` T5 (the FNV-1a digest).
- **Fuzz:** `fuzz/fuzz_targets/parse_write_parse.rs` (the `write` hook, read in the target) and
  `fuzz/src/check.rs` (`check_write_with`, W1 to W4; `check` never reads the environment).

### Toolchain

Run **every** cargo, `just` and `sh ci/...` command with `export PATH=$HOME/.cargo/bin:$PATH`.
Homebrew rustc otherwise comes first and gives false failures (`guidance/toolchain-brief.md`, last
section). The shell is zsh: run word-list loops under `sh`. Write long output to a file and read it
with the file tool.

- **The fuzz gate:** `FUZZ_TARGETS=parse_write_parse FUZZ_SECONDS=60 LUT_RS_FUZZ_FAULT=canonical
  sh ci/gates.sh fuzz` (must exit 1 with `canonical property failed:`), the same without the hook
  (clean), and a 300-second run without it. Do not source `ci/gates-selftest.sh` (about an hour).
- No bench run is needed: `canonical_bytes` is on no bench path and changes no existing code path.

### Decisions that apply

- `DEC-016`: the format (normative).
- `DEC-015`: the token texts the bytes carry (append-only vocabulary).
- `DEC-004`: `Cube` and its public fields; `Cube` is `#[non_exhaustive]`, `Body` is not.
- `DEC-006`: bit-exact determinism (the bytes involve no float arithmetic).
- `DEC-003`: no `unsafe`, no panic path; the `Vec` follows `to_rgba_f32`.
- `DEC-014`: the fuzz toolchain and its limits; the spec's finding 7 shows the largest canonical
  form a fuzz input can make (131,177 bytes) is under `-malloc_limit_mb=2`.

### Constraints that apply

- `test-before-implementation`: T1 to T5 are written first and fail to compile before
  `canonical_bytes` exists; the mutants show they bite.
- `no-unsafe-no-panics`, `zero-runtime-dependencies`, `public-friendly-content`.

### Prior related work

- SPEC-011 (the writer and `Precision::RoundTrip`), SPEC-012 (the encoding comment, DEC-015),
  SPEC-022 (`to_rgba_f32`), SPEC-031 to SPEC-033 (digest tests on three targets).

## Expected Deliverables

- **Tests first:** T1 to T5 written against the public names; the first commit says they do not
  compile yet without `canonical_bytes`.
- **The code:** `src/canonical.rs` and `mod canonical;`; T1 to T5 green in debug and release; the
  printed lines `CANONICAL decoded=118`, `CANONICAL roundtrip=109 skipped=9` and
  `T5 digest = 0xD956A0C26BDDB988`.
- **Nearest wrong behaviours:** M1 to M12, each a scratch edit of `src/canonical.rs`, run with
  `cargo test --release --test canonical`, the failing tests and one failure line each recorded,
  restored. Each must fail at least the tests its row names.
- **Fuzz:** K1 to K4 and the hook; the three host runs, their summary lines quoted.
- **Gate line:** `--test canonical` on the `wasm-test` release line; its time before and after.
- **Docs:** as the spec's Outputs list.
- **Checks:** `just gates`; `just validate`; `just decisions-index --check`.
- Push the branch. Do not open the PR.

## Out of Scope

- Any change to DEC-016, `write`, the parser, an existing output bit or an existing test's
  expectation; a hash function or dependency; a decoder in `src/`; a streaming form; `unsafe`.

## Return Criteria — how to hand back

**Completing this handoff means filling in the `handback:` front-matter block
above AND the `## Handback` section below.** An unfilled handback is an
incomplete cycle, and `just handback-sync` will tell the orchestrator so.

On success:
1. Fill the `handback:` front-matter — **including a real `tokens_total`**.
2. Fill the `## Handback` section (the reflection is part of it, not optional).
3. Set `handoff.status` → `completed` and `handback.status` → `completed`.
4. Open a PR (build) or return your verdict (verify).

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

- **Branch / PR:** [link]
- **Completed at:** YYYY-MM-DD
- **All acceptance criteria met?** yes/no (if no, explain)
- **For `verify`:** the verdict — ✅ APPROVED (at commit SHA) / ⚠ PUNCH LIST / ❌ REJECTED

### Cost self-report

Mirror what you put in the `handback:` front-matter, and say where the number
came from. **This is the number that lands in the spec** — the orchestrator
transcribes it via `just handback-sync`, it does not estimate it.

- **Tokens (total):** <real number, or null + why>
- **Estimated USD:** <number, or null>
- **Duration (minutes):** <estimate>
- **Source of the number:** `/cost` | API `usage` | harness report | none available

### Drift and new artifacts

- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs that should be added to the stage's backlog]

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

4. **Which kind of context problem was the worst one above?** — one word from a
   fixed vocabulary, so `just dash context` can count it across handoffs.
   Name what the context did wrong, not how it felt:
   `clarity` (it could be read more than one way) | `actionability` (something
   you needed was never said) | `fidelity` (something it said was wrong or
   stale) | `none` (nothing slowed you down).
   — <one word>
   *(Asked separately because answers to Q1 mix these up: across 1,047 dogfood
   answers, "unclear" most often meant "wrong". See
   docs/harvests/2026-11-19-cafe-reflection-harvest.md in the template repo.)*
