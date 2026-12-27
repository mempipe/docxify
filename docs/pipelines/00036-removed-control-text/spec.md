# Decisions on the text a removed control leaves

ECMA-376 Part 1 §17.5.2.43 says a one-time control "shall be removed" when its contents are modified. Nothing of the control is then left that could limit an edit. So the engine edits what it leaves as it would after an export and reopen.

### D1 — Paragraphs join where a removed control's edge was

Overturns: 00033 D4, only that a paragraph made by Enter gets a copy of the format.

Paragraphs join when only the edges of removed controls stand between them. The edge of a control that is still shown keeps them apart, as before.

- **The join records the removal too.** A join changes the control's contents, so the clause applies to it as well. Someone else can undo the typing that removed the control. The control would then return with no paragraph of its own. So it stays removed until the join is undone as well.
- **The text keeps the control's format.** The bold, italic and underline given to a plain-text control's whole value are recorded once, on its opening edge or paragraph mark, as [00006 D3](../00006-text-content-controls/spec.md) says. A join can delete that mark. What was recorded on it stays in the shared text, and is read from there. So there is no copy that an undo of the format would miss. Text that takes after the control's text reads this format, wherever the text is now, and nothing is written onto the text. So a format someone else gives a letter at the same moment holds, and so does one given to the whole value.

Word 16.115.3 for Mac was measured on 2026-12-27 through its scripting interface, after typing had removed the control:

| Edit in Word | Result | Here |
| --- | --- | --- |
| Backspace at the start of the control's text, or of the paragraph after it | Joined, with the format of the first paragraph | Same |
| The same, where the control's whole value was bold | Joined, and the value stays bold | Same |
| Undo of the join, then of the typing | The paragraphs split, then the control returns | Same |
| Backspace where the edge of another control is still shown | Not joined | Same |

Three rare cases remain, each with two people. No text is lost, and every replica shows the same document.

- **Two people join the same two paragraphs at once,** each deleting a different paragraph mark. If those paragraphs come right after a one-time control, their text has no mark of its own left. It then joins the control's last paragraph when the control is removed. Keeping them apart would need a stored paragraph that nobody made.
- **The same can happen before a one-time control.** Two people join the first two paragraphs at once, and one of them has just emptied the first. Only an empty paragraph with no mark is left before the control. It goes when the control is removed, and undo brings it back.
- **Someone merges away an empty first paragraph inside a removed control,** and the other person then undoes their own edits around it. The control returns around text that has no paragraph mark. Typing in it moves that text to the paragraph before.

### D2 — Filling a one-time check box, list or date writes text

Overturns: 00006 D3, only that these fills are assignments, and only for a one-time control the fill removes.

The fill removes the control and writes its value as ordinary text where the control was. In an ordinary control, a fill is still an assignment.

- **Two people who fill the same control both leave their value.** With an assignment, one value replaces the other. But the control is gone, so these are two people typing in the same place, and typing never discards what someone else wrote.
- **Undo never removes someone else's text.** If another person typed in the value, their text stays when the fill is undone. The control then returns beside that text if it was in a line. If it was around a paragraph, it stays removed while the text is there, or while someone else's deletion of that paragraph stands.

That the value is ordinary text follows from the clause. These two rules do not: ECMA-376 does not cover editing by several people, and Word was not measured with two.

The alternative was to keep the assignment and let edits reach inside it. That needs a second way to store text, with its own typing, formatting, comments and undo.

Word 16.115.3 for Mac was measured on 2026-12-27 with real mouse clicks on one-time controls, in a line and around a paragraph:

| Edit in Word | Result | Here |
| --- | --- | --- |
| Choose an entry from a drop-down list's menu | The control is removed, and the entry stays as ordinary text | Same |
| Pick a day in a date's calendar | The control is removed, and the date stays as ordinary text | Same |
| Click a check box | The control is removed, and the ticked box stays as ordinary text | Same |
| Type and Backspace in the chosen entry, then undo each step | Edited like any text. The last undo brings the control back with its earlier text | Same |
| Backspace at the start of a date picked around a paragraph | Joined to the paragraph before. Undo splits them | Same |

Word also opened a file exported here after fills, joins and corrections, and showed the same text.

### D3 — The shared format becomes `docx-engine.yrs/22`

A `/21` replica would read these edits differently. It would keep joined paragraphs apart, and it does not know the place where a value around a paragraph is written. Two versions in one session would then show different documents. So sessions saved by 0.4.0 are refused, as the intent allows. DOCX files are not affected.
