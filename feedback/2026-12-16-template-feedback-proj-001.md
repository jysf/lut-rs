---
source: "lut-rs (PROJ-001), for spec-driven-template"
captured_at: 2026-12-16
captured_by: claude
status: open
---

# Feedback for spec-driven-template from lut-rs PROJ-001 (v0.1.0 shipped)

## The issue

lut-rs ran the template end to end through PROJ-001. That was 27 specs in 4 stages, with a Sonnet builder, an Opus verifier and an Opus orchestrator in one long session. It ended with `lut-rs` 0.1.0 on crates.io on 2026-12-16. These 15 items are what the template should know, numbered for reference: two bugs, the release-spec gaps, cost tracking, the handoff and stage lifecycle, the signals this project rejected, and what worked.

## Bugs

1. **The prompt number is wrong in two places.** Both say to run "the Stage Ship prompt (Prompt 1c)", but `FIRST_SESSION_PROMPTS.md` has 1c = STAGE FRAME and 1d = STAGE SHIP:
   - `scripts/archive-spec.sh:154`;
   - `projects/_templates/stage.md:109`.
2. **`just advance-cycle SPEC-NNN ship --verdict approved` skips verify.** On a spec still at `cycle: design` (the release builder never advanced it), it moved design → ship. It did not stamp `verify_verdict` or `verify_rounds`, so I set them by hand. The command could refuse, or warn, when a spec skips verify, or stamp the verdict anyway.

## The release spec (`just new-release-spec`)

3. **Bump every lockfile.** A version bump changes every `Cargo.lock` that pins the crate, not only the root one. lut-rs has nested `fuzz/` and `bench/` crates with their own lockfiles. Their `--locked` gates failed until each lockfile carried the new version, and only the hour-long gate self-test found it. Suggestion: the release template lists "every lockfile in the repository" under the version bump.
4. **The CHANGELOG preamble ships.** `scaffold-clean.sh` seeds the preamble lines "All notable changes to this app" and "a release spec (DEC-006) promotes the section…". The CHANGELOG is in the published crate, and DEC-006 is a different decision in an instance (here, the numeric contract). The verifier caught it before publish. Suggestion: a neutral preamble with no DEC number, or a release pre-flight item to rewrite it.
5. **Verify the release before merge.** The normal flow is build PR merged → verify → consolidate PR. A release should be verified before merge, because publish follows merge and cannot be undone. What worked here:
   - the verifier reviewed the unmerged build PR in a detached worktree;
   - the orchestrator folded the consolidate content into the release PR;
   - the user merged once, so `main` held everything at publish.

   The prompts and `consolidate` assume the merged flow, so a release-mode note would help.
6. **Two phases worked well.** Phase 1 is the build PR with `cargo publish --dry-run` and `[now]` checks. Phase 2 is the user's publish and tag, then a ship cycle with `[cut]` checks: the published crate's `.cargo_vcs_info.json` `sha1` against the tag, files byte-identical to the tag, a fresh `cargo add` consumer, and docs.rs. The anchored `include` list plus a `package` gate that pins the file list (`ci/package-files.txt`) is worth templating for Rust crates. Without `include`, `cargo package` would have shipped 528 files, and unanchored patterns pulled in nested READMEs.

## Cost tracking

7. **Subagents cannot read their own transcript.** The builder's handback reported 6M as an estimate; the transcript measured 33.4M. The transcript also grows after the handback message: the final number only exists after the agent's last completion notification, and here it moved twice. The handoff template could say the orchestrator re-sums after the final completion, and that the agent's own figure is a floor.
8. **Orchestration cost is hard to split by stage.** The orchestrator was one session across three stages. Stage boundaries were tracked by message index (each `message.id` counted once), so the stage figures can be reproduced. A helper that sums the main transcript between two message indexes or timestamps, and prices it per component, would remove the manual step.

## Handoffs and the stage lifecycle

9. **The `## Handback` heading got lost.** A builder's edit removed it and the "On success" steps from HANDOFF-072, and nothing flagged it. `validate` or `handback-sync` could check that the heading exists and that the body's cost lines agree with the front matter. Here the body said "none available (estimate)" while the front matter said `basis: transcript`.
10. **`stage.status` was never set to `active`.** STAGE-004 stayed `proposed` from frame to close. `frame-stage`, or the first spec design, could set it.
11. **The stage-close prompt (1d) on a project's last stage.** Signals owned by the stage close have no later stage to go to. The prompt could say: move them to the project close.
12. **Stale `from_agent` on new handoffs.** `new-handoff` takes `from_agent` from `.repo-context.yaml` `tier_map`, which in this instance still says `claude-opus-4-7` / `claude-sonnet-4-6`. This is instance drift, not a template bug. A `just doctor` check that `tier_map` matches the models actually in the transcripts would catch it.

## Signals the project rejected

13. **`lightweight-verify-lane`**, flagged twice in bragfile feedback, was rejected here. Every lut-rs spec, XS patches included, took a separate verify session, and verify caught the worst defect more often than any other cycle. Five of seven STAGE-004 specs were approved in round 1, but the two punch lists found real gaps: a per-CPU record left incomplete, and a self-test case missing. The project found no case where a lighter lane would have been safe.
14. **`collapse-build-completion-and-reflection`** was also rejected here as template-level. It is still a fair point for the template itself.
15. **`estimate-low-by-half`** did not persist. STAGE-001 ran about 5x over its estimate and STAGE-002 1.6x over. STAGE-003 came within 1% and STAGE-004 about 10% under. `just calibration`'s observed per-size bands (S about 17M, M about 42M, L about 67M median here) are the better tool once n is reasonable.

## What worked, worth keeping

- **Shown-red evidence:** every gate has a self-test case that must fail for its own reason. For the release, the new `package` and `docs` gates were shown red on `main` (501 unexpected files, 3 rustdoc errors) before the fixes.
- **The verify contract's stop rule** for mutants: a survivor goes on the punch list only if it lets a stated wrong outcome through, otherwise it is recorded as residue. It kept punch lists short and real.
- **The design probe** measures each claim before the spec states it, and found most problems before a build started.
- **Signals with an N bar and a forced disposition.** No lesson was silently carried; 14 sit below bar at N=1 or N=2.

## Context

The items were collected at the PROJ-001 project close, from:
- the STAGE-004 and PROJ-001 reflections;
- the SPEC-026 release cycle;
- the project-close signal dispositions in `guidance/signals.yaml`.

The record of each is in `projects/PROJ-001-safe-exact-core/brief.md` (Project-Level Reflection), `projects/PROJ-001-safe-exact-core/stages/STAGE-004-gpu-performance-and-release.md` and `projects/PROJ-001-safe-exact-core/specs/done/SPEC-026-*`.

## Priority (their assessment)

- **High:** items 1 and 2, real template bugs, small to fix.
- **Medium:** items 3, 4, 5, 7 and 9. Each one either reached the edge of an irreversible publish or produced a wrong cost record.
- **Low:** the rest, which are notes and candidate improvements.

## Resolution

Open. This is to be sent to the spec-driven-template repository, which captures it in its own `feedback/` and triages it into its signals. Record here what it decided and links to, then set `status: addressed` or `deferred`.
