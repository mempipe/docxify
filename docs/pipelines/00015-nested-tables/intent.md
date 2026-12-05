---
status: in-progress
---

# Nested tables

## Problem

A table cell can hold a table. The editor lays a cell's blocks out in turn, so a nested table draws. Nobody has compared it with Word, no browser check covers it, and `docs/parity.md` marks the row unknown. Issue #22 asks for that comparison.

On 2026-12-05 the operator asked to start work on #22. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- Nested tables have been compared with Word: column widths, borders, cell margins, and a nested table that crosses a page break.
- A browser check covers what matches.
- Each difference is fixed or filed as an issue.

## Affected users and systems

People reading documents with tables inside table cells. `@mempipe/docxify-editor` and the demo that uses it.

## Constraints

- Where the behavior is a choice, follow Word. Measure it in Word; do not guess it.

## Open questions

None.
