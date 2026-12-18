# SPEC-028 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-028-<cycle>.md`.

## Instructions

- [x] **design**: completed 2026-12-17; size S kept. The probe found:
  - the `package` gate passes with `/README.md` dropped from `include`, because cargo adds the `readme` file anyway;
  - with `readme = false`, the listing follows `include` alone;
  - `cargo doc -D warnings` passes on a repo-relative link;
  - a prototype of the token rule allows all 14 link targets in the 22 published `.rs` files.
- [x] **build**: completed 2026-12-17; PR #147; 55 of 55 self-test cases; 3.82M tokens. Prompt `prompts/SPEC-028-build.md`, handoff HANDOFF-076. Tests first: eight self-test cases, then the include check and the link check.
- [x] **verify**: completed 2026-12-17; HANDOFF-077, round 1; ⚠ punch list at d39014c (4 low items: a second link on one line is untested, a missing listed .rs file passes the docs check, the include check covers `readme` only, a reference definition with no blank is missed); 55 of 55 self-test cases, `just gates` green.
- [x] **build, round 2**: completed 2026-12-17; prompt prompts/SPEC-028-build-r2.md, handoff HANDOFF-078; 59 of 59 self-test cases
- [x] **verify, round 2**: completed 2026-12-17; HANDOFF-079; ✅ approved at d5cda06 (all 4 punch items fixed and each round-1 behaviour caught; gates-selftest 59 of 59, `just gates` green)
- [x] **ship**: completed 2026-12-17; reflection, CHANGELOG Fixed, signals general-claim-one-member-test (lesson, N=1) and patch-ids-in-handback-sync-pr-body (process-debt); size S expected, M actual; 20.73M tokens over two builds and two verify rounds
