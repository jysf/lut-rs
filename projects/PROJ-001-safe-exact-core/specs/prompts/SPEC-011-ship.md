Cycle: ship. Verify round 2 (HANDOFF-038) APPROVED PR https://github.com/jysf/lut-rs/pull/56 for SPEC-011 (the `.cube` writer: both dialects, `Fixed(6)` and `RoundTrip`, LF only, and the `parse_write_parse` fuzz target) at head 7561196. Merge PR 56 at that commit.

**Round 1 (HANDOFF-037, at `1339ed8`)** gave a punch list of three. All were test gaps; the writer behaved as the spec says on every input tried.
- The key's reason was not pinned when a row-1 fault comes with non-ASCII text. Four `key_reason` mutants survived (`#`, LF and CR dropped from the pre-check, and `_` admitted), each turning `NotUnknownKeyword` into `NonAscii`.
- `--selftest` did not show the reject-or-cannot-run rule red: `elif [ "$rc" -eq 2 ]` survived.
- `--selftest` did not show the reject-reason match red: a reason mismatch that is not fatal survived.

**Rework 1 (`7561196`)** closed all three. It did not touch `src/`.
- `reasons_within_one_text_are_checked_in_order` pins `F#Ö`, `FÖ#`, `FÖ\n`, `FÖ\r`, `_Ö`, `FÖ ` and `FÖ\t` as `NotUnknownKeyword`, and `TITLEÖx` as `NonAscii`. The first five keys are also in the generator's `EXTRA_KEYS`.
- There are two new selftest cases. `ffmpeg-missing` runs with `ORACLE_HOST=1`, the native venv's python and `FFMPEG=/nonexistent/ffmpeg`, and must exit 2. `wrong-reason` reads a doctored TSV through the test-only `WRITE_ORACLE_TSV` hook and must exit 1.
- Notes from round 1 are fixed too. The api-contract `Fixed` bound now uses the ulp of the value read back. The generator spoils a value in 1 cube in 64. The text menu has multi-byte long texts of 240 to 260 bytes.

**What the round 2 verifier found:**
- It rebuilt its own versions of round 1's six survivors.
  - `reasons_within_one_text_are_checked_in_order` and W2 in `write_properties_on_generated_cubes` kill all four `key_reason` mutants.
  - The `ffmpeg-missing` selftest case kills `elif [ "$rc" -eq 2 ]`, which exits 1 where 2 is expected.
  - The `wrong-reason` case kills the non-fatal reason mismatch, which exits 0 where 1 is expected.
- It also rebuilt the characters-not-bytes comment-length fault. `comment_too_long_refused_at_250` and the property test kill it, and a 60 s `parse_write_parse` run now finds it in 987 runs (W2). In round 1, 585,340 runs did not.
- A padding-dropped mutant is also killed, so the new space and tab rows are live.
- The unmodified `parse_write_parse` ran 60 s clean: 629,228 runs.
- **The hooks.** `WRITE_ORACLE_TSV` only selects the TSV path the loop reads. `FFMPEG` was already read by `oracle.py`, and native mode overwrites it: `FFMPEG=/nonexistent/ffmpeg` in native mode still exits 0. The verifier read each selftest case's messages. Each one fails for the reason it claims: `ffmpeg-missing` gets past OCIO and stops on "cannot run ffmpeg", and `wrong-reason` mismatches only on the quoted reason.
- Local checks passed:
  - host `cargo test --locked`: 349 passed, 1 ignored;
  - `just gates`, including MSRV 1.90.0, with `golden_bytes_match` passing 5 times;
  - `tests/write_oracle.sh` in native mode (26 rows, 0 mismatches) and `--selftest` (0, 1, 2, 2, 1);
  - `just validate`.
- PR 56's CI at 7561196 is 15 of 15 green, including `gate fuzz` (31m12s) and `gates self-test` (13m42s).

Before shipping, settle the cost entries. Do not re-sum any of these:
- **Build:** HANDOFF-036's front matter records 53,476,691 tokens (transcript basis, a floor). The rework adds 12.84M, also a floor.
- **Verify round 1:** HANDOFF-037's `handback.tokens_total` is 19,772,180 (a floor).
- **Verify round 2:** HANDOFF-038's `handback.tokens_total` (a floor).

Ship steps for this cycle (coordinator, main loop):
- Merge PR 56 at 7561196.
- Append the "## Reflection" block to the spec. Draft it from the build handback (HANDOFF-036, including "Rework 1") and both verify rounds (HANDOFF-037 and HANDOFF-038).
- Record the sessions with `just handback-sync SPEC-011`. Then add a `cycle: ship` cost session (numerics null, main-loop, not separately metered) and set `cost.totals` to the sum of the metered sessions. Stamp `task.complexity_actual`.
- `just cost-audit` must pass. Then run `just advance-cycle SPEC-011 ship --verdict approved` and `just archive-spec SPEC-011`.
- Record template and process lessons in `guidance/signals.yaml`. Candidates:
  - When two refusal reasons can apply to one text, test each disqualifier together with the lower-ranked fault, not alone. Round 1's four key survivors were all of this kind, and the builder had called three of them equivalent.
  - A harness self-test's "tool missing" case must reach the code path it names. A missing python never reached `oracle.py`, so the reject-or-cannot-run rule was untested until a missing `FFMPEG` was used.
  - A generator's long texts should include multi-byte ones, so that byte and character counts disagree near a limit.
- Update STAGE-002's backlog to mark SPEC-011 shipped.
- Non-blocking follow-ups (all optional):
  - `ffmpeg-missing` relies on the `control` case to provision the native venv first. If the venv were missing, `native.sh paths` would still print a path and the case would exit 2 at OCIO, for the wrong reason. A `native.sh check venv` before the case would make it stand alone.
