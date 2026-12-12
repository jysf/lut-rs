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
  id: HANDOFF-067
  cycle: verify                 # build | verify — which cycle is delegated
  from_agent: claude-opus-4-7       # the orchestrator (tier_map.design; DEC-005)
  to_agent: claude-opus-5-5           # from tier_map.<cycle> — the executing agent
  from_role: architect
  to_role: verifier             # implementer | verifier
  created_at: 2026-12-11
  status: completed                # pending | accepted | completed | rejected

task:
  spec_id: SPEC-024

project:
  id: PROJ-001
  stage: STAGE-004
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
  tokens_total: 16181643           # REAL combined count — what cost-audit reads
  estimated_usd: null              # per component at `agent`'s rates (docs/cost-tracking.md "Pricing")
  duration_minutes: 75
  branch: verify/spec-024
  pr: 122
  completed_at: 2026-12-11         # YYYY-MM-DD
  notes: "tokens_total re-summed by the orchestrator from the full subagent transcript after the session ended (94 deduplicated messages; the verifier reported a 14,442,014 floor). Verdict punch-list, text only (docs/benchmarks.md x2, README.md); code at 5d76b76 needs no change."
  synced_at: 2026-12-11
---

# HANDOFF-067: Verify SPEC-024 (throughput: tetrahedral from its four corners with a case table; DEC-010 recalibrated), round 1

## Delegation Summary

`claude-opus-5-5` (acting as architect) hands `SPEC-024` to `claude-opus-5-5` (acting as `verifier`) for the **`verify`** cycle, round 1.

## Context the Receiving Agent Needs

### Primary

- **Spec:** `./projects/PROJ-001-safe-exact-core/specs/SPEC-024-throughput-optimisation-reach-50-mp-s-tetrahedral-u16-rgb-on.md`.
  - Your checklist: "Behaviour", "Acceptance Criteria", "Failing Tests" and "Nearest wrong behaviour" (families 1 to 5).
  - It carries an amendment at build (2026-12-11): the 50 MP/s STOP fired and the user recalibrated DEC-010. The criteria measured against 50 MP/s are met by the recorded per-CPU table. Do not fail the spec on 50 MP/s.
- **Build handoff:** `./projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-065-build-throughput-optimisation-reach-50-mp-s-tetrahedral-u16-rgb-on.md`. Read the handback for the red evidence, the 16 mutants (15 killed; fault 5 alone survives as predicted), the per-CPU table and the deviations.
- **Decisions:** DEC-006 (the numeric contract: weights, sum order, tie rule, zero sign) and DEC-010 as amended at build (no absolute throughput target; the same-job slowdown gate is the only ongoing check).
- **Code:** `src/model/lut3d.rs` (`TETRA_CASES`, `locate`, `tetrahedral_at`, the `Interp::Tetrahedral` arm, and the new unit tests), `src/eval.rs` (`tetrahedral` now `#[cfg(test)]`).
- **Docs:** `docs/benchmarks.md` ("After SPEC-024", including the `parse_65` known limit), `guidance/questions.yaml` (`throughput-target`, now answered), `decisions/DEC-010-*.md` and `decisions/INDEX.md`, the brief's throughput success signal, the STAGE-004 row.

### Decisions that apply

- DEC-001, DEC-003, DEC-006, DEC-010 (amended), DEC-011, DEC-012, all read-only.

### Constraints that apply

- `no-unsafe-no-panics`, `numeric-contract-operations`, `zero-runtime-dependencies`, `test-before-implementation`, `public-friendly-content`.
- **Signals:** `equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`, `disclose-test-edits`, `sandbox-rejects-eval-word`, `sampled-max-is-lower-bound`, `runner-cpu-not-pinned`.

### Prior related work

- **PR:** https://github.com/jysf/lut-rs/pull/122, merged into main at `5d76b76` (first parent `03d8dbd`). Review the change with `git diff 5d76b76^1 5d76b76` or `gh pr diff 122`. Its commits:
  - `246bf45`: tests first, red against stubs (and `Lut3d::locate` factored out of `eval_with`);
  - `7a9c7a9`: the implementation, the last code commit;
  - `8459535`: per-CPU docs, `throughput-target` notes, the build handback;
  - `59af616` and `15b5978` (orchestrator, user decisions): DEC-010 recalibrated, the spec amended and advanced to verify, `throughput-target` answered, the brief's success signal, the re-summed build cost;
  - `1898216` and `0a372b1` (orchestrator): the `parse_65` known limit in `docs/benchmarks.md`.
- **CI:**
  - Run 48893375233 on `8459535`: all green. x86_64 `bench` attempts 1 to 5 (jobs 150365530430, 150390686676, 150391131534, 150391572555, 150391994757), aarch64 `bench` 150365530435, gates self-test 150365530407.
  - Run 48904128235 on `15b5978`: the x86_64 `bench` job drew an AMD EPYC 9V45 twice and failed on `parse_65` (0.888, then 0.885).
  - Run 48932802551 on `0a372b1`: all 20 checks green after one self-test rerun. The first self-test attempt failed `bench-bit-moved` without a reason, most likely a third path under 0.90 (the case prints only the first 60 lines of its log).
- **`parse_65` and the gate (user decision 2026-12-12).** The orchestrator built the library for `x86_64-unknown-linux-gnu` with rustc 1.100.1 at `03d8dbd` and `15b5978` and found every parse function's instructions identical; the grown `Lut3d::eval` moves them. A separate parse binary (PATCH-001, PR #123) did not remove the effect on Linux (6 of 21 parser symbols still moved) and was closed. The gate is unchanged; the limit is recorded. Do not punch-list the gate's placement sensitivity itself; do check that the recorded text is accurate.

### How to run this round

**1. Judge the deviations first.** For each, say whether it is harmless, a fair reading of the spec or a weakening:
- the spec's grid test split into `on_grid`, `on_ties` and `on_special_inputs`, and the added `tetra_case_table_matches_reference_paths`;
- `Lut3d::locate` factored out in the tests-first commit (behaviour-preserving?);
- the draft PR opened early so CI could run;
- the apply-loop lift measured (1.085 noisy, 1.021 quiet) and dropped under the 3% bar;
- the builder's local `just gates` stopping at `cargo clippy --all-targets` on the untouched `tests/corpus.rs` and `tests/properties.rs` while CI's clippy passed. Reproduce it, and say whether it is a local toolchain difference or a real lint issue;
- the STOP and its resolution: the cycle was not advanced by the builder; the orchestrator advanced it after the user's decision. Check the amendments read consistently across the spec, DEC-010, the brief, `throughput-target` and `docs/benchmarks.md`.

**2. Mutants, all in this round,** each applied in your worktree and restored after:
- every "Nearest wrong behaviour" item in families 1 to 3 and 5, with your own patches, not the builder's (family 4 does not apply: no `apply.rs` change was kept; confirm by `git diff`);
- the unreachable rows `k = 3` and `k = 4`: the builder found them killed by `tetra_case_table_matches_branches` alone. Decide whether one test is enough for rows no fractions reach;
- fault 5 alone: confirm it survives, and show it red paired with 2d yourself;
- a commutative mutant (for example `w1 * p1` written `p1 * w1`, or the two middle terms swapped in a way IEEE addition does not preserve) and say which are real kills;
- re-run at least 5 of the builder's kills.

Touch each restored file, or clean, so a stale test binary is not reused. The stop rule: a survivor goes on the punch list only if it lets a wrong output bit through every test and digest; record the rest as accepted residue, one line each.

**3. Re-measure independently:**
- Build `246bf45` in a detached worktree and confirm each new test is red against the stubs for its own reason.
- Derive the eight `TETRA_CASES` rows yourself from `eval::tetrahedral`'s branches (with your own program or by hand) and compare.
- Run the tetrahedral equivalence over your own input set, at least 1,000,000 inputs including ties, `-0.0`, subnormals, values outside the domain, `NaN` and the cell edges, comparing `to_bits` with the reference.
- Run `ci/gates.sh bench` on the host with `BENCH_BASE=5d76b76^1` (`03d8dbd`) and record every ratio.
- Read the x86_64 `bench` logs of runs 48893375233 and 48904128235 yourself; check each CPU model and tetrahedral `u16` figure in `docs/benchmarks.md` against them.
- Re-check the `parse_65` claim: build `03d8dbd` and `0a372b1` for `x86_64-unknown-linux-gnu` (`--emit=asm` is enough) and compare the parse functions.

**4. Docs.** Grep `50 MP/s`, `50 megapixels`, `throughput target` and `stated target` across `README.md`, `docs/`, `guidance/`, `decisions/`, the brief and `AGENTS.md`. Every remaining mention must be historical or match the recalibrated DEC-010. Check DEC-010's "amended 2026-12-11" sentences and its alternatives for accuracy against the CI logs.

**5. Also check:**
- `git diff 5d76b76^1 5d76b76 -- tests/ bench/ ci/ .github/ Cargo.toml Cargo.lock fuzz/` is empty, and nothing under `tests/` or any pinned digest was edited.
- No `unsafe`, no new `#[allow]` of a deny lint, no dependency, no new public item, no allocation in `apply_*`. The library's new `unwrap`s are only in `#[cfg(test)]` code.
- Run `just validate`, `just gates` (or say where it stops and why), `cargo test --locked`, `cargo test --locked --release`, and `just decisions-index --check`.
- **Cost:** the orchestrator re-sums the builder's figure (21,161,648). Do not re-sum it.

## Expected Deliverables

You are **not** the agent that implemented this. Review it cold, run `just decisions-audit --changed`, and output exactly ONE of: ✅ APPROVED (at SHA) / ⚠ PUNCH LIST / ❌ REJECTED.

## Out of Scope

- Rewriting code.
- Editing any decision or the brief.
- The 50 MP/s figure (dropped from DEC-010 by the user) and the bench gate's placement sensitivity on `parse_65` (a recorded limit, user decision 2026-12-12). Check only that what is written about them is accurate.
- Further optimisation, SIMD or `unsafe`.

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

- **Branch / PR:** `verify/spec-024` (local, not pushed); reviewed PR #122, merged at `5d76b76` (tree identical to `0a372b1`).
- **Completed at:** 2026-12-11
- **All acceptance criteria met?** The code and the tests: yes. The documentation of the measurements: no, see the punch list (text only).
- **For `verify`:** ⚠ PUNCH LIST, round 1. Every item is a defect in text only; none is in the code or the tests.

**Punch list (each a defect in text only; the code at `5d76b76` needs no change):**

1. `docs/benchmarks.md`, "`parse_65` on the AMD EPYC 9V45": "Each side was steady across its five rounds (base 261 to 276 MB/s, head 231 to 234)" covers attempts 1 and 2 as written, but attempt 2 (job 150442804455) has a base median of 256.939 and a head median of 227.347. Both medians are below the stated ranges, so the ranges cannot hold for that attempt. Attempt 1 (job 150402680638: 262.436 and 233.008) is consistent with them. State the ranges for attempt 1 only, or give each attempt its own.
2. `docs/benchmarks.md`, "Per CPU, tetrahedral `u16` against 50 MP/s": the table, which DEC-010 now names "the v0.1 throughput record", leaves out CPUs that ran the same code. It also says "the best is 33.8 and the worst 27.6 MP/s", while the same file records 43.2 and 42.2 MP/s on the EPYC 9V45 further down. The missing rows are:
   - run 48904128235 on `15b5978`: EPYC 9V45, jobs 150402680638 (43.2 MP/s, 1.887) and 150442804455 (42.2 MP/s, 1.891);
   - run 48932802551 on `0a372b1`, the final commit: EPYC 7763, job 150499046713 (27.7 MP/s, 1.965); and on aarch64 a Neoverse-V3, job 150499046737 (46.3 MP/s, 2.314).

   Add these rows (or say that the table is run 48893375233 only), and correct the best-and-worst sentence. The SPEC-023 section's "The aarch64 runner drew Neoverse-N2 in every run so far" is no longer true either (the Neoverse-V3 above). The same "27.6 to 33.8 ... three CPUs" range appears in the STAGE-004 row (fix it with the docs). It also appears in DEC-010's amendment and alternative and in the brief's success signal: those need the user (out of scope here, listed for the orchestrator).
3. `README.md:44`: "Planned for v0.1: benchmarks with stated throughput targets." This does not match the recalibrated DEC-010 (no absolute target; benchmarks exist since SPEC-023). It is not historical text.

Not on the list, for the orchestrator. These are decision or source-brief text, which this cycle must not edit:
- DEC-003 lines 46 and 59 still speak of "the throughput target" and say "If the 50 megapixels/s target proves unreachable ... revisit". That has now happened.
- The project brief still says "Benchmarks with stated throughput targets" (scope) and has the 50 MP/s risk line.
- `docs/brief/lut-rs-technical-brief.md` lines 24, 87 and 379 hold the original target. That is the source brief, so it is historical.
- The SPEC-023 section of `docs/benchmarks.md` ("`throughput-target` ... stays open until then") is historical but now reads stale.

**Deviations, judged:**
- The grid test split into `on_grid`, `on_ties` and `on_special_inputs`, plus `tetra_case_table_matches_reference_paths`: **harmless, a fair reading**. Together they cover every input set the spec lists. `on_ties` and `on_zero_sums` work at cell level, so exact ties are hit without depending on the domain mapping. The added test checks the table against the reference's behaviour, not only against a restatement of it.
- `Lut3d::locate` factored out in `246bf45`: **harmless**. The moved lines are verbatim from `eval_with`. My differential program (below) compares the public `Lut3d::eval` of `03d8dbd` and `0a372b1` for both interpolations on 6.39M inputs and finds no differing bit.
- The draft PR opened early: **harmless**. CI runs only on pull requests, and nothing was merged before the cycle was advanced.
- The apply-loop lift measured (1.085 noisy, 1.021 quiet) and dropped: **a fair reading** of the 3% bar. `git diff 5d76b76^1 5d76b76 -- src/apply.rs` is empty, so family 4 does not apply.
- The builder's local `just gates` stopping at clippy on `tests/corpus.rs` and `tests/properties.rs`: **not reproduced, so a local environment difference, not a lint issue**. On this machine `just gates` passes end to end with `~/.cargo/bin` first (rustc and clippy 1.100.1): fmt, clippy, test, msrv, nostd, wasm-build, wasm-test, deny and zero-deps. `cargo clippy --locked --all-targets -- -D warnings` with Homebrew's cargo and clippy 0.1.99 alone in PATH is also clean. Most likely the builder ran a mix of toolchains. The handback's "a local toolchain difference" is right in substance, but "Homebrew 1.99" is not the cause on its own.
- The STOP and its resolution: **consistent**. DEC-010 (the amended sentence, the new alternative, the Validation at confidence 0.8), `decisions/INDEX.md` (0.8), the brief's success signal, `throughput-target` (answered, with the user's decision), the spec's amendment and the STAGE-004 row all say the same thing: no absolute target, the per-CPU table is the record, and the same-job gate is the only ongoing check. The only inaccuracies are the incomplete CPU range and the sentences in items 1 and 2.

**Mutants.** Each was applied by a script that keeps the original in memory, writes it back and touches the file. Each ran `cargo test --locked --release --no-fail-fast` and the bench crate's tests (`workload_outputs_pinned`). The patches are my own except those marked B; the number is the count of failing tests.

| Mutant | Result |
|---|---|
| 1a rows k=2 and k=5 swapped | killed (20): `tetra_case_table_matches_branches`, the five equivalence tests, `eval_tetra_digest_is_pinned`, `apply_f32`/`apply_int` digests, `workload_outputs_pinned`, ... |
| 1b k=5 `b`,`c` swapped | killed (20) |
| 1b k=0 `b`,`c` swapped | killed (16) |
| 1c k=3 mapped to `[2,1,0]` | killed (1): `tetra_case_table_matches_branches` only |
| 1c k=4 mapped to `[0,2,1]` | killed (1): the same test only |
| 1d `>` for `>=` on `fr`/`fg` | killed (5): `tetra_zero_sign_pinned`, `..._on_zero_sums`, `eval_tetra` and `apply_f32` digests, `tetra_matches_independent_reference` |
| 1d `>` on `fg`/`fb` | killed (5) |
| 1d `>` on `fr`/`fb` | killed (3) |
| 2a `c111` without `N*N` | killed (21) |
| 2a `c111` without `N` | killed (21) |
| 2b `c2` read at `i1` | killed (20) |
| 2c green and blue strides swapped | killed (21) |
| 2d last-cell cap lost (`eval::cell`, `n - 1`) | killed (33): `cell_positions`, `top_of_domain`, the digests, the grid, special-input and random equivalence tests (the fast step's `None` meets their `unwrap`) |
| 3a sum regrouped `(..)+(..)` | killed (14) |
| 3b `w1*p1` as `a*p1 - b*p1` | killed (14) |
| 3b `w2*p2` as `b*p2 - c*p2` | killed (15) |
| 3c `map` with a reciprocal multiply | killed (9): `map_divides_by_the_span`, the `eval_3d`/`eval`/`eval_tetra` digests, ... |
| 5 fallback returns zeros, alone | **survived** (equivalent: the arm is unreachable) |
| 5 paired with 2d | killed (34): 2d's 33 plus `tetra_identity_bound_holds`, which tells the zeros apart from the input that 2d alone returns |
| commutative c1 `w1*p1` as `p1*w1` | survived: equivalent (IEEE multiplication commutes) |
| commutative c2 the first addition's operands swapped | survived: equivalent (one IEEE addition commutes) |
| commutative c4 `w3*p3` moved to the left of the outer addition | survived: equivalent (the same) |
| c3 the two middle terms swapped `((w0p0 + w2p2) + w1p1)` | killed (11): a **real kill**; IEEE addition is not associative |
| B 1a rows k=1 and k=2 swapped | killed (18) |
| B 1b k=7 `b`,`c` swapped | killed (20) |
| B 1c k=3 mapped differently | killed (1) |
| B 1c k=4 mapped differently | killed (1) |
| B 3a sum regrouped | killed (14) |

- **Unreachable rows k=3 and k=4.** One test is enough. Fractions are never NaN (`map` sends NaN to 0 and `cell` keeps `f` finite), and for non-NaN floats `>=` is transitive, ±0 included. So no input reaches those rows, and a wrong row cannot move an output bit. The test enforces only the spec's "equal to the branches for every `k`" rule; no digest could ever see these rows.
- **Stop rule.** No survivor lets a wrong output bit through. Accepted residue, one line each:
  - fault 5 alone: equivalent (an unreachable arm), red when paired with 2d;
  - c1, c2 and c4: equivalent by IEEE commutativity of a single operation, so not kills of anything;
  - the builder's "other 96 library tests green" at `246bf45`: the run shows 97 (104 in total); a miscount only.
- **Checked by reading.** There is no `unsafe` (`forbid(unsafe_code)` unchanged). No `#[allow]` line is added in `5d76b76^1..5d76b76`. No new public item: `TetraCase`, `TETRA_CASES`, `locate` and `tetrahedral_at` are private. No dependency (`Cargo.toml`/`Cargo.lock` diff empty). No allocation in `apply_*`: `apply.rs` is unchanged, and `tetrahedral_at` uses only stack arrays and `get`. Every new `unwrap` sits in the `#[cfg(test)] mod tests` of `lut3d.rs`. `git diff 5d76b76^1 5d76b76 -- tests/ bench/ ci/ .github/ Cargo.toml Cargo.lock fuzz/` is empty.

**Independent measurements:**
- **Tests first.** I built `246bf45` in a detached worktree (now removed) with `cargo test --release --lib`: 97 passed and 7 failed. Each of the 7 fails for its own reason: k=0 order `[0,0,0]` against `[2,1,0]`; the stub path lacks corner 3 at `f=[0.75,0.5,0.25]`; zeros against the reference bits at the first lattice point, tie, special input, zero-sum and random input respectively.
- **`TETRA_CASES`.** I derived the eight rows by hand and with a separate program from `eval::tetrahedral`'s branches. They give `[2,1,0] [2,0,1] [1,2,0] [0,1,2] [1,0,2] [0,2,1] [1,0,2] [0,1,2]` for k=0..7, with middle corners `1<<a` and `(1<<a)|(1<<b)`, which match the reference's `v100`/`v010`/`v001` and `v110`/`v101`/`v011` choices. Equal to the table. The strides `[1, N, N*N]` match `corners` and the table order (red fastest).
- **Equivalence.** A scratch crate linked lut-rs at `03d8dbd` and at `0a372b1` side by side and compared public results with `to_bits`. It used 58 tables: sizes 2, 3, 5, 17, 33 and 65 on three domains, entries random (negatives included) or from {±1, ±0.5, ±0} for zero sums, plus 40 two-cubed zero-sum tables. Inputs:
  - every combination of 24 specials per axis: ±0, ±1, NaN, ±inf, ±MAX, ±MIN_POSITIVE, the largest subnormal of either sign, ±the smallest subnormal, the bounds and ±1 ulp;
  - nodes ±1 ulp on each axis, quarter points with every tie pattern;
  - 5.56M random inputs (a widened domain, raw bit patterns, exact ties).

  6,386,234 `Lut3d::eval` inputs, tetrahedral and trilinear, gave **0 mismatches**; `apply_f32`/`u16`/`u8` (tetrahedral, strength 0.75) on all 58 tables also had 0. As a control, the 1d mutant applied to the scratch copy gave 21,595 mismatches.
- **Host gate** `BENCH_BASE=03d8dbd ./ci/gates.sh bench`, Apple M4 Pro, load average about 6. Two runs, because `parse_65` and trilinear fell outside [0.95, 1.05] on the first:

  | Path | Run 1 | Run 2 |
  |---|---|---|
  | `tetrahedral_u16_rgb` | 3.079 (94.8 MP/s) | 3.063 (95.1 MP/s) |
  | `tetrahedral_u8_rgb` | 2.930 | 2.938 |
  | `tetrahedral_f32_rgb` | 3.217 | 3.229 |
  | `trilinear_u16_rgb` | 1.044 | 1.053 |
  | `trilinear_u8_rgb` | 1.047 | 1.049 |
  | `trilinear_f32_rgb` | 1.031 | 1.038 |
  | `parse_65` | 0.928 | 0.940 |

  Both runs PASS. `parse_65` is about 6% slower on the host as well. The library's `aarch64-apple-darwin` assembly at `03d8dbd` and `0a372b1` has all 29 parse-named functions identical: the same code-placement effect, smaller than the 9V45's 11%. That is worth adding to the gate-limit signal. (The builder's host column is against `246bf45`, not `03d8dbd`; `docs/benchmarks.md` does not say which base the host used.)
- **`parse_65` claim.** Built for `x86_64-unknown-linux-gnu` with rustc 1.100.1 (`--emit=asm`): all 29 parse-named functions of the library are identical at `03d8dbd` and `0a372b1` once labels are normalised. The only functions that changed are `Lut3d::eval` (12 to 474 instructions), `Cube::eval`, the three `apply_pixel` instances, and `eval_with`, `eval::tetrahedral` and `eval::trilinear`, which are no longer emitted on their own. Confirmed as written.
- **CI logs read** (`gh api .../jobs/<id>/logs`):
  - run 48893375233: x86_64 `bench` 150365530430, 150390686676, 150391131534, 150391572555 and 150391994757, aarch64 150365530435, self-test 150365530407. Every CPU model, head median and ratio in the docs' per-CPU and per-path tables matches. Each job has `bench: PASS`, `workload_outputs_pinned ... ok` and base `03d8dbd`.
  - run 48904128235: 150402680638 and 150442804455 (EPYC 9V45, `parse_65` 0.888 and 0.885, tetrahedral `u16` 43.201 and 42.163, ratios 1.887 and 1.891). These match the docs except the per-round ranges (item 1).
  - run 48932802551: bench 150499046713 (EPYC 7763), 150499046737 (Neoverse-V3), self-test 150499046899. The self-test log for `bench-bit-moved` shows only its first 60 lines, which end before the comparison table. The check prints no reason, which means its two `FAIL output changed` greps passed and `bench: FAIL (2 paths)` did not match. So the path count was not 2. "Most likely a third path under 0.90" fits but cannot be confirmed from the log.
- **Other checks.** `cargo test --locked` and `cargo test --locked --release` are green (104 library tests). `just gates` exits 0. `just validate`, `just decisions-index --check` and `just decisions-audit --changed 03d8dbd` all pass; the last flags only DEC-004 for `src/model/lut3d.rs`, which this change is consistent with (no public type or field changed). `git worktree list` shows no gate or verifier worktree left over.

### Cost self-report

- **Tokens (total):** see the front matter. The figure is summed from this subagent's transcript before the final commit and report, so it is a floor.
- **Estimated USD:** null
- **Duration (minutes):** about 75
- **Source of the number:** transcript (`docs/cost-tracking.md` "Measuring a cycle": deduplicated by `message.id`, largest `output_tokens`)

### Drift and new artifacts

- **New decisions emitted:** none.
- **Deviations from spec:** none by the verifier. Mutants were run with my own patches, plus 5 of the builder's.
- **Follow-up work identified:**
  - the punch-list fix PR, which is text only;
  - DEC-010, DEC-003 and project-brief wording on the CPU range and the old target, for the user;
  - a signal on the gate's placement limit, which should note `parse_65` at about 0.93 on the Apple M4 Pro host against `03d8dbd`, with identical parse code.

### Reflection (4 questions, short answers)

1. **What was unclear in the spec or handoff that slowed you down?**
   — The handoff gives "the final commit" three meanings (code commit `7a9c7a9`, the build's `8459535` and the merged `0a372b1`). The docs' table follows the first, so runs on later, code-identical commits went unrecorded.

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — DEC-003: its throughput-target sentences now need the same recalibration as DEC-010.

3. **If you did this task again, what would you do differently?**
   — Start the scratch-crate differential and the mutant script in the first minutes. Both are cheap and they ran in the background while I read the logs.

4. **Which kind of context problem was the worst one above?**
   — fidelity
