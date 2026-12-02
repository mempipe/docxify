# A table style's conditional formatting

The decisions below were settled in Word 16.109.1 for Mac. Word opened `fixtures/generated/table-styles.docx` and saved it as a PDF, and its pages were read at 80 to 400 dots per inch. Tables A to F use Word's own definitions of five built-in styles, which Word saved after they were applied to a table. Tables J to M use probe styles that give each part a different fill or text format.

### D1 — Which parts a cell takes

Proposed: awaiting operator approval.

A table's `w:tblLook` turns on the header row, the last row, the first and last columns, banded rows and banded columns.

- Attributes such as `w:firstRow` state the options. A look with only `w:val` states them as Word's bitmask.
- A table with no `w:tblLook` takes Word's default options: the header row, the first column and banded rows. Table H, with no look, matched table A, with Word's default look.
- The header row is every row at the top marked as a header row (`w:tblHeader`), or the first row when none is. In table I, both header rows took the header row's fill and text, and banding started at the third row.
- The first and last columns are the cells that start at the grid's first column and end at its last.
- Banded rows count from the first row after the header rows, and stop before the last row, when those options are on. Groups of `w:tblStyleRowBandSize` rows, one by default, alternate between `band1Horz` and `band2Horz`. Banded columns work the same way between the first and last columns. Every style read uses bands of one, so larger bands follow the OOXML definition and were not checked in Word.
- A band applies across the other direction's edges. In table L, the column bands set the header row's and last row's text, and the row bands set the first and last columns' text. Table F, with banded columns only, started banding at the first column.
- A corner cell takes its part only when both of its options are on. In table M, with the header row and the last column on, the top-right cell took `neCell` and the top-left cell did not take `nwCell`.

### D2 — The order in which parts apply

Proposed: awaiting operator approval.

Later parts override earlier ones:

1. The whole table.
2. Banded rows.
3. Banded columns.
4. The first column, then the last column.
5. The header row, then the last row.
6. The corner cells.

In table J, the header row and the last row kept their fills across the first and last columns, and those columns kept theirs over the bands. Column bands covered row bands. In table K, each corner cell kept its own fill. A table of one row or one column, where the header and last parts overlap, was not checked.

The parts set the same toggle property without cancelling each other. Grid Table 4's header row and first column both set bold, and Word drew that corner cell bold.

### D3 — A part's borders apply to its area

Proposed: awaiting operator approval.

A part's `w:tcBorders` describe the area the part covers. Its top, bottom, left and right borders apply to the area's outside edges, and its `w:insideH` and `w:insideV` to the edges between the area's cells. The header row of Grid Table 4 states `w:insideV` as `nil`, and Word drew no lines between its header cells.

The area of a row part is its rows across the whole table. The area of a column part is its columns down the whole table. A corner's area is its cell.

### D4 — Where two cells' borders meet, one wins

Proposed: awaiting operator approval.

Each cell reports the same border for the edge it shares with its neighbour.

- A border a cell states for itself wins over a border from the table's `w:tblBorders`. A cell's own `w:tcBorders` and a style part's borders are both stated for the cell. This keeps a cell's `nil` bottom from being drawn over by the table's inside border below it, as before.
- When both cells state the edge, the heavier border wins. Its weight is its width in eighths of a point times its style's number in the OOXML border list: single is 1, thick 2, double 3. A drawn border beats `nil`.
- At equal weight, the darker colour wins, by the OOXML rule's brightness R + B + 2G.

In table E, Grid Table 1 Light's header row states a bottom border 12 eighths wide. Word drew it in full over the table's 4-eighths inside border below. In table D, List Table 3's first column removes its right border, and the column band beside it states a left border. Word drew the band's border. The equal-weight rule is the OOXML rule and was not seen in Word.

### D5 — What a part formats

Proposed: awaiting operator approval.

A part's cell fill, cell borders, paragraph formatting and run formatting are applied. Its table properties (`w:tblPr`), row properties (`w:trPr`), cell margins and vertical alignment are not. None of the five built-in styles read uses them. They wait for a document that does.

`w:cnfStyle`, which Word writes on cells and paragraphs to record their parts, is not read. Word worked the parts out from `w:tblLook` for the fixture, which has no `w:cnfStyle`.
