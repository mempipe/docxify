`symbols.ts` maps the byte codes of the Symbol and Wingdings fonts to Unicode characters. The tables come from these sources:

- **Symbol:** Unicode, Inc.'s mapping file `symbol.txt` (Adobe Symbol Encoding to Unicode, table version 1.0, 2011 July 12), https://www.unicode.org/Public/MAPPINGS/VENDORS/ADOBE/symbol.txt. Its notice follows.
- **Symbol bytes that `symbol.txt` maps to the Corporate Use Subarea:** the character the Unicode Character Database names for the same glyph, in Unicode 18.0.0's `UnicodeData.txt`, https://www.unicode.org/Public/18.0.0/ucd/UnicodeData.txt. The left parenthesis top is U+239B LEFT PARENTHESIS UPPER HOOK, for example. The sans-serif registered, copyright and trade mark signs take U+00AE, U+00A9 and U+2122. The radical extender has no such character, and a bullet is drawn in its place.
- **Wingdings:** the character table of Unicode WG2 document N4384, section 7, references 1033 to 1254, https://www.unicode.org/L2/L2012/12368-n4384.pdf.

The notice of `symbol.txt`:

Copyright (c) 1991-2011 Unicode, Inc. All Rights reserved.

This file is provided as-is by Unicode, Inc. (The Unicode Consortium). No claims are made as to fitness for any particular purpose. No warranties of any kind are expressed or implied. The recipient agrees to determine applicability of information provided. If this file has been provided on magnetic media by Unicode, Inc., the sole remedy for any claim will be exchange of defective media within 90 days of receipt.

Unicode, Inc. hereby grants the right to freely use the information supplied in this file in the creation of products supporting the Unicode Standard, and to make copies of this file in any form for internal or external distribution as long as this notice remains attached.
