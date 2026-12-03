---
status: in-progress
---

# A table style's conditional formatting

## Problem

A Word table style can format parts of a table differently: the header row, the last row, the first and last columns, banded rows and columns, and the corner cells. Word's built-in table styles, such as Grid Table 4, rely on it for their header fills and banding. [Issue #21](https://github.com/mempipe/docxify/issues/21) found that docxify draws only a style's whole-table formatting, so such tables lose their header fill, header text formatting and bands.

On 2026-12-03 the operator set rendering a whole document ahead of editing, and started work on issue #21. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- Each part of a table that the table's `w:tblLook` turns on takes its formatting from the style: fills, borders, and paragraph and run formatting.
- Where parts overlap, such as a header cell in the first column, the result matches Word for Mac.
- Tables in a few of Word's built-in styles are drawn as Word for Mac draws them.

## Affected users and systems

People reading documents with styled tables in the browser editor, and applications that read the engine's inspection.

## Constraints

- Where the behavior is a choice, follow Word.
- Rendering only. Applying a table style or changing `w:tblLook` is editing, and comes later.
