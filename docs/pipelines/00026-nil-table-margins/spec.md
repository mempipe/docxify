# Nil table margin decisions

### D1 — A nil edge is zero in every `w:tblCellMar`, and unstated in `w:tcMar`

Proposed: awaiting operator approval.

The issue measured a nil edge in a table's own properties. Word treats one in a table style's `w:tblCellMar` the same way, so the rule covers both. Only `w:tcMar` on a cell leaves a nil edge to inherit.

The zero is an ordinary stated margin. A later layer can override it, and it overrides the layers below. The exception for the built-in Normal Table in 00025 D1 still applies, because Word ignores the margins saved in that style.

## Word measurements

Word 16.115.3 for Mac, compatibility mode 15, on 2026-12-11. The probe used the styles and fixed-width 3000-twip cells of `fixtures/generated/table-cell-margins.docx`. Unless stated, each table inherits left/right margins of 160/240 twips. The PDF was measured as 00025 D1 describes, at 288 dpi. Text flush with an edge measures within about 0.4pt of the border center.

| Nil edge | Word's margins in twips |
| --- | --- |
| Table, left | 0/240 |
| Table, right | 160/0 |
| Table, left, with `w:w="300"`, with no `w:w`, or written as `w:start` | 0/240 |
| Cell, left, with `w:w` of 0 or 300 | 160/240 |
| Table and cell, left | 0/240 |
| Cell left, over a table left of 80 | 80/240 |
| Table left, under a cell left of 100 | 100/240 |
| Table style, left | 0/240 |
| Table style, right | 160/0 |
| Table style left, under a table left of 80 | 80/240 |
| Style based on Normal Table, left | 0/108 |

Top and bottom follow the same rule. Over inherited top and bottom margins of 200 twips, nil edges on the table or its style removed both, and nil edges on the cell kept both.
