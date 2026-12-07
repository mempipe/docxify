---
status: in-progress
---

# Draw symbol-font bullets

## Problem

[Issue #62](https://github.com/mempipe/docxify/issues/62) reports that Word's default round bullet and other Symbol-font bullets draw as empty boxes in Chrome on macOS. Word stores the bullet as a private-use character in the numbering level, where the font determines its meaning. The browser draws the character as Unicode, where the installed Symbol font has no glyph for it. Wingdings can have the same problem on a machine without that font.

On 2026-12-07 the operator asked to start work on #62. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- Word's default round Symbol bullet and other mapped Symbol bullets draw their Unicode equivalents rather than empty boxes.
- Wingdings bullets keep their glyphs when the font is available. Otherwise the editor draws their mapped Unicode equivalents.
- An unmapped private-use bullet draws a plain bullet.
- The displayed marker is used for both measurement and painting. The document's stored numbering text and font are unchanged by opening and drawing it.
- A fixture is checked against Word for Mac and a regression check covers the missing-font case.

## Affected users and systems

Readers and editors of DOCX files in the browser, including Mempipe's viewer. The editor's list-marker layout.

## Constraints

- Keep this a rendering change. Do not alter the engine's numbering model, stored bullet definitions, or ordinary text.
- The package ships no Mempipe styling ([00013 D2](../00013-editor-demo-redesign/spec.md)).

## Open questions

None.
