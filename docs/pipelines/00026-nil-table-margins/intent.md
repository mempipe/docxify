---
status: done
---

# Honor nil table-level cell margins as zero

## Problem

[Issue #83](https://github.com/mempipe/docxify/issues/83) reports that Word treats a `w:type="nil"` edge in a table's `w:tblCellMar` as zero. The engine treats it as unstated and keeps the inherited margin, so the text sits away from a cell edge that Word draws it against. Pipeline 00025 found the difference and left it out of scope.

The operator asked to start work on #83 on 2026-12-11. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

- In table-level margins, an edge that is nil, or that otherwise states no width in twips, resolves to zero as in Word instead of inheriting.
- In a cell's own margins, an edge that states no `w:w` resolves to zero as in Word. A nil edge that states one still inherits.
- Other width readers are unaffected.
- Regression coverage distinguishes the table and cell cases, and the rendered output is checked against Word.
- The stored DOCX formatting is unchanged when a document is opened and rendered.

## Affected users and systems

People reading and editing documents whose tables remove a margin with a nil edge. The engine's effective cell margins and the editor's layout.

## Constraints

- Keep the margin cascade from pipeline 00025 D1.

## Open questions

None.
