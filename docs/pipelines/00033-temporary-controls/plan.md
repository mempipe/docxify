# One-time controls

- [x] Check in Word which edits remove a one-time control, and in which controls ([D1](spec.md), [D2](spec.md)).
- [x] Read `w:temporary` at import, without changing the inspection.
- [x] Record the removal in the edit that types, deletes or fills, and give a removed block, cell or form control's place to its content when the document is built ([D3](spec.md)).
- [x] Keep a plain-text control's whole-value formatting on its content once it is removed, by writing it onto the text in the removing edit.
- [x] Keep the editor's caret after the typed text when the control goes.
- [x] Check that replicas converge, and that Word opens the export.
- [x] Keep a one-time control locked against deletion when its contents change ([D4](spec.md)).
- [x] Remove a one-time control when a merge or node removal deletes inside it, and keep the caret at the join ([D1](spec.md)).

## Verification

- `cargo test --release -p docx-engine --test codec -- one_time keeps_its_formatting_when_typing` covers fills of every type, typing, deleting, formatting, clearing after removal, block and cell controls, undo and redo, and formatting kept after removal. Each of the five tests failed before the change it covers.
- `cargo test --release -p docx-engine --test codec -- locked_against_deletion_stays` fills every type of control in a one-time control locked against deletion, and types in a block one. Each control stays. It failed before the change.
- `cargo test --release -p docx-engine --test codec -- merging_or_removing_inside` removes a tab from an inline and a block control, joins two paragraphs of a block control, and removes a table from one. Each control goes. Removing a bookmark keeps it, and joining the paragraph before a block control is refused. Each removal case failed before the change, and the bookmark case failed without the marker exception.
- `cargo test --release -p docx-engine --test codec -- later_edits_keep clearing_a_removed a_removed_plain_text filling_a_control_inside deleting_only_a_bookmark a_one_time_control_that_declares` covers what happens after removal and at its edges. Later edits in a removed block or form control keep it removed. Clearing a removed block placeholder leaves no prompt. Later formatting of a removed plain-text control's content takes effect. Filling a control inside a one-time control removes the outer one. Deleting only a bookmark keeps the control. A control whose tags declare a namespace stays, and its export is valid. Each failed before the change it covers.
- `cargo test --release -p docx-engine --test codec -- a_paragraph_split_from a_removed_cell_control removing_a_control_inside` keeps a removed plain-text control's format on a paragraph split from it, also once the first half is emptied and joined. It refuses a column edit in a table whose removed cell control still shapes the source grid, and allows one after a control inside a cell is removed. `cargo test --release -p docx-engine-yrs --test controls -- undo_keeps_a_one_time` splits the content of a removed plain-text block control on one replica and undoes the removal on the other, and the control stays removed on both. `cargo test --release -p docx-engine-yrs --test controls -- typing_in_a_removed` types twice more in a removed inline control, and each edit redraws only its paragraph. Each failed before the change it covers.
- `cargo test --release -p docx-engine-yrs --test controls -- one_time` types in one block and one inline one-time control from two replicas. The control stays removed while either typing stands, and comes back when both are undone. A replica that joins later exports the same file. It failed before the engine change.
- `node apps/demo/scripts/check-browser.mjs one_time` types in the inline and the block control of `fixtures/generated/control-one-time.docx`, locally and in two shared tabs. The control goes, the caret stays after the typed text, the other tab agrees, and undo restores the file. It also presses Backspace at the start of the second paragraph of the `Steps` control: the control goes and the caret stays at the join. Before each editor change, its caret check failed.
- The whole browser suite passed: 33 features, 3,057 checks, in Chrome.
- With Rust 1.100.0 from rustup, `moon check --all` passed 23 tasks.
- Word 16.115.3 for Mac opened two engine exports and saved them as PDF. `verify33--typed.docx` filled both controls of `control-one-time.docx` with text, which the engine applies as typing. `verify33--forms.docx` filled a check box, a drop-down list, a combo box, a date and a block text control, and typed in an inline rich-text control, all one-time. Word showed each value where the control was, and the typed name in the bold of the control's `w:sdtPr/w:rPr`. The inputs and PDFs are under `target/word-compare/verify33--*`.

## Limits

- Check box and drop-down list fills were not checked in Word, since they change only by a click ([D1](spec.md)).
- A removed block or cell control's text keeps its own region until the file is reopened. Joining its first paragraph to the paragraph before, or its last to the one after, is refused. Word joins them.
- The value a fill leaves when it removes a check box, list or date control stays read-only until the file is reopened.
- Inserting or removing a column is refused in a table whose cell control was removed, until the file is reopened. The source grid still has the control, so the column would otherwise wait for it.
- A one-time control whose `w:sdt` or `w:sdtContent` tag declares a namespace stays when edited ([D5](spec.md)).
- Word drops `w:temporary` from a one-time control locked against deletion once it is edited. The engine keeps it ([D4](spec.md)).
