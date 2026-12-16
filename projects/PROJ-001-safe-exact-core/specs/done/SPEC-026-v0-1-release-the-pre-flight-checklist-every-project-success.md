---
# Maps to ContextCore task.* semantic conventions.
# Build and verify run as separate agents (usually fresh Claude sessions
# or subagents) — context for them lives in handoffs/HANDOFF-*.md, not in
# the spec itself.

task:
  id: SPEC-026
  type: release                    # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved         # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]        # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-001
  stage: STAGE-004
repo:
  id: lut-rs

handoff:
  from_agent: claude-opus-4-7  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-001, DEC-002, DEC-006, DEC-007, DEC-010, DEC-011, DEC-012]
  constraints: [test-before-implementation, zero-runtime-dependencies, license-policy, public-friendly-content, no-secrets-in-code]
  related_specs: [SPEC-001, SPEC-023, SPEC-024, SPEC-025, SPEC-027]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-021, SPEC-022, SPEC-023, SPEC-024, SPEC-025, SPEC-027]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-004's <capability>". Optional; null is acceptable.
value_link: "Puts v0.1 in users' hands: the package, metadata and docs a crates.io user sees, with every project success criterion backed by evidence, ready for the user to publish."

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 35000000
  sessions:
    - cycle: build
      handoff: HANDOFF-072
      agent: claude-sonnet-5-5
      interface: other
      basis: transcript
      tokens_total: 33442335
      estimated_usd: null
      duration_minutes: 190
      recorded_at: 2026-12-16
      notes: "tokens_total re-summed by the orchestrator from the subagent transcript after its final completion. Deviation: fuzz/Cargo.lock and bench/Cargo.lock carry the lut-rs version bump (see Handback)."
    - cycle: verify
      handoff: HANDOFF-073
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 8268593
      estimated_usd: null
      duration_minutes: 7
      recorded_at: 2026-12-16
      notes: "Verified PR 137 at 1a698c0 without merging it; tokens_total re-summed by the orchestrator from the subagent transcript after its final completion."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-16
      notes: "orchestrator ship session, main-loop, not separately metered."
  totals:
    tokens_total: 41710928
    estimated_usd: null
    session_count: 3
shipped_at: 2026-12-16
---

# SPEC-026: v0.1 release: the pre-flight checklist, every project success criterion checked with evidence, docs led by the numeric contract and the encoding note, changelog, crate metadata, `cargo package` contents and `cargo publish --dry-run`; ends with the commands for the user to publish and tag

## Context

The last spec of STAGE-004 and of PROJ-001. Every v0.1 feature has shipped (SPEC-001 to SPEC-025, SPEC-027). The 24-hour fuzz evidence is in `docs/fuzzing.md`: run 49021168841 at `5bf01be`, every target clean at 86,405 s. `src/` last changed at `7a9c7a9` (2026-12-11), before that run, so the run tested the code being released. The crate is still `version = "0.0.0"` with `publish = false`, and the docs still say "pre-release".

This is a release spec (`task.type: release`, AGENTS.md "Cutting a release"). It ships in two phases:
- **Phase 1, reversible (this spec's build PR):** metadata, docs, changelog, the package contents and two gates that keep them right.
- **Phase 2, irreversible (the user):** `cargo publish` and the tag. The user publishes and tags (user decision 2026-12-09); no agent runs `cargo publish` or pushes a tag.

The spec ships after the cut, so the ship cycle can check the published crate.

## Goal

Leave lut-rs ready to publish as 0.1.0:
- crate metadata and a package of exactly the files a user needs;
- README and crate docs led by the numeric contract and the encoding note;
- a 0.1.0 changelog;
- every PROJ-001 success criterion checked with evidence;
- a clean `cargo publish --dry-run`.

It ends with the commands for the user to publish and tag.

## Release Scope

- **Version / tag:** `0.1.0`, tag `v0.1.0` (semver, `.repo-context.yaml` `spec.version.scheme: semver`; `just next-version` leaves the choice to us). It is the first release; MINOR 1 because the API is new and may change before 1.0.
- **What's included:** the shipped specs of STAGE-001 to STAGE-004. Seed the list with `just release-notes`; at design it gave 26 notes from 26 specs.
- **Delivery shape:** a library, published as a source crate on crates.io, with docs built by docs.rs. There is no binary, no signing and no service.

## Verified at design time

Probed on a scratch copy of `origin/main` at `dec4aca`, with `version = "0.1.0"` and `publish = false` removed:
- **Unanchored include patterns over-include.** `include = [..., "README.md", ...]` matched every `README.md` in the tree, including `guidance/agents/README.md` and `tests/corpus/README.md`. Anchoring each pattern with a leading `/` fixed it.
- **The anchored list packages 30 files, 289.5 KiB (76.7 KiB compressed):**
  - `/src/**/*.rs`, `/examples/raw_video.rs`, `/Cargo.toml`, `/README.md`, `/CHANGELOG.md`, `/LICENSE-MIT`, `/LICENSE-APACHE`;
  - plus cargo's own `Cargo.toml.orig`, `Cargo.lock` and `.cargo_vcs_info.json`.
- **Verification:** `cargo package --locked` verified it by building the packaged crate on its own. It warned "ignoring test ... not included in the published package" for each integration test, which is expected.
- **Without an include list,** `cargo package --list` gives 528 files, including `projects/`, `scripts/`, `guidance/`, `AGENTS.md` and the template files.
- **Changing the version rewrites `Cargo.lock`** (one line), so the build commits `Cargo.lock` too; every gate runs `--locked`.
- **`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked` fails today** with 3 errors:
  - `[`write`]` is ambiguous between the function and the `core::write!` macro, at `src/lib.rs:8` and `src/write.rs:109`;
  - the public `scan_lines` links to the private `LineScanner`, at `src/parse/lines.rs:208`.
  - docs.rs builds without `-D warnings`, so these render as broken links rather than failing.
- **Crate docs:** `src/lib.rs` still says "Status: ..." and "Numeric contract pending". The README says "Status: pre-release", "not yet on crates.io", "The API may change until v0.1" and "Planned for v0.1: the release".
- **On crates.io:** `lut-rs` is not taken (`/api/v1/crates/lut-rs` returns 404). The categories `multimedia::images`, `graphics`, `no-std` and `parser-implementations` exist (each returns 200).

## Inputs

- **Project and stage:** the PROJ-001 brief "Success Criteria", and the technical brief's "Release gate for v0.1" (`docs/brief/lut-rs-technical-brief.md`) and "Numeric contract" and "Colour-encoding metadata" sections.
- **Decisions:**
  - DEC-006: the numeric contract;
  - DEC-007 and DEC-015: the encoding comment;
  - DEC-010: the evidence the release cites;
  - DEC-002: MSRV and versioning.
- **Evidence:** `docs/fuzzing.md`, `docs/benchmarks.md`, `docs/api-contract.md` "Guarantees".
- **Packaging and gates:** `Cargo.toml`, `CHANGELOG.md`, `ci/gates.sh`, `ci/gates-selftest.sh`, `.github/workflows/ci.yml`.
- **Template:** `projects/_templates/release-spec.md`, for the pre-flight categories.

## Outputs

- **`Cargo.toml`:**
  - Set `version = "0.1.0"` and remove `publish = false` and its comment.
  - Add `include` with exactly the seven anchored patterns above.
  - Add `keywords = ["lut", "cube", "color", "grading", "no-std"]`.
  - Add `categories = ["multimedia::images", "graphics", "no-std", "parser-implementations"]`.
  - Add `[package.metadata.docs.rs] all-features = true`.
  - Keep `description`, `license`, `repository`, `readme`, `rust-version` and the empty `[dependencies]`.
  - Commit the updated `Cargo.lock`.
- **`ci/package-files.txt`** (new): the 30 expected paths, sorted, one per line.
- **A `package` gate in `ci/gates.sh`:**
  - `cargo package --list --locked` must equal `ci/package-files.txt` exactly. On a difference it prints each unexpected and each missing path.
  - Then `cargo package --locked` must verify (it builds the packaged crate on its own).
  - It joins `all`. A job in `ci.yml` runs it on ubuntu.
- **A `docs` gate in `ci/gates.sh`:**
  - Run `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked`, with and without `--all-features`.
  - It joins `all`. A job in `ci.yml` runs it.
- **Self-test cases in `ci/gates-selftest.sh`,** each red for its own named cause in a scratch copy, as the existing cases do:
  - `package-extra-file`: `/tests/**` added to `include`;
  - `package-missing-file`: `/LICENSE-MIT` removed;
  - `package-unanchored`: `/README.md` written as `README.md`, so the nested READMEs appear;
  - `docs-broken-link`: an unresolved intra-doc link planted in a doc comment.
- **README doctest:** `src/lib.rs` gains `#[cfg(doctest)] #[doc = include_str!("../README.md")] struct ReadmeDoctests;` (or an equivalent), so `cargo test` compiles and runs the README's Rust example.
- **Rustdoc fixes:**
  - Disambiguate `[`write`]` as `[`write()`]` or `[`write`](fn@write)`.
  - Rewrite the `scan_lines` doc so it does not link to a private item.
  - Doc comments only.
- **`src/lib.rs` crate docs,** rewritten as the docs.rs front page. In this order:
  1. One-line summary.
  2. **Numeric contract.** Plain-language rules:
     - only IEEE-754 basic operations, so output is bit-identical on x86_64, aarch64 and wasm32, except the bits of a NaN result, which arises only from non-finite input;
     - domain mapping clamps to [0, 1] and maps NaN to 0;
     - grid nodes are exact only where `s` computes to an integer, otherwise within a measured bound;
     - integer paths equal `apply_f32` on `v / max`, then rounding half up and saturating;
     - strength 0 is the identity and strength 1 equals the LUT, bit for bit.
     - Link DEC-006 by its absolute GitHub URL.
  3. **Encoding note:**
     - `.cube` has no encoding field; the crate records one in a versioned comment and never converts;
     - a table applied to data in another encoding gives wrong colours;
     - the domain and the encoding are different things.
  4. What the crate does, with intra-doc links: read, write, build, evaluate, apply, GPU export.
  5. Design constraints: zero dependencies, `no_std + alloc`, no `unsafe`, no panics, MSRV 1.90.
  6. A short example.

  Every link must work on docs.rs: intra-doc links or absolute `https://github.com/jysf/lut-rs/...` URLs, never a repo-relative path. Remove "Status:" and "pending".
- **`README.md`:**
  - Remove the status block and "Planned for v0.1".
  - Add, near the top and before "Why lut-rs", short **Numeric contract** and **Encoding note** sections, consistent with the crate docs.
  - Add an **Install** section: `lut-rs = "0.1"`, `default-features` and the `std` feature.
  - Move "Done:" items into Features where missing.
  - README links may stay repo-relative, since crates.io resolves them against `repository`.
- **`CHANGELOG.md`:**
  - Promote `[Unreleased]` to `## [0.1.0] - <date the build PR opens>`, with a fresh empty `[Unreleased]` above it.
  - The 0.1.0 section is outward-facing, with no SPEC ids, grouped under `Added`: Reading, Writing, Tables, Evaluation, Apply, GPU export, Encoding metadata, Example and docs, and Quality (fuzzing, oracles, benchmarks, CI gates).
  - Seed it from `just release-notes`, as the "Release Notes" below.
- **This spec's "Success Criteria Evidence" and "Release Pre-Flight" sections,** filled at build with the evidence for each item.

## Acceptance Criteria

- [ ] **Package contents:** `./ci/gates.sh package` passes, and `cargo package --list --locked` equals `ci/package-files.txt` (30 paths). The four self-test cases are red for their own causes, and `just gates-selftest` passes.
- [ ] **Docs build:** `./ci/gates.sh docs` passes, with no rustdoc warning under `-D warnings`, with and without `--all-features`.
- [ ] **README example:** the README's Rust example runs under `cargo test --locked` (the doctest). The build shows it red once against a deliberate break, then restores it.
- [ ] **Docs lead with the contract:** both the crate docs and the README begin, after the summary, with the numeric contract and the encoding note. No sentence in `README.md`, `src/lib.rs`, `SECURITY.md` or `docs/*.md` (except `docs/brief/`) says the crate is pre-release, unpublished or pending. Grep each stale claim listed under "Verified at design time" and record the grep.
- [ ] **Only comment changes in `src/`:** `git diff <base> HEAD -- src/` changes only `//!` and `///` lines, plus the `#[cfg(doctest)]` item. So the 24-hour fuzz run and the benchmark figures still describe the released code.
- [ ] **Dry run:** `cargo publish --dry-run --locked` succeeds on a clean checkout of the build PR's head. Its output (the file count, the size and "aborting upload due to dry run") goes in the handback.
- [ ] **Clean consumer** `[now]`:
  - In a new directory outside the repository, a fresh `cargo new` crate depends on the unpacked `target/package/lut-rs-0.1.0` by path.
  - Its `main.rs` is the README example, and it runs.
  - The same crate builds with `default-features = false` for `thumbv7m-none-eabi` and for `wasm32-unknown-unknown`.
- [ ] **Evidence table:** every PROJ-001 success criterion has a row in "Success Criteria Evidence" with evidence that resolves (a CI run id on the build PR's head, a doc section or a gate). "Published on crates.io" is marked `[cut]`.
- [ ] **Pre-flight:** every item is `[now]` with evidence, `[cut]` with the command for the ship cycle, or `N/A` with the reason.
- [ ] **Changelog and checks:** `CHANGELOG.md` has the 0.1.0 section, and `just gates`, `just validate` and `just decisions-index --check` pass. CI is green on the build PR. The run ids for the test (x86_64 and aarch64), wasm, nostd, msrv, deny, zero-deps, fuzz, bench and oracle jobs are recorded for the evidence table.

## Failing Tests

Written first, red against `origin/main` (no `include`, no gate yet):

- **`ci/package-files.txt` and the `package` gate:** red on main, with about 500 unexpected paths, and green after `Cargo.toml` changes.
- **Self-test cases:**
  - `package-extra-file`: red, naming an unexpected `tests/` path;
  - `package-missing-file`: red, naming the missing `LICENSE-MIT`;
  - `package-unanchored`: red, naming a nested `README.md` (for example `guidance/agents/README.md` or `tests/corpus/README.md`, whichever the scratch copy holds);
  - `docs-broken-link`: red, with rustdoc's unresolved-link error.
  - Each case checks that the gate failed for its own cause, not merely that it failed, as the existing cases do.
- **The `docs` gate:** red on main for the 3 rustdoc errors, and green after the fixes.
- **`ReadmeDoctests`:** add it in the tests-first commit. It is expected green, because the README example compiles today. Show it red in the handback by breaking the example once (for example a wrong `assert_eq!`), then restore it.

## Nearest wrong behaviour

1. **Package contents.**
   - An unanchored pattern pulls in nested files: killed by `package-unanchored`.
   - A pattern too broad pulls in tests or a corpus: killed by `package-extra-file`.
   - A licence or the README left out: killed by `package-missing-file`, and README by the list.
   - An `exclude` list instead of `include` drifts as the repository grows: the gate compares the exact list, so it catches this.
2. **Docs that do not render.**
   - A repo-relative link in crate docs works on GitHub but breaks on docs.rs: check by reading, and grep `src/` for `](` links that do not start with `http` or a rustdoc path.
   - An ambiguous or private intra-doc link: killed by the `docs` gate.
3. **A stale or overreaching claim.**
   - "Pre-release" left in one place: the grep criterion.
   - A claim that is true only after the cut, such as "available on crates.io" written as a fact with a link that 404s until published: the "Install" text gives the dependency line only.
   - A numeric claim stronger than DEC-006, such as "exact at every node" or "NaN bits identical": the verifier reads each contract sentence against DEC-006.
4. **Code change in a release PR.**
   - A non-comment `src/` edit would make the 24-hour fuzz run and the benchmark figures describe different code: the comment-only diff criterion.
5. **Version and lock drift.**
   - `version` bumped without `Cargo.lock`, which fails every `--locked` gate in CI;
   - the changelog heading not matching `0.1.0`;
   - a tag that does not point at the published commit, checked at `[cut]` through `.cargo_vcs_info.json`.
6. **Publishing from a dirty tree.**
   - `cargo publish --allow-dirty` records `"dirty": true` and no clean provenance. The cut commands below run on a clean checkout without `--allow-dirty`, and the ship cycle checks `.cargo_vcs_info.json`.

## Release Notes

*Seed for `CHANGELOG.md` and the PR body; outward-facing, no SPEC ids.*

**Headline:** lut-rs 0.1.0 is a small, pure-Rust library for `.cube` colour lookup tables. It reads, writes, builds, evaluates and applies them, and gives the same bits on every supported platform.

- Read `.cube` files in the Adobe/IRIDAS and DaVinci Resolve dialects (1D, 3D, and a shaper with a 3D table), in lenient or strict mode. Each error and warning is typed and gives its line and column, and hostile sizes are refused before any allocation.
- Write either dialect, with fixed decimals or round-trip digits that read back bit for bit, and the same bytes on every platform.
- Build tables with `identity`, `bake` and `from_table`.
- Evaluate with trilinear or tetrahedral interpolation. Apply to `f32`, `u16` and `u8` buffers (RGB, RGBA, BGRA) with a uniform or per-pixel strength. The integer paths equal the `f32` path, then rounding.
- Export a 3D table for the GPU as RGBA `f32` or binary16 bits, with the sampling rules documented.
- Record the colour encoding a table expects in a versioned header comment (metadata only).
- An example grades video between two ffmpeg commands; `docs/video.md` says when ffmpeg alone is enough.
- **Checked:**
  - Each of the five fuzz targets ran 24 hours clean.
  - Results agree with OpenColorIO and ffmpeg on the corpus.
  - Output is bit-identical on x86_64, aarch64 and wasm32.
  - The crate has zero runtime dependencies, is `no_std + alloc`, has `forbid(unsafe_code)`, and its MSRV is 1.90.

**Breaking / action required:** none; this is the first release.

## Release Pre-Flight

Filled at build; `[now]` is verified in the build session with the evidence, `[cut]` is verified by the ship cycle after the user publishes.

- [x] **1. Version / tag integrity and build provenance:**
  - `[now]` done: `Cargo.toml` and `Cargo.lock` say `0.1.0` (also `fuzz/Cargo.lock` and `bench/Cargo.lock`). On a clean checkout at `ddc184f`, `cargo package --locked` wrote `.cargo_vcs_info.json` with `git.sha1` `ddc184fd82a2326c66e50757d62320f285535699` (equal to `HEAD`) and no `"dirty"` key. The PR head after this evidence commit differs only in markdown outside the package, so the package contents are byte-identical; the ship cycle re-reads the sha1 of the published crate.
  - `[cut]`:
    - exactly one tag `v0.1.0` exists, and `git tag --points-at <published sha>` shows it;
    - the published crate's `.cargo_vcs_info.json` `sha1` equals the tagged commit;
    - crates.io shows version 0.1.0.
  - `[cut]` done 2026-12-16: one tag, annotated `v0.1.0`, `git tag --points-at 73375c9` prints it and it is on `main` (the merge of PR #137). The crate downloaded from crates.io (80,908 bytes, sha256 `b2f89353…adb29df`, equal to the crates.io checksum) has `.cargo_vcs_info.json` `sha1` `73375c9c02e50c56cbdd867805fb943a1825e02c`, the tagged commit, with no `"dirty"` key; its 30 files equal `ci/package-files.txt` at the tag, and every file is byte-identical to the tag (`Cargo.toml.orig` against `Cargo.toml`). From the verified head `1a698c0` to the tag, the packaged files differ only in the CHANGELOG preamble, corrected before merge. crates.io shows 0.1.0, published 2026-12-16 21:13 UTC, `MIT OR Apache-2.0`, `rust_version` 1.90, the five keywords and four categories.
- [x] **2. Artifact trust on a clean host:** N/A. It is a source crate, with no binary to sign or notarise.
- [x] **3. Distribution-channel trust:**
  - `[cut]`: in a new directory, `cargo new smoke && cd smoke && cargo add lut-rs@0.1.0` resolves from crates.io, and the README example runs as `main.rs`.
  - `[cut]`: docs.rs builds 0.1.0, and its front page opens with the numeric contract.
  - `[cut]` done 2026-12-16: in a scratch directory, `cargo new smoke && cargo add lut-rs@0.1.0` resolved from crates.io (lockfile checksum `b2f89353…adb29df`), and the README's Rust example as `main.rs` ran with exit 0. docs.rs serves https://docs.rs/lut-rs/0.1.0/lut_rs/ (HTTP 200); its sections open "Numeric contract", then "Encoding note", and its DEC-006 link resolves (HTTP 200).
- [x] **4. Data isolation:** N/A. It is a library with no data store.
- [x] **5. Runtime smoke on a clean host:**
  - `[now]` done: the clean-consumer criterion. A fresh `cargo new` crate in a scratch directory outside the repository, with a path dependency on the unpacked `lut-rs-0.1.0.crate`: the README example ran (exit 0) on the host; with `default-features = false`, a `#![no_std]` lib calling `Lut3d::bake` and `Cube::eval` built for `thumbv7m-none-eabi` and for `wasm32-unknown-unknown`.
  - `[cut]`: the same, from crates.io (item 3).
  - `[cut]` done 2026-12-16: the host run in item 3; a `#![no_std]` lib depending on `lut-rs = { version = "0.1.0", default-features = false }` from crates.io built for `thumbv7m-none-eabi` and `wasm32-unknown-unknown`.
- [x] **6. Rollback:**
  - A publish cannot be undone. `cargo yank --version 0.1.0` stops new resolution, while existing lockfiles keep working.
  - The name `lut-rs` is claimed permanently on the first publish.
  - Documented here; the yank is not exercised.

`cargo publish --dry-run --locked` on the clean tree at `ddc184f` (no `--allow-dirty`): "Packaged 30 files, 297.3KiB (79.1KiB compressed)", "Verifying", "Compiling lut-rs v0.1.0", "Finished", "Uploading", "warning: aborting upload due to dry run".

## Success Criteria Evidence

Filled at build: one row per PROJ-001 success criterion, with its evidence. CI run 49698836100 (workflow CI) and run 49698836101 (workflow oracle) are on the build PR's head `ddc184f` (all jobs green).

| Criterion (PROJ-001 brief) | Evidence | Timing |
|---|---|---|
| Published on crates.io under `MIT OR Apache-2.0`, MSRV 1.90, empty `[dependencies]` | `Cargo.toml` (`license`, `rust-version = "1.90"`, empty `[dependencies]`); run 49698836100 jobs `msrv` 153090805194 and `zero-deps` 153090804981 green; the dry run above; published 2026-12-16 as 0.1.0, tag `v0.1.0` at `73375c9` (Cut Record) | `[now]` + `[cut]` |
| Every oracle tolerance row passes, each comparison shown red with a passing control | run 49698836101, jobs `native` on ubuntu-24.04 153090805558, ubuntu-24.04-arm 153090805115, macos-15 153090805532 and `container` 153090805573; the self-test cases in `oracle/selftest.sh` and `oracle/native-selftest.sh`; `gates self-test` job 153090868269 | `[now]` |
| Fuzz clean: 10 minutes in CI on every change, 24 hours before release; security fixtures return typed errors | `fuzz` job 153090868247 (10 minutes per target, then the memory bound); `docs/fuzzing.md` run 49021168841 at `5bf01be`, every target clean at 86,405 s; `git diff 7a9c7a9 HEAD -- src/` is doc comments and the `cfg(doctest)` item only, so the run tested the released code; the security fixtures in `tests/security.rs` run in the `test` jobs | `[now]` |
| Bit-identical on x86_64 and aarch64; wasm32 build and tests pass | `test` jobs 153090805105 (x86_64) and 153090805113 (aarch64), both running the pinned digests; `wasm-build` 153090805231; `wasm-test` 153090805250 | `[now]` |
| Release gate: `no_std` and wasm32 builds, zero runtime dependencies, licence policy, numeric contract and encoding note at the top of the docs | `nostd` 153090805380, `wasm-build` 153090805231, `zero-deps` 153090804981, `deny` 153090805261 jobs; crate docs (`src/lib.rs`) and `README.md` open with "Numeric contract" then "Encoding note"; `package` 153090805306 and `docs` 153090805466 jobs | `[now]` |
| Benchmarks in CI, throughput recorded per CPU (DEC-010 as amended) | `bench` jobs 153090868314 (x86_64) and 153090868319 (aarch64); `docs/benchmarks.md` | `[now]` |

## The cut (for the user, after the build PR and verify)

Run on a clean checkout of `main` at the commit to publish:

```bash
git switch main && git pull --ff-only
git status --porcelain          # must print nothing
cargo publish --dry-run --locked
cargo publish --locked
git tag -a v0.1.0 -m "lut-rs 0.1.0"
git push origin v0.1.0
```

If the publish date differs from the changelog's date, correct the heading in the ship PR. Then tell the orchestrator, and the ship cycle runs the `[cut]` checks.

## Non-Goals

- Running `cargo publish` or pushing a tag (the user does).
- Any library behaviour change, API change, deprecation or performance work. A defect found here becomes its own patch spec before the cut.
- A GitHub Release page, release automation, or `cargo-semver-checks` (no previous version to compare).
- Re-running the 24-hour fuzz workflow (the code it tested is the code released).
- v0.2 work (PROJ-002).

## Notes for the Implementer

- Read AGENTS.md "Cutting a release" and `projects/_templates/release-spec.md`; this spec already carries the template's sections.
- `cargo publish --dry-run` uploads nothing, but it needs the crates.io index. If the network is down, say so and record `cargo package --locked` instead, leaving the dry run to the verifier.
- Never pass `--allow-dirty` to the dry run you record. Commit first.
- The self-test runs gates in a scratch copy. Make the `package` cases edit that copy's `Cargo.toml`, never the real one.
- Public-friendly (DEC-011): no host paths, user names or emails in the docs, changelog or evidence.
- **STOP and report** if:
  - a rustdoc fix or the README doctest needs a non-comment change in `src/`;
  - the packaged crate needs a file outside the seven patterns to build;
  - `cargo publish --dry-run` fails for a reason the metadata cannot fix;
  - `lut-rs` is taken on crates.io;
  - an evidence row cannot be filled from a CI run, a doc or a gate.

## Cut Record

*One line, appended at ship after the user's publish: the version live, the commit, and the clean-install check.*

- 2026-12-16: `lut-rs` 0.1.0 live on crates.io (published 21:13 UTC by the user), tag `v0.1.0` at `73375c9` (the merge of PR #137), the published `.cargo_vcs_info.json` `sha1` equal to the tag with no `"dirty"`; a fresh crate with `cargo add lut-rs@0.1.0` ran the README example (exit 0) and built `no_std` for thumbv7m and wasm32; docs.rs built 0.1.0, contract first.

---

## Reflection

*Appended during **ship**. Drafted by the coordinator from the build handback (HANDOFF-072) and the verify round (HANDOFF-073); edit if you disagree.*

1. **What would I do differently next time?**
   — List every `Cargo.lock` in the repository in a release spec's version bump: `fuzz/` and `bench/` pin `lut-rs` by version, and only the hour-long self-test found that their gates fail under `--locked` without the one-line bump. Read the CHANGELOG preamble as published text, not scaffolding: it ships in the crate, and the template's "this app" lines were caught by verify, then fixed before merge. Probing `cargo package` and `cargo doc -D warnings` at design paid off: the unanchored patterns and the 3 rustdoc errors were known before the build started. The spec came in at 41.71M against a 35M estimate, with one verify round, approved.

2. **Does any template, constraint, or decision need updating?**
   — No decision. Text corrected before merge: the CHANGELOG preamble, the evidence table's oracle cell (`oracle/selftest.sh` and `oracle/native-selftest.sh`, not `docs/provenance.md`) and HANDOFF-072's `## Handback` heading and cost lines; at ship, the CHANGELOG date to 2026-12-16, the publish date. Residue recorded, not fixed: cargo always packages the `readme` file, so the `package` gate cannot see `/README.md` dropped from `include`; the `docs` gate does not catch a repo-relative link in crate docs (rustdoc treats it as a plain URL), only the grep does. **Signals** in `guidance/signals.yaml`:
   - New lesson `release-bumps-sibling-lockfiles`, N=1.
   - `bench-selftest-exact-count` gains SPEC-026 evidence: `bench-bit-moved` failed with no reason shown on a markdown-only commit, green on re-run.
   - `estimate-low-by-half` gains SPEC-026 evidence (35M estimated, 41.71M actual).

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. Closing STAGE-004 and PROJ-001 follows this ship. A release template that lists every lockfile and the CHANGELOG preamble is a candidate for the template repository.

4. **Where was the worst defect caught?** — verify

5. **What can a user do now that they couldn't before?** — two lines, one per
   audience.
   — Before, lut-rs could only be used from a copy of its repository; now anyone can add `lut-rs = "0.1"` to a Rust project and read its documentation on docs.rs, which opens with exactly what the numbers promise.
     Technical: 0.1.0 on crates.io (tag `v0.1.0` at `73375c9`, `.cargo_vcs_info.json` `sha1` equal), 30 files, 79.0 KiB compressed, zero dependencies, `no_std + alloc`, MSRV 1.90; the README example runs as a doctest and from a fresh crate on crates.io, and builds `no_std` for thumbv7m and wasm32; the `package` gate pins the file list and the `docs` gate denies rustdoc warnings; `src/` changed only in doc comments since the 24-hour fuzz run at `5bf01be`.
