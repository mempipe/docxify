# One-time controls

- [x] Check in Word which edits remove a one-time control, and in which controls ([D1](spec.md), [D2](spec.md)).
- [x] Read `w:temporary` at import, unless the control must stay ([D2](spec.md)). Report it in the inspection: the editor needs it to tell a control that can leave its contents behind from one that comes and goes with them.
- [x] Record the removal in the edit that changes the contents. When the document is built, give a removed block, cell or form control's place to its content, which takes the namespaces the control's tags declared ([D1](spec.md), [D3](spec.md)).
- [x] Keep a plain-text control's format on its content, and bring the control back only around content it can hold ([D4](spec.md)).
- [x] Keep the editor's caret in place when the control goes and when it returns.
- [x] Check that replicas converge, and that Word opens the export.

## Verification

Each new test failed before the change it covers, or with the line it guards taken out.

- `cargo test --release -p docx-engine -p docx-engine-yrs` passed 603 tests, 50 of them new. The new ones are in `crates/docx-engine/tests/codec/controls.rs` and `crates/docx-engine-yrs/tests/controls.rs`. They cover:
  - the edits that remove a control ([D1](spec.md)), in inline, block and cell controls, nested ones included, and formatting or removing a bookmark, which keep it. No test checks that a style, a list, a link or a comment leaves a control that was never removed in place: those commands never record a removal;
  - the controls that stay ([D2](spec.md)), and a control whose `w:temporary` is off, also with spaces around the value;
  - undo, redo, clearing, and edits from two replicas, compared with a fresh export after each sync ([D3](spec.md));
  - what a removed plain-text control's text keeps, and what keeps the control removed after undo ([D4](spec.md)).
- `moon check --all` passed 23 tasks with Rust 1.100.0 from rustup.
- The whole browser suite passed in Chrome: 33 features, 3,103 checks. `node apps/demo/scripts/check-browser.mjs one_time` is the new one. It checks the caret after typing, joining, splitting, tracked deletion and undo, in nested controls and in a second tab.
- A temporary test, not committed, ran random sequences of 16 edits, undos, redos and syncs on two replicas. They typed, split, joined, linked, formatted, made lists, tracked deletions, and changed tables and fields, in and around one-time controls: inline, block, cell, nested, side by side, around parts of a field, and in merged cells.
  - After every step the shown document matched a fresh export, except where a namespace is declared, listed below. No plain-text control held content or mixed formatting it cannot. After every sync the replicas agreed and the export opened.
  - The final engine ran 10,800 sequences, and 7,500 more where each control's tags declare a namespace its content uses. All passed but a few, which stop on a crash `main` also has: insert a row or column, press Enter in an empty new cell, join the paragraphs, then undo.
- A second temporary test made the same edits in two tables that differ only in `w:temporary`: 3,000 sequences of typing, inserting and removing rows, undo and redo, in tables with merged cells in and beside cell controls. The cells were the same after every edit. The tables differed only where a control still in place refused a row copy.
- A third temporary test ran the same 9,800 sequences on `main` and on this branch, with ordinary controls only. The exports were the same in all but eight. In those, two people had joined the same paragraphs at once. `main` then gave the text the format of the control before it, and in four of them showed a document that differed from its export. This branch did neither.
- Typing in the first paragraph of a 4,000-paragraph document took 730 µs per keystroke, against 706 µs on `main`: the best of five runs of 300 keystrokes through the replica, in a native release build. The browser build was not measured.
- A temporary check, not committed, compared where the next letter lands. It ran 6,576 edits in three documents, at every position and short selection: typing, Backspace, Delete, Enter, Shift+Enter and paste, with Track Changes on and off. It typed after each edit, after undo and after redo. The controls were inline, around paragraphs and tables, and directly inside each other. One document repeats the same letters in and beside its controls.
  - One-time controls against the same controls without `w:temporary`: the letter landed in the same place of the text after every edit and redo. After undo it differed in 56 cases. In each, the letters that came back are also beside the change, and the text alone cannot tell which ones they are. Plain text has the same limit, also on `main`. In about 90 more, the letter went inside the end of the restored one-time control instead of just after it.
  - Ordinary controls against `main`: the letter landed in the same place after every edit. After redo it now always follows the text typed last. On `main` it did not in about two of five redos. After undo it differed in 334 cases. In most of them `main` put it in a paragraph or control the undo did not change. In a few, where undo restored a paragraph typed or pasted over with Track Changes on, it now lands one paragraph after where `main` put it.
- Word 16.115.3 for Mac opened two engine exports and saved them as PDF. `verify33--typed.docx` filled both controls of `control-one-time.docx` with text, which the engine applies as typing. `verify33--forms.docx` filled a check box, a drop-down list, a combo box, a date and a block text control, and typed in an inline rich-text control, all one-time. Word showed each value where the control was, and the typed name in the bold of the control's `w:sdtPr/w:rPr`. The inputs and PDFs are under `target/word-compare/verify33--*`.

## Limits

The follow-ups are in #106.

Until the file is reopened, a removed control still shapes a few things:

- A removed block or cell control's text keeps its own region. Joining its first paragraph to the paragraph before, or its last to the one after, is refused. Word joins them.
- What a check box, list or date fill left, and what a removed read-only control held, stays read-only.
- In a table whose cell control was removed, inserting or removing a column is refused. A copied row gets a plain cell in that place, without its shading or paragraph format.

Others:

- "Update fields now" skips a field whose result is already right, so a one-time control around it stays. Word removed it.
- A control around a whole table row stays. The engine preserves such a row and refuses edits in it, as it does in a group, a building block, a citation and a data-bound control. Word removed the control around a row.
- `w:val=" 0 "`, with spaces, turns `w:temporary` off, as the schema's boolean type says. Word read it as on.
- Check box and drop-down list fills were not checked in Word ([D1](spec.md)).
- An edit made while the control is not shown does not keep it removed ([D3](spec.md)). So undoing the edit that removed it brings it back around text someone else typed since. If a link or a second paragraph was all that kept it removed, taking that back does the same. The next edit in its text removes it.
- Joins can delete the paragraph marks that hold a plain-text control's format ([D4](spec.md)).
  - If someone takes the format back, and the file's own paragraph is then joined away, a paragraph split from it shows the format again.
  - Undoing a split after others joined the paragraphs can lose the format. If no mark is left, bold, italic and underline given to the restored control do nothing until the file is reopened.
- After a removed control's paragraph is split, the shown document can declare a namespace on a run where a fresh export declares it on the paragraph. The two mean the same, and a saved file is always a fresh export.
- A control that states `w:temporary` only inside an `mc:AlternateContent` stays, as on `main`. The engine does not choose between compatibility branches, and removing a control the chosen branch does not ask to remove would be worse.
