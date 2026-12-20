# Verify session: read this first

Read this file whole before anything else; it replaces reading `AGENTS.md`.

Then write these sections of `AGENTS.md` to a file, and read that file whole with your file tool
(not `cat`: a shell output filter can cut it). The command prints the file's path,
`target/agents-section-6-9-11-12-13-16.md`:

```sh
just agents-section 6 9 11 12 13 16
```

Then read `guidance/toolchain-brief.md` and `guidance/constraints.yaml`.

## Verify rules (moved from AGENTS.md §15, SPEC-030)

Check:
1. Acceptance criteria all met and tested?
2. Failing tests from spec now pass?
3. No drift from referenced decisions?
4. No constraint violations?
5. Non-trivial implementer choices have accompanying `DEC-*`?
6. Implementer reflection answered (not mailed in)?
7. `cost.sessions` has entries for prior cycles? Flag if missing
   (don't block).
8. For any acceptance criterion claiming **runtime behavior** (a component
   registers, a hook fires, a binary resolves on PATH, a server answers, a
   config takes effect), was the *behavioral* surface actually exercised — not
   just the shape validated (§12 behavioral pre-flight)? This is the class that
   escapes.

How to run the mutation pass (codified from STAGE-002 and STAGE-003; signal ids in brackets):

- **Whole families in round 1.** For each rule, write every edge as one mutant
  family in the first round (start, end delimiter, spelling, position), rather
  than finding one to three neighbours per round. [`mutant-family-first-round`]
- **Stop rule.** A surviving mutant goes on the punch list only if it changes
  output on input a real file could contain. Record equivalent and exotic
  survivors as accepted residue, with the inputs you tried. [`verify-stop-rule`]
- **An equivalence claim needs a second fault.** Before recording a survivor
  as equivalent, pair it with a real fault a later check would report, and list
  the pairs tried: a redundant check often decides which error is reported, or
  masks another fault, rather than whether one is reported. A reordered
  commutative operation is equivalent by construction and needs no pair.
  [`equivalence-needs-two-faults`, `commutative-mutant-not-a-kill`]
- **Harness mutants come in pairs.** A mutant of the test harness alone shows
  nothing; pair it with a real-code fault that only that harness reaches.
  [`harness-mutant-needs-pair`]
- **CI claims.** Before claiming a CI step ran or was not skipped, read the job
  log through `gh api repos/<owner>/<repo>/actions/jobs/<id>/logs`;
  `gh run view --log` can drop whole steps. [`gh-run-log-drops-steps`]

For check 3, run `just decisions-audit --changed main` (your default
branch) — it flags which `DEC-*` records govern the files the implementer
touched, so you can confirm the work stayed consistent with them. Pass the
base ref: verify usually runs on a clean checkout, where a bare `--changed`
has no uncommitted changes to look at and falls back with a warning. `just decisions-audit`
(no flag) lints the records themselves. See `/guidance/recommended-tools.md`
for optional, heavier verify tooling (e.g. LineSpec for protocol-level
integration tests).

Fill the verify handoff's `handback:` block (with a real `tokens_total`)
before returning the verdict — not `cost.sessions`; `just handback-sync`
transcribes it.

Output: ✅ APPROVED (with SHA) / ⚠ PUNCH LIST / ❌ REJECTED.
