# Editing Word text content controls

### D1 — Copy the visible prompt

Plain text and HTML include a selected, visible prompt. The prompt contributes no editable characters. Typing at the prompt replaces it.

### D2 — Format the whole plain-text value

Bold, italic and underline apply to the whole value, including concurrent typing. A selection extending outside the control also formats the selected surrounding text. Word applies the same character formatting throughout a plain-text control, even when only one word is selected. The Open XML definition of `w:text` requires the same behavior. [Word documentation](https://learn.microsoft.com/en-us/dotnet/api/microsoft.office.tools.word.plaintextcontentcontrol) · [Open XML plain-text controls](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.sdtcontenttext)

Clearing and reopening preserves the format for the next character. The exporter writes the entry format into the control’s `w:sdtPr/w:rPr`, or into the paragraph mark for a block paragraph without a visible prompt. The DOCX format defines the control’s run properties as the format for text entered in place of a prompt. [Open XML run properties](https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.runproperties)

### D3 — Edit the value within its original control

Proposed: awaiting operator approval.

A fill of an editable text control replaces its text and merges with concurrent typing. Check boxes, lists, dates and inline text controls locked against deletion still take fills as assignments. Typing at the end of a named label extends that label, even when the next control starts there. A wrapped cell occupies its table position, including when it is read-only or spans rows.

The opening edge of an inline control or the paragraph mark of a block value carries the plain-text control’s explicit formatting changes. Tracked replacement text inside a plain-text control takes the destination run’s formatting. Creating a hyperlink in the value or across either edge is refused, including when the control is empty.

- Two permanent positions in the paragraph name the source inline control. Its tag, alias, ID and run properties come from the file. The text between the positions is its value.
- The editor represents an editable inline control as one ProseMirror node with inline content. The points `before` and `after` are outside. The points `start` and `end` are inside. They coincide when the value is empty. Arrow keys can reach the inside caret and either outside position. A paragraph split preserves these distinctions, including at a paragraph end.
- Clearing the value keeps the control available for retyping. Backspace at an empty inline control can remove it. An untracked selection across both edges normally removes the control and its value. A replacement confined to the result control of a complex Word field follows D6. Crossing just one edge of a populated control preserves it. Tracked deletion keeps a populated control. A tracked selection covering an entire empty control or its displayed prompt is refused.
- Each removal is independently undoable. Once every removal is undone, the control returns around the surviving content if it can hold that content. A link or picture keeps a plain-text control inactive, as does a soft break in a single-line control. The content stays visible. Removing the incompatible edit restores the control. A paragraph break inserted while the control was absent stays stored. Restoring the control hides the break, and redoing the removal reveals it.
- If someone formats a single character while a plain-text control is removed, restoring the control shows its whole-value formatting again. Redoing the removal reveals the character’s own formatting. A rich-text control can display that character’s formatting in both states.

### D4 — Derive prompts from the source document

Proposed: awaiting operator approval.

Clearing a control that originally showed a prompt restores the prompt from the opened DOCX while the control exists. Joining paragraphs in a block or cell control keeps the source paragraph that can restore it. Clearing a prefilled inline control with no source prompt exports an empty value.

In Word 16.109.1 for Mac, clearing `Ada` with Backspace or by selecting its three characters and pressing Delete kept both plain and rich inline controls. Word saved an empty value with the caret inside and five placeholder spaces after it left. Shared export derives one result regardless of the collaborators’ caret locations. The engine uses the saved prompt content and does not resolve the glossary building block.

### D5 — Preserve imported annotations and undo session comments

Proposed: awaiting operator approval.

Deleting the last selected character of a session comment made entirely on text in one control removes its thread. Undo can restore both. The comment payload records where the selection was made. A point comment or a selection extending outside the control can keep an anchor there after clearing. The anchor can suppress the prompt. The control still accepts typing.

A new comment in a plain-text inline control exports its reference run after the control. Imported references retain their source position. Clearing imported commented text can leave a point comment, and a fill that would replace a saved comment marker is refused. An imported tracked insertion keeps its original XML and revision identity. A whole-value formatting command is refused if it would need to change protected text in the control.

### D6 — Match desktop Word when editing a field result or a one-time prompt

Proposed: awaiting operator approval.

An inline plain-text control wholly inside an unlocked complex field result accepts typing at either inside edge. Replacing the value keeps the instruction, all three field delimiters, and the control. With Track Changes off, replacing exactly the control from its outer opening edge to its outer closing edge with text has the same result. Explicit control removal still removes the complete field.

Within a complex field, a rich-text control, a control in a locked field, or a control containing its own field delimiters stays whole. An inside text edit is refused and the instruction survives.

The first edit to the value of a one-time inline text control (`w:temporary`) consumes its wrapper. This includes a fill or an allowed soft break. Surviving text keeps its formatting. Deleting the new text leaves ordinary document content. Undo restores the wrapper and its original value or prompt. With tracking on, Word revision markup records the text change only. Block and cell controls retain their wrappers. [Word’s one-time control setting](https://learn.microsoft.com/en-us/office/vba/api/word.contentcontrol.temporary)

Whole-value formatting from D2 also applies when the selected letter belongs to a run with a saved formatting revision. The edit preserves the run’s `w:rPrChange` and its history.

Word 16.109.1 on macOS 26.5.2 accepted both selections in the `DOCPROPERTY Title` fixture with Track Changes off. The letters occupied positions 25 through 27. The outer selection spanned positions 24 through 28. Word saved `X` inside the control in both cases. Selecting only `A` and applying italic saved all of `Ada` in one italic run with the formatting revision. Typing over the one-time prompt removed its wrapper on the first save.
