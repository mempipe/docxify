# Nil table margin decisions

### D1 — Read a margin edge without a twip width as Word does

The operator chose Word's full rule on 2026-12-11. It depends on where the edge is stated:

| Edge | `w:tblCellMar` on a table or its style | `w:tcMar` on a cell |
| --- | --- | --- |
| States no `w:w`, whatever its type | zero | zero |
| States `w:w` with type `nil`, `auto` or `pct` | zero | inherits |
| States `w:w` in twips | that width | that width |

[Issue #83](https://github.com/mempipe/docxify/issues/83) asked for nil edges on tables only, and for cells to keep inheriting. Word's handling of cells turned out to depend on `w:w`, and its handling of tables covers the other types too. One rule for each layer is simpler than an exception for nil.

The zero is an ordinary stated margin. A later layer can override it, and it overrides the layers below. The exception for the built-in Normal Table in 00025 D1 still applies, because Word ignores the margins saved in that style.

Two related cases stay as they were:

- Margins in a row's `w:tblPrEx` are not read. Word applies them.
- A `w:w` that is not a whole number is not read as a width. The edge then follows its type: a twip or untyped edge inherits, and so does any such edge on a cell, while another type on a table or its style is zero. Word reads `10pt` as 10 points even on a nil edge, and a twip width of `100.5` as 100.

## Word measurements

Word 16.115.3 for Mac, compatibility mode 15, on 2026-12-11. The probes used the styles and fixed-width 3000-twip cells of `fixtures/generated/table-cell-margins.docx`. Each table inherits left/right margins of 160/240 twips unless stated. The PDF was measured as 00025 D1 describes, at 288 dpi. Text flush with an edge measures within about 0.4pt of the border center.

| Left edge | On the table | On its style | On the cell |
| --- | --- | --- | --- |
| nil, `w:w` of 0 | 0 | 0 | 160 |
| nil, `w:w` of 300 | 0 | 0 | 160 |
| nil, no `w:w` | 0 | 0 | 0 |
| auto, `w:w` of 0 | 0 | 0 | 160 |
| pct, `w:w` of 300 | 0 | 0 | 160 |
| auto, no `w:w` | 0 | 0 | 0 |
| pct, no `w:w` | 0 | 0 | 0 |
| dxa, no `w:w` | 0 | 0 | 0 |
| neither attribute | 0 | 0 | 0 |

The style results for nil with a `w:w` of 300, and for auto and pct without one, come from independent review probes. The right edge kept 240 in every row. Further cases:

- A right edge follows the same rule, and so does an edge written as `w:start`.
- A nil edge on a table under a cell left of 100 gave 100. A nil style edge under a table left of 80 gave 80.
- Over a table left of 80, a cell's nil edge gave 80 with a `w:w` and 0 without one.
- A nil left edge in a style based on Normal Table gave 0/108.
- Over inherited top and bottom margins of 200, nil edges on the table or its style removed both. On the cell they kept both with a `w:w`, and removed both without one.
