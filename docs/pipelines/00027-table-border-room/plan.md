# Table border room

- [x] Measure in Word how borders and margins combine.
- [x] Lay out cells with room for their borders, with layout tests from those measurements.
- [x] Measure rows whose cells have different margins and borders, and correct the layout to Word's rule for the row.
- [x] Add a fixture and a browser check that compares text positions with Word's.
- [x] Check the fixture against its own export from Word.
- [x] Record the decisions, update the parity record, and run all checks.

## Verification

- `moon check --all`: 21 tasks passed, including the editor's 89 layout and session tests and the no-op export checks over 42 fixtures.
- The 14 new layout tests failed before the change they cover.
- `node apps/demo/scripts/check-browser.mjs`: every check passed, in 30 features. With the old layout, 114 of the first 124 `table_border_room` checks failed.
- The Word probes were opened in the editor. Baselines were within 0.2 points of Word's in the even-margin and page-break probes, apart from triple and thin-thick borders (D3). The long tables broke at the same rows. Side positions were within 0.4 points once the table's own place (D3) is taken out.
- `node apps/demo/scripts/compare-with-word.mjs` on the generated fixtures: `table-styles.docx` went from 359 to 365 of 365 lines, and no other fixture changed.

Not verified: Word for Windows, and the real-world fixtures' positions.
