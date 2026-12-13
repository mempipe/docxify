# Style toggles

- [x] Reproduce the hidden run and cover all three levels, document defaults, direct formatting and export.
- [x] Combine the resolved levels in the engine. Other properties keep their existing precedence.
- [x] Check the editor and the repository.

## Verification

Both new toggle tests failed before the change. `cargo test -p docx-engine --test codec -- toggles_ last_default table_styles_format_the_parts` passed all five checks, including the header and first column overlap in table A of `table-styles.docx`.

A Node 26.13.1 check opened a temporary DOCX in the built WebAssembly module and passed the body through the editor's Blocks and LineBreaker. A run hidden at both paragraph and character levels appeared. Runs hidden only by a paragraph style, by a parent and child paragraph style, or by direct formatting stayed hidden.

With Rust 1.100.0 from rustup, `moon check --all` passed 23 tasks. `node apps/demo/scripts/check-browser.mjs hidden format style style_in_effect link table_cell_margins` passed 556 checks in Chrome across both style pipelines.

Word's PDF export stalled during the default-style comparison. The cross-level toggle example remains unverified in Word.
