# One-time control decisions

Word evidence is from Word 16.115.3 for Mac on 2026-12-19. The probe document holds one one-time control per paragraph: inline plain and rich text, with and without a prompt, a check box, a drop-down list, a date, block plain and rich text, and a control around a table cell. A script placed the selection with Word's scripting interface and typed, deleted or formatted with `type text`, `type backspace` and the font object, then saved. Each case ran on its own copy. The probe and scripts are not committed.

### D1 — Typing and deleting remove the control; formatting does not

Proposed: awaiting operator approval.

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

Word's scripting interface does not reach content controls, and the host does not allow scripted clicks, so check box, list and date fills were not checked in Word. They follow the clause, since a fill changes the contents. A person can check them in Word by hand. If Word keeps those controls, this decision changes.

### D2 — Every control the engine edits is in scope

Proposed: awaiting operator approval.

> Which controls are in scope: inline, block and cell controls, of every type the engine edits?

All of them: inline, block and cell controls, of every type the engine fills or types in. Word removed the inline, block and cell controls it was given, of both text types. The clause does not distinguish them.

Not checked: a one-time control that is also locked against deletion (`w:lock` of `sdtLocked`). It follows the same rule.

### D3 — The removal is part of the edit

Proposed: awaiting operator approval.

The edit that changes the contents also records the removal, in the same step. So:

- Undo of that edit brings the control back with its earlier contents.
- Clearing the contents afterwards does not bring the control back. The clause's note says such a control "should not return once replaced with content".
- Replicas share the removal as part of the edit. Two replicas that each change the contents each record one. Undoing one leaves the other, so the control stays removed while either edit stands.

The alternative was to work the removal out each time the document is read, from whether the contents differ from the file. It needs no writes, but clearing the contents would bring the control back, against the clause's note.
