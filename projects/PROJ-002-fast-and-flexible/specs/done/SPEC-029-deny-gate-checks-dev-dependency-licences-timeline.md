# SPEC-029 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-029-<cycle>.md`.

## Instructions

- [x] **design**: completed 2026-12-17; size S kept. The probe on cargo-deny 0.19.9 found:
  - a GPL path dev-dependency passes `licenses` (exit 0);
  - in a copy with `dev-dependencies` headers renamed to `build-dependencies`, it fails (exit 4), in the plain, target and dotted-table forms;
  - the lockfile stays valid;
  - dotted-key and inline forms need a fail-closed refusal.
- [x] **build**: prompt `prompts/SPEC-029-build.md`, handoff HANDOFF-080. Tests first: seven self-test cases, then `gate_deny`.
- [x] **verify**: handoff HANDOFF-081, round 1: PUNCH LIST at bb41240, 3 items (build-dependency refusal misses commented, indented and dotted forms; no two-table case; no checkout-untouched check). Gates and self-test 66 of 66 green.
- [x] **build, round 2**: completed 2026-12-18; 70 of 70 self-test cases; prompt prompts/SPEC-029-build-r2.md, handoff HANDOFF-082
- [x] **verify, round 2**: handoff HANDOFF-083, APPROVED at 2d238b4; all 3 round-1 items fixed and caught by their cases (round-1 gate and two mutants shown red); gates and self-test 70 of 70 green.
- [x] **ship**: 2026-12-18; reflection, CHANGELOG, signals (deny-gate-dev-dependencies done, general-claim-one-member-test N=2, gate-copy-checkout-untouched new); two text nits fixed (spec round-2 wording, gate comment).
