---
status: in-progress
---

# Draw legacy symbol-font bullet markers

## Problem

[Issue #68](https://github.com/mempipe/docxify/issues/68) reports that Word interprets some Symbol and Wingdings bullet markers stored as legacy byte values without the private-use offset. docxify leaves them unchanged, so it draws the wrong glyph. Pipeline 00019 addressed private-use markers only.

The operator asked to start work on #68 on 2026-12-09. This records approval to work on the issue. Acceptance remains with the operator.

## Proposed outcome

- Establish which legacy values Word interprets as symbol-font codes and which Unicode markers Word keeps.
- Draw the confirmed markers as Word does, including both available and missing Wingdings fonts.
- The translated marker is used for measurement and painting without changing the stored numbering definition.
- Add a regression fixture and compare its visible markers against Word for Mac.

## Affected users and systems

Readers and editors of DOCX documents with Symbol and Wingdings bullet markers.

## Constraints

- Keep the change in bullet rendering. Preserve the document's stored numbering text and font, ordinary text, numbered lists and other font families.
- Respect the existing private-use marker behavior from pipeline 00019.

## Open questions

None.
