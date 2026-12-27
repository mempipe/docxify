---
status: in-progress
---

# Text a one-time control leaves cannot be edited like the text around it

## Problem

A one-time content control (`w:temporary`) is removed when its contents are edited, since [00033](../00033-temporary-controls/intent.md). What it leaves should then be ordinary text. Two edits that work in ordinary text are refused there until the document is exported and opened again. [Issue #106](https://github.com/mempipe/docxify/issues/106) lists both.

### A filled-in value is read-only

Someone picks a date in a one-time date control. The control goes, and the date stays. They then try to correct the date by typing, or to delete it. The engine refuses both.

It is the same for a drop-down list, a combo box and a check box, inside a line and around a paragraph.

### Paragraphs do not join

Someone types in a one-time control around a paragraph, and the control goes. They then press Backspace at the start of that paragraph, or Delete at its end. The engine refuses to join it to the paragraph before or after. It also refuses to delete a selection that crosses either place, with Track Changes on or off.

### What was measured

Each edit was made on `main` at `a2ef764`, and again after an export and reopen. All were refused before the reopen, and all worked after it.

ECMA-376 Part 1 §17.5.2.43 says the control "shall be removed" when its contents are modified. So no control is left that could limit these edits.

Word 16.115.3 for Mac was measured on 2026-12-27 through its scripting interface, with the paragraphs `Before`, `Ada` in a one-time control, and `After`:

| Edit in Word, after typing removed the control | Result |
| --- | --- |
| Backspace at the start of `Ada`, in a rich-text and a plain-text control | Joined to `Before`, with the paragraph format of `Before` |
| Backspace at the start of `After`, in a rich-text and a plain-text control | Joined to `Ada`, with the paragraph format of `Ada` |
| Undo twice after the first join | The first undo splits the paragraphs again. The second brings the control back |
| Typing again in the value of a date control | Typed |

Picking a date from the control's own menu was not measured in Word, because its scripting interface does not click.

## Proposed outcome

- After a check box, list or date fill removes a one-time control, the value can be typed in, deleted and formatted like the text beside it.
- After a one-time control around paragraphs is removed, its first paragraph joins to the paragraph before it, and its last to the paragraph after it. Deleting or typing over a selection across either place also works, with Track Changes on or off.
- Each of these edits gives the same document as making it after an export and reopen.
- Undo takes back one edit at a time, and then brings the control back with its earlier contents.
- Two replicas that make these edits, in any order, show the same document. It matches a fresh export.
- Regression tests cover this, and fail without the fix.

## Affected users and systems

- People filling in templates and forms in the editor.
- Programs that edit documents through the engine or its replica.
- Hosts that store shared sessions, if the format changes. See the constraints.

## Constraints

- A control that is still there keeps today's behavior. A date, list or check box is still filled, and not typed in. Text still does not join across the edge of a control that is shown.
- A document nobody edits is exported as it was.
- The format of shared sessions may change from `docx-engine.yrs/21`. Then sessions saved by 0.4.0 do not open in the next release, as with 0.3.1 and 0.4.0. If the build finds a sound way to avoid it, the format stays.
- Out of scope: inserting or removing a column in a table where a one-time control around a cell was removed. It is refused until the file is reopened. It has a different cause, in how the table's columns are counted.
- Out of scope: the contents of a one-time control that the engine neither fills nor types in, such as one bound to data. Updating a field in it removes the control, and the rest of its text stays read-only until the file is reopened.

## Open questions

None.
