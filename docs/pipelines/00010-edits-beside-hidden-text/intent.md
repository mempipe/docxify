---
status: in-progress
---

# Edits beside hidden text

## Problem

Word hides text formatted as hidden, and so does docxify's page. Pipeline 00007 made the arrow keys pass over hidden text as Word does. Edits made beside hidden text can still change it without the page showing why.

- **Deleting erases hidden text.** [Issue #9](https://github.com/mempipe/docxify/issues/9): with visible `AB`, hidden `secret` and visible `CD`, Delete just before the hidden run stored `ABecretCD`, and Backspace just after it stored `ABsecreCD`. The page did not change, but the stored text did.
- **Typing becomes hidden.** [Issue #17](https://github.com/mempipe/docxify/issues/17): a click just right of a hidden run puts the caret after it. Text typed there joins the hidden run and never shows. The issue's comment lists other ways to reach the same place:
  - Home, or Up or Down into a line's first column, when a hidden run starts the line;
  - typing at a paragraph's start, before a hidden run that opens the paragraph;
  - ArrowLeft when one visible character separates two hidden runs.

On 2026-12-03 the operator started work on issues #9 and #17 together. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- Delete and Backspace beside a hidden run leave the hidden text as it was, with Track Changes on and off.
- Text typed beside a hidden run is visible, wherever the caret got there: a click on either side, Home, Up or Down, the arrow keys, or a paragraph's start.
- Each case holds inside a line and at a line wrap, and checks the painted text, the exported document and undo.

## Affected users and systems

People editing a document with hidden text in the browser editor, `@mempipe/docxify-editor`, and the demo that uses it.

## Constraints

- Where the behavior is a choice, follow Word.
- Visible text keeps the browser's native character boundaries when deleted.

## Open questions

- "Whether a click should stop before the hidden run, as the arrow keys do since #16, or the typed text should leave the hidden run."
