---
status: in-progress
---

# Deeply nested content aborts the process

## Problem

[Issue #93](https://github.com/mempipe/docxify/issues/93) reports that a small DOCX with deeply nested tables or content controls overflows the stack in `docx-engine`. In Rust a stack overflow is not a panic. It aborts the whole process. A service that reads uploaded DOCX files then loses every request in flight, not just the bad file. 1,000 nested tables compress to 1.3 KB.

On 2026-12-13 the operator asked to start work on #93. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when no nesting depth aborts the process. Either `open` returns an error for nesting past a documented limit, or every walk uses heap rather than stack for depth. Specifically:

- Nested tables, block content controls, inline content controls, links, simple fields and tracked changes, at any depth, neither abort `Document::open`, `inspect`, export, the editor nor the replica, on a thread with a 2 MiB stack.
- The WebAssembly build does not trap on them either.
- A test covers it.

## Affected users and systems

Services that open uploaded DOCX files with `docx-engine`. People opening such files in `@mempipe/docxify-editor`.

## Constraints

- Real documents keep opening.

## Open questions

None.
