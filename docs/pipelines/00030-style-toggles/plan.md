# Style toggles

- [x] Reproduce the hidden run and cover all three levels, document defaults, direct formatting and export.
- [x] Combine the resolved levels in the engine. Other properties keep their existing precedence.
- [x] Check the editor and the repository.
- [x] Match Word when a toggle is on by default and verify both default settings.

## Verification

Before D2, the regression test failed when the character style turned off hidden text. `cargo test -p docx-engine --test codec -- toggles_ last_default table_styles_format_the_parts` passed all six checks, including the header and first column overlap in table A of `table-styles.docx`.

A Node 26.13.1 check opened a temporary DOCX in the built WebAssembly module and passed the body through the editor's Blocks and LineBreaker. A run hidden at both paragraph and character levels appeared. Runs hidden only by a paragraph style, by a parent and child paragraph style, or by direct formatting stayed hidden.

With Rust 1.100.0 from rustup, `moon check --all` passed 23 tasks. `node apps/demo/scripts/check-browser.mjs hidden format style style_in_effect link table_cell_margins` passed 556 checks in Chrome across both style pipelines.

## Word interoperability

On 2026-12-13, `node apps/demo/scripts/compare-with-word.mjs` compared the editor with Word 16.115.3 for Mac. The script scores lines. A separate check compared the visible text, bold and italic from `pdftohtml -xml -zoom 1 -stdout -i` on Word's PDFs with the WebAssembly inspection. Local inputs and PDFs are under `target/word-compare/interop98--*` and `target/word-compare/verify98--*`.

With no document default, Word and the editor agreed on bold and italic for a parent and child paragraph style, two and three style levels, and direct on and off. Both showed text hidden by both a paragraph and a character style.

To test bold and hidden text, independently vary the paragraph and character settings between omitted, off and on. Give each pair two runs. Force the second visible by direct formatting to read its bold value. Keep paragraph marks visible. The counts below apply separately to each property.

| Document default | Matches on `main` (`2a3fda5`) | Matches under §17.7.3 (`0a16e96`) | Matches with D2 |
| --- | --- | --- | --- |
| Omitted | 7 of 9 | 9 of 9 | 9 of 9 |
| On | 7 of 9 | 5 of 9 | 9 of 9 |

With the default on, Word turned the property off when exactly one of the two styles specified off. The [interoperability exception](spec.md) preserves this behavior. With bold and italic on by default, all 27 combinations of table, paragraph and character settings also matched Word for both properties.

With caps, small caps or single strike enabled by default, all nine paragraph and character combinations matched Word for each property. For caps and small caps, check the case and font size in Word's PDF. For strike, check the line positions with `pdftocairo -svg`. The line scorer matched only four of nine small caps labels because it compares the editor's lowercase source text with the uppercase glyphs extracted from the PDF. The editor applies small caps through CSS.

On 2026-12-16 a further comparison covered the default paragraph style inside tables. The six `interop98--tbl-default-*` inputs vary the document default between omitted and on. They vary what the default paragraph style states between omitted, off and on. Each holds table styles that state bold and italic for the whole table or for the first row. Cell paragraphs omit the style, name the default style, or name another paragraph style. Bold and italic from `pdftohtml` on Word's PDFs were compared with `effective_run_props` from a temporary test. Word matched the engine on all 300 paragraphs. `main` (`2a3fda5`) matched 260. Word combines the default paragraph style with the table style like any other paragraph style.

`interop98--wrong-type.docx` showed that Word applies nothing when `w:rStyle` names a paragraph style or `w:pStyle` names a character style.

`interop98--based-on.docx` gives a paragraph, a character and a table style each a `w:basedOn` to a bold and italic style of both other types. Word applied none of the six parents. Three controls with a parent of the same type came out bold and italic. A run whose character style is based on its own paragraph's style kept that paragraph style's bold and italic. `effective_run_props` matched Word on all eleven paragraphs.

`interop98--tbl-wrong-type.docx` holds tables whose `w:tblStyle` names a bold and italic paragraph style or character style. Word applied nothing from either to the cells. A cell paragraph in that same paragraph style stayed bold and italic. `effective_run_props` matched Word on all six paragraphs.

`interop98--tbl-wrong-type-props.docx` gives a paragraph, a character and a table style the same centered alignment, left cell margin and cell fill. Each is named by one table. Word applied all three properties from the table style and none from the other two.

## Separate layout differences

- In the three-level check, Word moved the final two of 27 lines to page two. The editor kept them on page one. Removing all bold and italic settings reproduced the same difference. With the editor's fixed measurer, both `2a3fda5` and the updated engine produced one page.
- Word joins two paragraphs when the first paragraph mark is hidden. A two-paragraph probe with only `w:pPr/w:rPr/w:vanish` on the first mark printed as one line in Word. The editor gave two lines on both `2a3fda5` and `0a16e96`. Setting only that mark to visible gave two lines in both applications.
