# One-time controls

- [x] Check in Word which edits remove a one-time control, and in which controls ([D1](spec.md), [D2](spec.md)).
- [x] Read `w:temporary` at import, without changing the inspection.
- [x] Record the removal in the edit that types, deletes or fills, and give a removed block, cell or form control's place to its content when the document is built ([D3](spec.md)).
- [x] Keep a plain-text control's whole-value formatting on its content once it is removed.
- [x] Keep the editor's caret after the typed text when the control goes.
- [x] Check that replicas converge, and that Word opens the export.
- [x] Keep a one-time control locked against deletion when its contents change ([D4](spec.md)).

## Verification

- `cargo test --release -p docx-engine --test codec -- one_time keeps_its_formatting_when_typing` covers fills of every type, typing, deleting, formatting, clearing after removal, block and cell controls, undo and redo, and formatting kept after removal. Each of the five tests failed before the change it covers.
- `cargo test --release -p docx-engine --test codec -- locked_against_deletion_stays` fills every type of control in a one-time control locked against deletion, and types in a block one. Each control stays. It failed before the change.
- `cargo test --release -p docx-engine-yrs --test controls -- one_time` types in one block and one inline one-time control from two replicas. The control stays removed while either typing stands, and comes back when both are undone. A replica that joins later exports the same file. It failed before the engine change.
- `node apps/demo/scripts/check-browser.mjs one_time` types in the inline and the block control of `fixtures/generated/control-one-time.docx`, locally and in two shared tabs. The control goes, the caret stays after the typed text, the other tab agrees, and undo restores the file. Before the editor change, the caret check failed for both controls.
- The whole browser suite passed: 33 features, 3,050 checks, in Chrome.
- With Rust 1.100.0 from rustup, `moon check --all` passed 23 tasks.
- Word 16.115.3 for Mac opened two engine exports and saved them as PDF. `verify33--typed.docx` filled both controls of `control-one-time.docx` with text, which the engine applies as typing. `verify33--forms.docx` filled a check box, a drop-down list, a combo box, a date and a block text control, and typed in an inline rich-text control, all one-time. Word showed each value where the control was, and the typed name in the bold of the control's `w:sdtPr/w:rPr`. The inputs and PDFs are under `target/word-compare/verify33--*`.

## Limits

- `MergeParagraphs` and `RemoveNode` of content inside a one-time control do not remove it. The editor sends Backspace and Delete as `ReplaceRange`, which does.
- Check box and drop-down list fills were not checked in Word, since they change only by a click ([D1](spec.md)).
- Word drops `w:temporary` from a one-time control locked against deletion once it is edited. The engine keeps it ([D4](spec.md)).
