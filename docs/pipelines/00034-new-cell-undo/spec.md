# Undo decisions

### D1 — Undo puts back the selection from before the edit, and redo the one after it

ECMA-376 describes the file and says nothing about selections or undo. So this follows Word.

Word 16.115.3 for Mac was measured on 2026-12-25 and 2026-12-26. Typing, Enter, Backspace, Delete and bold were run with real key presses, in a paragraph. Enter was also pressed in a table cell, with the same result. Rows and columns were inserted and deleted from its Table menu. The header and prompt cases were run through its scripting interface. Positions count characters, and a paragraph break counts as one. The text is `Alpha` at 0 to 5 and `Bravo` at 6 to 11, and the table starts at 12.

| Edit | Before | After | Word, undo | Word, redo |
| --- | --- | --- | --- | --- |
| Type `xyz` | 8 | 11 | 8 | 11 |
| Type a paragraph break | 8 | 9 | 8 | 9 |
| Type a paragraph break over a selection | 7 to 9 | 8 | 7 to 9 | 8 |
| Backspace at the start of `Bravo` | 6 | 5 | 6 | 5 |
| Delete at the end of `Alpha` | 5 | 5 | 5 | 5 |
| With an empty paragraph at 6, Backspace at the start of `Bravo` | 7 | 6 | 7 | 6 |
| With an empty paragraph at 6, Delete in it | 6 | 6 | 6 | 6 |
| Delete across the two paragraphs | 3 to 8 | 3 | 3 to 8 | 3 |
| Bold | 7 to 9 | 7 to 9 | 7 to 9 | 7 to 9 |
| Insert a row below, from the first row | 14 | 25 to 28 | 14 | 25 to 28 |
| Insert a column to the right, from the first column | 14 | 18 to 19 | 14 | 18 to 19 |
| Delete the first of two rows | 14 | 12 | 14 | 12 |
| Delete the first column | 14 | 12 | 14 | 12 |

Moving the caret within the text before undo or redo changed nothing in Word, and changes nothing here. With the caret or a selection in a header, Word undoes and redoes a change in the body and leaves the header's caret or selection as it was. So does the editor.

The editor keeps its selection from before and after each change as the same tokens that hold a caret in a shared document. A token stays beside its text while other people edit, and finds the text again after this person's undo has brought it back.

**After someone else's edit, undo and redo give a caret and select nothing.** This holds for a change made before that edit arrived, wherever that edit was. Text that someone else deletes and puts back is new text, which a token does not find. A selection could then cover text that was not selected, and the next letter would replace it. Comparing the text does not settle it, because the same letters can stand side by side. When nobody else has edited, undo gives exactly the document the tokens were made in, so the selection is exact. The caret goes where the selection's moving end was, or after text that someone else added there. If that place is gone, the caret stays where the redraw leaves it and nothing stays selected, because an earlier undo may have selected it.

The engine knows nothing of selections. It says only how many changes it keeps for undo and for redo. The editor needs those counts because one undo can pass over several changes, when someone else's edits left nothing of them.

The selection cannot be worked out by comparing the document before and after instead. Delete at the end of a paragraph and Delete in the empty paragraph after it remove the same paragraph mark, but leave the caret in different paragraphs. Rows the editor adds are also stored out of document order.

What this does not settle:

- **Word was not measured with two people editing.** The caret after someone else's edit is a choice for safety.
- **Table edits leave the caret elsewhere than in Word.** Word selects a new row or column. Here the caret stays in its cell after a new row, and goes to the text after the table after a new column. After a column is deleted, Word puts the caret in the table's first cell, and here it goes to the text after the table. That is about the edit and not about undo, which brings the caret back to its cell in both. [Pipeline 00035](../00035-table-edit-caret/intent.md) has since moved the caret to the cell where typing goes in Word.
- **Word selects a content control's prompt whole.** It never puts a caret inside one, so its undo selects the whole prompt again. Here a caret can stand in a prompt. If the prompt fills a paragraph or a cell, a caret at its end comes back at its start. A prompt is not part of the text, so both ends are the same place. In both, what the person types next replaces the prompt.

What would overturn this: a measurement of Word, made with real keys, that shows another selection after undo or redo. Its scripting commands are not such a measurement where they differ from what a person does. For a paragraph break, the scripted redo puts the caret before the break. For a deleted row, the scripted undo selects the row.
