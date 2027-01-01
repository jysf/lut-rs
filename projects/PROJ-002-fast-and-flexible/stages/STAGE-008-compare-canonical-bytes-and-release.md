---
# Maps to ContextCore epic-level conventions.
# A Stage is a coherent chunk of work within a Project.
# It has a spec backlog and ships as a unit when the backlog is done.

stage:
  id: STAGE-008                     # stable, zero-padded, continuous across the repo
  status: shipped                   # proposed | active | shipped | cancelled | on_hold
  priority: high                    # critical | high | medium | low
  target_complete: null             # optional: YYYY-MM-DD

project:
  id: PROJ-002                      # parent project
repo:
  id: lut-rs

created_at: 2026-12-27
shipped_at: 2026-12-31

# What part of the project's value thesis this stage advances.
# If you can't articulate value_contribution, the stage may be
# infrastructure-only — acceptable but flag it.
value_contribution:
  advances: >-
    The "comparison and canonical bytes" half of the thesis, and the release that makes all
    of v0.2 usable: `compare` states how far two LUTs differ, numerically and reproducibly,
    `canonical_bytes` gives every `Cube` a versioned byte form to hash, both bit-identical
    on x86_64, aarch64 and wasm32, and lut-rs 0.2.0 ships with the v0.1 guarantees intact.
  delivers:
    - "`compare(a, b, &CompareOptions) -> Comparison`: the maximum and p99 difference, per channel and combined, over a dense sample, in the tables' own encoding"
    - "`Cube::canonical_bytes()`: a versioned byte form for hashing and caching, with its format, version tag and change policy in a DEC"
    - "lut-rs 0.2.0 on crates.io, after every fuzz target, old and new, has run 24 hours clean"
  explicitly_does_not:
    - "Perceptual colour differences in `compare` (they need a colour space; left to downstream code)"
    - "A hash function: `canonical_bytes` returns bytes, the caller picks the hash (no dependency)"
    - "Change any output bit of `apply_*`, `resample`, `compose` or `lut_from_hald`, or any rule in DEC-006"
    - "CLF, `.3dl`, inversion, extrapolation or the reference shader (v0.3)"
    - "Add `unsafe`, a runtime dependency or a panic path"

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
  sessions:
    - tokens_total: 100469582
      estimated_usd: 49.24
      recorded_at: 2026-12-31
      notes: "Orchestrator session, 2026-12-27 to 2026-12-31: the main transcript after the STAGE-007 close commit (505 message ids, each once at its largest output), claude-opus-5-5 (427 ids, 86,225,761 tokens, $34.05) then claude-opus-5-6 (78 ids, 14,243,821 tokens, $15.19), each at its own list rates (the two are the same). Input 1,134, 1h cache write 2,806,426, cache read 97,295,825, output 366,197. Covers the STAGE-008 frame, the designs of SPEC-037 to SPEC-039 with their prototypes, PATCH-005's design and ship, the handoffs and ships, both 24-hour runs, the release checks and this close. A floor: taken during the close."
                                    # - tokens_total: N
                                    #   estimated_usd: N
                                    #   recorded_at: YYYY-MM-DD
                                    #   notes: "framing + spec breakdown"
---

# STAGE-008: Compare, canonical bytes and release

## What This Stage Is

The last stage of v0.2. Two small, numerically strict functions and the release. `compare`
answers "how different are these two looks?" with figures a caller can gate on: it evaluates
both cubes over a dense sample of inputs with the existing evaluation and reports the maximum
and p99 difference, per channel and combined, in the tables' own encoding. `canonical_bytes`
answers "are these the same look?": one byte form per cube, versioned, so a cache or an asset
pipeline can hash it, and two files that differ only in what the format lets vary (number
spelling, whitespace, comments) give the same bytes. Both are bit-identical on x86_64,
aarch64 and wasm32. The release then checks every PROJ-002 success criterion with evidence,
runs every fuzz target 24 hours, and leaves 0.2.0 ready to publish.

## Why Now

STAGE-006 and STAGE-007 have shipped, so every v0.2 function except these two exists and
the numeric contract has stopped moving: `compare` can be built on settled evaluation, and
`canonical_bytes` can fix a format knowing every body kind and field it must cover
(including DEC-015's encoding). The release has to come last, and these two are the last
features in the project brief's scope.

## Success Criteria

- **`compare`:** returns the maximum and p99 difference, per channel and combined, over a stated dense sample, for any two accepted cubes (`D1`, `D3`, `Shaped`, either interpolation); `compare(a, a)` is zero and `compare(a, b)` equals `compare(b, a)`; each figure is shown red against a doctored pair (a difference in one channel, a difference only between nodes, a difference on fewer than 1% of samples that moves the maximum and not the p99).
- **`canonical_bytes`:** its format, version tag and change policy are in a new DEC; equal content gives equal bytes and different content different bytes (a stated property, checked over the corpus and by fuzzing); its digests are pinned on x86_64, aarch64 and wasm32; every rule about `-0.0` and NaN entries is stated and probed (signal `signed-zero-in-exactness-claims`).
- **Bit identity:** `compare` and `canonical_bytes` give bit-identical output on x86_64, aarch64 and wasm32, by pinned digests in the existing cross-target tests.
- **Safety held:** no new `unsafe`, panic path or dependency; new errors, if any, are typed; the fuzz targets cover both functions; every fuzz target, old and new, runs 10 minutes in CI and 24 hours clean before release (SPEC-025's workflow).
- **Release:** lut-rs 0.2.0 passes `cargo publish --dry-run` with an empty `[dependencies]`, MSRV 1.90, `no_std + alloc` and wasm32 builds green, every `Cargo.lock` that pins the crate bumped (signal `release-bumps-sibling-lockfiles`), a 0.2.0 CHANGELOG, and every PROJ-002 success criterion checked with evidence; the user publishes and tags.

## Scope

### In scope
- `compare`, `CompareOptions` and `Comparison`, their rustdoc and contract section, tests, red cases and fuzz coverage.
- `Cube::canonical_bytes`, its DEC, digests on three targets, tests and fuzz coverage.
- The v0.2 release spec: the 24-hour fuzz run of every target, the PROJ-002 evidence table, metadata, CHANGELOG, package contents and the dry run.

### Explicitly out of scope
- Perceptual or colour-space differences in `compare`.
- A built-in hash, or any dependency for one.
- Any change to an existing output bit or DEC-006 rule.
- v0.3 work: the WGSL shader, inversion, CLF, `.3dl`, extrapolation.
- YUV and video-range input (the roadmap item stays parked).

## Spec Backlog

Ordered. IDs assigned by `just frame-stage STAGE-008` on 2026-12-27, after the user confirmed the list.

- [x] SPEC-037 (shipped on 2026-12-27) [M] `canonical_bytes` and its DEC: a version tag first, a fixed little-endian layout of the body kind, sizes, domains, entries and encoding (title, comments, unknown keywords and dialect left out), the `-0.0` and NaN rules probed, digests pinned on three targets, equal-content and different-content properties over the corpus, a fuzz property
- [x] SPEC-038 (shipped on 2026-12-28) [M] `compare`: `CompareOptions` (sample density, interpolation) and `Comparison` (max and p99, per channel and combined), any two bodies over a dense sample, a p99 defined so it is bit-identical everywhere, symmetry and zero-on-self, red pairs, digests on three targets, a fuzz property
- [x] SPEC-039 (shipped on 2026-12-31) [M] v0.2 release: the 24-hour fuzz run of every target (SPEC-025's workflow, with the new targets added), every PROJ-002 success criterion with evidence, CHANGELOG 0.2.0, every `Cargo.lock` bumped, package contents, `cargo publish --dry-run`, and the commands for the user to publish and tag; no new CI bench paths (each speed figure labelled with where it was measured)
- [ ] SPEC-040 (design) [S] v0.2.1 release, added 2027-01-01 after the stage shipped: PATCH-006 (`compare` sees every table node) to crates.io, with a 24-hour fuzz run. The stage stays shipped

**Count:** 3 shipped / 1 active / 0 pending

`canonical_bytes` goes first because its format is the one promise that is expensive to undo
once published (the brief's risk), so it gets the most time before the release. `compare`
does not depend on it and can run in parallel. The release depends on both.

## Design Notes

- **What is content (user decision 2026-12-27).** The body (kind, sizes, domains, entries) and DEC-015's encoding are the look; `TITLE`, comments, unknown keywords and the dialect are the file and are left out, so a renamed or re-commented file gives the same bytes. The DEC records the split and why; the design decides the video-range flags with a probe, and the version tag lets a later version add a field.
- **One spelling per number.** Entries are `f32`; the bytes are their IEEE bit patterns, so two spellings of one value agree and two values never collide. `-0.0` and NaN need a stated rule each (canonicalise or keep), probed on the corpus and on tables that contain them, because evaluation can tell `-0.0` from `0.0`.
- **Allocation.** `canonical_bytes` returns `Vec<u8>` per the brief; its size is a function of the table size, so it uses the crate's fallible reservation pattern or states why not.
- **`compare` is built on evaluation, not on the tables.** Two cubes of different kinds or sizes are compared through `eval` over the same sample points, so `compare` adds no numeric rule. The sample (a grid of stated density over which domain), the interpolation and the p99 definition (nearest rank over a sorted list, sorted with `total_cmp`, so no float is compared in a platform-dependent way) are the spec's design decisions.
- **Differing domains.** What `compare` does when the two domains differ (sample the intersection, the union, or return a typed error) is the spec's decision, probed on the corpus.
- **Red cases on more than identity.** Each figure is shown red on a non-identity pair (signal `identity-table-misses-layout-mutant`), and each mutant named as caught is run against the design prototype (design checklist line 13).
- **The release reuses v0.1's.** SPEC-026's release spec and SPEC-025's 24-hour workflow are the templates; the 24-hour run is sized from measured job durations against the hosted cap (signal `hosted-job-cap-includes-setup`).
- **Bench paths (STAGE-007 follow-up; user decision 2026-12-27).** The release ships without new CI bench paths: it quotes the host and experiment-branch figures for the `D1`/`Shaped` `u16` tables and the strided forms as they are, labelled with where each was measured. CI bench paths for them are discussed after the release, at PROJ-002's close.

## Dependencies

### Depends on
- STAGE-006 and STAGE-007: every v0.2 function the release ships, and the settled DEC-006 contract.
- PROJ-001: evaluation (SPEC-024), the cross-target digest tests, the fuzz targets and SPEC-025's 24-hour workflow, SPEC-026's release spec.
- DEC-015 (encoding) for what `canonical_bytes` covers.
- The user: publishing 0.2.0 and tagging it, and the `gate fuzz (derived tables, 10 minutes each, then the memory bound)` required check (open since SPEC-031).

### Enables
- PROJ-002's close: lut-rs 0.2.0 published.
- Downstream caches and asset pipelines that key LUTs by `canonical_bytes`.
- v0.3: `compare` to state CPU/GPU parity for the reference shader, `compose` to bake chains.

## Stage-Level Reflection

*Filled in when status moves to shipped. Run Prompt 1d (Stage Ship) in
FIRST_SESSION_PROMPTS.md to draft this.*

- **Did we deliver the outcome in "What This Stage Is"?** Yes. Each success criterion:
  - **`compare`:** met (SPEC-038, corrected by PATCH-005). Maximum and p99 per channel and combined for any two bodies, zero on itself, every figure shown red on a doctored pair. `compare(a, b)` equals `compare(b, a)` bit for bit only since PATCH-005: two domain bounds that differed in the sign of zero broke it.
  - **`canonical_bytes`:** met (SPEC-037). Format v1, its version byte and change policy are in DEC-016; `-0.0` is kept because it changes output bits; fuzz properties K1 to K4 hold.
  - **Bit identity:** met. Both functions' digests are pinned on x86_64, aarch64 and wasm32.
  - **Safety held:** met. No new `unsafe`, panic path or dependency; `CompareError` is typed. All eight fuzz targets ran 24 hours clean on the released code (run 52653359955). `apply` met the time but did far fewer runs than in v0.1 (signal `apply-fuzz-tiled-share`).
  - **Release:** met. 0.2.0 was published on 2026-12-31 from `bcbaf0c`, and the checks on the published crate pass (SPEC-039, Cut Record).
- **How many specs did it actually take?** Three, as planned, and one patch (PATCH-005).
  - **Cost:** 43.7M tokens and $20.47 across the specs: SPEC-037 13.1M, SPEC-038 14.1M, SPEC-039 16.5M, against 85M estimated. PATCH-005 added 7.1M ($2.73). Orchestration added about 100.5M ($49.24).
  - **Size:** all three were sized M and took M.
  - **Verify:** SPEC-037 and SPEC-038 were approved in their first round. SPEC-039 got a punch list, text only, fixed without a second round. PATCH-005 took two rounds, both approved.
- **How many outlines survived unchanged?** 3 of 3.
- **What changed between starting and shipping?** The first 24-hour run found a `compare` bug that build and verify had missed, so the stage gained a patch and a second 24-hour run.
- **Lessons that should update AGENTS.md, templates, or constraints?** Landed on the user's approval, 2026-12-31:
  - **Design checklist line 15, "Zero has a sign":** a claim that a float result is exact, symmetric or bit for bit is probed on inputs with `-0.0`. Wherever a rule says smaller or larger, the property test includes a pair that differs only in a zero's sign, and its oracle is not written with the same comparison. [`signed-zero-in-exactness-claims`]
  - **AGENTS.md section 6, "Long text goes through a file":** text a session must read or reuse whole goes to a file, read with the file tool; a shell output filter can shorten what a command prints. [`output-filter-truncates-reads`]
  - **Release template, `projects/_templates/release-spec.md`:** the cut stops unless `Cargo.toml` on `main` has the new version, publishes before tagging, and tags the published commit by its full id; a semver check runs at the new version and must report a non-zero number of checks. [`release-template-cut-gaps`, a project-close signal, now done]
- **Signals dispositioned at this close?** Every stage-close signal was walked on 2026-12-31 (18).
  - **Codified (N=3):** `signed-zero-in-exactness-claims` and `output-filter-truncates-reads`.
  - **Dropped:** `release-bumps-sibling-lockfiles` (the `package` gate now checks it), `outputs-gate-side-files` and `spec-error-trait-pattern` (no defect; the gate or the builder caught each).
  - **Watch, carried to the PROJ-002 close:**
    - N=2: `order-mutants-first-round`, `red-case-both-sides`, `runner-cpu-not-pinned`, `nan-bits-differ-by-platform` and `identity-table-misses-layout-mutant`.
    - N=1: `spec-test-names-mode`, `fuzz-limits-by-arithmetic`, `char-class-complement`, `grep-tab-bsd-vs-gnu`, `sampled-max-is-lower-bound`, `hosted-job-cap-includes-setup` and `single-target-selftest-misses-cross-target`.
  - **Deferred with its trigger:** `compose-oracle-pairs`.
- **Should any spec-level reflections be promoted to stage-level lessons?**
  - The 24-hour run earned its place: it found the one code defect of the stage, after build, verify and the 10-minute CI runs had passed. A test oracle written from the same rule as the code shares its mistakes.
  - Prototyping a design and running its mutants first (checklist line 13) gave SPEC-037 and SPEC-038 clean first rounds at about half their estimates.

### Carried to the PROJ-002 close

- `apply-fuzz-tiled-share`: make the tiled inputs rarer or give them their own target before the next 24-hour run.
- Small tidies: C3 per cube and one unneeded `clone` in `fuzz/fuzz_targets/compose.rs` (SPEC-038); an exhaustive `Cube` destructure in `src/canonical.rs` (SPEC-037); `src/compare.rs` in DEC-006's `affected_scope`; the old model names in `.repo-context.yaml`'s `tier_map`.
- CI bench paths for the `D1` and `Shaped` `u16` tables and the strided forms: to be discussed after the release (user decision 2026-12-27).
- Apple bench runs on the user's two other Macs; not blocking.
- The user adds two checks to the `main` ruleset's required checks: `gate fuzz (derived tables, 10 minutes each, then the memory bound)` (open since SPEC-031) and `gate agents (build and verify cold reads)` (open since SPEC-030). Neither was on the list on 2026-12-31.
