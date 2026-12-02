# Build and verification

| Behavior | Verification |
| --- | --- |
| A wrapped cell occupies its column and can be edited. | Opened the PowerTools fixture from [issue #7](https://github.com/mempipe/docxify/issues/7) at upstream commit `5881422a` through the WebAssembly replica. Row one had four cells. The second cell contained the Danish prompt, and copying the story included it. Its edited value reopened inside the control. The original control properties survived except for the placeholder flag that typing clears. |
| A plain click anywhere in a read-only wrapped cell releases typing focus. | The `placeholder` Chrome check focuses Name and types after clicking the Product label and the blank space beside it. Both exports stay byte-identical. It then clicks the adjacent editable prompt and types `Ada` into that cell. |
| Opening and exporting an untouched document preserves the whole file. | The fixture's original 21,251 bytes matched the no-edit export and the export after typing and undo. The engine's `roundtrip` test checks whole-file equality across the repository fixtures. |
| A selection copies the prompts and values visible on the page. | The `placeholder` Chrome checks cover text and HTML for inline, paragraph and cell controls in local and shared sessions. Chrome parses the copied HTML and checks that the locked label and editable value occupy their original table cells. |
| An empty inline control exposes its visible prompt to assistive technology. | The `placeholder` check finds Country as a named group in the focused editor’s Chrome accessibility tree. Copied HTML carries the prompt as text with no duplicate label. |
| IME input stays on the selected side of a control. | Chrome’s `placeholder` check paints successive Japanese candidates inside City when the selection ends outside it. It also checks tracked replacement, typing in a restored prompt, and byte-identical undo after composing between controls or over the whole Name control. Canceling keeps Name and allows a peer’s City edit through. |
| A whole-story selection that leaves no text caret refuses composition. | The `table` Chrome check selects all in `opc-RP009-Deleted-Table-Row.docx`. The table stays visible, the export is byte-identical, and a peer can still type in the first cell. |
| A restored caret beside an invisible marker stays on its side of an inline control. | The editor test inserts text at markers just inside and outside both edges and checks the resulting control value. |
| A caret between adjacent controls at a line wrap follows the painted lines. | The `placeholder` Chrome check leaves one control with ArrowRight, checks the caret's line, presses ArrowDown and types into the next control. |
| Reopening preserves annotations and typing format. | The replica's `controls` tests exercise links, both tracked change types and comment markers under rebound XML prefixes. They compare retyping before and after reopening a cleared plain-text control, starting from both prompted and prefilled forms. A saved tracked insertion that would need reformatting prevents the entire formatting edit. |
| Undo preserves a peer’s changes. | Two replicas exercise pictures, links and breaks against rich, single-line and multiline controls. The exports agree after undo and after joining from a saved session. |
| A control in a complex Word field result accepts a supported fill. Explicit removal takes the whole field. | Replica tests check typing refusal for plain-text and rich-text controls, reopen a filled control with its instruction and delimiters intact, and verify byte-identical undo after fill and removal. |
| Selecting a letter with a saved formatting revision italicizes the value. | The replica test checks all three letters in the saved italic run, the surviving revision, and a byte-identical export after undo. |

Word 16.109.1 on macOS 26.5.2 reopened five exports from `8e5907d` without a repair or conversion prompt. The cleared control typed italic, the comment selected `ell` in `Hello`, and the insertion contained `Ada` by Ada. The second cell remained editable after save and reopen. Undo kept the peer’s hyperlink on `X` in `XY`, targeting `https://example.org`, outside any control.

Word also reopened the italicized `Ada` export and retained its formatting revision.

`cargo test --release -p docx-engine-yrs --test controls` covers both sides of inline controls, whole-value formatting during concurrent typing, per-author undo, saved annotations, namespace bindings and fresh export. The editor layout test checks the text, position, row span and absence of an editable caret for a read-only wrapped cell.

`moon run demo:browser` exercises both local and shared sessions. The fill and placeholder checks cover composition, caret movement, typing after multiline paste, clearing and undo, whole-value formatting and copying visible prompts.
