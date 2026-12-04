# Thin double borders: decisions

Word 16.115 for Mac saved `fixtures/generated/table-styles.docx`, `table-layout.docx` and `double-borders.docx` as PDFs on 2026-12-04. The filled rectangles in each PDF's page content gave the widths below. The page was drawn in headless Chrome 158 by the demo.

### D1 — The page draws a double border's two lines itself, in whole pixels

Proposed: awaiting operator approval.

A double border is a line, a gap and a line, and the three parts are equal. Each is the border's stated width, which Word rounds to its own steps. Word drew these:

| Border | Each part in Word's PDF | Each part at 96 dpi |
| --- | --- | --- |
| Table D's last row in table-styles, 4 eighths | 0.48pt | 0.64 px |
| `double-borders.docx`, 4 eighths | 0.48pt | 0.64 px |
| `double-borders.docx`, 8 eighths | 0.96pt | 1.28 px |
| `double-borders.docx`, 11 eighths | 1.2pt | 1.6 px |
| `double-borders.docx`, 16 eighths | 1.92pt | 2.56 px |
| "Own borders" top in table-layout, 12 eighths | 1.44pt | 1.92 px |

A single border 4 eighths wide was 0.48pt in the same PDF.

The page draws the two lines as solid borders on either side of a box, and the gap as the box's own size. Each part is the stated width rounded to whole CSS pixels, and at least one pixel. So at the editor's default zoom, 4 and 8 eighths draw as 1, 1 and 1 pixels. 11 and 12 eighths draw as 2, 2 and 2, and 16 eighths as 3, 3 and 3. The page no longer uses CSS `double`:

- Chrome drew a CSS `double` border 1.5pt wide as one line 2 pixels wide.
- A gap less than a pixel can round to nothing, so each part is at least a pixel.
- A part that is not a whole number of pixels can round unequally. Chrome rounds each border and the box between them separately. Before the rounding, an 11-eighth double drew as 1, 1 and 1 pixels, and a 16-eighth double as 2, 3 and 2. Rounding each part first keeps the three equal, as Word draws them.
- Edge boxes are `content-box`. A host page that resets every box to `border-box` would otherwise let the two borders cover the gap.

Each line keeps running past the cell's corner by half the whole border, as before. Where the double ends at a thinner border on a table's outer edge, it shows about a pixel beyond that border. Word stops it at the border. A thick single border over a thin one does the same, so that is left to how corners join.

Limits:

- Word's screen drawing was not seen. The comparison is with Word's PDF, at 96 dots per inch.
- On a screen with 2 device pixels per CSS pixel, each part is a whole number of CSS pixels, so 2 device pixels or more. Word's 0.48pt would be 1.3 device pixels. Single borders differ from Word's in the same way.
- At zoom levels that are not a whole number of device pixels per CSS pixel, a thin double can still blur into one line. Whether it does depends on where the edge falls on the page. With 1.1 device pixels per CSS pixel, the 4-eighth double in `double-borders.docx` drew as one band 4 device pixels wide. With 0.9, its 4- and 8-eighth doubles drew as one band 3 device pixels wide. Table D's did not, at either ratio. At 1.25, 1.5 and 2, every double checked showed two lines. Drawing parts in whole device pixels would need the page to read the device pixel ratio and repaint when it changes.

### D2 — How wide a double border is, and why cell content does not move

Proposed: awaiting operator approval.

The proposed outcome says:

> The total width of a double border matches Word's, so the cell's content does not move.

The whole border is three parts, each the stated width rounded to whole pixels. Word does not round the stated width: its parts look like the stated width floored to steps of 0.24pt. So the two can differ by a pixel per part. Each part matched Word's part rounded to the nearest pixel at 4, 8, 10, 11, 12 and 16 eighths. At 9 eighths, Word drew 0.96pt parts, 1 pixel each, and the page draws 2 pixels. Word gave 1.68pt parts for 15 eighths and 2.4pt for 21, so the page's parts are a pixel wider there too. The difference is at most a pixel per part. The thinnest doubles cannot match more closely: two lines and a gap need at least 3 pixels. Word's whole 4-eighth double is 1.44pt, 1.92 pixels at 96 dpi. The page draws it 3 pixels wide, 2.25pt. Before this change, it drew 2 pixels, 1.5pt, as one line. Where the two outcomes conflict, this decision chooses two visible lines.

Cell content does not move. The layout does not read border widths, so drawing the border wider or narrower moves nothing in the cell.

Word's layout does use them. In Word's PDF, each row of table D is 13.92pt below the one before, and the last row is 14.88pt below. That is the 13.44pt row plus the 0.48pt single border or the 1.44pt double border between them. The editor places every row 13.45pt below the one before, whatever its borders. That difference applies to every table border, not only doubles, so it is left to #49.

## Verification

- `apps/demo/scripts/browser/border.mjs`, alone and in two shared tabs. It reads a column of screen pixels across each double border in three fixtures and counts the lines and the gap between them. It expects three equal parts, each the stated width rounded to whole pixels: 1, 1 and 1 for 4 and 8 eighths, 2, 2 and 2 for 11 and 12, and 3, 3 and 3 for 16. In the single tab, it checks again after adding a `border-box` reset to the page. 48 checks pass.
- The same check failed before each fix:
  - With CSS `double`, the 4-eighth double drew as one line 2 pixels wide.
  - With unrounded parts, the 11-eighth double drew as 1, 1 and 1, and the 16-eighth double as 2, 3 and 2. Under the reset, every double drew as one line.
- The same check at 2 device pixels per CSS pixel, run once by emulating that screen before loading the page: every check passed. A single border of 4 eighths in table D measured 1 device pixel at 1 device pixel per CSS pixel, and 2 at 2.
- The same check at 1.1, 1.25, 1.5 and 0.9 device pixels per CSS pixel, run once: the "two lines" checks gave the results in D1's limits.
- Word's PDFs of `table-layout.docx` with its double changed to 8, 9, 10, 11, 15 and 21 eighths gave parts of 0.96, 0.96, 1.2, 1.2, 1.68 and 2.4pt. Only the double's `w:sz` was changed.
