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
  id: HANDOFF-038
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-05
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-011

project:
  id: PROJ-001
  stage: STAGE-002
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
  verdict: approved                # verify handoffs: approved | punch-list | rejected
  basis: transcript                # transcript | agent-result | slash-cost | api-usage | estimate
  tokens_total: 6693850            # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 10
  branch: verify/spec-011
  pr: https://github.com/jysf/lut-rs/pull/56
  completed_at: 2026-12-05         # YYYY-MM-DD
  notes: "round 2 at head 7561196, approved; tokens_total is a floor, measured before the handback commit; duration is the transcript's timestamp span"  # if unusual; double-quote it — an unquoted " #" starts a YAML comment
  synced_at: 2026-12-05
---

# HANDOFF-038: Verify SPEC-011 (the `.cube` writer), round 2

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-011` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 2.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-011-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md`
- **Round 1:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-037-verify-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md`. It holds the punch list, the mutant families and the accepted residue.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-036-build-writer-both-dialects-fixed-6-and-roundtrip-lf-only-parse-wri.md`, especially its "Rework 1" section.
- **Toolchain brief:** `./guidance/toolchain-brief.md`

### Decisions and constraints

As in HANDOFF-037.

### What changed since round 1

Rework 1 is one commit, `7561196`, on top of `1339ed8`. It does not touch `src/`. The files are `tests/write.rs`, `tests/write_oracle.sh`, `fuzz/src/generate.rs`, `docs/api-contract.md` and the handoff.
- **Item 1:**
  - `reasons_within_one_text_are_checked_in_order` pins `F#Ö`, `FÖ#`, `FÖ\n`, `FÖ\r` and `_Ö` as `NotUnknownKeyword`. It also pins `FÖ ` and `FÖ\t`, and `TITLEÖx` as `NonAscii`.
  - The same keys are added to the generator's `EXTRA_KEYS`.
- **Item 2:** a new selftest case, `ffmpeg-missing`. It runs with `ORACLE_HOST=1`, the native venv's python, and `FFMPEG=/nonexistent/ffmpeg`, and the script must exit 2.
- **Item 3:** a new selftest case, `wrong-reason`. A test-only `WRITE_ORACLE_TSV` hook names a doctored TSV, and the script must exit 1.
- **Notes:**
  - The api-contract `Fixed` bound now uses the ulp of the value read back.
  - The generator spoils a value in 1 cube in 64.
  - The text menu has multi-byte long texts (240 to 260 bytes).

### How to run this round

- Confirm `git diff 1339ed8 7561196 -- src` is empty.
- Rebuild YOUR OWN versions of round 1's six punch-listed survivors, and confirm each now fails a test:
  - the four `key_reason` mutants: `#`, LF and CR dropped from the pre-check, and `_` admitted;
  - `elif [ "$rc" -eq 2 ]`;
  - the reason mismatch that is not fatal.
- Also rebuild the characters-not-bytes comment-length fault, and confirm a 60 s `parse_write_parse` run now finds it.
- **The new hooks.** Check that `WRITE_ORACLE_TSV` and the `FFMPEG` override can only change which file or binary is used, so a normal run cannot pass because of them. Check that each selftest case passes for the right reason: read its expected message, not only its exit code.
- **Scope.** Do not reopen round 1's accepted residue, or start new mutant families outside the reworked code. Only a survivor in the reworked code, or a new test that passes for the wrong reason, may go on a punch list, under the same stop rule.
- **Checks:**
  - `cargo test --locked` on the host and on MSRV 1.90;
  - `tests/write_oracle.sh` and `--selftest` in native mode;
  - `just gates`, `just validate`;
  - `gh pr checks 56` at `7561196`.
- **Cost:** the builder's rework figure is 12.84M; do not re-sum it.

## Expected Deliverables

Output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- New mutant families outside the reworked code.
- Reopening accepted residue.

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

### Execution notes

- **Branch / PR:** reviewed https://github.com/jysf/lut-rs/pull/56 at head `7561196`; this handback is committed on the local branch `verify/spec-011` only (not pushed).
- **Completed at:** 2026-12-05
- **All acceptance criteria met?** Yes. All three round 1 punch items are closed. Each rebuilt survivor is now killed, and each new test or selftest case passes for the reason it claims.
- **For `verify`:** ✅ APPROVED (at commit `7561196`)

### Verdict: ✅ APPROVED — merge at commit 7561196

No punch items.

### Scope check

- `git diff 1339ed8 7561196 -- src` is empty. The rework touches only `tests/write.rs`, `tests/write_oracle.sh`, `fuzz/src/generate.rs`, `docs/api-contract.md` and HANDOFF-036.

### The rebuilt mutants (my own edits, each applied alone and then restored)

The Rust mutants ran under `cargo test --locked -q --no-fail-fast --test write --test properties`. The script mutants ran under `tests/write_oracle.sh --selftest` in native mode.

| Mutant (my version) | Killed by | What failed |
|---|---|---|
| `#` dropped from `breaks_the_token` (`matches!(b, b'\n' \| b'\r')`) | `reasons_within_one_text_are_checked_in_order`, `write_properties_on_generated_cubes` | `F#Ö` gives `NonAscii`, expected `NotUnknownKeyword`; W2 the same |
| LF dropped (`matches!(b, b'#' \| b'\r')`) | the same two | `FÖ\n`: `NonAscii` against `NotUnknownKeyword`; W2 |
| CR dropped (`matches!(b, b'#' \| b'\n')`) | the same two | `FÖ\r`: the test, and W2 on a generated cube whose first extra key is `FÖ\r` (Resolve, `Fixed(2)`) |
| the first-byte class admits `_` (`!(starts_a_keyword(first) \|\| first == b"_")`) | the same two | `_Ö`: the test, and W2 on a generated cube with key `_Ö` (Adobe, `RoundTrip`) |
| `classify`: any exit 2 is a reject (`elif [ "$rc" -eq 2 ]; then`) | `--selftest` case `ffmpeg-missing` | exit 1, expected 2. The other four cases were unchanged. |
| a reason mismatch is not fatal (`mismatch=1` at line 129 replaced by `:`) | `--selftest` case `wrong-reason` | exit 0, expected 1. The other four cases were unchanged. |
| a comment's length counted in characters (`comment.chars().count().saturating_add(1)`) | `comment_too_long_refused_at_250`, `write_properties_on_generated_cubes`, and a 60 s `parse_write_parse` run | The fuzz run found it after 987 runs: `W2: refused with Text { Comment { index: 1 }, LineBreak }, the spec says Text { Comment { index: 0 }, TooLong { len: 253 } }`, on a comment of `é` characters. In round 1, 585,340 runs did not find it. |

One more mutant in the reworked test's reach: I dropped `is_padding` from `breaks_the_token`. It is killed by `extra_key_cases`, `reasons_within_one_text_are_checked_in_order` (`FÖ ` and `FÖ\t`) and `write_properties_on_generated_cubes`. So the new space and tab rows are not dead.

The fuzz control: the unmodified `parse_write_parse` ran 60 s clean, 629,228 runs, with a peak RSS of 552 MB. So the new generator (multi-byte long texts, the five new keys, spoiling 1 cube in 64) gives no false alarm.

### The new hooks

- **`WRITE_ORACLE_TSV`** only chooses which TSV path the loop reads (`tsv=${WRITE_ORACLE_TSV:-$here/write_oracle.tsv}`). When it is unset, a normal run reads the checked-in TSV. `examples/write_samples.rs` still builds its file list from the checked-in TSV through `include_str!`, so the hook cannot change which files are written. CI does not run this script.
- **`FFMPEG`** was already honoured by `oracle.py` (`os.environ.get("FFMPEG", "ffmpeg")`), and the rework adds no new override. In native mode `oracle/run.sh` sets `FFMPEG` from `native.sh paths`, which replaces any caller value. I checked this: `FFMPEG=/nonexistent/ffmpeg sh tests/write_oracle.sh` in native mode exits 0. The override only takes effect under `ORACLE_HOST=1`, which is for development only.
- **Each selftest case, read by hand rather than by exit code alone:**
  - `ffmpeg-missing`: the venv python exists, and `adobe_3d_identity_fixed6.cube ocio load load` prints first, so OCIO really ran. The script then stops with `write_oracle: ffmpeg could not be run (exit 2): oracle.py: cannot run ffmpeg: [Errno 2] No such file or directory: '/nonexistent/ffmpeg'`. That is the harness error the case claims to test, not the missing-python path.
  - `tool-missing`: `write_oracle: ocio could not be run (exit 1): ... /nonexistent/python3: No such file or directory`.
  - `wrong-reason`: the doctored TSV differs from the original only on line 11 (`resolve_1d_title.cube`, OCIO reason `'TITLE'` changed to `'FOO'`). All 26 load and reject results still match. The exit 1 comes only from `# resolve_1d_title.cube ocio: the message does not contain the quoted reason: Unsupported tag: 'FOO'`.
  - `control` 0 and `fault-truncate` 1, as in round 1.
- **A weak point that does not break the stop rule.** If the native venv were missing, `native.sh paths` would still print a path. The `ffmpeg-missing` case would then fail at OCIO and give exit 2 for the wrong reason. This cannot happen in practice: the `control` case runs first in native mode and provisions the venv, and if provisioning fails, `control` fails and the selftest fails.

### Checks run here (macOS arm64)

- `cargo test --locked` on the host passes: 349 passed, 1 ignored.
- `just gates` exits 0. It covers fmt, clippy, test ×3, MSRV `rustc 1.90.0`, nostd, wasm-build, wasm-test, deny and zero-deps. `golden_bytes_match` passed 5 times.
- `tests/write_oracle.sh` in native mode exits 0: 26 rows, 0 mismatches. `--selftest` gives control 0, fault-truncate 1, tool-missing 2, ffmpeg-missing 2 and wrong-reason 1, and exits 0.
- `just validate` passes.
- **CI at `7561196`:** `gh pr checks 56` shows 15 of 15 passing. Runs 47491559159 (CI) and 47491559209 (oracle) are both for head `756119651bf9`, and both succeeded. `gate fuzz` took 31m12s and `gates self-test` took 13m42s.
- **Restored:** every mutation was undone with `git checkout --`. Fuzz corpora and artifacts went to the scratchpad. `git status` shows only this handoff, the timeline and the ship prompt.

### Cost self-report

- **Tokens (total):** see `handback.tokens_total`. It is a floor, measured before the handback commit.
- **Estimated USD:** null
- **Duration (minutes):** see the front matter.
- **Source of the number:** the transcript, `subagents/agent-af7159a3b6e04cb7e.jsonl`, counting each message.id once and taking its largest output_tokens.

### Drift and new artifacts

- **New decisions emitted:** none
- **Deviations from spec:** none
- **Follow-up work identified:** optional. `ffmpeg-missing` could assert that `oracle/native.sh check venv` passes before it runs, so that it does not depend on `control` running first.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — Nothing much. The handoff named each mutant and each hook to check.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — No.

3. **If you did this task again, what would you do differently?**
   — I would run every selftest case by hand first and read its messages, and only then mutate. Doing that answered the "right reason" question before any mutant ran.

4. **Which kind of context problem was the worst one above?**
   — none
