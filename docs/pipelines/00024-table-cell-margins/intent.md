---
status: in-progress
---

# Resolve table cell margins as Word does

## Problem

[Issue #56](https://github.com/mempipe/docxify/issues/56) reports that the engine gives every table cell default left and right margins of 108 twips (5.4pt) even when the document's table style sets no margins. Word draws those cells without padding in the measured nested table.

The operator asked to start work on #56 on 2026-12-10. Acceptance remains with the operator.

## Proposed outcome

- Measure Word's cell margins with and without a default table style and with a named style that declares no margin.
- Resolve the cell margins as Word does, retaining the explicit table and cell overrides and style inheritance.
- Add a regression check covering a table whose styles set no cell margins, and compare the rendered fixture against Word.

## Affected users and systems

People reading and editing documents with tables. The engine's effective cell formatting and the editor's layout.

## Constraints

- Keep the current table geometry and conditional-formatting rules except where resolving the cell margins requires change.
- Do not change a table's position for older Word compatibility modes (#54) or its automatic column sizing (#55).
- Keep the stored document's formatting unchanged by opening or drawing it.

## Open questions

None.
