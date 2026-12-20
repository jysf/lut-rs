# Build session: read this first

Read this file whole before anything else; it replaces reading `AGENTS.md`.

Then write these sections of `AGENTS.md` to a file, and read that file whole with your file tool
(not `cat`: a shell output filter can cut it). The command prints the file's path,
`target/agents-section-5-6-9-11-12-13.md`:

```sh
just agents-section 5 6 9 11 12 13
```

Then read `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

## Build rules (moved from AGENTS.md §15, SPEC-030)

Before writing code:
1. Read the `/projects/PROJ-*/handoffs/HANDOFF-*.md` for your spec.
2. Read the linked `SPEC-*.md`, `STAGE-*.md`, and the project's `brief.md`.
3. Read every `DEC-*` listed in the handoff's references.
4. Read `/guidance/constraints.yaml`; check rules for paths you'll touch.
5. Read `/guidance/toolchain-brief.md` — the per-repo toolchain facts (test
   framework, lint quirks, runtime globals, installed dev utilities, gotchas) a
   cold implementer otherwise re-derives loop by loop. **The coordinator injects
   this brief into the handoff / implementer prompt** (DEC-004 rule 5).
6. If anything is ambiguous, add to `/guidance/questions.yaml` and stop.

When done:
1. Fill in the handoff's `## Completion` section (including reflection).
2. Update `handoff.status` → `completed`; update spec's `task.cycle` → `verify`.
3. Fill the handoff's `handback:` block, including a real `tokens_total`.
   **Do not write the spec's `cost.sessions` yourself** — the orchestrator's
   `just handback-sync` transcribes it. One owner per field: when both the
   agent and the script wrote it, cycles landed twice. A figure you take
   before your last commit is a floor: say so; the orchestrator re-sums it
   from the transcript after the session ends.
   [`build-prompt-cost-writer`, `cost-sum-after-final-commit`]
4. Create `DEC-*` files for non-trivial implementer decisions. When a
   decision is tied to specific code, fill in its `affected_scope`
   with the path globs it governs (e.g. `src/lib/log.ts`,
   `src/api/**`). This is required for file-bound decisions — it's
   what lets `just decisions-audit --changed` surface the decision
   when those paths change later. Leave `affected_scope: []` only for
   decisions not tied to particular files (e.g. a process choice).
5. Open PR following Section 13.

Shortcut: `just advance-cycle SPEC-NNN verify`.
