# Features

This page tracks what docxify can do. Use it to choose the next pipeline and to see how far docxify has come.

docxify follows ECMA-376 / ISO/IEC 29500, and aims to interoperate with Word. [Pipeline 00029](pipelines/00029-standards-and-licensing/spec.md) records how the two are weighed.

## Keeping it current

- A pull request that changes what docxify can do updates its rows here. The **Next** column then names the pipeline or issue that did it, or the one that will.
- A row changes from ✗ or ◐ only when a check covers the new behavior. Name the check in the pipeline's plan or handoff, not here.
- When a row's behavior is a choice, settle it by ECMA-376, as pipeline 00029 describes.

## Status

Read in the code, the demo's README and the pipeline specs at `main` `3128958` on 2026-12-03, and updated by later pipelines.

| Mark | Meaning |
| --- | --- |
| ✓ | Supported |
| ◐ | Partly supported; the note says what is missing |
| ✗ | Not supported |

## Opening and saving

| Feature | docxify | Next |
| --- | --- | --- |
| Open `.docx`, `.dotx`, `.docm`, `.dotm` | ✓ | |
| Open Strict Open XML | ✗ refused | |
| Open more than 32 tables inside one another | ✗ refused | 00028 |
| Open other content more than 100 levels deep, such as content controls or links | ✗ refused | 00028 |
| Open and edit documents whose compatibility markup (`mc:AlternateContent`) nests at any depth | ✓ | 00032 (#102) |
| Save keeps what was not edited | ✓ | |

## What the pages show

| Feature | docxify | Next |
| --- | --- | --- |
| Pages, sections, margins, columns | ✓ | |
| Balanced columns | ✗ | #20 |
| Headers and footers, first page and odd and even | ✓ | |
| Footnotes and endnotes | ✓ | |
| Keep rules, widows and orphans | ◐ "Keep with next" and "Keep lines together" not inside table cells | |
| Tables: borders, fills, merged cells, repeated header rows | ✓ | |
| Conditional table formatting | ✓ | 00008 |
| Automatic-colour text on a dark fill | ✗ drawn black | #33 |
| Borders where a merged cell meets several cells | ◐ two lines can show | #34 |
| Thin double borders | ✓ | 00012 |
| Nested tables | ✓ | 00015 |
| Room for table borders, and one top margin for a row's cells | ✓ | 00027 (#85, #49, #86) |
| Triple, thin-thick and other border styles | ◐ waves straight, bevels flat, dash patterns approximate | #90 |
| Table borders joined at corners | ✗ lines cross | #91 |
| Merged cells whose parts state different margins or borders | ✗ the first part's margins | #92 |
| A table's outside border around each part at a page break | ✓ | 00027 |
| A table's place across the page, by compatibility mode | ✓ | 00027 (#54) |
| Table columns sized to their content | ✗ stored widths | #55 |
| Cell margins when no table style sets them | ✓ named and default style margins | 00025 (#56) |
| Cell margin edges that state no width in twips, such as `nil` | ✓ | 00026 (#83) |
| Pictures, inline and anchored with wrapping | ✓ | |
| EMF and WMF pictures | ✗ labelled box | #23 |
| Text boxes | ✗ empty box | #24 |
| Shapes, charts, SmartArt | ✗ empty box | #25 |
| Equations | ✗ kept, not drawn | #26 |
| Symbol-font bullets | ◐ private-use and legacy byte-coded Symbol and Wingdings, in the Latin font slot; approximate glyph metrics | 00023 (#68), 00024 (#79) |
| Hidden text | ✓ | 00007, 00030 |
| Toggle properties across table, paragraph and character styles | ◐ bold, italic, caps, small caps, single strike and hidden text | 00030 (#98) |
| Multiple defaults of one style type | ✓ last declared paragraph, table or character default wins | 00031 (#98) |
| Tracked changes, with balloons and change bars | ✓ | |
| Comments in balloons | ✓ | |
| Resolved comments shown as resolved | ✗ drawn as open | #27 |
| Right-to-left text | ✗ | #28 |
| East Asian line breaking | ◐ breaks around CJK only | #29 |
| Vertical text | ✗ | #30 |
| Fonts metric-compatible with the document's | ◐ five families, others installed | #31 |

## Typing and moving

| Feature | docxify | Next |
| --- | --- | --- |
| Typing, Enter, line breaks | ✓ | |
| Arrow keys, Home and End, Up and Down by page lines | ✓ | |
| Caret beside hidden text | ✓ | 00010 (#17) |
| Delete and Backspace beside hidden text | ◐ word-deleting keys unchecked | 00010 (#9) |
| Undo and redo | ✓ | |
| Find and replace | ✗ | |
| Spelling and grammar | ✗ | |
| Copy | ✓ text and HTML | |
| Paste with formatting | ✗ plain text | #14 |
| Paste pictures | ◐ PNG, JPEG, GIF | |

## Formatting

| Feature | docxify | Next |
| --- | --- | --- |
| Bold, italic, underline | ◐ single underline only | |
| Font, size, colour, highlight | ✗ | |
| Strikethrough, subscript, superscript, caps | ✗ | |
| Character styles | ✗ | |
| Paragraph styles | ✓ | |
| Editing style definitions | ✗ | |
| Alignment, indents, spacing, line spacing | ✗ | |
| Bullets, numbering, list levels | ✓ | |
| Setting tab stops | ✗ | |

## Document structure

| Feature | docxify | Next |
| --- | --- | --- |
| Insert page, column or section breaks | ✗ | |
| Page setup: size, margins, orientation, columns | ✗ | |
| Insert a table | ✗ | |
| Insert and remove rows and columns, remove a table | ✓ | |
| Merge and split cells | ✗ | |
| Resize columns and rows | ✗ | |
| Insert a picture | ◐ inline; PNG, JPEG, GIF | |
| Resize, move, wrap a picture | ✗ | |
| Edit header and footer text | ✓ | |
| Create headers and footers, link to previous | ✗ | |
| Insert and edit footnotes and endnotes | ✗ | |
| Links | ✓ | |
| Bookmarks | ◐ remove and link to | |
| Cross-references | ✗ | |

## Fields

| Feature | docxify | Next |
| --- | --- | --- |
| Update page numbers, page counts, page references | ✓ | |
| Update dates and times | ✓ | |
| Update a table of contents' page numbers | ✓ | |
| Rebuild a table of contents' entries from headings | ✗ | |
| Insert a table of contents | ✗ | |
| Insert other fields | ✗ | |
| Mark fields to update on open (`w:updateFields`, Part 1 §17.15.1.90) | ✓ | |

## Review

| Feature | docxify | Next |
| --- | --- | --- |
| Track typing and deleting | ✓ | |
| Track formatting, tables, pictures, lists | ✗ refused while tracking | |
| Accept or reject one change | ◐ only changes from the opened file | |
| Accept or reject all changes | ✗ | |
| Add and reply to comments | ✓ | #8 |
| Edit, delete, resolve comments | ✗ | |
| Compare two documents | ✗ | #12 |
| Combine several reviewers' copies | ✗ | |

## Forms and protection

| Feature | docxify | Next |
| --- | --- | --- |
| Fill text, check box, list and date controls | ✓ | 00006 |
| Remove a one-time control once its contents are edited | ✓ | 00033 |
| Repeating sections | ✗ | |
| Insert content controls | ✗ | |
| Document protection and editing restrictions | ✗ | |
| Read-only viewing | ✓ | 00013 |
| Mail merge | ✗ | |

## Working together

| Feature | docxify | Next |
| --- | --- | --- |
| Editing at the same time | ✓ | |
| Each person's undo takes back only their changes | ✓ | |
| Others' carets and names | ✓ | |
| Documents kept between sessions | ✗ in memory | |
| Sign-in and access | ✗ | |
| Version history | ✗ | |

## Export

| Feature | docxify | Next |
| --- | --- | --- |
| DOCX | ✓ | |
| PDF | ✗ | |
| HTML | ✗ | |
| Markdown | ✗ | |
| Print | ✗ | |

## For developers

| Feature | docxify | Next |
| --- | --- | --- |
| Published packages | ◐ the editor on npm as `@mempipe/docxify-editor`; the Rust crates unpublished | |
| Engine without a browser | ✓ Rust crate | |
| Browser engine in WebAssembly | ✓ | |
| React components | ✓ the editor's `react` module | |
| Python, command line, MCP server | ◐ Rust examples only | |
| License | Source-available; third-party work under its own licenses, listed in `NOTICES.md` | |

## The largest gaps

docxify shows a document and edits it with others in real time. It edits far less than it shows. The largest gaps are:

1. Formatting beyond bold, italic and underline, and paragraph formatting.
2. Find and replace.
3. Inserting tables and merging cells.
4. Editing, deleting and resolving comments, and accepting or rejecting all changes.
5. Rebuilding a table of contents and inserting fields and cross-references.
6. Comparing documents.
7. Export beyond DOCX.

The operator chooses which of these becomes a pipeline, and in what order.

## Current priority

On 2026-12-03 the operator set the priority: docxify should first render a whole document, and editing comes later. The gaps in [What the pages show](#what-the-pages-show) come first. Each has an issue in its **Next** column.
