# Plan

The engine's inspection already resolves each cell's fill and borders, and each run's and paragraph's formatting, from the table style. The page draws what the inspection reports. So the work is in the engine, and the page needs no change.

## Steps

1. Read the parts. Each table style's `w:tblStylePr` parts and band sizes, and each table's `w:tblLook`. (`import.rs`, `ir.rs`)
2. Work out a cell's parts, in D2's order, from where the cell sits. (`inspect.rs`)
3. Apply the parts' paragraph and run formatting in the table style's layer.
4. Apply the parts' fills, and their borders by area (D3).
5. Settle shared edges between neighbouring cells (D4). Inspection works out each table once, so its cost stays linear in the table's rows.
6. Update `docs/parity.md` and the demo's README.

## Verification

| Check | Covers | Result |
| --- | --- | --- |
| Word's PDF of `table-styles.docx` | D1 to D4 | Read before building. The spec records what Word drew. |
| `cargo test -p docx-engine --test codec table_style` | Each decision on the fixture's tables A to Q, and bands of two | Passes. The main test failed on the engine before the change, again on the engine before tables N to P's rule, and again before table Q's (#39). |
| `cargo test -p docx-engine --test codec table` | D4 on `table-layout.docx`: a `nil` bottom gives way to the border below, and a top across two cells keeps its own border | Passes. Both failed on the engine before the D4 rule changed. |
| `cargo test -p docx-engine --lib inspect::tests` | D4's ranking: dotted and dashed weights, and equal-weight ties won by the later style from either cell | Passes. The tie test fails when the earlier style wins. |
| The release `inspect` example on one table of 5 columns, timed as the median of three runs | Inspection stays linear in a table's rows | 5,000 rows: 138 ms plain and 169 ms in Grid Table 4, against 128 ms and 160 ms on `main`. Before inspection worked out each table once, the branch took 1,459 ms and 1,133 ms. |
| `moon check --all` | Format, lint, every crate's tests, the fixture through the WebAssembly module, and the editor | All 21 tasks pass |
| The demo's pages beside Word's PDF | The drawn result | Tables A to Q match Word in fills, text and borders, compared by eye in headless Chrome |

## Seen but not changed

Each is tracked: #33, #34 and #35 for what the page draws, and #36 for the rest of the deferred limits.

- Word draws text in the automatic colour white on a dark fill, as in the probe tables' last rows. The page draws it black. Word's built-in styles state white for their dark parts, so they are not affected. (#33)
- A double border 4 eighths wide is drawn as one line at screen scale, where Word draws two thin lines. That is the page's border drawing, not the style's. (#35)
- An edge across a merged cell can show two lines where Word draws one, as D4 records. (#34)
