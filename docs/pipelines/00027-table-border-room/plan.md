# Table border room

- [x] Measure in Word how borders and margins combine.
- [x] Lay out cells with room for their borders, with layout tests from those measurements.
- [x] Measure rows whose cells have different margins and borders, and correct the layout to Word's rule for the row.
- [x] Add a fixture and a browser check that compares text positions with Word's.
- [x] Check the fixture against its own export from Word.
- [x] Match Word where only one cell states a border, for each border style, and where a page cuts a nested table.
- [x] Give each part of a table its outside border at a page break, as the operator asked on 2026-12-11.
- [x] Record the decisions, update the parity record, and run all checks.

## Verification

- `moon check --all`: 21 tasks passed, including the editor's 95 layout and session tests and the no-op export checks over 42 fixtures.
- The 20 new layout tests and the engine's tests of `own_borders` and `break_borders` failed before the changes they cover.
- `node apps/demo/scripts/check-browser.mjs`: every check passed, in 30 features. With the old layout, 114 of the first 124 `table_border_room` checks failed. With one line drawn for each border, its four checks of the lines failed. With page breaks ignored, its checks of the rows, places and borders on the last four pages failed.
- The sixteen Word probes were opened in the editor. What differs is listed in D5, except that a style's row bands start one row later in five tables. That is not about borders, so it was left. Positions down the page are within 0.2 points of Word's elsewhere, once Word's own 1 point shift after a page break is taken out. That shift moves one row to the next page in two probes that fill a page exactly. The rows drawn on each page, and the borders at each break, match in the rest.
- The spec's table of fixtures was measured again on the final layout.
- A table of 3,000 rows and five columns, with one row on each page, took about 120 ms to lay out, against 77 ms before page breaks were changed.
- `node apps/demo/scripts/compare-with-word.mjs` on the generated fixtures, before the last step of the build: `table-styles.docx` went from 359 to 365 of 365 lines, and no other fixture changed.

Not verified: Word for Windows, and the real-world fixtures' positions.

## The related issues

- [#49](https://github.com/mempipe/docxify/issues/49): rows are as far apart as Word's for single and double borders, the effect of vertical borders is measured and followed (D2), and the fixture is compared by position.
- [#86](https://github.com/mempipe/docxify/issues/86): its three cases are in the fixture under "Level". Bottom margins, merged cells, and centred and bottom cells were measured too (D1).
