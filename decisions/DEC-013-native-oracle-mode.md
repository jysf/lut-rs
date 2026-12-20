---
insight:
  id: DEC-013
  type: decision
  confidence: 0.7
  audience:
    - developer
    - agent

agent:
  id: claude-sonnet-5-5
  session_id: null

project:
  id: PROJ-001
repo:
  id: lut-rs

created_at: 2026-12-03
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  - "oracle/native.sh"
  - "oracle/native-selftest.sh"
  - "oracle/run.sh"
  - ".github/workflows/oracle.yml"
tags:
  - oracle
  - ci
  - reproducibility
---

# DEC-013: Native oracle mode: the default runs from checksummed inputs on the machine, the container stays as an option and a CI job

## Decision

`oracle/run.sh` runs the oracle in one of three modes: `native` (the default), `container` and `host` (`ORACLE_HOST=1`, development only). Native mode provisions the pinned tools into a cache directory by running the container's own steps without the container: ffmpeg is built from the release tarball after its sha256 is checked against `oracle/PINS`, with the configure flags from the same file, and OpenColorIO is installed from the hashed PyPI wheel into a virtual environment. A manifest records what was built, `check` recomputes it, and a failed provision exits 2 with a reason and never starts Docker. CI runs the native mode on named Ubuntu and macOS runners with the cache as an accelerator, and keeps the container as a second job. This changes the execution part of DEC-009 ("run in a pinned container in CI"); DEC-009 is not edited.

## Context

SPEC-004 shipped the oracle as a container. In practice the container is heavy on a developer machine, so later specs ran the oracle with `ORACLE_HOST=1` on whatever ffmpeg and OpenColorIO the host had, and `pins_match` checked those only by version number. The container does nothing a script cannot do: it downloads a tarball, checks a hash, builds, and installs a hashed wheel. Native mode pins the same versions from the same checksums; what it gives up is the compiler and the OS userland, which come from the runner or the developer's machine (Apple clang 21 on the probe machine, gcc 13 on `ubuntu-24.04`, against gcc 12 in the image).

## Alternatives Considered

- **Keep the container as the only default.**
  - Why rejected: it keeps every developer on `ORACLE_HOST=1`, which pins nothing but a version number.
- **Use the host's own tools (Homebrew ffmpeg, a package-manager OpenColorIO).**
  - Why rejected: not checksummed, not reproducible, and a different build per machine; the self-test would measure the machine.
- **Pin the sha256 of the built `ffmpeg`.**
  - Why rejected: different compilers produce different binaries (macOS and Linux exact fractions differ in the last digits); the pinned inputs, the manifest and the self-test bounds are the record instead.
- **Chosen: native by default, container optional, both in CI.**

## Consequences

- **Positive:** the oracle runs on a developer machine and on a runner without Docker, from checksummed inputs; a second run touches no network; the cache is safe to restore because `check` recomputes it.
- **Negative:** native builds differ from the container's in the last digit of some outputs, so the container remains the byte reference for committed tier-2 corpus files and for `oracle/FINDINGS.md`; two jobs cost more CI time than one.
- **Neutral (amended 2026-12-19, user decision at the STAGE-005 close):** neither oracle job is a required check. Both stay advisory: the native job and the container job run on every pull request that touches the oracle's paths, and a failure is read and fixed but does not block a merge. One reason not to make either required: the oracle workflow has a `paths` filter, so a required check from it would never report on other pull requests and would block them. A later spec that wants a required oracle check must first make the workflow report on every pull request. This answers `native-oracle-dec`.

## Validation

`oracle/native-selftest.sh` shows each failure of native mode red next to a control and an at-the-bound case; the self-test bounds are unchanged and pass on both runners and in the container. Confidence is 0.7 because the compiler and userland are no longer fixed, which the first CI runs measured but one version of each runner cannot rule out for the next.

## References

- Related specs: SPEC-004 (oracle container and scripts), SPEC-005 (test corpus), SPEC-006 (native oracle mode)
- Related decisions: DEC-009 (changed in part), DEC-011, DEC-012
- Related constraints: `oracles-shown-red`, `public-friendly-content`
