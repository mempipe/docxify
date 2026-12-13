# Default style selection

- [x] Test declaration order, explicit references and the default character style a generated link inherits.
- [x] Select the default per type at import.
- [x] Check the repository.

## Verification

Both new default style tests failed before the change. `cargo test -p docx-engine --test codec -- toggles_ last_default table_styles_format_the_parts` passed all five checks. The link test checks the live document and the reopened export.

## Word interoperability

The [Word comparison](../00030-style-toggles/plan.md#word-interoperability) used copies of `fixtures/generated/table-cell-margins.docx` with the style declarations in both orders. APara and ZPara set left indents of 240 and 960 twips. ATable and ZTable set left cell margins of the same widths. The first paragraph and table omitted style references.

Word and docxify chose 48 pt for both when Z came last and 12 pt when A came last. With a 72 pt left margin, the text started 120 and 84 pt from the page edge respectively. Word saved explicit references to the winning paragraph and table styles. Explicit A and Z references kept their widths.

The WebAssembly module reported only the last default per type. In separate link probes, AChar set bold and ZChar italic. Word rendered a link created by `DocxReplica` in italic with Z last and bold with A last. Unstyled text stayed plain. This verifies the exported link's explicit inheritance. In the original order probes with red and blue character styles, Word saved its own Default Paragraph Font as the default in both orders. Which base Word itself would pick for a new link remains unknown.
