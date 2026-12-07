Cycle: ship. Verify round 2 (HANDOFF-041) APPROVED PR https://github.com/jysf/lut-rs/pull/60 for SPEC-012 (the encoding comment: `# lut-rs v1: input=<space> output=<space>`, read into `Cube::encoding`, written as line 0, and unknown by default) at head 497b752. Merge PR 60 at that commit.

**Round 1 (HANDOFF-040, at `384bcf3`)** gave a punch list of one item, test-only. The code was correct on every input probed, but which bytes count as padding before `lut-rs v` was unpinned:
- V-X3: the writer refusal on `comment.trim_start()` refused `"\u{a0}lut-rs v1"`, which the reader keeps as an ordinary comment. No test failed.
- V-R1: `padding_len` also skipping VT made `#\x0blut-rs v1: input=unknown output=unknown` warn `EncodingComment`. No test failed.

**Rework 1 (`497b752`)** closed it. In `src/`, only the `EncodingMarker` display text changed.
- `read_comment_cases` lists `\x0blut-rs v1`, `\x0clut-rs v1` and `\u{a0}lut-rs v1` as `NotOurs`.
- `other_whitespace_is_not_padding` pins the exact written bytes of four such comments, reads them back (no `EncodingComment`, the encoding unknown, `NonAsciiText` at 1:2 for the no-break space), and checks that a `#\x0b...` file is silent in both modes.
- The cube generator's clean text menu gains `"\x0clut-rs v1"` and `"\u{a0}lut-rs v1"`.
- `TextError::EncodingMarker` now displays "would be read as the lut-rs encoding comment", so a `WriteError` reads "comment 3 would be read as the lut-rs encoding comment". `docs/api-contract.md` describes the reason but does not quote the text.

**What the round 2 verifier found:**
- `git diff 384bcf3 497b752 -- src` is the one `Display` arm (rustfmt folded three lines into one).
- It rebuilt eight mutants of its own; all were killed:
  - V-X3 (writer `trim_start()`): `other_whitespace_is_not_padding`, `write_properties_on_generated_cubes`;
  - writer skips space, tab and VT: `other_whitespace_is_not_padding`;
  - writer skips space, tab and FF: `other_whitespace_is_not_padding`, `write_properties_on_generated_cubes`;
  - writer skips every ASCII whitespace byte and VT: the same two;
  - V-R1 (`padding_len` skips VT): `other_whitespace_is_not_padding`, `read_comment_cases`;
  - `padding_len` skips FF, every ASCII whitespace byte and VT, or the bytes of U+00A0: those two and `write_properties_on_generated_cubes`.
- A probe confirmed the written comments read back the same in strict mode (VT and FF silent; the no-break space is the usual strict `NonAsciiText` error at 1:2).
- Local checks passed: host `cargo test --locked`, `just gates` (MSRV 1.90.0, wasmtime 51, nothing skipped) and `just validate`.
- PR 60's CI at 497b752 is 15 of 15 green, including `gate fuzz` (31m18s) and `gates self-test` (16m44s).

Before shipping, settle the cost entries. Do not re-sum any of these:
- **Build:** HANDOFF-039's front matter records 35,600,000 tokens (transcript basis, a floor). The rework adds 9.58M, also a floor.
- **Verify round 1:** HANDOFF-040's `handback.tokens_total` is 9,531,704 (a floor).
- **Verify round 2:** HANDOFF-041's `handback.tokens_total` (a floor).

Ship steps for this cycle (coordinator, main loop):
- Merge PR 60 at 497b752.
- Flip DEC-015 from `proposed` to `accepted`, with the user as decider (add the user to `deciders`).
- Append the "## Reflection" block to the spec. Draft it from the build handback (HANDOFF-039, including "Rework 1") and both verify rounds (HANDOFF-040 and HANDOFF-041).
- Record the sessions with `just handback-sync SPEC-012`. Then add a `cycle: ship` cost session (numerics null, main-loop, not separately metered) and set `cost.totals` to the sum of the metered sessions. Stamp `task.complexity_actual`.
- `just cost-audit` must pass. Then run `just advance-cycle SPEC-012 ship --verdict approved` and `just archive-spec SPEC-012`.
- Record template and process lessons in `guidance/signals.yaml`. Candidates:
  - When a recognition rule names a character class ("spaces and tabs"), write a mutant for its complement too (VT, FF, a Unicode space) before the per-family mutants. Round 1's two survivors were both of this kind.
  - Put the complement in the generator's text menu, so the property tests meet it as well as the pinned tests.
- Update STAGE-002's backlog to mark SPEC-012 shipped.
- Non-blocking follow-ups (optional):
  - `other_whitespace_is_not_padding` reads the writer's output back in lenient mode only; the reader half covers both modes. `padding_len` takes no mode, so no mutant hides there; a strict read-back of the written cases is optional hardening.
