# Table cell margin resolution

- [x] Measure Word in controlled fixed-width tables with named, implicit and missing styles, explicit margins and different compatibility modes.
- [x] Add regression cases reproducing the measured effective margin rules.
- [x] Correct the engine's margin resolution at the existing style cascade.
- [x] Compare the fixture against Word and update the parity record.
- [x] Verify the final browser suite.

## Verification

- Word 16.115.3 for Mac exported 23 controlled probe documents plus three independent review probes. D1 records the inputs, measurement method and results. Both marked mode 15 and unmarked files had the same effective margins. Other compatibility variants were not measured.
- `PATH="$HOME/.cargo/bin:$PATH" cargo run -q -p docx-engine --example make_fixtures` generated `table-cell-margins.docx` without changing other fixtures. The replica corpus contains 41 fixtures.
- `PATH="$HOME/.cargo/bin:$PATH" cargo test -p docx-engine --test codec table_cell_margins`: four tests passed. They cover the twelve cells in the generated fixture, absent or partial defaults, a non-table style reference, and the existing unmarked table fixture. The original three tests failed before the fix. The non-table reference test fails if the fallback is restricted to missing references.
- `PATH="$HOME/.cargo/bin:$PATH" moon check --all`: 21 tasks passed, including the engine's 240 codec tests, the editor's 75 tests, and the engine/replica corpus checks. No-op export checks remain unchanged.
- `node apps/demo/scripts/compare-with-word.mjs generated/table-cell-margins.docx`: one page in both Word and Chrome, 24 of 24 lines matched in order.
- Visual and geometric comparison of the generated fixture: Word's border and text intervals agree with the intended margins for all twelve cells. Chrome's rendered cell and text bounding rectangles differ from the expected left and right padding by at most 0.02pt. The comparison is of padding, not exact glyph metrics or vertical line heights. The captures are in the local ignored `target/word-compare` directory: `generated--table-cell-margins-word-1.png` and `table-cell-margins-chrome.png`.
- `node apps/demo/scripts/check-browser.mjs table_cell_margins table nested_tables border symbol_bullets list`: 362 checks passed, including the margin fixture's 26 local and shared session checks and the border fixture's 48 checks. The border probe samples inside unpadded cells. Border rendering itself is unchanged.
