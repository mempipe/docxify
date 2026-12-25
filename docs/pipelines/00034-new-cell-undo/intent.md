---
status: in-progress
---

# Undo can crash in a new table cell, and can leave the caret in the wrong place

## Problem

### The crash

[Issue #106](https://github.com/mempipe/docxify/issues/106) lists a crash as its most serious item. These ordinary edits cause it, in a plain table:

1. Insert a table row or column.
2. Press Enter in one of its new, empty cells.
3. Join the two paragraphs again.
4. Undo.

The engine then panics with "a parent lists its children" instead of showing the two paragraphs. It also happens when text was typed in the cell first. The published editor, 0.3.1, has the same code.

### The caret

After undo or redo, the caret can jump to the next paragraph or table cell. What the person types next then goes there. For example, press Enter in the middle of a paragraph, undo, then type.

It happens in any paragraph, after undoing or redoing an Enter, a join, or a deletion across two paragraphs. Most of these cases also happen in 0.3.1. #105 fixed some and made one worse: two empty paragraphs joined, then undone.

Word 16.115.3 for Mac puts the caret back where the edit was made.

## Proposed outcome

The crash:

- After these steps, the cell shows its two paragraphs again, and the document can still be edited, saved, undone and redone.
- What is shown matches a fresh export after every step.
- This holds for an inserted row and an inserted column, with and without text in the cell.
- A regression test covers it, and fails without the fix.

The caret:

- After undo, the selection is where it was before the edit. After redo, it is where the edit left it. Word does the same. If someone else has edited the document since, undo and redo place a caret there and select nothing.
- This holds for typing, Enter, joining paragraphs, and deleting or typing over a selection, in body text and in table cells. It also holds for inserting and removing table rows and columns.
- A caret someone else has in a shared document still stays beside its text.
- A regression test covers it, and fails without the fix.

## Affected users and systems

- People who edit tables in the editor.
- Programs that edit documents through the engine's replica.

## Constraints

- The other five items in #106 are out of scope. They stay open there.
- The format of shared sessions does not change.

## Open questions

None.
