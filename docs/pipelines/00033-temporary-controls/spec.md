# One-time control decisions

Word evidence is from Word 16.115.3 for Mac on 2026-12-19 to 2026-12-24. Seven probe documents hold one-time controls.

- The first holds inline plain and rich text, with and without a prompt, a check box, a drop-down list, a date, block plain and rich text, and a control around a table cell.
- The second holds inline plain text locked against deletion, inline plain text with its contents locked, block rich text locked against deletion, and a combo box, a date, a check box and a drop-down list that each show a value.
- The third holds block rich text of two paragraphs, inline rich text holding a tab, block rich text holding a table, block rich text after a plain paragraph, and inline rich text holding a bookmark.
- The fourth holds block rich text around a table of two rows and two columns, and block and inline rich text that each hold a date field.
- The fifth holds block and inline rich text that each hold a field whose result is already right, and inline rich text holding a name.
- The sixth holds inline and block text, a prompt, a control around a table row, one whose tag declares a namespace, and two whose `w:temporary` is off.
- The seventh holds controls inside each other, one-time and ordinary, inline and block, and a table in a block control.

A script placed the selection with Word's scripting interface and typed, deleted or formatted with `type text`, `type backspace`, `type paragraph`, `insert break`, `undo` and the font object, then saved. It removed a table or a bookmark with `delete`. Each case ran on its own copy. The probe and scripts are not committed.

### D1 — Any change to the contents removes the innermost control around it

Proposed: awaiting operator approval. New since the approval: only the innermost control counts.

> Which edits count as changing the contents: typing and deleting, a fill of a check box, list or date, and formatting the value?

ECMA-376 says the control goes "when the its contents are modified", and does not limit how. So these remove it:

- typing, tracked typing, and a fill of any type, also when the value is the one already there;
- deleting text, a tab, a drawing, a field or a table, or joining two of its paragraphs;
- pressing Enter in it, or putting in a line break or a picture;
- inserting or removing a table row or column inside it;
- updating a field or setting its result, when the control is around the result.

These leave the contents as they were, and keep it:

- formatting the value, a style, a list, a link or a comment;
- removing a bookmark, a permission range or a proofing mark;
- an edit that writes nothing, such as a tracked deletion of text already marked as deleted.

A control inside another is a control of its own. An edit in it does not count as a change to the outer one, whatever the types. The clause does not say, and Word does this. It also keeps the control around a form while someone fills the fields in it.

| Edit in Word | Control |
| --- | --- |
| Typing over an inline plain-text prompt | removed; the text took the bold in the control's `w:sdtPr/w:rPr` |
| Typing in prefilled inline plain and rich text | removed |
| Backspace in prefilled inline plain text | removed |
| Typing with Track Changes on | removed; the typing is a tracked insertion, and the removal is not tracked |
| Typing in block plain and rich text | removed; the paragraph stays in the body |
| Typing in a control around a table cell | removed; the cell stays in the row |
| Bold over the whole value | kept; Word also wrote the bold into `w:sdtPr/w:rPr` |
| Typing over the value of a combo box | removed |
| Typing over the value of a date | removed |
| Typing in a check box or a drop-down list | refused, as in Word's own interface |
| Deleting the mark between two paragraphs of a block control | removed; the paragraphs joined |
| Deleting a tab in inline rich text | removed |
| Deleting a table in a block control | removed; the paragraphs around it stay |
| Deleting the mark of the paragraph before a block control | kept; Word joined the paragraphs and made the control inline, with its contents as they were |
| Deleting a bookmark in inline rich text | kept |
| Inserting or deleting a row or column of a table in a block control | removed |
| Updating a field in block and inline rich text | removed |
| Deleting a field in block and inline rich text | removed |
| Updating a field in block and inline rich text whose result is already right | removed |
| Typing a value over the same value in inline rich text | removed |
| A date field Word refreshes by itself when it opens the file | kept |
| Adding a link or a comment to part of the text | kept |
| Changing the paragraph style, or making the paragraph a list item | kept |
| Enter or a line break in block rich text, a line break in inline text | removed |
| Undo of typing in inline and block rich text | back, still one-time |
| Typing over a prompt, then deleting what was typed | removed; the prompt does not return |
| Typing in an ordinary control inside a one-time one, inline or block | both kept |
| Typing in a one-time control inside another one-time one | the inner one removed; typing again removes the outer one |
| Typing beside an inner control, or in a table, in a one-time block control | the one-time control removed; the inner one kept |
| Typing in a control whose tag declares a namespace | removed |
| Typing in a control whose `w:temporary` is `0` or `off` | kept |

Word keeps the control in two deletions the clause does not except. The engine follows the clause and removes it:

- deleting its text with Track Changes on, which Word leaves in the control, marked as deleted;
- deleting from the text of one inline control into the next, where Word keeps both.

Word's scripting interface does not click, so check box and drop-down list fills were not checked in Word. They follow the clause. If Word keeps those controls, this decision changes.

### D2 — Every control the engine edits is in scope, unless it is locked against deletion

> Which controls are in scope: inline, block and cell controls, of every type the engine edits?

All of them. The clause does not distinguish them, and Word removed the inline, block and cell controls it was given.

A control whose `w:lock` is `sdtLocked` or `sdtContentLocked` stays, and the engine treats it as one that is not one-time. The `ST_Lock` value `sdtLocked` says such a control "shall not be deleted in its entirety". The temporary clause does not say which rule wins. In Word the lock wins, for an inline and a block control. Word then drops `w:temporary`, and the engine keeps it, which changes nothing a reader sees.

### D3 — The removal is part of the edit

The edit that changes the contents also records the removal, in the same step. So:

- Undo of that edit brings the control back with its earlier contents.
- Clearing the contents afterwards does not. The clause's note says such a control "should not return once replaced with content".
- Replicas share the removal. Two people who each change the contents before they sync each record one, so the control stays removed until both edits are undone. While the control is not shown, an edit in its former text is an ordinary edit and records none.
- The shared format becomes `docx-engine.yrs/21`, for the reason in [00010 D3](../00010-edits-beside-hidden-text/spec.md): a `/20` replica would still show a removed block or cell control.

The alternative was to work the removal out on each read, from whether the contents differ from the file. Clearing the contents would then bring the control back, against the note.

### D4 — A removed plain-text control follows 00006 D3, and its text keeps its format

A one-time block or cell control behaves as [00006 D3](../00006-text-content-controls/spec.md) already decides for an inline one. Undo keeps it removed around a link, a picture or a refused line break that a session added. The engine works this out on each build and records nothing more.

A paragraph added meanwhile keeps it removed too, until that paragraph is taken back. This differs from an inline control, which returns and hides the break. Hiding it would drop a break its author never undid.

The text a removed plain-text control leaves keeps the control's bold, italic and underline. Formatting given to a character afterwards wins.

- The format is read from where the control states it: the opening edge of an inline control, or the file's paragraph mark for a block or cell control. So the text follows a format another person changes without having seen the removal. Writing the format onto the text in the edit would lose that change.
- A paragraph made by Enter also gets a copy, used only when the file's paragraph mark is gone.
