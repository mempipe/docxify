# Legacy symbol-font bullet decisions

### D1 — Interpret assigned byte-valued bullet markers, not arbitrary Unicode

Proposed: awaiting operator approval.

Word 16.115.3 for Mac treats byte-valued markers in Symbol and Wingdings as legacy font codes when the font assigns them a glyph. This extends 00019 D1 at the same rendering boundary. It does not change how private-use markers, other fonts or numbered lists are treated.

- Symbol uses the existing Unicode mapping for assigned byte positions. When a legacy glyph has no equivalent in that table, such as byte 60, use the same plain-bullet fallback as for private-use markers.
- Wingdings uses the corresponding private-use code when the face is installed. Otherwise use the existing Unicode mapping. Byte FF is a Windows logo with no Unicode equivalent; use the existing plain-bullet fallback when the font is absent.
- Display U+00A0 as a regular space in both families. Word draws a blank, not the glyph that the mapping table assigns to that byte. Chrome on this Mac draws a dot for an unchanged non-breaking space in Wingdings. The stored U+00A0 remains unchanged.
- Display the measured unassigned control bytes as blank: U+007F in both families and U+0080–U+009F in Symbol. Wingdings assigns glyphs to U+0080–U+009F, so those are still translated.
- Leave other unmapped raw values unchanged. Word draws U+00F0 and U+00FF in Symbol as Latin letters.
- Leave non-private-use markers beyond U+00FF untouched. Word draws genuine Unicode characters such as Greek alpha and the check mark using an appropriate font.

The mapping is a legible fallback, not exact font metrics. The private-use policy from 00019 remains unchanged.

## Word measurements

On 2026-12-09, two copies of `fixtures/generated/symbol-bullets.docx` were made, one per family. Each had a one-level bullet list definition per code, with the code as `w:lvlText/@w:val`, both ASCII and hAnsi font names set to the family, and body text labeling the code. Each byte from 20 through FF was paired with its F0xx counterpart. Word exported the files to PDF. `pdftohtml -xml -hidden -i -stdout` was used to compare the marker and its embedded font family, not to infer the visible glyph from the extracted text.

Of 224 pairs in each family, the extracted marker/font records matched for 221 Symbol pairs and 223 Wingdings pairs. The differences were A0 in both fonts, and F0 and FF in Symbol. Word printed Symbol F0 and FF as ð and ÿ in Cambria. In the separate representative probe, the rendered PDF showed Symbol B7 as a round bullet, A8 as a diamond, 61 as alpha, Wingdings A7 as a square, FC as a check, 4A as a smiley, and FF as the legacy logo. U+00A0 drew blank in both fonts. The representative probes also included U+0100, U+03B1, U+2022, U+25C6 and U+2713 as ordinary Unicode; they were not reinterpreted as bytes. Word's PDF text layer exposes legacy values for some visible glyphs, so visible shape, not extracted text alone, is the reference for the regression fixture.
