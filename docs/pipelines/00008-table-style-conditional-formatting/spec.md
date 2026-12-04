# A table style's conditional formatting

The decisions below were settled in Word 16.109.1 for Mac. Word opened `fixtures/generated/table-styles.docx` and saved it as a PDF, and its pages were read at 80 to 400 dots per inch. Tables A to F use Word's own definitions of five built-in styles, which Word saved after they were applied to a table. Tables J to Q use probe styles that give each part a different fill or text format.

### D1 — Which parts a cell takes

A table's `w:tblLook` turns on the header row, the last row, the first and last columns, banded rows and banded columns.

- Attributes such as `w:firstRow` state the options. A look with only `w:val` states them as Word's bitmask.
- A table with no `w:tblLook` takes Word's default options: the header row, the first column and banded rows. Table H, with no look, matched table A, with Word's default look.
- The header row is every row at the top marked as a header row (`w:tblHeader`), or the first row when none is. In table I, both header rows took the header row's fill and text, and banding started at the third row.
- The first and last columns are the cells that start at the grid's first column and end at its last.
- Banded rows count from the first row after the header rows, and stop before the last row, when those options are on. Groups of `w:tblStyleRowBandSize` rows, one by default, alternate between `band1Horz` and `band2Horz`. Banded columns work the same way between the first and last columns. Every built-in style read uses bands of one. In probe documents with bands of two, Word alternated rows and columns in pairs, and banding still started after the header row and stopped before the last row (#36).
- A band applies across the other direction's edges. In table L, the column bands set the header row's and last row's text, and the row bands set the first and last columns' text. Table F, with banded columns only, started banding at the first column.
- A corner cell takes its part only when both of its options are on. In table M, with the header row and the last column on, the top-right cell took `neCell` and the top-left cell did not take `nwCell`.
- The top corners belong to every header row. In table Q, with two header rows, both rows' end cells took `nwCell` and `neCell`, and the third row's end cells took the first and last columns. Word saved the fixture as a PDF on 2026-12-04 (#39).

### D2 — The order in which parts apply

Later parts override earlier ones:

1. The whole table.
2. Banded rows.
3. Banded columns.
4. The first column, then the last column.
5. The header row, then the last row.
6. The corner cells.

In table J, the header row and the last row kept their fills across the first and last columns, and those columns kept theirs over the bands. Column bands covered row bands. In table K, each corner cell kept its own fill.

A row in the header row is not also the last row, and a column that is the first column is not also the last column. In table N, a single row with every option on took only the header row's fill. In table O, the single row's end cells took the top corners, not the bottom ones. In table P, a single column with the first and last columns on took only the first column's fill. Probe documents showed the same for text: the last row's italic and the last column's bold were not applied there (#36). With only the last row or the last column on, that part applies.

The parts set the same toggle property without cancelling each other. Grid Table 4's header row and first column both set bold, and Word drew that corner cell bold.

### D3 — A part's borders apply to its area

A part's `w:tcBorders` describe the area the part covers. Its top, bottom, left and right borders apply to the area's outside edges, and its `w:insideH` and `w:insideV` to the edges between the area's cells. The header row of Grid Table 4 states `w:insideV` as `nil`, and Word drew no lines between its header cells.

The area of a row part is its rows across the whole table. The area of a column part is its columns down the whole table. A corner's area is its cell.

### D4 — Where two cells' borders meet, one wins

Word's rule for conflicting cell borders settles the edge. Microsoft documents it in [MS-OE376, section 2.4.63](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oe376/23213ddc-942c-4535-bda0-7f9b12d8596a). Each cell's border on that side comes from its own `w:tcBorders`, then its style parts', then the table's `w:tblBorders`. Then:

1. A border that draws nothing, `nil` or `none`, gives way to the other cell's border.
2. The heavier border wins. Its weight is its width in eighths of a point times its style's number in the OOXML border list. Single is 1, thick 2, double 3, and dotDash 8 up to inset 27. Dotted and dashed weigh 1 at any width.
3. At equal weight, the style later in the list wins. The list runs single, thick, double, dotted, dashed, and so on. Word drew double 4 over single 12, thick 6 over single 12, double 4 over thick 6, `triple` 9 over `dotDotDash` 10, and dotted 24 over single 1. So the later style wins even when it is the wider border. MS-OE376's "higher on this precedence list" means further down it.
4. At the same style, the darker colour wins, by R + B + 2G, then B + 2G, then G.
5. Otherwise the border of the cell earlier in reading order wins.

Both cells report the winning border when they share the whole side. A side across several cells keeps the cell's own border, as the top of a cell merged across two columns does. Each of those cells settles its part of the edge with it. The page draws both, so such an edge can show two lines where Word draws one. Settling each part of a merged edge separately would need the page to draw a side in parts.

In table E, Grid Table 1 Light's header row states a bottom border 12 eighths wide. Word drew it in full over the table's 4-eighths inside border below. In table D, List Table 3's first column removes its right border, and the column band beside it states a left border. Word drew the band's border. In `table-layout.docx`, the cell "Own borders" states a `nil` bottom, and Word drew the table's inside border below it. Probe documents in Word checked these from either cell, on 2026-12-03 (#36):

- Dotted and dashed borders 24 eighths wide lost to single 8.
- `triple` 2 beat single 16, and `dotDash` 2 beat single 12.
- At equal weight and style, red beat blue, magenta beat green, and `000A28` beat `001E00`.

The weights of the other styles, from `thinThickSmallGap` on, follow MS-OE376 and were not seen in Word. Nor were merged edges.

### D5 — What a part formats

A part's cell fill, cell borders, paragraph formatting and run formatting are applied. Its table properties (`w:tblPr`), row properties (`w:trPr`), cell margins and vertical alignment are not. None of the five built-in styles read uses them. They wait for a document that does.

`w:cnfStyle`, which Word writes on cells and paragraphs to record their parts, is not read. Word worked the parts out from `w:tblLook` for the fixture, which has no `w:cnfStyle`.
