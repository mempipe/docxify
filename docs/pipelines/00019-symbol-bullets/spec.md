# Symbol-font bullet decisions

### D1 — Translate the displayed list marker, not the numbering definition

Proposed: awaiting operator approval.

The engine keeps Word's marker text and font. A paragraph's layout already resolves the font and passes the marker to the line breaker, which measures and paints the same text. Translate only a bullet marker at that boundary. Opening and drawing a document must not change the exported DOCX or a numbered list's text.

A Symbol marker's U+F0xx values represent the byte positions in Adobe's [Symbol encoding](https://www.unicode.org/Public/MAPPINGS/VENDORS/ADOBE/symbol.txt). Map them to Unicode even when the font is installed. Apple's updated [Symbol mapping](https://www.unicode.org/Public/MAPPINGS/VENDORS/APPLE/SYMBOL.TXT) identifies modern equivalents for the former corporate-use glyphs, such as the parts of braces and the registered sign. For Wingdings, use the [Unicode WG2 N4384](https://www.unicode.org/L2/L2012/12368-n4384.pdf) section 7 reference table when the resolver cannot find Wingdings. Keep the installed face's glyphs otherwise. The tables contain only Unicode code points, not font data. A private-use value without an equivalent becomes U+2022. The fallback is a legible marker, not a claim to exact glyph metrics for every font or platform.

Word 16.115.3 for Mac exported the generated five-level fixture. Visually, it draws a solid round bullet, an `o` from Courier New, a small solid square, a solid diamond and a check mark. The PDF text layer reports some Wingdings and Symbol characters using their legacy byte values, so its extracted text is not a glyph reference for this fixture.
