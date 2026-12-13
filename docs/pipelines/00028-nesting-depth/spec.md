# Nesting depth decisions

Measurements are from `main` at `57c4b3f` and this branch, built with Rust 1.100.0 on macOS (Apple silicon), on 2026-12-13. [How the depth was measured](#how-the-depth-was-measured) describes the probe.

### D1 — Refuse deep nesting when opening, instead of walking with explicit stacks

Binding: a later pipeline that adds a command able to nest content, such as inserting a table into a cell or pasting.

`Document::open` refuses a part whose nodes nest more than `MAX_DEPTH` levels. It returns `OpenError::Unsupported`, naming the part, with the reason "content nested more than 100 levels deep, such as more than 32 tables inside one another". The importer checks the depth of each node it adds. Once one is too deep, it reads at most a table's row and cell further, so the import itself stays shallow.

The alternative was to make every walk iterative. Every walk over the node tree recurses once per level: the importer, `inspect` and its `NodeView` tree, export, the editor's projection and the replica, and the editor's layout in JavaScript. Converting them all touches most of the engine, and every walk written later would have to remember. One check at the entry bounds them all. No command today adds more than a level or two: a link or a tracked change wraps runs, and inserted rows and columns sit beside existing ones.

So a document at the limit can be edited past it, and its export is then refused when it is opened again. For example, linking the text in the innermost of 32 nested tables wraps it one level deeper. The operator tolerated this on 2026-12-13. It needs content within a level or two of the limit and an edit at the deepest point. Word still opens the file, and undoing the edit gives back one docxify opens.

A later pipeline is in violation if a command can make a story nest deeper than `MAX_DEPTH` plus a few levels, for example by nesting a table inside an inserted table repeatedly.

What would overturn this: real documents that nest deeper than the limit, or a command that has to nest content without bound.

### D2 — The limit is 100 nodes deep, counting the story

The limit is on node depth, not on tables or controls. The stack each walk uses grows with node depth, whichever kind of node nests. A table costs 3 levels (table, row and cell), so 32 nested tables fit, with the paragraph, run and text inside the innermost.

The deepest of the 44 fixtures is 13 nodes deep.

The value is the engine's own. ECMA-376 lets a table cell hold any block-level content, tables included, and states no maximum depth. Microsoft's notes on how Word implements the standard ([MS-OI29500](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/51518f1b-aa87-46ad-af91-607351eba2db)) state none for `w:tbl` or `w:tc` either.

Word has no such limit. Word 16.115.3 for Mac opened 10, 32, 33, 50, 63, 64, 65, 100, 200 and 1,000 nested tables. In each, the table around the first character, in the innermost cell, reported that many levels through AppleScript's `nesting level`. So the engine refuses documents Word opens. Matching Word would need every walk to use an explicit stack, which D1 rejected. The operator kept the limit on 2026-12-13, with this known. Deep content controls and links were not measured: Word stopped answering AppleScript on 2,000 nested links.

Before the change, on a 2 MiB thread, these depths aborted:

| Build | `inspect`, the replica | `open`, export, the editor |
| --- | --- | --- |
| release | about 465 nodes (155 nested tables, 464 controls) | about 2,830 nodes (944 nested tables) |
| debug | about 204 nodes (68 nested tables) | about 843 nodes (281 nested tables) |

The WebAssembly build, run in Node 26.13.1, trapped with "memory access out of bounds" between 155 and 200 nested tables. A trap leaves the module unusable.

100 is about half the lowest threshold, in a debug build. The deepest document the limit allows was measured on smaller stacks:

| Build | 256 KiB | 512 KiB | 1 MiB |
| --- | --- | --- | --- |
| release | export only | all | all |
| debug | none | export only | all |

Rust's spawned threads, Tokio's workers and the test harness default to 2 MiB.

What would overturn this: a real document that nests deeper, or a host whose stack is smaller than 512 KiB.

### D3 — A part that is too deep fails the whole open

Headers, footers, notes and comments are refused as the body is. This matches how `open` already treats a story it cannot model, such as Strict Open XML. Skipping only that story would show the document without part of its content, without telling the reader.

## How the depth was measured

A scratch program built each document, then ran one operation on a thread with a set stack size. A separate process ran each depth, and a bisection found the first depth that aborted. The operations were `Document::open`, `inspect`, `export`, `editing::Editor::open` with its view and export, and `docx_engine_yrs::Replica::seed` with its view's inspection and export.

Each document is `word/document.xml` with this body, repeated `n` times, around `<w:p><w:r><w:t>x</w:t></w:r></w:p>`:

| Kind | Opening markup | Closing markup |
| --- | --- | --- |
| Tables | `<w:tbl><w:tblGrid><w:gridCol w:w="100"/></w:tblGrid><w:tr><w:tc>` | `<w:p>…</w:p></w:tc></w:tr></w:tbl>` |
| Block controls | `<w:sdt><w:sdtContent>` | `</w:sdtContent></w:sdt>` |

The inline kinds nest inside one paragraph, around its run: `w:sdt`, `w:hyperlink`, `w:fldSimple` and `w:ins`. Opaque nesting, `w:smartTag` and `w:customXml`, did not abort at 4,000 levels before the change. The importer keeps such an element as one node, and walks inside it with `roxmltree`'s iterators.

After the change, each kind at 20,000 levels was refused or opened, and nothing aborted, in release and debug. The WebAssembly module returned an `Error` for documents past the limit and opened the deepest one allowed.
