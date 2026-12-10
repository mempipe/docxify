# Table cell margin resolution

- [x] Measure Word in controlled fixed-width tables with named, implicit and missing styles, explicit margins and different compatibility modes.
- [x] Add regression cases reproducing the measured effective margin rules.
- [x] Correct the engine's margin resolution at the existing style cascade.
- [x] Compare the fixture against Word and update the parity record.
- [x] Verify the final browser suite.

## Verification

- Word 16.115.3 for Mac exported 23 controlled probe documents. D1 records the inputs, measurement method and results. Both marked mode 15 and unmarked files had the same effective margins. Other compatibility variants were not measured.
- `PATH="$HOME/.cargo/bin:$PATH" cargo run -q -p docx-engine --example make_fixtures` generated `table-cell-margins.docx` without changing other fixtures. The replica corpus now contains 41 fixtures, including the independently merged bullet-font-slot fixture.
- `PATH="$HOME/.cargo/bin:$PATH" cargo test -p docx-engine --test codec table_cell_margins`: all three tests failed before the fix and passed afterwards. They cover the twelve cells in the generated fixture, style variations with no/default/partial margins, and the existing unmarked nested-table fixture.
- `PATH="$HOME/.cargo/bin:$PATH" moon check --all`: 21 tasks passed, including the engine's 239 codec tests, the editor's 75 tests, and the engine/replica corpus checks. No-op export checks remain unchanged.
- `node apps/demo/scripts/compare-with-word.mjs generated/table-cell-margins.docx`: one page in both Word and Chrome, 24 of 24 lines matched in order.
- Visual and geometric comparison of the generated fixture: Word's border and text intervals agree with the intended margins for all twelve cells. Chrome's rendered cell and text bounding rectangles differ from the expected left and right padding by at most 0.02pt. The comparison is of padding, not exact glyph metrics or vertical line heights. The captures are in the local ignored `target/word-compare` directory: `generated--table-cell-margins-word-1.png` and `table-cell-margins-chrome.png`.
- The browser regression test `table_cell_margins` passed all 26 checks in local and shared sessions. The existing `border` check initially failed on unpadded cells because it sampled two pixels left of their text, outside the border. It now samples whitespace to the right of the text within the cells, and all 48 checks pass. Border rendering itself was not changed.
- `node apps/demo/scripts/check-browser.mjs`: all 2,501 checks across 29 browser features passed before rebasing onto main at `b1a714e`, including table, nested tables, borders, styles, and the new margin fixture.
- After rebasing onto `b1a714e`, `moon check --all` passed all 21 tasks (41 fixtures through WASM). The six browser features `table_cell_margins table nested_tables border symbol_bullets list` passed 362 checks. The Word text comparison for the table-margin fixture still matched all 24 lines.
