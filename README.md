# lut-rs

*This file replaces the template README when you run `just init` — rename or customize as needed.*

This repo uses a spec-driven multi-agent workflow. Claude designs each spec; build and verify are handed off, usually to a fresh Claude session or subagent (another tool such as Kilo Code, Factory Droids or Cursor also works), through a handoff document per cycle.

## Hierarchy

```
Repo (this app)
 └─ Project (a wave of work: "MVP", "v2 improvements")
     └─ Stage (a coherent chunk within a project)
         └─ Spec (an individual task)
              └─ Cycle (Frame → Design → Build → Verify → Ship)
```

## Getting started

**First time?** Read `GETTING_STARTED.md` — it walks you through your first project end-to-end.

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

`just report-daily` and `just report-weekly` generate quantitative
snapshots under `reports/daily/` and `reports/weekly/` from spec
front-matter and git log. Daily reports show specs by cycle, value
thesis, cost activity today, and flags. Weekly reports aggregate
ships, cycle times, cost by cycle and interface, and value
advancement. Reports are stand-alone artifacts — re-running
overwrites, so they're always a current snapshot.

## The app itself

`lut-rs` is a small, pure-Rust library for `.cube` colour lookup tables. It reads, writes,
builds and applies 1D and 3D LUTs, and it is designed to be embedded: in desktop and mobile
apps, batch and server pipelines, the browser through WebAssembly, and other crates. It
has zero runtime dependencies, is `no_std + alloc`, never panics on untrusted input, and
documents its numerics so output is bit-identical on every supported platform.

- Design: `docs/brief/lut-rs-technical-brief.md` (decisions in `decisions/` and specs take precedence where they differ), `docs/architecture.md`.
- Commands and conventions: `AGENTS.md` sections 5, 6 and 11.
- Tests: `just test` (or `cargo test`). CI gates: `just gates`; each gate shown red: `just gates-selftest`.

Status: pre-release. The first release (v0.1) is PROJ-001, `projects/PROJ-001-safe-exact-core/`.

## Where things live

| Path | Purpose |
|---|---|
| `AGENTS.md` | Conventions for agents working in this repo |
| `.repo-context.yaml` | Structured metadata about the app |
| `docs/` | Architecture, data model, API contract |
| `guidance/` | Repo-level rules, open questions, and the signals ledger (`just dash signals`) |
| `decisions/` | Decision log (accumulates across projects) |
| `projects/` | Each project (wave of work) lives here |
| `projects/*/brief.md` | What this project is and why |
| `projects/*/stages/` | Stages within a project |
| `projects/*/specs/` | Specs within a project |
| `projects/*/handoffs/` | Architect → implementer delegation records |
| `src/` | The crate (created by the crate-skeleton spec) |

## License

Licensed under either of

- Apache License, Version 2.0 (`LICENSE-APACHE`)
- MIT license (`LICENSE-MIT`)

at your option.
