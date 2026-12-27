# The demo

A browser editor for DOCX, built on the engine through its WebAssembly bindings. The editor itself is the package [`@mempipe/docxify-editor`](../../packages/editor/README.md), and this is a page that uses it. It lays a document out on pages, and you edit on the pages. One person can edit alone, or several can edit one document together.

It is a demo. It has no sign-in and no storage, and it was tried in headless Chrome only.

| Path | What it is |
| --- | --- |
| `web/` | The demo page, the collaboration server, and two Node programs that check the editor |
| `scripts/` | Checks that drive the demo in headless Chrome, and interoperability checks with Word and python-docx |
| `fixtures`, `target` | Links to the repository's `fixtures/` and to Cargo's `target/` |

`scripts/` is the prototype's, unchanged. `web/` holds the prototype's files that are not the editor, edited to import the package. Both expect to be run from this directory, with `fixtures/` and `target/` beside them. That is why the two links exist. Some comments in them give paths in the prototype's own repository. Read those as relative to this directory.

## Running it

`proto use` at the repository's root installs Node.js and pnpm. Then build the demo:

```bash
moon run demo:build
```

This installs the npm packages and `wasm-bindgen-cli`, builds the editor package with its WebAssembly module, and bundles the page into `web/dist/`.

Everything below runs from this directory, `apps/demo`.

```bash
node web/collab-server.ts                   # http://127.0.0.1:8766/
node web/collab-server.ts --host 0.0.0.0    # reachable from other devices
```

Open `http://127.0.0.1:8766/`. The page opens a sample alone. Type in the text, and press Download.

- The panel on the left lists samples. `?fixture=real-world/python-docx.docx` opens any fixture by its path.
- Open takes a DOCX file from your computer.
- `?mode=view` opens a document view-only.
- Shared, in the panel, shares the open document. [Editing together](#editing-together) says how.
- Licenses and notices, at the foot of the panel, opens `web/dist/NOTICES.txt` as text. The build writes it from the project's license, the module's notices, the license files of every package it bundles or serves, and the samples' licenses. The build fails on a package with no license file or with a license outside its allowed list.

## The interface

The page is two things. The editor's own interface comes from the package: the toolbar, the popups, the toast and the status bar. The demo adds a header, the panel and the look.

- **Modes.** The switch in the status bar chooses Editing, Suggesting or Viewing. It is there, not in the toolbar, so a change of mode leaves the page where it was. Suggesting is Track changes: it records typing and deleting under your name. Viewing shows no caret and no editing control. Nothing changes the document in it, and you can still select, copy, follow a link with a click, and read the balloons.
- **The toolbar.** It is one row at every width. Where the tools do not fit, as on a phone, the row scrolls sideways. An end with tools out of sight fades, and a mouse wheel over the row scrolls it.
- **Controls that cannot act.** A control is off when it cannot act, and its tooltip says why. Bold, Italic and Underline are off with nothing selected. The Table menu is off outside a table. While suggesting, everything the editor does not record is off.
- **Refusals.** What the editor refuses is said in a toast over the page. The page does not move.
- **The status bar.** It shows the page in view and the page count, and holds Fit width and zoom. Zoom scales the pages. It never changes a line break or a page break. A window narrower than the page opens fitted to its width.
- **The look.** `web/theme.css` holds the Mempipe design system's light and dark token values, copied from `@mempipe/design-system` 0.2.0, and sets the editor's `--docxify-*` properties from them. The theme follows the system's setting. The page itself is the document's, so it stays white in both themes.

## Editing

The page shows the document laid out on pages, and you edit on the pages. Click to place the caret, and drag or Shift+click to select. Up and Down move by the lines on the page. Left and Right pass over hidden text in one press, and stop before it. Home, Up and Down also stop before hidden text that opens a line. Delete and Backspace beside hidden text change nothing, and text typed beside it is visible. Double-click a header or footer to edit it, and double-click the body to go back.

Each story keeps a hidden ProseMirror view (the package's `editor` module) that takes the keyboard. ProseMirror never holds the document. Its state is a view built from the inspection, and each character carries a `leaf` mark naming its engine text node. Every edit becomes engine commands first, and the commands go to a replica of the document's editing state, whether one person edits or several:

- Typing sends one `ReplaceRange` for the text being replaced. At a caret, both ends name the same place, including in an empty paragraph.
- Enter splits the paragraph and Shift+Enter inserts a line break. Backspace at a paragraph's start joins it to the previous one, and Delete at its end joins the next one.
- Deleting a shaded item removes it with `RemoveNode`: a tab, a field, a tracked insertion or deletion, a drawing or a preserved element. For revisions already in the source file, removing an insertion rejects it and removing a deletion accepts it. Removing a revision created in this session is refused.
- After a command that adds or removes nodes, the story is drawn again from the engine.
- Undo and redo take back and restore your own changes, through the replica.
- The engine refuses what it cannot do safely, and the page says why. Examples are joining across a section break or a table, and typing inside a field result. The view stays as it was.
- A caret beside a field is outside it. Text typed between two fields goes between them, and each field keeps its own result. A range that covers a whole result removes the whole field. A range that cuts into an instruction or a result is refused.
- Deleting, typing, Enter or cut over a selection that spans paragraphs becomes `ReplaceRange`. So does any paste, and ordinary keyboard input over a selection in one paragraph: the whole selection is replaced with the whole text, even where the two share letters. Copying writes one line per paragraph, so pasting a copy makes the same paragraphs. A copy holds what the body shows: a filled control's value, tabs and line breaks, and not the words a tracked change deleted. Pasted text is plain, and a pasted tab becomes a space. A paste with no text and no image the document can hold changes nothing, and the page says what can be pasted.
- ⌘B, ⌘I and ⌘U, or the B, I and U buttons, become `FormatRange` over the selection. A property is turned off when all the selected text has it, and on otherwise. The buttons show what the selection has. With nothing selected, the page says to select text first.
- The style picker, ⌘⌥1 to ⌘⌥3 for headings and ⌘⌥0 for the default style become `SetParagraphStyle` over the selected paragraphs, or the caret's paragraph. The picker shows the style the selected paragraphs share, and is blank when they differ.
- The bullets and numbering buttons, ⌘⇧8 and ⌘⇧7 become `SetList` over the selected paragraphs, or the caret's paragraph. A list is taken off when every paragraph already has that kind, and the buttons show the kind they share. Tab and Shift+Tab at the start of a list item, or over a selection that spans paragraphs, become `ChangeListLevel`. Enter in an empty list item ends the list, and Backspace at the start of one takes it out of the list.
- The link button and ⌘K open an address field below the selection, and Enter applies it as `SetLink`. A typed address without a scheme gets `https://`, an email address `mailto:`, and `#name` points at a bookmark. With the caret or a selection inside a link, the command acts on the whole link. A bar below a link shows its address, with Edit and Remove. ⌘-click, or Ctrl-click off a Mac, opens a link. Only `http`, `https` and `mailto` links open, in a new tab; others are shown, not opened.
- With the caret in a table cell, the Table menu offers Insert row above, Insert row below, Insert column left, Insert column right, Delete row, Delete column and Delete table. A new row or column copies the caret's. Next to a cell that spans columns, "left" is before its first column and "right" after its last. Remove column removes the first column the caret's cell covers.
- The Picture button, or pasting an image with no text, names the image with `mediaName` and puts it at the caret with `InsertPicture`, in place of the selection if there is one. A pasted image goes where it was pasted, even if the selection moves while the image is read. Its size is its pixel size at 96 dots per inch, made smaller to fit between the page's margins. PNG, JPEG and GIF images are taken; others are refused with a reason. Text pasted with an image is pasted as text.
- Suggesting records typing and deleting as tracked changes, under your name in the panel. Typing, Enter, Backspace, Delete, pasting, cutting and an IME's composed text each become one `ReplaceRange` with an author and a date. Backspace and Delete pass over what is deleted already, and at a paragraph's edge they take its paragraph mark. For ordinary text the browser supplies the deletion range, including when formatting splits an emoji across two runs. Deleting one's own insertion removes it. Typing on from one's own change keeps its date, so it stays one change. While tracking is on, the other commands above and Shift+Enter are refused.
- The Comment button and ⌘⌥M open a field below the selection, and Enter adds the comment as `AddComment`; Shift+Enter starts a new line in it. With nothing selected, the comment goes on the word at the caret. The comment goes on what was selected when the field opened, wherever the selection moves while it is typed. If that text is removed meanwhile, the draft stays and the page says so. Each comment's balloon has a Reply button, which adds a reply as `ReplyToComment`, drawn in the same balloon. The author is your name in the panel. A comment is never a tracked change. Deleting all the text covered by a comment made within a text control in this session removes that comment. Comments imported from a DOCX can remain as point comments when their text is cleared. A fill that would replace a saved comment marker is refused.
- In the Fields menu, "Mark fields to update on open" asks the application that opens the downloaded file to update its fields, such as a table of contents, as `SetUpdateFields`. It sets `w:updateFields` (ECMA-376 Part 1, §17.15.1.90). It is ticked while the document asks, and choosing it again stops asking. It is never a tracked change, and undo takes it back on its own.
- Click a plain-text or rich-text control to type in it. This works inside a paragraph, around paragraphs and in a wrapped table cell. Typing over a shown placeholder replaces the whole prompt with text in the control’s formatting. Copying a visible prompt includes its text in both plain text and HTML. Clearing the control restores the prompt that the opened file displayed. The editor does not look up a replacement prompt in the document’s glossary.
- Clearing a prefilled inline control keeps its tag, alias and ID. A blank space marks where you can click or keep typing. The control exports empty even after you click elsewhere. Backspace once more in an empty control removes it when Track changes is off.
- A selection crossing one edge of a populated inline control preserves it. Crossing both edges removes it when Track changes is off. With Track changes on, a deletion across an empty control or its prompt is refused. Canceling your own tracked value leaves the caret in that control for retyping.
- Backspace beside a block or cell placeholder leaves it in place. Enter and multiline paste can start paragraphs in rich-text block and cell controls. Inline and plain-text controls keep their paragraph boundary. Shift+Enter inserts a line break in rich-text and multiline plain-text controls. Plain-text controls apply bold, italic and underline to the whole value. Formatting preserves a saved run formatting revision even if only one letter is selected. Formatting is refused if it would change protected text in an imported insertion. Plain-text controls refuse hyperlinks and pictures. Single-line controls also refuse line breaks.
- Arrow keys enter and leave an inline control, including when it is empty. Linked text in a rich-text control remains editable after reopening. Saved tracked insertions keep their original revision boundaries. You can type beside them. A placeholder containing protected content, such as a tracked insertion or a drawing with a locked control, also stays read-only. Replacing a paragraph’s prompt preserves its paragraph properties and paragraph-mark revisions.
- If someone removes a control while another person types in it, the new text survives outside the control. Each person can undo their own removal. Restoring a control keeps its value together. A rich-text control can return around pictures, links and line breaks. A plain-text control stays inactive while the surviving content includes a picture, a link, or a line break it cannot hold. The content remains visible. A restored inline control hides a paragraph break inside it, which becomes visible again if its removal is redone. A one-time plain-text control around a paragraph or cell stays removed instead while its text has a second paragraph.
- Typing, deleting, joining its paragraphs or filling in a one-time control (`w:temporary`) removes the control and leaves its contents in place, as ECMA-376 Part 1 §17.5.2.43 says. So does adding or removing a table row or column inside it, or updating a field. This holds in a line, around paragraphs and around a table cell. Only the innermost control around the edit goes. Formatting its value keeps the control, and so does a lock against deleting it. What is left is ordinary text, also when it was filled in: it can be corrected by typing, and its paragraphs join to the ones around them. Undo brings the control back, and clearing its contents does not.
- Clicking a check box toggles it. Clicking a list, date, or inline text control locked against deletion opens the fill box. Enter or Fill applies the value. Escape or clicking elsewhere closes the box. A content lock or a custom XML binding prevents filling. Track changes must be off to use the fill box or toggle a check box.
- In the Fields menu, "Update fields now" updates the body's fields as `UpdateFields`. Dates and times take the local time. Page numbers, the page count and page references, such as the page numbers in a table of contents, take the pages the editor laid out, numbered as each section numbers its pages. A locked field, and a field the engine cannot work out, keep their results. Header and footer page numbers need no update, since the layout draws them on each page. When no result would change, the page says so. An update is refused while Track changes is on, and undo takes it back on its own.

After a rebuild, Safari can keep running the previous build's modules from its cache, because the server sends no cache headers. Open the page in a private tab to load the new build. A failure while loading is shown at the bottom of the page.

### Limits

- Controls inside field results do not accept direct typing. The existing fill commands apply to supported controls.

## Editing together

The page always edits through a Yrs replica. Shared, in the panel, shares that replica's state live through the collaboration server.

Sharing asks the server for a room. The room starts from the document as it is, edits included, and keeps its name. The pages take no edits for the moment the room takes to open, so nothing typed then is left behind. The page then moves to the room's address. The header then has two links to copy:

- **The view link** names the room. Whoever opens it reads the document as it changes, view-only, with no way to switch.
- **The edit link** also carries the room's key. Whoever opens it edits.

The server enforces the difference. It makes a connection without the room's key read-only and drops what that connection sends, so a changed page cannot edit through a view link.

- Each person who edits sees the others' edits as they are made. The header lists who is here, and your name is in the panel.
- A person has one colour, from their name: on their caret and selection in the others' pages, in the header, and on their comments and changes.
- Undo and redo take back only your own changes, and leave everyone else's.
- A page in a background tab or a minimized window applies the others' edits when it is shown again.
- Just me, in the panel, leaves the room and keeps the document in the tab.
- The server keeps rooms in memory. After a restart every room is gone, and its addresses stop working. Each open tab says so in its header, stops offering the links, and still holds the document, so **Download** keeps it. Shared starts a new room from it.
- Anyone who can reach the port can make rooms, and can read any room whose name they know.

## What the pages show

| Content | Shown |
| --- | --- |
| Paragraphs | Spacing, indents, alignment, line spacing, tab stops with their alignment and leaders, list markers, small capitals and capitals |
| Fonts | Calibri, Cambria, Arial, Times New Roman and Courier New use open fonts of the same widths. Other families use installed fonts when available. Open loads the families used by content and styles, including Tinos for review labels (32 files, 0.78 MB on a cold page). All five bundled families together are 132 WOFF2 files (2.8 MB). Successful loads are shared across opens. |
| Pages | Size, orientation and margins per section; columns; how each section starts; first-page, even and odd headers and footers; page numbers, page counts and section page counts |
| Keep rules | Keep with next, keep lines together, widow and orphan control, page break before |
| Tables | Grid widths, borders and fills as the engine resolves them, a table style's formatting for the header row, last row, first and last columns, bands and corners, cell margins, vertical alignment, merged cells, header rows repeated on each page, rows split between lines |
| Pictures | Inline and anchored, with text wrapped around them or not, in front of or behind the text: PNG, JPEG, GIF, BMP, WebP and SVG |
| Notes | Footnotes at the foot of the page that refers to them, endnotes after the body |
| Tracked changes | Insertions and moved text on the line; deletions, moves and formatting changes in balloons beside the page; change bars |
| Comments | In balloons beside the page, with the text they cover shaded, an inline picture they cover outlined, and each reply in the balloon of the comment it answers |

A click on a balloon puts the caret at its change, and a move's arrow goes to the move's other end.

Not shown: balanced columns. A picture the browser cannot show, such as EMF or WMF, is a labelled box. The rendering rules are in the [spec](../../docs/pipelines/00004-docx-engine-demo/spec.md).

## Checks

`moon check --all` runs these five, after building the editor package:

| Task | What it runs |
| --- | --- |
| `editor:test` | The layout with a fixed measurer, and where the editor places a typed change |
| `editor:types` | That the package's `wire.generated.ts` is what the Rust types generate |
| `demo:test` | How the Word interoperability check scores lines |
| `demo:fixtures` | Every fixture through the WebAssembly module in Node: open, inspect, edit, export, validate, re-open and lay out |
| `demo:collab` | The collaboration server and its replicas in Node, with a viewer the server makes read-only, an upload and a restart |

The others run on request:

- `moon run demo:browser` edits in the built demo in headless Chrome, a feature at a time, alone and in two shared tabs. It needs Google Chrome at its usual place on a Mac, and takes about a minute. `node scripts/check-browser.mjs range table` runs only the features named.
- `scripts/check-with-python-docx.sh` edits every fixture and reads the result with python-docx. It needs uv.
- To check layout interoperability with Word, run `node scripts/compare-with-word.mjs`. It needs Word, Google Chrome and poppler (`pdftotext`, `pdfinfo`), and a built demo. It opens each fixture in Word without asking for access to the file. It exits non-zero when a fixture falls outside the tolerance: the same page count as Word, and 95% of lines broken the same way. The symbol-font bullet fixtures can report a text mismatch even when the drawn markers match: Word’s PDF text layer sometimes exposes legacy font codes instead of the visible glyphs and splits markers from their paragraph text. Compare those markers visually.
- `node scripts/bench-editor.mjs` times the editor in headless Chrome. Its header says how to make the large documents it reads.
