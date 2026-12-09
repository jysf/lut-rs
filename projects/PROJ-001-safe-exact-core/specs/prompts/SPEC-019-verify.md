Cycle: verify, round 1. The implementer built SPEC-019 (`apply_f32`: `Cube::apply_f32`, `Layout`, `Apply`, `Strength` and `ApplyError` in `src/apply.rs` and `src/error.rs`, its tests in `tests/apply_f32.rs`, the contract section, and the `ci/gates.sh` release and wasm runs). You are a fresh reviewer; review cold.

Your instructions are in `projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-056-verify-apply-f32-rgb-rgba-and-bgra-layouts-with-alpha-untouched-uni.md`. Read it first. Then read:
- the spec, including "User decision" and its "NaN bits" note (the note is in PR https://github.com/jysf/lut-rs/pull/97 if that PR has not merged yet; read it with `gh pr diff 97`);
- HANDOFF-055 (the build, including its handback, mutants, survivors and deviations);
- DEC-006 (the strength bullet; the determinism line as PR #97 amends it);
- the constraints and signals the handoff lists;
- `guidance/toolchain-brief.md`.

Before reading code, mark verify `[~]` in `projects/PROJ-001-safe-exact-core/specs/SPEC-019-apply-f32-rgb-rgba-and-bgra-layouts-with-alpha-untouched-uni-timeline.md`.

Review PR https://github.com/jysf/lut-rs/pull/95 at head 7850387 (`gh pr diff 95`). The PR code is on the local branch `verify/spec-019`, with the verify handoff and this prompt committed on top. Check it out in your worktree (`git checkout verify/spec-019`).

Setup:
- Put the toolchain's own bin first in PATH for any cargo command (`export PATH="$HOME/.cargo/bin:$PATH"`).
- On macOS use BSD `sed -i ''`.
- The sandbox rejects shell lines containing the word "eval": put such commands in a script file.
- Test-before-implementation is checked by building `13d9a62` itself, in a separate checkout or a detached worktree. Return to `verify/spec-019` afterwards.

Run every mutant family in this round, and apply the stop rule; both are in HANDOFF-056, under "How to run this round".
- A survivor goes on the punch list only if it lets a wrong result pass. Record equivalent and exotic survivors as accepted residue in the handback.
- Restore every mutation. `git status` must be clean apart from your handback edits before you commit.

Before returning, fill the HANDOFF-056 `handback:` block and its `## Handback` section with:
- the mutant families you ran, the kills, the survivors and the accepted residue;
- your independent reference and re-measurement, and the CI logs you read;
- your judgement of the DEC-006 text and the contract against the code, with exact corrections if needed;
- a real `tokens_total`: the sum after your last commit, or labelled a floor.
Do not append to `cost.sessions`.

Output exactly ONE of:
- APPROVED — merge at commit <SHA>;
- PUNCH LIST: numbered and specific, each item with the input that shows it. Do not rewrite code;
- REJECTED because [reason].

If APPROVED:
- write the ship prompt to `projects/PROJ-001-safe-exact-core/specs/prompts/SPEC-019-ship.md`, modelled on `SPEC-018-ship.md`. It must:
  - name any DEC-006 or brief wording you judged needs changing, to be edited at ship only with the user's approval, or say that none does;
  - not tell the shipper to re-sum costs (the orchestrator does that in the consolidate PR);
  - remind the shipper that reflection question 5 takes two lines, a plain one and a `Technical:` one;
- mark verify `[x]` in the timeline with the approved SHA;
- add the ship line.

Otherwise leave verify `[~]` (or `[?]` with a reason).

Make edits only on branch `verify/spec-019`, and commit them there with messages ending `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Do not push, do not merge, and do not modify the PR branch on the remote. Do not edit any file under `decisions/` or `docs/brief/`. Give one final report when finished; do not send interim notifications.
