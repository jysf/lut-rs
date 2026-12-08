Cycle: ship. Verify round 2 (HANDOFF-046) APPROVED PR https://github.com/jysf/lut-rs/pull/71 for SPEC-014 (STAGE-002 carry-over patch) at head 08b524f. Round 1 (HANDOFF-045) returned a punch list of three items in `brief_cells_match_outcomes`, and the rework at 08b524f closed all three. Merge PR 71 at that commit.

**What the verifier found:**
- **Round 1.**
  - Items 1, 3 and 4 behave as the spec says.
  - The arm leg (`ubuntu-24.04-arm`) ran every step on Linux aarch64. Its measurements match `oracle/FINDINGS.md`: tetrahedral exact fractions 0.967514, 0.978399 and 0.978872, and tier-2 2 ok and 3 INFO.
  - `observe_ocio.sh --selftest` output is byte-identical to `main`'s.
  - `fuzz-limit-literal` and `fuzz-limit-literal-other` are red, with the control green.
  - The checksum cases assert the mode each run reports.
  - Real faults injected and caught: the arm leg removed (`reason=matrix_legs`); a second hard-coded `-malloc_limit_mb=2048` (the gate names line 143); checksum cases run in the wrong mode; primary and DEC-015 outcomes changed in the generator and the manifest together.
  - The builder's two untested equivalence claims hold under two faults.
- **Round 2.**
  - The rework touches only `tests/corpus.rs` and HANDOFF-044. It adds in-test mutants for a DEC-015 row, the strict side of a DEC row and the lenient side of a primary row.
  - The verifier rebuilt the whole `check_brief_cells` comparison family: each side of each comparison, each filter prefix, each direction, and the duplicate and loop mutants.
  - Every mutant that models a fault is killed. The only survivors are the two redundant brief-versus-`BRIEF_CELLS` directions, which the control's 21-row count, the other direction and `brief_table_matches_row_list` cover.
- **Local checks**, in native mode: `cargo test --locked`, `just gates` (MSRV 1.90.0 and wasm under wasmtime included), `REQUIRE_ALL=1 ./ci/gates-selftest.sh` (32 passed in round 1), `just validate` and `just decisions-index --check`. PR 71's checks at 08b524f are 16 of 16 green.
- **No library change.** Nothing changed under `src/`, `Cargo.*`, `oracle/PINS` or `decisions/`.

**For the user (not for ship to decide):**
- **The Adobe licence citation.** The archived *Cube LUT Specification* 1.0 states "Creative Commons Attribution Non-Commercial 3.0" in its text but links the by-nc-sa 3.0 licence page. The brief says CC BY-NC-SA 3.0. Which one to cite is the user's call, recorded in `guidance/questions.yaml` (`provenance-adobe-cube-spec-unread`). Ship changes no citation without the user's explicit approval in chat.
- **Still-unreadable provenance sources.** Pass this list to the user:
  - **P-01:** Adobe's own PDF (`wwwimages2.adobe.com/.../cube-lut-specification-1.0.pdf`, HTTP 404). Only the Internet Archive copy was read, so the row is `secondary`.
  - **P-01:** the Google Drive copy the `colour` docs cite (a viewer page, not the document).
  - **P-02:** the live Blackmagic forum thread (`viewtopic.php?p=232952` and `p=232958`, HTTP 403). The archived reply was read; it does not mention the video-range flags. Resolve's shipped developer documentation is also unread.
  - **P-08 and P-09 part (b):** the IEEE 754-2019 text (paid).
  - Both provenance questions stay open.

Before shipping, settle the cost entries. Do not re-sum any of these:
- **Build plus rework:** HANDOFF-044's figure, 29.34M tokens (transcript basis, a floor).
- **Verify round 1:** HANDOFF-045's `handback.tokens_total` (a floor).
- **Verify round 2:** HANDOFF-046's `handback.tokens_total` (a floor).

Ship steps for this cycle (coordinator, main loop):
- Merge PR 71 at 08b524f.
- Append the "## Reflection" block to the spec. Draft it from the build handback (HANDOFF-044, with its rework section) and the verify handbacks (HANDOFF-045, HANDOFF-046).
- Record the sessions with `just handback-sync SPEC-014`. Then add a `cycle: ship` cost session (numerics null, main-loop, not separately metered) and set `cost.totals` to the sum of the metered sessions. Stamp `task.complexity_actual`.
- `just cost-audit` must pass. Then run `just advance-cycle SPEC-014 ship --verdict approved` and `just archive-spec SPEC-014`.
  - The spec went through two verify rounds (punch list, then approved). Check that `verify_rounds` records both.
- Record template and process lessons in `guidance/signals.yaml`. Candidates:
  - An in-test mutant pins only the side of a comparison it changes. A check written `a != x || b != y`, with one mutant per check, leaves the other side unpinned. Give each side of each comparison, and each prefix of a filter, its own red case.
  - On macOS, BSD grep and ugrep both expand `\t` in a pattern, and GNU grep does not. A tab mutant in a grep pattern cannot be shown red on a Mac; only the Linux CI legs can show it.
- Update STAGE-003's backlog to mark SPEC-014 shipped.
- Non-blocking follow-ups (optional):
  - Nothing in `tests/provenance_ledger.rs` stops a row from being marked `verified` from an archived copy; only review does. A rule keyed on "archived" or "snapshot" in the Source cell would make it a test.
  - The `ci_check` leg rules in `oracle/native-selftest.sh` match literals. A matrix `exclude:`, `continue-on-error` on the arm leg, or a skip inside a step's shell would pass them.
  - The container job has no equivalent of the native job's `ci_check` leg rules.
