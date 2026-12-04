---
status: in-progress
---

# Thin double borders

## Problem

[Issue #35](https://github.com/mempipe/docxify/issues/35): a double cell border 4 eighths of a point wide draws as one line on the page at screen scale. Word draws two thin lines with a gap.

The page draws a double border as a CSS `double` border three times the stated width. At 1.5 points, a browser has too few pixels to draw two lines, so it draws one. It was seen in List Table 3's last row in `fixtures/generated/table-styles.docx`.

On 2026-12-04 the operator started work on issue #35. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- A double border of 4 eighths draws as two lines with a gap at the editor's default zoom, as Word for Mac draws it.
- The total width of a double border matches Word's, so the cell's content does not move.
- A fixture is compared with Word's pages.

## Affected users and systems

People reading documents with double table borders in the browser editor, `@mempipe/docxify-editor`, and the demo that uses it.

## Constraints

- Where the behavior is a choice, follow Word.
- Rendering only.
