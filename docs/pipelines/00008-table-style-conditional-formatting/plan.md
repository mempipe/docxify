# Plan

The engine's inspection already resolves each cell's fill and borders, and each run's and paragraph's formatting, from the table style. The page draws what the inspection reports. So the work is in the engine, and the page needs no change.

## Steps

1. Read the parts. Each table style's `w:tblStylePr` parts and band sizes, and each table's `w:tblLook`. (`import.rs`, `ir.rs`)
2. Work out a cell's parts, in D2's order, from where the cell sits. (`inspect.rs`)
3. Apply the parts' paragraph and run formatting in the table style's layer.
4. Apply the parts' fills, and their borders by area (D3).
5. Settle shared edges between neighbouring cells (D4).
6. Update `docs/parity.md` and the demo's README.

## Verification

| Check | Covers | Status |
| --- | --- | --- |
| Word's PDF of `table-styles.docx` | D1 to D4 | Read before building; see the spec |
| `cargo test -p docx-engine` | Each decision on the fixture's tables | |
| `moon check --all` | The fixture through the WebAssembly module, and the editor | |
| The demo's page beside Word's PDF | The drawn result | |
