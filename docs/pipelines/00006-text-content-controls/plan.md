# Build and verification

| Behavior | Verification |
| --- | --- |
| A wrapped cell occupies its column and can be edited. | Opened the PowerTools fixture from [issue #7](https://github.com/mempipe/docxify/issues/7) at upstream commit `5881422a` through the WebAssembly replica. Row one had four cells. The second cell contained the Danish prompt, and copying the story included it. Its edited value reopened inside the control. The original control properties survived except for the placeholder flag that typing clears. |
| Opening and exporting an untouched document preserves the whole file. | The fixture's original 21,251 bytes matched the no-edit export and the export after typing and undo. The engine's `roundtrip` test checks whole-file equality across the repository fixtures. |
| A selection copies the prompts and values visible on the page. | The `placeholder` Chrome checks cover text and HTML for inline, paragraph and cell controls in local and shared sessions. Chrome parses the copied HTML and checks that the locked label and editable value occupy their original table cells. |
| Reopening preserves annotations and typing format. | The replica's `controls` tests exercise links, both tracked change types and comment markers under rebound XML prefixes. They compare retyping before and after reopening a cleared plain-text control, starting from both prompted and prefilled forms. A saved tracked insertion that would need reformatting prevents the entire formatting edit. |
| Undo preserves a peer’s changes. | Two replicas exercise pictures, links and breaks against rich, single-line and multiline controls. The exports agree after undo and after joining from a saved session. |
| Explicitly removing a control inside a Word field removes the whole field. | The replica test checks removal of its instruction, delimiters and result, then verifies that undo restores the original DOCX. |
| Typing in the result of a complex field preserves its instruction. | The replica test reads the saved instruction, delimiters, and value after both full replacements, both inside-edge insertions, and a partial replacement. A soft break in the same selection obeys the control’s line mode and preserves the instruction. The rich-text and field-locked variants refuse inside selections and retain the original bytes. In Chrome the next typed character stays inside the editable result control. |
| Typing over a one-time inline prompt removes the control. | Replica tests check one-step undo, soft breaks in rich and multiline plain text, and italic text after unwrapping both live and after reopening. Chrome checks the caret after typing and after Shift+Enter. |
| Selecting a letter with a saved formatting revision italicizes the value. | The replica test checks all three letters in the saved italic run, the surviving revision, and a byte-identical export after undo. |

`moon check --all` passed all 21 tasks.

Word 16.109.1 on macOS 26.5.2 reopened five exports from `8e5907d` without a repair or conversion prompt. The cleared control typed italic, the comment selected `ell` in `Hello`, and the insertion contained `Ada` by Ada. The second cell remained editable after save and reopen. Undo kept the peer’s hyperlink on `X` in `XY`, targeting `https://example.org`, outside any control.

Word also reopened the four corrected engine exports. Both field replacements showed `DOCPROPERTY Title` with result `X`. The italicized `Ada` retained its formatting revision. The `Ada` typed over the one-time prompt was ordinary text.

`cargo test --release -p docx-engine-yrs --test controls` covers both sides of inline controls, whole-value formatting during concurrent typing, per-author undo, saved annotations, namespace bindings and fresh export. The editor layout test checks the text, position, row span and absence of an editable caret for a read-only wrapped cell.

`moon run demo:browser` exercises both local and shared sessions. The fill and placeholder checks cover composition, caret movement, typing after multiline paste, clearing and undo, whole-value formatting and copying visible prompts.
