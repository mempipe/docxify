---
status: in-progress
---

# Which default style applies

## Problem

[Issue #98](https://github.com/mempipe/docxify/issues/98) reports that the engine picks the first default style by ID. Renaming a style can change the layout even if its definition and position stay the same.

On 2026-12-13 the operator approved using the last declared default alongside the toggle fix.

## Proposed outcome

For paragraph, table and character styles, the last declared default of each type wins. The editor and engine agree on the selection. Explicit references still work. Unstyled runs stay unstyled.

## Affected users and systems

Readers and editors of documents with multiple defaults, including people adding links.

## Constraints

Keep the original style definitions on export.

## Open questions

None.
