# Thin double borders: decisions

Word 16.115 for Mac saved `fixtures/generated/table-styles.docx` and `fixtures/generated/table-layout.docx` as PDFs on 2026-12-04. The filled rectangles in each PDF's page content gave the widths below. The page was drawn in headless Chrome 158 by the demo.

### D1 — The page draws a double border's two lines itself

Proposed: awaiting operator approval.

A double border is a line, a gap and a line. Each part is as wide as the border's stated width, so the whole border is three times as wide. Word drew these:

| Border | Line | Gap | Line | Whole border |
| --- | --- | --- | --- | --- |
| Table D's last row, double, 4 eighths | 0.48pt | 0.48pt | 0.48pt | 1.44pt |
| Table-layout's "Own borders" top, double, 12 eighths | 1.44pt | 1.44pt | 1.44pt | 4.32pt |

Word rounds widths to 0.48pt, a 150th of an inch. A single border 4 eighths wide was 0.48pt in the same PDF.

The page draws the two lines as solid borders on either side of a box, and the gap as the box's own size. It no longer uses CSS `double`:

- Chrome drew a CSS `double` border 1.5pt wide as one line 2 pixels wide.
- Chrome draws any border less than a CSS pixel wide as one CSS pixel. At 2 device pixels per CSS pixel, a single border 4 eighths wide drew 2 device pixels wide.
- A gap less than a pixel can round to nothing, so each part is at least a CSS pixel, 0.75pt. Then each line of a double is as wide as a single border of the same width beside it, as in Word's PDF.

At the editor's default zoom, a double border of 4 eighths draws as two lines 1 pixel wide with a 1-pixel gap. On a screen with 2 device pixels per CSS pixel, each part is 2 device pixels. Word's 0.48pt would be 1.3 device pixels. Single borders differ from Word's in the same way.

Each line keeps running past the cell's corner by half the whole border, as before. Where the double ends at a thinner border on a table's outer edge, it shows about a pixel beyond that border. Word stops it at the border. A thick single border over a thin one does the same, so that is left to how corners join.

Word's screen drawing was not seen. The comparison is with Word's PDF, drawn at 96 dots per inch.

### D2 — Cell content does not move

Proposed: awaiting operator approval.

The proposed outcome says:

> The total width of a double border matches Word's, so the cell's content does not move.

The whole border stays three times the stated width, as before, so a double border is as wide as Word's. The layout does not use border widths, so drawing two lines moves nothing in the cell.

Word's layout does use them. In Word's PDF, each row of table D is 13.92pt below the one before, and the last row is 14.88pt below. That is the 13.44pt row plus the 0.48pt single border or the 1.44pt double border between them. The editor places every row 13.45pt below the one before, whatever its borders. That difference applies to every table border, not only doubles, so it is left to a separate issue.

## Verification

- `apps/demo/scripts/browser/border.mjs`, alone and in two shared tabs. It reads a column of screen pixels across each fixture's double border and counts the lines and the gap between them. A double of 4 eighths draws as 1, 1 and 1 pixels. A double of 12 eighths draws as 2, 2 and 2 pixels. Before the change, the double of 4 eighths drew as one line 2 pixels wide, and its 6 checks failed.
- The same check at 2 device pixels per CSS pixel, run once by emulating that screen before loading the page: 2, 2 and 2 device pixels for 4 eighths, and 4, 4 and 4 for 12 eighths. A single border of 4 eighths in table D measured 1 device pixel at 1 device pixel per CSS pixel, and 2 at 2.
