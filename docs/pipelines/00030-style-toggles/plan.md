# Style toggles

- [x] Reproduce the hidden run and cover all three levels, document defaults, direct formatting and export.
- [x] Combine the resolved levels in the engine. Other properties keep their existing precedence.
- [x] Check the editor and the repository.

## Verification

Both new toggle tests failed before the change. `cargo test -p docx-engine --test codec -- toggles_ last_default table_styles_format_the_parts` passed all five checks, including the header and first column overlap in table A of `table-styles.docx`.

A Node 26.13.1 check opened a temporary DOCX in the built WebAssembly module and passed the body through the editor's Blocks and LineBreaker. A run hidden at both paragraph and character levels appeared. Runs hidden only by a paragraph style, by a parent and child paragraph style, or by direct formatting stayed hidden.

With Rust 1.100.0 from rustup, `moon check --all` passed 23 tasks. `node apps/demo/scripts/check-browser.mjs hidden format style style_in_effect link table_cell_margins` passed 556 checks in Chrome across both style pipelines.

## Word interoperability

On 2026-12-13, `node apps/demo/scripts/compare-with-word.mjs` compared the editor at `0a16e96` with Word 16.115.3 for Mac. The comparison scores lines. For formatting, compare `pdftohtml -xml -zoom 1 -stdout -i` on Word's PDF with the effective run properties. The local inputs and PDFs are under `target/word-compare/verify98--*`.

With no document default, Word and the editor agreed on bold and italic for a parent and child paragraph style, two and three style levels, and direct on and off. Both showed text hidden by both a paragraph and a character style.

To test bold and hidden text, independently vary the paragraph and character settings between omitted, off and on. Give each pair two runs. Force the second visible by direct formatting to read its bold value. Keep paragraph marks visible. The counts below apply separately to each property.

| Document default | Matches with Word on `main` (`2a3fda5`) | Matches on `0a16e96` |
| --- | --- | --- |
| Omitted | 7 of 9 | 9 of 9 |
| On | 7 of 9 | 5 of 9 |

With the default on, Word turned the property off when exactly one style specified off. [D1](spec.md) keeps it on under §17.7.3. For example, with hidden text on by default and a character style setting `w:vanish w:val="0"`, Word and `main` show the text. This branch hides it. None of the 44 fixtures enables either document default.

Separately, Word joins two paragraphs when the first paragraph mark is hidden. A two-paragraph probe with only `w:pPr/w:rPr/w:vanish` on the first mark printed as one line in Word. Both engine versions gave the unchanged editor two lines. Setting only that mark to visible gave two lines in both applications.
