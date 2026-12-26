# Table edit caret decisions

### D1 — The table command puts the caret where Word types next

Proposed: awaiting operator approval.

A column edit changes every row, so the editor redraws them all, and a caret in them moves past the table. Drawing less would keep the caret in its old cell. Word moves it on purpose, so the command that knows what was added or removed places it.

- **After a new row,** the caret goes to the cell that covers the start of the row. That is the row's first cell, or a cell merged down into the row.
- **After a new or deleted column,** it goes to the first cell that starts at that column, or nearest before it. That is a new cell, the column that took a deleted one's place, or the new last column.
- **After a deleted row or table,** the redraw already leaves the caret where Word does.

Word 16.115.3 for Mac was measured on 2026-12-26 with its Table menu. A letter was then typed through its scripting interface. The tables have three rows, `a1 b1 c1` to `a3 b3 c3`.

| Table | Edit | The letter in Word | Here |
| --- | --- | --- | --- |
| Plain | Insert a column beside `b2` or `c3` | In the new column's top cell | Same |
| Plain | Insert a row beside `b2` or `c3` | In the new row's first cell | Same |
| Plain | Delete the column of `a2`, `b2`, `c2` or `c3` | In `b1`, `c1`, `b1`, `b1` | Same |
| Plain | Delete the first, second or last row | In `a2`, `a3`, the text after the table | Same |
| `a2` merged down, or every cell of its row | Insert a row below `b2` | In `a2` | Same |
| `a2` merged down | Insert a row above `b3` | In `a2` | Same |
| `b2` merged down | Insert a row below `a2` | In the new row's first cell | Same |
| A title across the first row | Insert a column beside `b2` | In a new cell before the title | In the first new cell below the title |
| A title across the first row | Insert a column before `a2` or after `c2` | In a new cell beside the title | Same |
| A title across the first row | Delete the column of `b2` or `c2` | In `c2`, `b2` | Same |
| A title across the first row | Delete the column of `a2` | In `b2` | In the title |

The two differences under a title come from the edits and not from the caret. When a column is inserted inside the title's width, Word gives the title's row a new cell, and here the title gets wider. Word deletes the title with any column under it, and here the title stays, so it is the first cell that starts at the first column.

The caret does not follow Word's selection. Word selects the new row or column, so Backspace then removes it. Here undo does.

What would overturn this: a cell selection in the editor. The new row or column would then be selected, as in Word.
