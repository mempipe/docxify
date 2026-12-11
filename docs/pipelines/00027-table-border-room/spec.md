# Table border room decisions

Word measurements are from Word 16.115.3 for Mac on 2026-12-11. [How Word was measured](#how-word-was-measured) describes the probes.

### D1 — Rows make room for their borders, and a row's cells share one top and one bottom margin

Proposed: awaiting operator approval.

A cell's text can only clear a horizontal border if the row makes room for it. So this covers what [#49](https://github.com/mempipe/docxify/issues/49) asks for. Word's rule for that room is also the rule [#86](https://github.com/mempipe/docxify/issues/86) asks for. Adding the widest border to each cell's own margin was tried first. It put one cell of `table-layout.docx` 4 points too low.

The layout follows Word:

- **Between rows.** Each boundary between rows, and the table's top and bottom, takes room as thick as its widest border. A thinner border on the same boundary is drawn at the top of that room, and the cell below fills the rest.
- **Top of a row.** The text of every cell starts at the same height: the most that any one cell's top border and top margin take together.
- **Bottom of a row.** The most that any one cell's bottom border and bottom margin take together is left below the row's tallest text. The border is the last thing in it.
- **Vertical alignment.** Centred and bottom cells are placed in the room between those two, whatever their own margins.
- **Row heights.** An exact height includes the border above the row and its top margin, but not its bottom margin. A minimum height applies to the text's room alone.
- **Page breaks.** Each part of a table has a whole border above and below it. The one below must fit on the page too.
- **Merged cells.** A cell merged down has its margins in every row it covers. Word writes them on each of its parts.

### D2 — Side borders and margins do not add up

Proposed: awaiting operator approval.

Word centres a side border on the cell's edge, so half of it is inside the cell. The text starts at the larger of the left margin and half the left border. The line is narrower than the cell by the larger of two sums: both margins, or both half borders.

The two sums matter when the sides differ. With a wide right border, no right margin and a left margin, Word lets right-aligned text reach over the border. The editor does the same, so that lines break where Word breaks them.

### D3 — What stays different from Word

Proposed: awaiting operator approval.

- **Where the table sits.** In a document marked for the current Word, Word moves the table right by half of its first row's left border. In others it moves the table left until the text meets the margin. Both depend on the compatibility mode, which is #54's subject. A nested table's thick left border therefore still overlaps the outer cell's.
- **Borders of more than two lines, or of unequal lines.** Word gives a triple border five times its stated width. The editor draws these as one line, and gives them one line's room.
- **A border that only the left cell states.** Word starts the next cell's text over that border's half. The editor keeps the text clear.
- **A merged cell whose parts state different margins.** The editor knows only the first part's. Word does not write such files itself.
- **A nested table cut by a page break.** The part above the break has no room of its own for its last border. The border is drawn over the outer cell's bottom edge.

## How Word was measured

Each probe is a set of fixed-width tables between lines of Arial 10 at an exact 14 points, so the distance between baselines is the room Word adds. Word saved each as a PDF. The text's origins and the borders' rectangles were read from it with PyMuPDF. Word places these to about a quarter of a point.

The probes varied:

- border widths from 0 to 18 points against margins from 0 to 10 points, the same on every side and different on each;
- borders shared by cells, stated by one cell or both, and of different widths along one boundary;
- double, triple, thin-thick and dashed borders;
- exact and minimum row heights, with text at the top, centre and bottom;
- merged cells, nested tables, a repeated header row, and a row split across pages.

The even-margin and uneven-row probes were repeated in a document not marked for the current Word, and the first also in mode 14. The room was the same. The uneven sides, page breaks and nested tables were measured in mode 15 only.

`fixtures/generated/table-border-room.docx` holds the representative cases. The `table_border_room` browser check compares each line with Word's print of it, to within half a point.

| Fixture | Furthest line from Word's height on the page, before | After |
| --- | --- | --- |
| `table-styles.docx` | 125.2pt | 0.6pt |
| `double-borders.docx` | 14.5pt | 0.2pt |
| `table-layout.docx` | 8.0pt | 0.1pt |
| `nested-tables.docx` | 5.9pt | 0.4pt |
