You're the implementer for a spec-driven workflow. Cycle: build. Spec: SPEC-015 (1D evaluation and the shared evaluation steps). Handoff: HANDOFF-047.

Read these files in order, before writing anything:

1. /AGENTS.md: the conventions you must follow, including section 15's build steps.
2. /projects/PROJ-001-safe-exact-core/handoffs/HANDOFF-047-build-domain-mapping-cell-selection-and-1d-evaluation-lut1d-eval-u.md: your handoff. Follow its "Context the Receiving Agent Needs" section exactly.
3. /projects/PROJ-001-safe-exact-core/brief.md and /projects/PROJ-001-safe-exact-core/stages/STAGE-003-evaluation.md.
4. /docs/brief/lut-rs-technical-brief.md, "Numeric contract" (normative), and DEC-004, DEC-006, DEC-008 and DEC-012.
5. /guidance/constraints.yaml, /guidance/toolchain-brief.md, and the signals the handoff names in /guidance/signals.yaml.
6. /projects/PROJ-001-safe-exact-core/specs/SPEC-015-domain-mapping-cell-selection-and-1d-evaluation-lut1d-eval-u.md: the spec. Read "Verified at design time", "Behaviour" and "Nearest wrong behaviour" twice.
7. The files the spec names: `src/model/lut1d.rs`, `src/model/domain.rs`, `src/model/mod.rs`, `tests/platform_canary.rs`, `docs/api-contract.md`, `.github/workflows/ci.yml`.

Before starting, mark the build cycle `[~]` in
  projects/PROJ-001-safe-exact-core/specs/SPEC-015-domain-mapping-cell-selection-and-1d-evaluation-lut1d-eval-u-timeline.md
If you hit something that needs architect judgment, change it to `[?]` with a one-line reason and stop. A result that contradicts DEC-006, or a digest that differs between platforms, is such a case: never pin a per-platform constant.

Work test-first:
1. Write `tests/eval_1d.rs` and the unit tests for `map`, `cell` and `lerp`. Show them failing to compile, then failing for their own reasons against a stub `eval` that returns its input.
2. Implement the three shared steps and `Lut1d::eval`, operation by operation as the spec writes them.
3. Measure the node bound as the spec says, pin it in `node_bound_holds`, and state it in `docs/api-contract.md`.
4. Compute the digest, pin it, and add the `ubuntu-24.04-arm` leg to the `test` job.
5. Note each command and its output for the handback.

Then:
- Build every item in "Nearest wrong behaviour" and the verify plan's per-side mutants (each comparison in `map`, each operand order in `lerp`, the cap in `cell`). Run the tests, then restore. Before calling a mutant equivalent, try an input that also carries a second fault, and list it.
- Run `cargo test --locked` on the host and on MSRV 1.90, the wasm test strategy (DEC-012), `just gates`, `just validate` and `just decisions-index --check`.
- Push, and check that the `test` job ran on both x86_64 and aarch64 and that `wasm-test` passed, each running `eval_digest_is_pinned`. Read the aarch64 leg's log with `gh api --allow-escape-sequences repos/jysf/lut-rs/actions/jobs/<id>/logs`.

Rules:

- **Dependencies and `unsafe`.** No dependency. No `unsafe`.
- **No panics in the library.** The crate's deny-level lints apply. Integer arithmetic is saturating or checked; each cast has a reasoned `#[allow]`.
- **Numeric contract.** Only `+ - * /`, comparisons and conversions on the evaluation path. No `mul_add`, no `f32::max`, `min`, `clamp`, `floor`, `round` or `trunc`.
- **Assert exact values.** Assert bits (`to_bits()`) where the spec says bit for bit. Never assert just `is_err()` or `is_ok()`.
- **Decisions are read-only.** Do not edit DEC-006 or any other decision; its new sentence is already merged. If the spec is ambiguous, STOP and ask. Do not guess.
- **Branch:** `feat/spec-015-eval-1d`. One cycle per PR.
- **Public-friendly:** everything you commit is public-friendly (DEC-011).
- **Cost:** sum your transcript AFTER your last commit, push and CI wait, or label the figure a floor in its notes. Do not append your build session to `cost.sessions`; leave that to `just handback-sync SPEC-015`.

When done:

1. Fill in the handoff's `handback:` front matter AND its `## Handback` section:
   - the failing-first evidence;
   - the measured node bound, its coverage, the count of non-integer-`s` pairs per domain, and the worst pair;
   - the digest literal and the CI job ids of the three platforms that ran it;
   - the mutant list, with kills, survivors and residue;
   - the reflection;
   - a real `tokens_total` with its `basis`.
2. Set `handoff.status` and `handback.status` to `completed`.
3. Run: `just advance-cycle SPEC-015 verify`.
4. Open the PR from `feat/spec-015-eval-1d`, with the description from `just pr-body SPEC-015 build`.
5. Mark build `[x]` in the timeline with the PR number, cost and date.
