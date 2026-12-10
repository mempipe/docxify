# Table cell margin decisions

### D1 — Resolve each margin from the applicable style and direct formatting

Word has no universal 108-twip side margin. Start with zero on each edge, then resolve the applicable table style chain:

- A valid named table style takes its stated properties and its `basedOn` ancestors. A named style without a parent does not inherit the document's default style implicitly.
- A table with no named style, or a reference to a missing or non-table style, takes the document's default table style, if there is one.
- The built-in style named Normal Table supplies 108 twips on the left and right and zero on top and bottom. Word recognizes its name, not just the style ID. Word ignores alternative margins written into that built-in style's definition. A derived style can override its margins.
- Other styles set only the margins they specify. Each edge is independent. The table's own `w:tblCellMar` and cell's own `w:tcMar` overlay the style margins, in that order. An explicit zero in twips is an override.

Resolve the effective margins once with the grid's table properties. Apply the existing cell overrides afterwards. This fix is limited to margins; it does not change how the engine resolves the default table style's other properties or the table's conditional formatting. Other default-style properties can be evaluated separately when needed.

If multiple table styles are marked default, the engine chooses the first by style ID. Word chose the last declared default in two probes with different IDs. We tolerate this ambiguous input to avoid retaining style declaration order solely for this case.

The existing margin parser ignores `w:type="nil"`. Word treats it as zero for a table-level edge but leaves inherited margins in place for a cell-level edge. That parsing difference remains outside this fix and is tracked in [#83](https://github.com/mempipe/docxify/issues/83).

## Word measurements

Word 16.115.3 for Mac on 2026-12-10. The initial 23 probes used copies of `fixtures/generated/table.docx` with the body replaced by one-cell tables of width 3000 twips, fixed layout, 4-eighth-point black borders, no indent, and two short paragraphs in each cell: one left-aligned and one right-aligned, each with zero before/after spacing. Each table was labeled A through J in its text. The page margins are 72pt. Only table style definitions, references, direct margins and the compatibility flag varied.

The Word PDF was read with `pdftotext -bbox` for the left text start and right text end, and rasterized with `pdftoppm -r 144 -gray`. The outside border pixels at each text row gave the cell's left and right edges. The intervals to the text differ from the stated margin by at most about 0.8pt due to the half-border and glyph bounds. These are the inferred margins in twips:

| Style configuration | Implicit style (A) | Named bare (B) | Based on base (C) | Named left 180 only (D) | Based on base, left 180 (E) | Missing style ID (F) |
| --- | --- | --- | --- | --- | --- | --- |
| No default; non-default Base 160/240 | 0/0 | 0/0 | 160/240 | 180/0 | 180/240 | 0/0 |
| Normal Table default, 108/108 | 108/108 | 0/0 | 108/108 | 180/0 | 180/108 | 108/108 |
| Normal Table default, no stated margins | 108/108 | 0/0 | 108/108 | 180/0 | 180/108 | 108/108 |
| Custom default, 160/240 | 160/240 | 0/0 | 160/240 | 180/0 | 180/240 | 160/240 |
| Normal Table non-default, 108/108 | 0/0 | 0/0 | 108/108 | 180/0 | 180/108 | 0/0 |

All five sets were exported both with compatibility mode 15 and with no compatibility mark. The padding was the same. Unmarked tables were moved left by the left margin, as #54 records. That placement difference remains separate.

Additional mode-15 probes:

- Removing the styles part entirely, including its relationship and content-type entry, gave 0/0 without direct margins. A custom default with no margins, or with only left 160, gave 0/0 or 160/0 respectively. A named style with a missing `basedOn` parent did not pick up the default style.
- Normal Table with no default flag still gives 108/108 when explicitly selected or inherited. A different style ID with name Normal Table, including a case variation, also gave 108/108. The ID TableNormal with name OddName gave 0/0 when no margins were stated.
- Normal Table's saved definition with left 160, right 240, both zero, or only one side stated still rendered 108/108. A child style with left 180 inherited right 108. These tests concern margins only, not other built-in style properties.
- Direct table left 80 and direct cell right 120 produced 80/120 over every default configuration (G). Direct table right 60 and explicit cell left zero produced 0/60 over every base (H).

Three independent review probes used copies of `fixtures/generated/table-cell-margins.docx` (the same fixed-width tables in mode 15). The PDF measurement method was the same except that the raster was at 288 dpi and the border centers were measured using the opposite-aligned text rows to avoid glyph interference. The original DOCX, PDF and measurement script are in the local ignored `target/word-compare` directory with the prefix `review-81-claude-`.

- The paragraph-style reference (ParaRef in `extra.docx`) gave 160/240 in Word, matching the Custom default.
- Two malformed-style probes added a second default table style after Custom, with margins 300/300 and IDs ADefault and ZDefault respectively. Word drew 300/300 in both cases. The engine resolved 300/300 for ADefault and 160/240 for ZDefault.
- On a table inheriting 160/240, a left margin of `w:w="0" w:type="nil"` in `w:tblCellMar` gave 0/240 in Word (NilTbl in `extra.docx`). The same edge in `w:tcMar` gave 160/240 (NilCell).

For example, the mode-15 custom default's table edges were 72pt and 222pt. A's text started at 80.16pt and ended at 210.18pt; B's started at 72.48pt and ended at 222.00pt. With the Normal Table default, A started at 77.76pt and ended at 216.98pt. The unmarked versions moved the border left while preserving the padding.
