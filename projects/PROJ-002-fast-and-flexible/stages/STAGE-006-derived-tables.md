---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-006                     # stable, zero-padded, continuous across the repo
  status: proposed                  # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-002                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-20
shipped_at: null

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >-
    The "table-deriving operations" half of the thesis: `resample`, `compose` and
    Hald input arrive, each with a written numeric rule in DEC-006, a fuzz target,
    and an agreement check shown red against a deliberate fault, while `src/` keeps
    no runtime dependency, no new `unsafe` and bit-identical output on x86_64,
    aarch64 and wasm32.
  delivers:
    - "`Lut3d::resample(size, interp)`: the same look at a new 3D size, for a GPU texture budget or to match another tool"
    - "`compose(first, then, size, interp)`: a shaper and a 3D table, or one table after another, baked into one 3D table, with the error against applying them in sequence measured and stated"
    - "`lut_from_hald(level, rgb)`: a 3D table from Hald CLUT pixels the caller has already decoded, checked against ffmpeg's `haldclut`"
    - "Three new fuzz targets (`resample`, `compose`, `lut_from_hald`) in the 10-minute CI run, and the new errors typed and `#[non_exhaustive]`"
  explicitly_does_not:
    - "Decode or encode images, including Hald CLUT images (the caller decodes; the oracle harness may use ffmpeg to make test images)"
    - "Add a runtime or dev-dependency (the native and container oracles already have OCIO and ffmpeg)"
    - "Start the fast integer paths, strided `apply_*`, `compare` or `canonical_bytes` (STAGE-007 and STAGE-008)"
    - "Change v0.1's evaluation, apply or parse behaviour, or any existing numeric rule in DEC-006 (rules are added, none is changed)"

# Orchestration cost — the spend that has no spec to attach to (roadmap:
# orchestration + framing cost attribution). Framing a stage, deciding the spec
# breakdown, and cross-spec steering all happen BEFORE/BETWEEN specs, so today
# they are invisible and recorded cost is systematically under-counted.
#
# THE ORCHESTRATOR FILLS THIS — not the human. At stage close, read your own
# session total (`/cost` in Claude Code; the `usage` object via API) and append
# one entry. Stage grain ONLY: do not try to split orchestration across specs —
# that is a division you cannot observe, so any per-spec number is invented.
# Warn-only, never a gate. A null here is honest; a guess is not. (DEC-013 §5)
orchestration_cost:
  sessions: []                      # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-006: Derived tables

## What This Stage Is

The crate learns to make new tables from tables it already has. `Lut3d::resample`
gives the same look at another 3D size. `compose` bakes a shaper and a 3D table, or one
table after another, into a single 3D table a GPU can sample once. `lut_from_hald`
builds a 3D table from Hald CLUT pixels the caller has already decoded, so looks that
arrive as images can be used without an image dependency. Each operation has a numeric
rule added to DEC-006, a fuzz target, and an agreement check against an independent
tool or a stated property, shown red against a deliberate fault with a passing control.

## Why Now

STAGE-005 and PATCH-003 have landed, so the gates these specs run through are trusted
and a build or verify session's cold read is about 16,300 tokens. The project brief puts
the most estimate risk here: PROJ-001's overruns were in its new-numerics stages
(STAGE-001 and STAGE-002), and `compose` and `resample` add new numerics. Doing them
before STAGE-007 means the fast paths, which must reproduce the general path bit for
bit, are built last on a numeric contract that has stopped moving. STAGE-006 and
STAGE-007 do not depend on each other, so the order is a choice, not a constraint.

## Success Criteria

- **Numeric rules:** DEC-006 gains a rule for each operation: which nodes are sampled (the existing `bake` node formula), which domain the result has, and what is exact. No existing rule changes.
- **`resample`:** where the rule promises exactness (for example a resample to the same size, at nodes where `s` computes to an integer), the result equals the input bit for bit; elsewhere the difference from the source table over a dense sample is measured per corpus table, size and interpolation, and recorded. Where OCIO's `ociobakelut` computes the same thing, the result agrees with it within a stated bound.
- **`compose`:** the result is compared with applying `first` then `then` in sequence (`then.eval(first.eval(x))`) over a dense sample; the bound is measured per corpus pair, size and interpolation, recorded, and pinned by a test. A shaper-plus-3D input is covered, since uniform sampling of a shaper's domain is where precision is lost. If OCIO can bake the same chain, it is an independent oracle too.
- **`lut_from_hald`:** whole-image agreement with ffmpeg's `haldclut` (interpolation chosen explicitly) on images made in the oracle harness, within a stated bound; a round trip from a `Lut3d` to Hald pixels and back is exact.
- **Each check is shown red** against a deliberate fault in the operation, with a passing control, as PROJ-001's oracle checks were.
- **Safety held:** each operation has a fuzz target that runs clean for 10 minutes in CI; each new error is typed, `#[non_exhaustive]`, with a one-line `Display`; no new `unsafe`, panic path or dependency; wasm32 and aarch64 output is bit-identical to x86_64 for each operation's tests.
- **Docs:** `docs/api-contract.md`, the rustdoc of each new item and the CHANGELOG describe each operation, its rule and its measured bound.

## Scope

### In scope
- `Lut3d::resample` with `SizeError` (or a wider error if the design needs one).
- `compose` over any two `Cube` bodies (`D1`, `D3`, `Shaped`), with `ComposeError`.
- `lut_from_hald` from `&[[f32; 3]]` pixels, with `HaldError`.
- The DEC-006 additions for the three rules.
- Fuzz targets `resample`, `compose` and `lut_from_hald` in the `fuzz/` crate, and their CI jobs.
- Oracle and property checks in the existing harness (`oracle/`, native and container modes), and corpus additions if a check needs them (a Hald image made by ffmpeg, a shaped pair).

### Explicitly out of scope
- Image decoding or encoding in the crate, including for Hald CLUTs.
- A dev-dependency (for example `lut-cube` or `ocio` crates); if a design finds it needs one, it proposes it, and the deny gate (SPEC-029) checks it.
- A `Lut1d` resample, or composing into a 1D table; only 3D results, as the brief's API states. Recorded in the stage reflection if a spec finds a need.
- Opt-in extrapolation beyond the domain (question `extrapolation-setting`): `compose` and `resample` clamp, as evaluation does.
- The PATCH-003 residue (an inline `just agents-section` in prose, a padded rules body, a sections line in another fence, a suffixed or relocated name, `run_control` wording): left in the patch record until a cycle file change makes one matter.
- Fast paths, strided `apply_*`, `compare`, `canonical_bytes` and the release.

## Spec Backlog

Ordered. IDs are assigned by `just frame-stage STAGE-006` once you confirm the list.

- [ ] (not yet written) [M] `Lut3d::resample`: the node-sampling rule and the result's domain in DEC-006, exactness where the rule promises it, the measured difference from the source table, agreement with `ociobakelut --cubesize` where it applies, and the `resample` fuzz target
- [ ] (not yet written) [L] `compose`: any two `Cube` bodies into one 3D table over `first`'s input domain, `ComposeError`, the bound against sequential application measured per corpus pair and pinned (shaped input included), OCIO as an oracle if it bakes the same chain, and the `compose` fuzz target; depends on the `resample` spec for the shared node rule
- [ ] (not yet written) [M] `lut_from_hald`: the Hald layout (level `L` gives size `L^2` and `L^6` pixels, red fastest; levels 2 to 16 fit the size limit), `HaldError`, a `Lut3d`-to-pixels round trip, whole-image agreement with ffmpeg's `haldclut` on images the harness makes, and the `lut_from_hald` fuzz target

**Count:** 0 shipped / 0 active / 3 pending

The `lut_from_hald` spec does not depend on the other two and can run in parallel with
them; `compose` follows `resample`. Sizes lean large on purpose: PROJ-001's
new-numerics specs overran, and STAGE-005's S specs each took M.

## Design Notes

- **One way to sample.** `resample` and `compose` both bake with the existing `Lut3d::bake` node formula (DEC-006), so they share one rule for where nodes fall. The `resample` design writes that rule; `compose` reuses it.
- **Bounds are measured, not assumed.** Following question `node-exactness-bound`, a design states exactness only where `s` computes to an integer, and pins every other bound with a test on the corpus. Measured maxima over a sample are lower bounds (signal `sampled-max-is-lower-bound`); a design says how dense its sample is and why.
- **Signed zero and NaN.** Exactness claims say whether they hold for `-0.0` (signal `signed-zero-in-exactness-claims`), and platform checks exclude NaN bits (`nan-bits-differ-by-platform`).
- **Fuzz budget.** Three new 10-minute targets add CI time. The design of the first spec checks how the fuzz jobs are laid out, and whether the hosted job cap counts setup (signal `hosted-job-cap-includes-setup`), before adding them.
- **Oracle red cases.** Each check is shown red with the fault on both sides of the comparison where that applies (signal `red-case-both-sides`), and with mutants ordered before the first verify round (`order-mutants-first-round`). An identity table is not enough to catch a layout fault (`identity-table-misses-layout-mutant`), which matters most for the Hald layout.
- **OCIO as an oracle.** `ociobakelut` takes `--cubesize` and chains `--lut` files, so it can bake a resample or a chain, but it has no interpolation option (checked 2026-12-20, OCIO 2.x `--help`). It checks one interpolation at most; the design finds which one OCIO uses for a file transform and covers the other by properties.
- **Hald images.** The oracle harness makes Hald images with ffmpeg (for example `haldclutsrc`) and decodes them itself; the crate's tests read decoded pixel arrays only. The Hald layout is a fact from provenance P-07, which is already verified.

## Dependencies

### Depends on
- STAGE-005 and PATCH-003: trusted gates, the deny gate's dev-dependency check, and the per-cycle cold read.
- PROJ-001: `Lut3d::bake` and its node formula, `Cube::eval`, DEC-006, the oracle harness (`oracle/`, native and container), the corpus, and the `fuzz/` crate.
- External: OCIO's `ociobakelut` and ffmpeg's `haldclut`, run natively or in the pinned container, never read or linked; provenance P-07 for the Hald layout.

### Enables
- STAGE-008: `compare` can state how far a composed or resampled table is from its source, and the release ships the three operations.
- v0.3: baking chains for the reference shader with `compose`.

## Stage-Level Reflection

*Filled in when status moves to shipped.*

- **Did we deliver the outcome in "What This Stage Is"?** <yes/no + notes>
- **How many specs did it actually take?** <number vs. plan>
- **How many outlines survived unchanged?** <n of m>
- **What changed between starting and shipping?** <one sentence>
- **Lessons that should update AGENTS.md, templates, or constraints?**
  - <one-line updates>
- **Signals dispositioned at this close?** Every `type: lesson` signal owned by this
  close was walked, including the 15 STAGE-005 carried here as `watch`.
  - <note what codified / what's still watch + its N>
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - <one-line items>
