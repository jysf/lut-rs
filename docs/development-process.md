# Development process

This repo is built with a spec-driven, multi-agent workflow (from the spec-driven
template). Claude designs each spec; build and verify are handed off, usually to a fresh
Claude session or subagent (another tool such as Kilo Code, Factory Droids or Cursor also
works), through a handoff document per cycle.

This page is about *how* the crate is built. For what the crate does, see the
[README](../README.md).

## Hierarchy

```
Repo (this app)
 └─ Project (a wave of work: "MVP", "v2 improvements")
     └─ Stage (a coherent chunk within a project)
         └─ Spec (an individual task)
              └─ Cycle (Frame → Design → Build → Verify → Ship)
```

## Getting started

**First time?** Read [`GETTING_STARTED.md`](../GETTING_STARTED.md) — it walks you through
your first project end-to-end. [`USAGE.md`](USAGE.md) covers the daily loop and
[`PLAYBOOK.md`](PLAYBOOK.md) the wider arc.

**Agents:** [`AGENTS.md`](../AGENTS.md) is the single source of truth for conventions,
commands and phase rules; [`guidance/constraints.yaml`](../guidance/constraints.yaml)
holds the repo-level rules.

**Daily work?** Run `just --list` to see available commands.

**Common commands:**
```bash
just status                        # See active project, stage, specs by cycle
just backlog                       # Spec-grained: what's next in the active stage
just roadmap                       # Stage-grained: where this project is going
just new-spec "title" STAGE-001    # Scaffold a new spec
just advance-cycle SPEC-001 verify # Update a spec's cycle
just archive-spec SPEC-001         # Move a shipped spec to done/
just review                        # Print the weekly review prompt
just report daily                  # Generate today's daily report
just report weekly                 # Generate this week's weekly report
just report status                 # Snapshot `just status` to reports/daily/<date>-status.md
```
`report-daily` / `report-weekly` remain as permanent aliases for
`report daily` / `report weekly`.

## Reports

`just report daily` and `just report weekly` generate quantitative
snapshots under `reports/daily/` and `reports/weekly/` from spec
front-matter and git log. Daily reports show specs by cycle, value
thesis, cost activity today, and flags. Weekly reports aggregate
ships, cycle times, cost by cycle and interface, and value
advancement. Reports are stand-alone artifacts — re-running
overwrites, so they're always a current snapshot. Cost tracking is
described in [`cost-tracking.md`](cost-tracking.md) and the signals
ledger in [`signals.md`](signals.md).

## Where things live

| Path | Purpose |
|---|---|
| `AGENTS.md` | Conventions for agents working in this repo |
| `.repo-context.yaml` | Structured metadata about the app |
| `docs/` | Architecture, data model, API contract, process docs |
| `guidance/` | Repo-level rules, open questions, and the signals ledger (`just dash signals`) |
| `decisions/` | Decision log (accumulates across projects) |
| `projects/` | Each project (wave of work) lives here |
| `projects/*/brief.md` | What this project is and why |
| `projects/*/stages/` | Stages within a project |
| `projects/*/specs/` | Specs within a project |
| `projects/*/handoffs/` | Architect → implementer delegation records |
| `reports/` | Generated daily and weekly reports |
| `src/` | The crate |
| `tests/`, `fuzz/`, `oracle/` | Tests, fuzz targets and the oracle harness |
| `ci/` | CI gate scripts (`just gates`, `just gates-selftest`) |

The current release work is PROJ-001, in `projects/PROJ-001-safe-exact-core/`.
