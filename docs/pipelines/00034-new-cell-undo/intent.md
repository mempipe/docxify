---
status: in-progress
---

# Undoing a join in a new table cell crashes the engine

## Problem

[Issue #106](https://github.com/mempipe/docxify/issues/106) lists a crash as its most serious item. These ordinary edits cause it, in a plain table:

1. Insert a table row or column.
2. Press Enter in one of its new, empty cells.
3. Join the two paragraphs again.
4. Undo.

The engine then panics with "a parent lists its children" instead of showing the two paragraphs. It also happens when text was typed in the cell first. The published editor, 0.3.1, has the same code.

## Proposed outcome

- After these steps, the cell shows its two paragraphs again, and the document can still be edited, saved, undone and redone.
- What is shown matches a fresh export after every step.
- This holds for an inserted row and an inserted column, with and without text in the cell.
- A regression test covers it, and fails without the fix.

## Affected users and systems

- People who edit tables in the editor.
- Programs that edit documents through the engine's replica.

## Constraints

- The other five items in #106 are out of scope. They stay open there.
- The format of shared sessions does not change.

## Open questions

None.
