# Undo decisions

### D1 — After undo or redo, the caret goes to where the change ends in the text

ECMA-376 describes the file and says nothing about carets or undo. So this follows Word where it can.

Word 16.115.3 for Mac was measured on 2026-12-25, through its scripting interface, in a paragraph and in a table cell. Positions count characters from the start of the word `Alpha`, and a paragraph break counts as one.

| Edit | Word, undo | Word, redo | docxify, undo | docxify, redo |
| --- | --- | --- | --- | --- |
| Type `xyz` at 2 | 2 | 5 | 2 | 5 |
| Enter at 0, 2 or 5 | where Enter was pressed | the same place | where Enter was pressed | after the break |
| Join the paragraphs of a split at 2 | 3, after the break | 2 | 3 | 2 |
| Join two paragraphs, the second one empty | after the break | before it | after the break | before it |
| Delete 1 to 4 | 1 to 4 selected | 1 | 4 | 1 |
| Type `xyz` over 1 to 4 | 1 to 4 selected | 4 | 4 | 4 |

The caret already went to where the change ended. The end was taken from the blocks the redraw replaced. A split or a join replaces whole paragraphs, so the end fell between two blocks, and the caret took the next one. Now the end is found by comparing the text before and after. When the change still ends between two blocks, the caret goes to the end of the first, or to the start of the second when there is no first in the same container.

Two differences from Word are accepted:

- **Word selects restored text again.** Here the caret goes to its end. A selection would need the place of each edit kept beside the undo history.
- **Word puts the caret before a break that redo brings back.** Here it goes after it, where it was when Enter was pressed.

When equal characters or empty paragraphs stand side by side, the text cannot tell which of them changed. The caret then goes to the last one it could be.

What would overturn this: a need for the exact selection from before an edit. That calls for storing it with each undo step.
