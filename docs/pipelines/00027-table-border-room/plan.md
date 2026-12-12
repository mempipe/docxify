# Table border room

- [x] Measure in Word how borders and margins combine.
- [x] Lay out cells with room for their borders, with layout tests from those measurements.
- [x] Measure rows whose cells have different margins and borders, and correct the layout to Word's rule for the row.
- [x] Add a fixture and a browser check that compares text positions with Word's.
- [x] Check the fixture against its own export from Word.
- [x] Match Word where only one cell states a border, for each border style, and where a page cuts a nested table.
- [x] Give each part of a table its outside border at a page break, as the operator asked on 2026-12-11.
- [x] Place tables across the page as Word does, as the operator asked on 2026-12-11 (#54).
- [x] Record the decisions, update the parity record, and run all checks.

## Verification

- `moon check --all`: 21 tasks passed, including the editor's 130 layout and session tests and the no-op export checks over 44 fixtures.
- The 56 new layout tests and the engine's tests of `own_borders`, `break_borders`, `header_border`, `middle_borders`, the compatibility mode and a table's indent failed before the changes they cover.
- `node apps/demo/scripts/check-browser.mjs`: every check passed, in 31 features. With the old layout, 114 of the first 124 `table_border_room` checks failed. With one line drawn for each border, its four checks of the lines failed. With page breaks ignored, its checks of the rows, places and borders on the last four pages failed. With the old placement, 148 of the 192 `table_position` checks failed.
- Every document probed in Word was opened in the editor. What differs is listed in D6, except that a style's row bands start one row later in five tables. That is not about borders, so it was left. Positions down the page are within 0.2 points of Word's elsewhere, once Word's own 1 point shift after a page break is taken out. That shift moves one row to the next page in four tables that fill a page exactly. The rows drawn on each page, and the borders at each break, match in the rest.
- Across the page, text in those probes is within 0.6 points of Word's in modes 14, 15 and unmarked, except in one table. Its indent names no width, which Word reads as zero. Real files are not expected to hold one, so it was left.
- `main` was built beside the branch to compare four fixtures that still differ from Word's print: `complex-mixed`, `table-cell-margins`, `python-docx` and `opc-RP009`. Their remaining differences are on `main` too, within half a point or larger there. The text in the table of `python-docx.docx`, which is marked 14, was 5.4 points right of Word's and now matches.
- The spec's table of fixtures was measured again on the final layout.
- A table of 3,000 rows and five columns, with one row on each page, took about 120 ms to lay out, against 77 ms before page breaks were changed. 3,000 rows under one merged cell, with five on each page, took 210 ms. The same with a repeated header row above took 157 ms, against 120 ms before merged rows could break. With a footnote in every tenth row under one merged cell and a repeated header, 1,500 rows took 64 ms and 3,000 took 122 ms, measured with the layout tests' fixed widths.
- `node apps/demo/scripts/compare-with-word.mjs` on the generated fixtures, before the last step of the build: `table-styles.docx` went from 359 to 365 of 365 lines, and no other fixture changed.

Not verified: Word for Windows. Of the real-world fixtures, only the two with a Word print on hand were compared.

## The related issues

- [#54](https://github.com/mempipe/docxify/issues/54): the rule is measured for modes 11, 12, 14, 15 and none, with stated indents, alignments and a first cell with its own margin (D5). Tables in cells are measured too, and a check compares positions with Word's.
- [#49](https://github.com/mempipe/docxify/issues/49): rows are as far apart as Word's for single and double borders, the effect of vertical borders is measured and followed (D2), and the fixture is compared by position.
- [#86](https://github.com/mempipe/docxify/issues/86): its three cases are in the fixture under "Level". Bottom margins, merged cells, and centred and bottom cells were measured too (D1).
