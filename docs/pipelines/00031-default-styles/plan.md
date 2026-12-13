# Default style selection

- [x] Test declaration order, explicit references and the default character style a generated link inherits.
- [x] Select the default per type at import.
- [x] Check the repository.

## Verification

Both new default style tests failed before the change. `cargo test -p docx-engine --test codec -- toggles_ last_default table_styles_format_the_parts` passed all five checks. The link test checks the live document and the reopened export.

In a copy of `fixtures/generated/table-cell-margins.docx`, default paragraph styles APara and ZPara set left indents of 240 and 960 twips. Default table styles ATable and ZTable set left cell margins of 240 and 960 twips. Each A style preceded its Z counterpart. The first paragraph and first table omitted style references. Word 16.115.3 for Mac reported 48 pt for both via AppleScript. Explicit A and Z references gave 12 and 48 pt respectively. Before the change, docxify chose 12 pt for both implicit references.

The built WebAssembly module in Node 26.13.1 reported only the last default per type in both orders, including AChar and ZChar. Both indent and margin followed the order. The [shared checks](../00030-style-toggles/plan.md) cover the editor and the repository.

Word's PDF export stalled. The reversed order was checked in the engine only. The [earlier Word probes](../00025-table-cell-margins/spec.md) also chose the last table default with IDs on either side of the first in sort order. Word's default character style selection was not verified.
