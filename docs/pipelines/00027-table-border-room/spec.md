# Table border room decisions

Word measurements are from Word 16.115.3 for Mac on 2026-12-11. [How Word was measured](#how-word-was-measured) describes the probes.

### D1 — Rows make room for their borders, and a row's cells share one top and one bottom margin

A cell's text can only clear a horizontal border if the row makes room for it. So this covers what [#49](https://github.com/mempipe/docxify/issues/49) asks for. Word's rule for that room is also the rule [#86](https://github.com/mempipe/docxify/issues/86) asks for. Adding the widest border to each cell's own margin was tried first. It put one cell of `table-layout.docx` 4 points too low.

The layout follows Word:

- **Between rows.** Each boundary between rows, and the table's top and bottom, takes room as thick as the widest border any cell there states, even if another is drawn. A thinner border on the same boundary is drawn at the top of that room, and the cell below fills the rest.
- **Top of a row.** The text of every cell starts at the same height: the most that any one cell's top border and top margin take together.
- **Bottom of a row.** The most that any one cell's bottom border and bottom margin take together is left below the row's tallest text. The border is the last thing in it.
- **Vertical alignment.** Centred and bottom cells are placed in the room between those two, whatever their own margins.
- **Row heights.** An exact height includes the border above the row and its top margin, but not its bottom margin. A minimum height applies to the text's room alone.
- **Page breaks.** Each part of a table has a whole border above and below it, as D4 describes. The one below must fit on the page too.
- **Merged cells.** A cell merged down has its margins in every row it covers. Word writes them on each of its parts.
- **Whose border counts.** Where two cells meet, Word draws the stronger border. Strength depends on the style as well as the width, so a 0.75 point triple border is drawn over a 6 point single one. The top and bottom of a row count only the border each cell states itself. So a margin below a border that only the cell above states overlaps that border instead of adding to it.

The engine settled each shared border and reported only the result. It now also reports the borders a cell states itself, as `own_borders`.

### D2 — Side borders and margins do not add up

Word centres a side border on the cell's edge, so half of it is inside the cell. The text starts at the larger of the left margin and half the left border. The line is narrower than the cell by the larger of two sums: both margins, or both half borders.

The two sums matter when the sides differ. With a wide right border, no right margin and a left margin, Word lets right-aligned text reach over the border. The editor does the same, so that lines break where Word breaks them.

The text's start counts only the left border the cell states itself. The line's width counts the borders drawn. So where only the cell before states a thick border, the next cell's text starts over it, as in Word.

### D3 — Each border style has Word's lines and Word's room

Word draws many styles as several lines. The stated width `w` is the width of one of them. From the top or left, on every side of a cell, the lines and the gaps between them are:

| Style | Parts, in points |
| --- | --- |
| `double`, `triple` | 3 or 5 parts of `w` |
| `thinThickSmallGap` | `w`, 0.75, 0.75 |
| `thickThinSmallGap` | 0.75, 0.75, `w` |
| `thinThickThinSmallGap` | 0.75, 0.75, `w`, 0.75, 0.75 |
| `thinThickMediumGap` | `w`, `w`/2, `w`/2 |
| `thickThinMediumGap` | `w`/2, `w`/2, `w` |
| `thinThickThinMediumGap` | `w`/2, `w`/2, `w`, `w`/2, `w`/2 |
| `thinThickLargeGap` | 1.5, `w`, 0.75 |
| `thickThinLargeGap` | 0.75, `w`, 1.5 |
| `thinThickThinLargeGap` | 0.75, `w`, 1.5, `w`, 0.75 |
| `wave`, `dashDotStroked` | 3 in all, whatever `w` is |
| `doubleWave` | 5.25 in all, whatever `w` is |
| `threeDEmboss`, `threeDEngrave` | `w` + 1.5 in all, or `w` + 3 from 3 points |

The other styles are one line `w` wide. The layout and the page read the same table. The page rounds each part to whole pixels, and draws none thinner than one, as 00012 D1 decided for double borders. So a compound border whose parts are under 0.75 points is drawn wider than its room, and can touch the text beside it.

### D4 — A page break gives each part of a table its outside border

Where a page break cuts a table, the row above it has the bottom border it would have as the table's last row. The row below has the top border it would have as the first. That is the cell's own border if it states one, then the table style's for that part, then the table's outside border. The row on the other side of the break adds nothing. The same holds for the two parts of a split row, and for a table inside a cell.

That border's width counts toward what fits on the page. So a row can move to the next page where a thick outside border does not fit, or stay where there is none.

A repeated header and the row below it are not neighbours in the table:

- The stronger of the header's bottom border and the row's top border is drawn where they meet. The header's wins a tie. Where the row has no cell, the header keeps its own.
- In a document marked 15, the row keeps the room it has below the row it follows in the table. A thick border of the header therefore covers the top of that row, as in Word. The rest of a split row has the room of the outside border instead.
- In an older document, the row has the room of the wider border it and the header state, split or not.

A merged cell that a break cuts between its first and last rows has the borders of a middle row there. Word writes a merged cell's top border on its first part only, and its bottom border on its last part only. So the middle has neither: it has the table's or the style's border. Below a repeated header it has the stronger of that and the header's. In an older document it adds no room of its own below the header.

An exact row height does not change at a break. It still counts the border the row has inside the table.

The engine reports these borders as `break_borders`, the one below a repeated header as `header_border`, and a merged cell's middle ones as `middle_borders`. The layout holds back each row until it knows whether the next one follows on the same page.

These of Word's rules decide where the break falls:

- **Rows of a table in a cell.** Word splits them across pages as it splits any row, however deep the table is. A row set not to split moves whole.
- **Header rows.** In a document marked 15, the header rows go to the next page unless the first row below them, or one line of it if it can split, fits with them. This holds for a table in a cell too. Where every row is a header row, the table goes to the next page whole if it fits there. An older document leaves them behind, and does not repeat header rows that are together taller than a page.
- **A header cell merged into the rows below.** A document marked 15 repeats all the rows the cell covers. Where those rows are together taller than a page, it starts them on a new page, breaks between them, and does not repeat them. An older document repeats only the rows set as headers, with as much of the merged text as fits in them, and breaks between the others. It leaves the header off a page where the rest of that text goes on.
- **Splitting a header row.** Word splits one only where it has to. In a document marked 15, it has to where the row is taller than a page, or where a table in a cell starts at the page's top. In an older document it never does.
- **Where a row can split.** Word splits a row only where its minimum height fits on the page and each of its cells has something above the break. Otherwise the row moves whole. In a document not marked 15, the minimum height does not count for a row that is the first thing in its cell. Each part of a split row keeps the whole minimum height, but the first part takes no more than its page has left.
- **Rows joined by a merged cell.** Word breaks between any two of them, and inside one that can split, as if they were not joined. None of the merged cell's text needs to be above the break. Between two rows, its text fills the room its rows have above the break. Inside a row, its text stops where the tallest of the cells that end in that row stops. A merged cell that itself ends in the row goes on to the page's foot. In an older document, a nested row at the start of a merged cell runs off the page if it cannot split, and the outer row does not wait for it.
- **Footnotes.** A break leaves room at the page's foot for the footnotes of the rows above it, not for those of the rest of the row or rows that go on below it.
- **Aligned text.** Text that goes on from the page before starts at the top of its cell, also where the cell centres its text or puts it at the bottom. So does the cut text of a merged cell in a repeated header of an older document.
- **Wrapped paragraphs.** In a document marked 15, a paragraph's widow and orphan control counts inside a cell as it does in the text: a break leaves no line of it alone. Where a page cannot hold two lines of the paragraph, it does not count. An older document ignores it there.
- **The space between paragraphs.** At a break between two paragraphs in a cell, the space after the first stays above the break, and has to fit there. If the second asks for more space before it, the difference goes below the break.
- **A nested row with room for its text but not its height.** Word ends it at the page's foot and puts what follows in the cell on the next page. It does so to the first row in a cell: at a page's top, and in an older document anywhere. Where nothing follows but an empty paragraph, an older document draws nothing more of the outer row, and one marked 15 draws the rest of it.
- **A nested row below its own header, at a page's top.** In a document marked 15, Word splits it there even if it is set not to split, where its minimum height fits. Otherwise the row goes to the next page and leaves the header behind.
- **A row set not to split that is taller than a page.** Word splits it in a document marked 15, and with it any such row of a table inside it. It lets the row run off the page in an older document.
- **Where a repeated header is left off.** A document marked 15 repeats no header on a page where the row, or the rest of it, can neither fit nor start below the header. If the table ends on such a page, Word starts the text after it on the next page. The editor starts it below the table instead, so as not to leave a gap. The gap is never taller than the header.
- **A row that can neither fit nor start below a repeated header, in an older document.** Word keeps the header and lets the row run off the page whole.

The editor differs from Word in these rare cases. No text is lost in any of them.

- On a page where Word left the header off, it also splits a later row set not to split, if that row could neither fit nor start below the header. The editor moves that row whole, as its setting asks.
- In an older document, Word ignores the minimum height of a cell's first row one table deep. The editor ignores it at any depth, so a row two tables deep can end at the page's foot where Word moves it.
- In an older document, a nested row that misses fitting by less than its table's bottom border moves whole in Word. The editor splits it.
- In a document marked 15, a row below a nested header can hold a third table, with a header of its own above a row that does not fit. Word moves the whole row. The editor leaves that inner header behind.
- Where a page break splits a row of a table inside a centred or bottom-aligned cell, Word starts that table at the cell's top. The editor aligns it in the room left above the break, up to 13 points lower.
- In an older document, a repeated header has room for only part of a line of the text of a cell merged below it. Word draws that line cut off, and the editor leaves it out.

### D5 — A table sits where Word puts it, by the document's compatibility mode

The operator moved [#54](https://github.com/mempipe/docxify/issues/54) into this pipeline on 2026-12-11.

ECMA-376 says that a table's indent goes before its leading edge. It does not say where the table's border or text then lies. Word changed that in Word 2013. A document asks for the new layout with a `compatibilityMode` of 15 or more. Word lays out a document marked 14, 12 or 11 the same way as one with no mark.

| Alignment | Marked 15 | Older, or not marked |
| --- | --- | --- |
| Left | Right by half the first row's left border, from the indent | The first row's text starts at the indent. The table moves left by its first cell's left margin, or half its left border if that is larger |
| Left, with no indent stated | The same, from the column's edge | Not moved |
| Centre | Right by a quarter of the first row's left border, and left by a quarter of its right border | Not moved |
| Right | Left by half the first row's right border | Each row moves right by its own first cell's left margin |

Word ignores the indent of a centred or right-aligned table.

A table that states no indent takes one from its style, or from the document's default table style, as 00025 D1 decided for cell margins. The style named Normal Table counts as an indent of zero, whatever its saved definition says. Word writes that style into its own files, so most tables have an indent of zero. "No indent stated" applies only where none of these gives one.

A table inside a cell moves as in a document marked 15 when it is left-aligned, whatever the mode. When it is right-aligned in an older document, it is not moved.

The engine now reports the document's `compatibility_mode`, with 12 for none. A setting without Word's own `w:uri` does not count, and the last of several does, as in Word. The engine reports a table's indent only when the table or a style gives one.

### D6 — What stays different from Word

The operator moved these to their own issues on 2026-12-11.

- **How waves, bevels and some dashes look.** Waves and slanted strokes are drawn straight, bevels are drawn flat, and every dash pattern as plain dashes. They take Word's room. [#90](https://github.com/mempipe/docxify/issues/90)
- **Corners.** Word joins the lines of two borders at a corner. The editor lets them cross, as it already did for double borders. [#91](https://github.com/mempipe/docxify/issues/91)
- **A merged cell whose parts state different margins or borders.** The editor knows the first part's margins and top border, and the last part's bottom border. It takes the middle parts' borders from the table, as Word writes them. Word puts the same margins on every part, and the outside borders only on the first and last parts. Another program might write other borders or margins on a middle part. [#92](https://github.com/mempipe/docxify/issues/92)

## How Word was measured

Each probe is a set of fixed-width tables between lines of Arial 10 at an exact 14 points, so the distance between baselines is the room Word adds. Word saved each as a PDF. The text's origins and the borders' rectangles were read from it with PyMuPDF. Word places these to about a quarter of a point.

The probes varied:

- border widths from 0 to 18 points against margins from 0 to 10 points, the same on every side and different on each;
- borders shared by cells, stated by one cell or both, and of different widths along one boundary;
- all 25 of Word's line styles for tables, at five widths, and six of them at eight more;
- borders that only one of two cells states, or that each states differently, on each side;
- exact and minimum row heights, with text at the top, centre and bottom;
- merged cells, nested tables, a repeated header row, and a row split across pages;
- the place across the page of 77 tables, inside cells and not, with different indents, alignments, margins and borders. 22 of them were measured with no mark and with modes 11, 12, 14 and 15, 35 with no mark, 14 and 15, and 20 with no mark and 15;
- page breaks in 38 tables whose outside, inside, style and own borders differ, with and without a repeated header;
- 14 pairs of cells where the wider border is not the one drawn, and six tables where a repeated header and the row below it state different borders;
- the indent of eight tables that state one, or take one from a style, under seven default table styles;
- seven centred tables whose side borders differ;
- header rows at the foot of a page, above a first row that fits, splits or does neither;
- rows of a nested table at a page's foot, up to three tables deep, set to split and not to, with and without borders;
- header rows of a nested table at a page's foot, up to two tables deep;
- rows at a page's foot with a minimum height, or with a cell whose first line does not fit, in a nested table and not;
- rows below a repeated header that fit only without it, or that run over up to three pages;
- nested rows whose height does not fit at a page's top or foot, alone in their cell and not, with minimum and exact heights;
- 40 tables of wrapped text, and rows whose paragraph of two lines or more meets a page's foot, with widow control and without;
- paragraphs in a cell with different space before and after, at a page's foot;
- 16 tables with a merged cell at a page's foot, with short and tall text in it, and rows under it that can split and cannot;
- 209 tables with a row that splits beside a merged cell that ends in that row or goes on, most of them over starting heights a point or two apart;
- 29 tables whose header row holds a cell merged into the rows below it, and 25 where those rows are taller than a page;
- tables whose rows are all header rows, and nested rows below their own tall header, set to split and not to.

The even-margin and uneven-row probes were repeated in a document not marked for the current Word, and the first also in mode 14. The room was the same. The last 14 probes above were measured both marked 15 and not. The uneven sides and the other page breaks were measured in mode 15 only.

Then 1,350 random tables were compared, about half marked 15 and the rest 14. They mix row heights, rows set not to split, headers, borders and tables in cells. In 1,323 of them every line is on Word's page, within 1.3 points of its place. About half of the other 27 are the row described above that Word splits against its setting. The rest are rare combinations of these rules, most with header rows or minimum heights near a page tall. The paragraphs in these tables have one line each. The 40 tables of wrapped text were compared apart, and every page break in them is Word's where the lines wrap alike. So were 1,510 more random tables, with wrapped text, spaced paragraphs, merged cells and merged header cells, some with rows up to 50 lines. All but seven of those match line for line.

`fixtures/generated/table-border-room.docx` holds the representative cases. The `table_border_room` browser check compares each line with Word's print of it, to within half a point. It also checks the lines of two border styles, where each table breaks, and the borders above and below two of the broken tables on each page.

`table-position.docx` and `table-position-unmarked.docx` hold the same tables, marked 15 and not marked. The `table_position` check compares where each cell's text starts with Word's print, to within half a point.

| Fixture | Furthest line from Word's height on the page, before | After |
| --- | --- | --- |
| `table-styles.docx` | 125.2pt | 0.6pt |
| `double-borders.docx` | 14.5pt | 0.2pt |
| `table-layout.docx` | 8.0pt | 0.1pt |
| `nested-tables.docx` | 5.9pt | 0.4pt |
