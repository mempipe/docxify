# One-time controls

- [x] Check in Word which edits remove a one-time control, and in which controls ([D1](spec.md), [D2](spec.md)).
- [x] Read `w:temporary` at import, without changing the inspection.
- [x] Record the removal in the edit that types, deletes or fills, and give a removed block, cell or form control's place to its content when the document is built ([D3](spec.md)).
- [x] Keep a plain-text control's whole-value formatting on its content once it is removed ([D7](spec.md)).
- [x] When undo brings a plain-text control back, keep it removed around a link, picture or refused line break, and hide paragraphs added meanwhile ([D6](spec.md)).
- [x] Keep the editor's caret after the typed text when the control goes.
- [x] Check that replicas converge, and that Word opens the export.
- [x] Keep a one-time control locked against deletion when its contents change ([D4](spec.md)).
- [x] Remove a one-time control when a merge or node removal deletes inside it, and keep the caret at the join ([D1](spec.md)).

## Verification

- `cargo test --release -p docx-engine --test codec -- one_time keeps_its_formatting_when_typing` covers fills of every type, typing, deleting, formatting, clearing after removal, block and cell controls, undo and redo, and formatting kept after removal. Each of the five tests failed before the change it covers.
- `cargo test --release -p docx-engine --test codec -- locked_against_deletion_stays` fills every type of control in a one-time control locked against deletion, and types in a block one. Each control stays. It failed before the change.
- `cargo test --release -p docx-engine --test codec -- merging_or_removing_inside` removes a tab from an inline and a block control, joins two paragraphs of a block control, and removes a table from one. Each control goes. Removing a bookmark keeps it, and joining the paragraph before a block control is refused. Each removal case failed before the change, and the bookmark case failed without the marker exception.
- `cargo test --release -p docx-engine --test codec -- later_edits_keep clearing_a_removed a_removed_plain_text filling_a_control_inside deleting_only_a_bookmark a_one_time_control_that_declares` covers what happens after removal and at its edges. Later edits in a removed block or form control keep it removed. Clearing a removed block placeholder leaves no prompt. Later formatting of a removed plain-text control's content takes effect. Filling a control inside a one-time control removes the outer one. Deleting only a bookmark keeps the control. A control whose tags declare a namespace stays, and its export is valid. Each failed before the change it covers.
- `cargo test --release -p docx-engine --test codec -- a_paragraph_split_from a_removed_cell_control removing_a_control_inside an_unedited_one_time` covers four cases. A paragraph split from a removed plain-text control keeps its format, also once the first half is emptied and joined. A column edit is refused in a table whose removed cell control still shapes the source grid, and allowed in the table around that one. It is allowed after a control inside a cell is removed. A one-time plain-text control nobody edited is exported as it was around a bookmark, a link, a line break or two paragraphs. Each failed before the change it covers.
- `cargo test --release -p docx-engine-yrs --test controls -- undo_ undoing_a_whole a_removed_one_time` edits block and cell controls from two replicas, and compares the shown document with a fresh export after each sync. A line break or a link added while the control was removed keeps it removed after undo, and taking that edit back restores the file ([D6](spec.md)). A split leaves the control around one paragraph with its own properties, also when the file's paragraph mark is gone, and redo shows the split. A prompt comes back too. A whole-value format given at the same time as the removal stays on the text, inline controls included, and undoing it after a split clears it from both paragraphs ([D7](spec.md)). Each failed before the change it covers.
- `cargo test --release -p docx-engine-yrs --test controls -- typing_in_a_removed` types twice more in a removed inline control, and each edit redraws only its paragraph. It failed before the change it covers.
- A temporary test, not committed, ran 72,000 random sequences of 14 edits, undos, redos and syncs on two replicas, over an inline, a block and a cell control. The shown document matched a fresh export after every step, the replicas agreed after every sync, and no restored control held content it cannot. On the code before D6 it failed within three sequences.
- `cargo test --release -p docx-engine-yrs --test controls -- one_time` types in one block and one inline one-time control from two replicas. The control stays removed while either typing stands, and comes back when both are undone. A replica that joins later exports the same file. It failed before the engine change.
- `node apps/demo/scripts/check-browser.mjs one_time` types in the inline and the block control of `fixtures/generated/control-one-time.docx`, locally and in two shared tabs. The control goes, the caret stays after the typed text, the other tab agrees, and undo restores the file. It also presses Backspace at the start of the second paragraph of the `Steps` control: the control goes and the caret stays at the join. Before each editor change, its caret check failed.
- The whole browser suite passed: 33 features, 3,057 checks, in Chrome.
- With Rust 1.100.0 from rustup, `moon check --all` passed 23 tasks.
- Word 16.115.3 for Mac opened two engine exports and saved them as PDF. `verify33--typed.docx` filled both controls of `control-one-time.docx` with text, which the engine applies as typing. `verify33--forms.docx` filled a check box, a drop-down list, a combo box, a date and a block text control, and typed in an inline rich-text control, all one-time. Word showed each value where the control was, and the typed name in the bold of the control's `w:sdtPr/w:rPr`. The inputs and PDFs are under `target/word-compare/verify33--*`.

## Limits

- Check box and drop-down list fills were not checked in Word, since they change only by a click ([D1](spec.md)).
- A removed block or cell control's text keeps its own region until the file is reopened. Joining its first paragraph to the paragraph before, or its last to the one after, is refused. Word joins them.
- The value a fill leaves when it removes a check box, list or date control stays read-only until the file is reopened.
- A paragraph made by Enter in a removed plain-text control's text keeps a copy of the format it had then. If someone takes the format back, and the file's own paragraph is then emptied and joined away, the text takes the copy's format again ([D7](spec.md)).
- Inserting or removing a column is refused in a table whose cell control was removed, until the file is reopened. The source grid still has the control, so the column would otherwise wait for it.
- A one-time control whose `w:sdt` or `w:sdtContent` tag declares a namespace stays when edited ([D5](spec.md)).
- Word drops `w:temporary` from a one-time control locked against deletion once it is edited. The engine keeps it ([D4](spec.md)).
