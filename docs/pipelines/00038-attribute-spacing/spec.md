# Attribute spacing decisions

### D1 — The engine finds the value by its opening quote

Proposed: awaiting operator approval.

XML allows any amount of white space around an attribute's `=` (XML 1.0 §2.8, production 25). `roxmltree` 0.21.2 counts the `=` and that space in one byte, so 255 bytes of space are enough to give a wrong start for the value. Its range for the whole attribute is right. A name, white space and `=` cannot hold a quote, so the first quote in that range opens the value. One function, `value_range`, finds it for both edits.

`roxmltree` 0.21.3 gives the right start, but it was not taken. It refuses an XML declaration with a line break or a tab after `<?xml`, which XML allows (§2.8, productions 23 and 24, and §2.3, production 3). The engine opens such a file today, and so does Word 16.115.3 for Mac, measured on 2026-12-28 with a line feed, a tab, and a carriage return with a line feed. The test `an_xml_declaration_opens_whatever_white_space_it_has` fails on 0.21.3, so an update cannot bring this in unnoticed.
