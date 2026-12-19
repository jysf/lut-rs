You're the implementer for a spec-driven workflow. Cycle: build, rework round 2. Spec: SPEC-029. Handoff: HANDOFF-082.

**Read, in order:**
1. /AGENTS.md section 15 (build).
2. /projects/PROJ-002-fast-and-flexible/handoffs/HANDOFF-082-build-deny-gate-checks-dev-dependency-licences.md (your handoff).
3. The spec, projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences.md, especially every place marked "Round 2" or "Round-1 punch list".
4. HANDOFF-081's `## Handback` (the punch list and its inputs).

**Timeline:** in projects/PROJ-002-fast-and-flexible/specs/SPEC-029-deny-gate-checks-dev-dependency-licences-timeline.md, add the line "- [~] **build, round 2**: prompt prompts/SPEC-029-build-r2.md, handoff HANDOFF-082" under the verify line. STOP and set it to `[?]` with a reason if a fix needs a file outside the allowed set, or if cargo rejects one of the new manifests before the gate's own check runs.

**Order of work:**
1. Tests first: four cases, each seen failing against the round-1 gate. For `deny-dev-checkout-untouched`, use a scratch gate that rewrites the checkout, as the handoff says. Put the evidence in the commit message.
2. Then the fix.
3. Then the checks:
   - `just gates`;
   - `just gates-selftest`, all 70 cases passing. Run it once at the end and log it to a file;
   - `just validate`.
4. Push `feat/spec-029-deny-dev-dependencies`. Do not open a PR.

**Rules:**
- Use `export PATH=$HOME/.cargo/bin:$PATH` for every command.
- POSIX sh only. Add no dependency.
- Never use `git stash`.
- Commits end with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never merge or push to main.
- Keep the content public-friendly.

**Handback:** fill HANDOFF-082's `handback:` block and its `## Handback` section with the red evidence, gate counts and any deviation. Keep `notes` a single double-quoted string with no trailing comment. Leave `tokens_total` null with basis transcript for the orchestrator, and do not touch `cost.sessions`.
