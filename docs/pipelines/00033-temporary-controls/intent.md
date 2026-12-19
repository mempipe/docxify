---
status: in-progress
---

# One-time controls stay after they are edited

## Problem

A content control can state `w:temporary`, which marks it as one-time placeholder text. ECMA-376 Part 1 §17.5.2.43 says the control "shall be removed from the WordprocessingML document when the its contents are modified". Its note says such a control "should not return once replaced with content".

The engine keeps the control. Someone fills a one-time prompt, such as a template's "Click here to enter text", and the value stays wrapped in the control. In the file, it is still a control. Clearing it can bring the prompt back.

Pipeline 00006 records this as a limit. In the same check, Word 16.109.1 for Mac removed the wrapper when typing replaced a one-time inline plain-text prompt.

[Issue #98](https://github.com/mempipe/docxify/issues/98) lists it as a gap. [00029 D6](../00029-standards-and-licensing/spec.md) recommends it among the first small gaps. The operator asked to start it on 2026-12-19.

## Proposed outcome

When a person changes the contents of a control that states `w:temporary`, the control is removed, and its new contents stay in place.

- Inspection no longer reports the control.
- Export writes the contents without the control's `w:sdt`.
- Undo brings the control back with its earlier contents.
- Two replicas that make the same edit converge.
- Tests cover these. Word opens the exported file and shows the contents without the control.

## Affected users and systems

- People filling in templates and forms in the editor.
- Programs that edit documents through the engine or its replica.

## Constraints

- A control without `w:temporary`, or with it turned off, keeps today's behavior.
- A one-time control whose contents are not changed is exported as it was.
- Documents opened and exported without edits are unchanged.

## Open questions

- Which edits count as changing the contents: typing and deleting, a fill of a check box, list or date, and formatting the value?
- Which controls are in scope: inline, block and cell controls, of every type the engine edits?
