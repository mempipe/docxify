# Attribute spacing decisions

### D1 — The parser is updated, and refuses more XML that is not well-formed

Proposed: awaiting operator approval.

`roxmltree` 0.21.3 gives the right start, so neither place in the engine changes. Working around it in the engine would leave the same trap for the next use of the value's start.

The new version also refuses some XML that is not well-formed and that 0.21.2 let through. The engine refuses to open a file with it, and names the part and the place. Word 16.115.3 for Mac did not open the files either, measured on 2026-12-28. Each is `simple-paragraphs` with one paragraph added:

| In the paragraph | Engine before | Engine now | Word |
| --- | --- | --- | --- |
| `a&#xD800;b` | Opened | Refused | Did not open |
| `a&#x110000;b` | Opened | Refused | Did not open |
| `<w:p xmlns="urn:a" xmlns="urn:b">` | Opened | Refused | Did not open |
| `<?XML x?>` before it | Opened | Refused | Did not open |

The new version also refuses an element with more than 65,535 attributes. That is well-formed XML. It was not tested, and no file that has it is known.
