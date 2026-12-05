# Nested tables: decisions

Word was measured on 2026-12-05 by printing documents to PDF and reading each word's place with `pdftotext -bbox`. The editor's places were read from the demo in headless Chrome. The documents were made for this purpose, in Arial at 11 points, with a three-column outer table of 3000 twips per column and 108-twip cell margins. Each nested table is in the outer table's middle cell. Unless a case says otherwise, it has two columns of 1400 twips, an automatic width and single borders, and one row whose cells name their case. A one-line label paragraph comes before each outer table. These cases were printed:

- column widths, borders and cell margins, with the document marked for the current Word and without the mark;
- a nested table of three levels, a nested header row, and merged cells in a nested table;
- a nested table of 30 rows that crosses a page break, with a header row on the outer table and on the nested one;
- the paragraphs that can follow a nested table in its cell, listed in D1.

`fixtures/generated/table.docx` was printed too. In Word, the row that holds its nested table is 21.36 points from baseline to baseline. In the editor, that row is 21.45 points tall after D1, and was 42.9 before it.

The probe documents are not kept in the repository. They were built by a script in the scratch space of the session that measured them, and this section and D1 describe each case so it can be rebuilt.

## What matches

Each item names the check that covers it, if any.

- Where each nested cell's text starts, and its borders, in documents Word has saved. Nested tables are placed and drawn by the same rules as other tables. No check compares these places with Word's; #54 asks for one.
- A nested table that crosses a page break. Word and the editor both repeat the outer table's header rows on the next page and do not repeat the nested table's. The layout test "a nested table across a page break repeats the outer table's header rows, not its own, as Word does" covers it. In the probe, the editor breaks the page two nested rows later than Word, because the rows above are about 24 points shorter in the editor (#49).
- A merged cell in a nested table, and a third level of nesting. No check covers either.
- A cell that holds a nested table is as tall as Word makes it (D1). The layout tests on a cell's empty last paragraph and the `table` browser check cover it.

## What differs, and where it is filed

Each of these shows in nested tables, but none is about nesting:

- Word leaves about half a point more room per horizontal border in each row (#49). Each nested row adds to it.
- In a document not marked for the current Word, Word moves a top-level table left by its cell margin, and a nested table only with its cell (#54).
- Word sizes an automatically sized table's columns again when it opens the document: a column grows to fit a word, a table shrinks to fit its space, and cells with no widths fit their text (#55).
- When no table style sets cell margins, Word gives cells none. The engine gives them 108 twips (#56).

### D1 — A cell's empty last paragraph after a table takes no room

Proposed: awaiting operator approval.

Word ends a cell with a paragraph. A cell that holds a nested table therefore ends with a paragraph after that table, usually an empty one. The editor gave that paragraph a line of its own, so each such cell was about one line taller than in Word.

Word gives the cell's last paragraph no room when it is empty and directly follows a table, whatever its mark's size and its spacing. An empty paragraph keeps its line when another block follows it in the cell, or when it is not directly after a table. An empty paragraph after a top-level table keeps its line too.

Each case below is one row of the outer table, below a one-line label. The distance is from the label's baseline to the next label's baseline.

| Case | The middle cell holds | Word | Editor before | Editor after |
| --- | --- | --- | --- | --- |
| M | a nested table, then a line of text | 39.84 | 37.87 | 37.87 |
| N | a nested table, then two empty paragraphs | 52.56 | 50.49 | 50.49 |
| O | a nested table, then an empty paragraph whose mark is 24 points | 27.36 | 52.78 | 25.24 |
| P | a nested table, then an empty paragraph with 12 points before and after | 27.36 | 61.87 | 25.25 |
| Q | a line of text, a nested table, then an empty paragraph | 39.84 | 50.49 | 37.86 |
| S | a nested table, an empty paragraph, a nested table, then an empty paragraph | 53.76 | 63.11 | 50.49 |
| T | a nested table, an empty paragraph, then a line of text | 52.56 | 50.49 | 50.49 |
| U | a top-level table followed by an empty paragraph, as body text | 38.88 | 37.87 | 37.87 |

After the change, every case is about 2 points short of Word for each table in it. That is the border room in #49.

The rule applies only to a cell's blocks. A header, a footer and the body keep the paragraph's line.

"Empty" means the paragraph holds nothing to lay out. A paragraph whose only text is hidden counts as empty. A paragraph that shows a list number or bullet does not: its line keeps its room, as before this change, so the number is not drawn over what follows. Word was not measured for either case. Word could not be driven when the question came up.

### D2 — The hidden paragraph keeps its line, at the foot of the table

Proposed: awaiting operator approval.

The paragraph still holds a caret position, and a person can type into it. So the editor still lays its line out, at the foot of the table before it, but the line adds nothing to the cell's height.

The line reaches below the cell, over the row or the body line under it. So that a click there still reaches what the person sees, a click treats the hidden line as having no height. The paragraph is reached with the arrow keys, from the nested table above it. The `table` browser check clicks to the right of the body line below such a table and expects the caret in that body line.

When a taller cell beside it makes the row split across pages, the hidden line stays on the page with the table it follows.

A selection that covers the hidden paragraph is drawn over what lies under the cell. This is tolerated: it shows only while that paragraph is selected. Word's own caret place in that paragraph could not be measured.

## Deferred

- The four differences above, each in its issue.
