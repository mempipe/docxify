# Table border room

- [x] Measure in Word how borders and equal margins combine, for single cells, shared borders, mixed widths, fixed heights, merged cells and page breaks.
- [x] Lay out cells with room for their borders, with layout tests from those measurements.
- [x] Add a fixture and a browser check that compares text positions with Word's.
- [ ] Measure rows whose cells have different margins and borders. `table-layout.docx` shows that Word gives a row one top inset: the largest sum of border and margin in any one cell. The layout adds the row's widest border to each cell's own margin, which puts one cell 4 points too low.
- [ ] Correct the layout to that rule.
- [ ] Check the fixture against its own export from Word.
- [ ] Record the decisions, update the parity record, and run all checks.

A row can only clear its horizontal borders if it makes room for them. That is also what #49 asks for, so this work covers it. The row's top inset is the rule #86 asks for.
