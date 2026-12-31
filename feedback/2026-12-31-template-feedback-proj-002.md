---
source: "lut-rs (PROJ-002), for spec-driven-template"
captured_at: 2026-12-31
captured_by: claude
status: open
---

# Feedback for spec-driven-template from lut-rs PROJ-002 (v0.2.0 shipped)

## The issue

lut-rs ran a second project through the template: 12 specs and four patches in 4 stages, ending with
`lut-rs` 0.2.0 on crates.io on 2026-12-31. These items are new since the PROJ-001 feedback
(`2026-12-16-template-feedback-proj-001.md`).

## Bugs

1. **`just close-project` always reports 0 decisions.** `scripts/close-project.sh:184` calls
   `get_dec_project_id`, which `_lib.sh` does not define; `scripts/decisions-index.sh:79` has its own
   `get_dec_project_id_local`. Each call prints "command not found", so the decision count and density are
   wrong and the "0 decisions attributed" warning is false. Move the function to `_lib.sh`.
2. **`just handback-sync` and `just pr-body` reject PATCH ids,** though `just new-handoff` accepts them. A
   patch's delegated cost and its PR body are written by hand.
3. **`just close-project` refuses a risk that is on watch.** `docs/signals.md` says a risk is revisited at each
   close and may be watched indefinitely, but the script refuses any project-close signal with status `open` or
   `watch`, even one walked that day. It could accept a `watch` risk whose `last_touched` is the close date.
4. **Still open from PROJ-001, item 1:** `archive-spec` says to run "the Stage Ship prompt (Prompt 1c)"; it is 1d.

## The release spec

5. **The cut steps must check each other.** Here the steps were run while the build PR was still open: the
   publish had nothing new to send, and the tag was pushed on the old version's commit. A tag-protection rule
   then blocked removing it. The local template now says: stop unless the default branch has the new version,
   publish before tagging, tag the published commit by its full id.
6. **A compatibility check can pass by checking nothing.** `cargo semver-checks` skips every check on a 0.x
   minor bump unless given `--release-type minor`. The local template now says a check that ran zero checks fails.

## Session reads

7. **Per-cycle read files.** Build and verify sessions read `guidance/cycles/<cycle>.md` and the `AGENTS.md`
   sections it names, instead of `AGENTS.md` whole: about 16,300 tokens against 36,529 (SPEC-030). A gate keeps
   each read under a byte budget. The template's handoff and phase prompts still point at `AGENTS.md` whole.
8. **Shell output filters shorten text.** Text a session must read whole goes to a file, read with the file
   tool. This happened three times.

## What worked, worth keeping

- **Prototype the design and run its mutants first.** The two specs of the last stage designed this way were
  approved in one verify round at about half their token estimates.
- **A long fuzz run before the release.** It found the one code defect that build, verify and 10-minute CI runs
  had all missed.
- **Signals with a bar and a forced decision.** Lines 11 to 15 of the design checklist came from them.

## Priority

- **High:** items 1 and 5.
- **Medium:** items 2, 3, 6 and 7.
- **Low:** items 4 and 8.

## Resolution

Open. To be sent to the spec-driven-template repository. Record here what it decided, then set
`status: addressed` or `deferred`.
