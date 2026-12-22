# One-time control decisions

Word evidence is from Word 16.115.3 for Mac on 2026-12-19 to 2026-12-21. Five probe documents hold one-time controls.

- The first holds inline plain and rich text, with and without a prompt, a check box, a drop-down list, a date, block plain and rich text, and a control around a table cell.
- The second holds inline plain text locked against deletion, inline plain text with its contents locked, block rich text locked against deletion, and a combo box, a date, a check box and a drop-down list that each show a value.
- The third holds block rich text of two paragraphs, inline rich text holding a tab, block rich text holding a table, block rich text after a plain paragraph, and inline rich text holding a bookmark.
- The fourth holds block rich text around a table of two rows and two columns, and block and inline rich text that each hold a date field.
- The fifth holds block and inline rich text that each hold a field whose result is already right, and inline rich text holding a name.

A script placed the selection with Word's scripting interface and typed, deleted or formatted with `type text`, `type backspace` and the font object, then saved. It removed a table or a bookmark with `delete`. Each case ran on its own copy. The probe and scripts are not committed.

### D1 — Typing and deleting remove the control; formatting does not

> Which edits count as changing the contents: typing and deleting, a fill of a check box, list or date, and formatting the value?

Typing and deleting in a one-time control remove it. That covers a text fill, which the engine already treats as typing, and tracked typing. Formatting the value keeps the control. A fill of a check box, list or date also removes it.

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

Typing in a combo box and a date removed them, so a change to a list or date value counts as a change to the contents. A check box and a drop-down list change only by a click. Word's scripting interface does not reach content controls, and the host does not allow scripted clicks, so those two fills were not checked in Word. They follow the clause, since a fill changes the contents. A person can check them in Word by hand. If Word keeps those controls, this decision changes.

Deleting counts whatever is deleted inside the control: text, a paragraph mark that joins two of its paragraphs, a tab, a drawing, a field or a table. The engine applies this to the merge and node removal commands as well as to a replacement. Two edits leave the contents as they were, and keep the control:

- Removing a bookmark, a permission range or a proofing mark inside it.
- Joining the paragraph before a block control to its first paragraph. The engine refuses that join, since a block control is its own text region.

### D2 — Every control the engine edits is in scope

> Which controls are in scope: inline, block and cell controls, of every type the engine edits?

All of them: inline, block and cell controls, of every type the engine fills or types in. Word removed the inline, block and cell controls it was given, of both text types. The clause does not distinguish them.

A one-time control that is also locked against deletion is the exception in [D4](#d4--a-lock-against-deletion-keeps-the-control).

### D3 — The removal is part of the edit

The edit that changes the contents also records the removal, in the same step. So:

- Undo of that edit brings the control back with its earlier contents.
- Clearing the contents afterwards does not bring the control back. The clause's note says such a control "should not return once replaced with content".
- Replicas share the removal as part of the edit. Two replicas that each change the contents each record one. Undoing one leaves the other, so the control stays removed while either edit stands.

The alternative was to work the removal out each time the document is read, from whether the contents differ from the file. It needs no writes, but clearing the contents would bring the control back, against the clause's note.

### D4 — A lock against deletion keeps the control

A one-time control whose `w:lock` is `sdtLocked` or `sdtContentLocked` stays when its contents change. The engine treats it as a control that is not one-time.

- In ECMA-376 Part 1, the `ST_Lock` value `sdtLocked`, "SDT Cannot Be Deleted", says such a control "shall not be deleted in its entirety". The temporary clause does not say which rule wins.
- Word lets the lock win. Typing in an inline and a block one-time control locked against deletion kept both controls, and Word dropped their `w:temporary`.
- The engine keeps `w:temporary` in the file it writes. Word's dropping it changes nothing a reader sees, since the lock keeps the control either way.
- `contentLocked` forbids the edit itself. Word refused to type in such a control, and the engine already refuses to fill it or type in it.

### D5 — A control whose tags declare a namespace stays

Proposed: awaiting operator approval.

A one-time control stays when its contents change if its `w:sdt` or `w:sdtContent` start tag declares a namespace binding its container does not have. The engine treats it as a control that is not one-time.

- Removing the control drops both tags. Content that uses a prefix one of them declares would then name an undeclared prefix, and the export would be malformed XML. A prefix one of them binds again would take its container's meaning instead.
- None of the files Word saved in the probes had such declarations. Whether Word ever writes them is not established.
- The engine compares the bindings the XML parser reports on the tag and on its container. Text that merely contains `xmlns` does not count.
- It also counts a declaration nothing inside uses, and one on an inline control, although an inline control's content would not need it.
- The alternative is to carry each binding onto the moved content. A removed inline control's content already keeps its bindings, since its text is rewritten in its paragraph. A removed block, cell or form control's content is lifted out instead, and is rebuilt from the file on every later edit of its paragraph. The declarations would have to be applied again on each rebuild, and to paragraphs split from it. That is more machinery than this case warrants.

### D6 — A plain-text control stays removed around content it cannot hold

Undo can bring a one-time plain-text control back after another person changed the text it left. What they did decides what happens:

- A link, a picture, or a line break in a single-line control keeps the control removed. Taking that edit back restores the control. A rich-text control can hold all three, so it returns.
- A new paragraph does not. The control returns around the first paragraph mark left, and the later ones are hidden. Their text stays, in that one paragraph. Redoing the removal shows the paragraphs again.

[00006 D3](../00006-text-content-controls/spec.md) already decides this for inline controls. This decision applies it to block and cell controls.

- The engine works it out from the shared edits each time it builds the document. It records nothing more.
- Only content a session added counts. A control in the file stays as it was, whatever the file has in it, until someone edits its contents.
- The first mark left need not be the one from the file. Emptying the first paragraph and joining it deletes that mark.

### D7 — The text keeps the control's whole-value format

The text a removed plain-text control leaves keeps the control's bold, italic and underline. Formatting given to a character afterwards wins over it.

- The format is read from where the control states it, each time the document is built. That is the opening edge of an inline control, and the file's paragraph mark for a block or cell control. So the text follows a format another person gives, or takes back, without having seen the removal.
- A paragraph made by Enter also gets a copy of the format. The copy is used only when the file's paragraph mark is gone.
- The alternative was to write the format onto the text in the edit that removes the control. It loses a format given at the same time by someone else.

### D8 — Changing a table or a field's result inside a control removes it

Proposed: awaiting operator approval.

These edits change what the control holds, so they remove it like the deletions in [D1](#d1--typing-and-deleting-remove-the-control-formatting-does-not):

- inserting or removing a row or column of a table in the control;
- updating a field, or setting its result, when the control is around the result. A control around only the field's instruction stays.

ECMA-376 says the control goes "when the its contents are modified", and does not limit how. Word does the same:

| Edit in Word | Control |
| --- | --- |
| Inserting or deleting a row or column of a table in a block control | removed |
| Updating a field in block and inline rich text | removed |
| Deleting a field in block and inline rich text | removed |
| Updating a field in block and inline rich text whose result is already right | removed |
| Typing a value over the same value in inline rich text | removed |
| A date field Word refreshes by itself when it opens the file | kept |
| Adding a link or a comment to part of the text | kept |
| Changing the paragraph style, or making the paragraph a list item | kept |

A link, a comment, a style and a list keep the control in the engine too.

Writing a value counts even when it is the value already there. That holds for typing, for filling a list or a date, and for setting a field's result. The person confirmed the value, and Word removed the control in the two cases it was given. An edit that writes nothing keeps the control:

- a tracked deletion of text already marked as deleted;
- updating fields, for each field whose result is already right.

### D9 — The shared format becomes `docx-engine.yrs/21`

Proposed: awaiting operator approval.

A replica on `docx-engine.yrs/20` reads the record of a removed control for inline controls only. It would still show a block or cell control that a new replica shows as gone, so two people in one session would export different files. A replica refuses a state with another format's name, so the two never share a session.

A `/20` session cannot be opened by the new engine. The demo keeps no sessions, so nothing stored needs migrating. [00010 D3](../00010-edits-beside-hidden-text/spec.md) made the same choice for `/20`.
