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

Two differences from Word are accepted:

- **Word selects restored text again.** Here the caret goes to its end. A selection would need the place of each edit kept beside the undo history.
- **Word puts the caret before a break that redo brings back.** Here it goes after it, where it was when Enter was pressed.

What would overturn this: a need for the exact selection from before an edit. That calls for storing it with each undo step.

### D2 — The engine says where the change ends

Proposed: awaiting operator approval.

The editor used to work out the end from the blocks a redraw replaced. A split or a join replaces whole paragraphs, so the caret went on to the next one. Comparing the drawn text instead is not enough. Between two unchanged paragraphs, a break after the first reads the same as a break before the second. A list shows this, because its numbering makes the engine draw the whole story again.

The shared flow can tell the two apart, because each paragraph mark in it has a name. So after undo or redo the engine compares the flow before and after, and gives the end as a place in the view. The editor puts the caret there. It no longer follows changes through a redraw, so the caret does not depend on how much was drawn again.

- A tracked deletion counts as a change of content, because it takes text off the page.
- An undo that changes only formatting, a style or a control changes no content, so the caret stays.
- Among equal characters side by side, the caret goes to the last one it could be.
- **One more difference from Word:** after someone removes an empty paragraph with Backspace from the start of the next one, undo puts the caret in the empty paragraph, and redo puts it at the end of the paragraph before. Word 16.115.3 puts it back at the start of the next one both times. The flow only shows that an empty paragraph went, and not from which side.

What would overturn this: the same as for D1.
