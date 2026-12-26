---
status: done
---

# The caret leaves the table after a column is added or removed

## Problem

[Issue #108](https://github.com/mempipe/docxify/issues/108): a person inserts or deletes a table column, and then types. The text lands in the paragraph after the table.

It happens from every cell when a column is inserted, and from almost every cell when one is deleted.

Word 16.115.3 for Mac was measured on 2026-12-26 with a table of three rows and three columns, using its Table menu:

| Edit | Word: what the person types next goes to | Here |
| --- | --- | --- |
| Insert a column | The new column, in its top cell | The text after the table |
| Insert a row | The new row, in its first cell | The cell the caret was in |
| Delete a column | The top cell of the column that took its place, or of the new last column | The text after the table, from almost every cell |
| Delete a row | The first cell of the row that took its place, or the text after the table if it was the last row | The same as Word |
| Delete the table | The text after the table | The same as Word |

## Proposed outcome

- After a row or column is inserted, the caret is in the first cell of the new row or the top cell of the new column. If a merged cell covers the start of the new row, the caret is in that cell, as in Word.
- After a column is deleted, the caret is in the top cell of the column that took its place, or of the new last column.
- Deleting a row or a table leaves the caret where it does today.
- Undo still brings the caret back to where it was before the edit, and redo to where the edit left it.
- A regression test covers this, and fails without the fix.

## Affected users and systems

- People who edit tables in the editor.

## Constraints

- Word selects the whole new row or column. Selecting it here is out of scope: the editor's selection runs from one place in the text to another, so it cannot hold one column of a table with several rows. A caret in the first new cell sends typing to the same place. Backspace differs: in Word it then removes the new row or column, and here undo does.
- If someone else deletes the column a person's caret is in, that person's caret also leaves the table. That is out of scope.
- The document and the format of shared sessions do not change.

## Open questions

None.
