Cycle: verify, round 1. The implementer built SPEC-020 (`Cube::apply_u16` and `Cube::apply_u8` in `src/apply.rs`, their tests in `tests/apply_int.rs`, the ffmpeg whole-image harness in `examples/oracle_image.rs`, `oracle/per_image.sh` and `oracle.py compare-floor`, the exclusions in `oracle/ffmpeg_exclusions.tsv`, the `apply` fuzz target, the `oracle.yml` and `ci/gates.sh` steps, and the contract section). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-058-verify-integer-paths-and-ffmpeg-apply-u16-and-apply-u8-bit-equal-to.md`. Read it first. Then read:
- the spec, including "User decisions" and "Build-time amendment";
- HANDOFF-057 (the build, including its handback, mutants, equivalents, residue and the tests edited after tests-first);
- DEC-006 and DEC-009 (the ffmpeg row as PR #102 amends it);
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-020-integer-paths-and-ffmpeg-apply-u16-and-apply-u8-bit-equal-to-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/101. It is already merged into main at `7296ae6` (head `1b1aeb2`, last code commit `62670a3`); review the change with `git diff aa5b2b3..7296ae6` or `gh pr diff 101`. That code is on the local branch `verify/spec-020`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-020`).

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval": put such commands in a script file.
- Test-before-implementation is checked by building `5d1f437` itself, in a separate checkout or a detached worktree. Return to `verify/spec-020` afterwards.
- ffmpeg is a black box: measure it, never read its source.

Run every mutant family in this round, and apply the stop rule; both are in HANDOFF-058, under "How to run this round".
- A survivor goes on the punch list only if it lets a wrong result pass. Record equivalent and exotic survivors as accepted residue in the handback.
- Restore every mutation. `git status` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-058 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- your independent reference and re-measurement (library and ffmpeg), and the CI logs you read;
- your judgement of the DEC-006 and DEC-009 text, `FINDINGS.md` and the contract against the code, with exact corrections if needed;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

Because the PR is already merged, a punch list becomes a follow-up fix PR; say for each item whether it is a defect in shipped behaviour or only in tests, harness or text.

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-020-ship.md`, modelled on `SPEC-019-ship.md`. It must:
  - name any DEC-006, DEC-009 or brief wording you judged needs changing, to be edited at ship only with the user's approval, or say that none does;
  - not tell the shipper to re-sum costs (the orchestrator does that in the consolidate PR);
  - remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
  - note that SPEC-020 is the last spec of STAGE-003, so the stage close follows the ship;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-020`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify any remote branch. Do not edit any file under `decisions/` or `docs/brief/`. Give one final report when finished; do not send interim notifications.
