---
insight:
  id: DEC-011
  type: decision
  confidence: 0.9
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

created_at: 2026-12-02
supersedes: null
superseded_by: null
status: accepted
deciders: [jysf, claude]
affected_scope:
  []
tags:
  - process
  - public
  - documentation
  - extensibility
---

# DEC-011: Public repository: public-friendly content and built-to-be-extended rule

## Decision

Everything committed to this repository may be read by anyone. Docs, specs, decisions and handoffs are forward-looking and technical: what the crate does and guarantees. They contain no business plans, product names, customer lists, pricing, or notes on features kept elsewhere. Downstream uses are described generically (desktop apps with GPU previews, batch and server pipelines, browser/wasm, other crates). Public types expose what downstream crates need (construction from a raw table, `bake`, table access, `Send + Sync`) so nothing downstream depends on internals.

## Context

The repository is public from the first commit, and the spec-driven process generates many documents (specs, handoffs, reports, cost data) that are easy to fill with context from outside the crate.

## Alternatives Considered

- **Keep process documents in a private repository**
  - Why rejected: the specs and decisions are part of the crate's evidence and provenance story.
- **Chosen: one public repository with a content rule**

## Consequences

- **Positive:** nothing needs scrubbing before release; reviewers read the real record.
- **Negative:** authors must describe motivation generically.
- **Neutral:** reviewers check this rule at verify (constraint `public-friendly-content`).

## Validation

Verify checks each PR's diff against the rule. Revisit if the repository becomes private or a document type needs a different audience.

## References

- Related decisions: DEC-004
- Related constraints: `public-friendly-content`
