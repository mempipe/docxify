---
status: in-progress
---

# Keep a cell's text clear of its borders, as Word does

## Problem

[Issue #85](https://github.com/mempipe/docxify/issues/85) reports that when a cell's margin is zero, the editor draws its text on top of a thick border. Word starts the text at the border's inner edge, on all four sides. The editor's layout does not read border widths at all.

The operator asked to start work on #85 on 2026-12-11. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

- How a border's width combines with a cell's margin is measured in Word, for zero and nonzero margins.
- Text in a cell with thick borders and zero margins starts where Word starts it, on all four sides.
- A fixture covers it, and its text positions are compared with Word's.
- A table sits where Word puts it across the page, in documents marked for the current Word and in others (#54). The operator added this on 2026-12-11.

## Affected users and systems

People reading and editing documents with bordered tables. The editor's table layout, and so where rows and pages break.

## Constraints

- Keep the stored document's formatting unchanged by opening or drawing it.
- Do not change a table's automatic column sizing (#55).

## Open questions

None.
