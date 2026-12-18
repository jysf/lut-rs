You're the implementer for a spec-driven workflow. Cycle: build, rework round 2. Spec: SPEC-028. Handoff: HANDOFF-078.

Read, in order: /AGENTS.md section 15 (build); /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-078-build-release-gate-gaps-readme-in-the-package-include-list-repo-re.md (your handoff); the spec (projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re.md), especially every place marked "punch item" and "Round-1 punch list"; the HANDOFF-077 Handback (the punch list and its inputs).

Mark the timeline's build rework `[~]` in projects/PROJ-002-fast-and-flexible/specs/SPEC-028-release-gate-gaps-readme-in-the-package-include-list-repo-re-timeline.md (add a line "- [~] **build, round 2**: prompt prompts/SPEC-028-build-r2.md, handoff HANDOFF-078" under the verify line). STOP and set it to `[?]` with a reason if a fix needs a change outside the allowed files, or if the `license-file` case cannot be built because cargo refuses the manifest.

Order: tests first (four cases, each seen failing against the round-1 gates, evidence in the commit message), then the fixes, then the checks (`just gates`, `just gates-selftest` with all 59 cases passing, run once at the end and logged to a file; `just validate`). Push `feat/spec-028-release-gate-gaps`. Do not open a PR.

Rules: `export PATH=$HOME/.cargo/bin:$PATH` for every command; POSIX sh only; no dependency; never `git stash`; commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`; never merge or push to main; public-friendly content. Fill HANDOFF-078's `handback:` block and `## Handback` (red evidence, gate counts, any deviation); leave `tokens_total` null with basis transcript for the orchestrator; do not touch `cost.sessions`.
