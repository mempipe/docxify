---
status: in-progress
---

# Keep the toolbar unavailable while opening

## Problem

[Issue #66](https://github.com/mempipe/docxify/issues/66) reports that the toolbar acts as if a document were open while its pages are loading, and after its open fails. Controls appear enabled even though they cannot act. The style picker says Mixed styles, and the status bar invites a person to edit a header or footer before there are pages to edit.

Pipeline 00018 made the scroller say Loading document and withheld the page count until the pages exist. That pipeline is closed, so this finding opens a new one.

On 2026-12-07 the operator asked to start work on #66. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

- Every Editing toolbar control is unavailable until the document’s pages exist, including when an open fails. Each gives the reason, as 00013 D11 requires.
- The style picker shows no style and the editing hint is hidden while there are no pages.
- Once a document opens, the controls and the style and status hints behave as before.
- A browser check covers the waiting, failed and recovered states.

## Affected users and systems

People opening documents in the browser editor, including hosts of the editor package. Its toolbar and status bar.

## Constraints

- Keep the existing loading and error messages and the rules for what can be used in Editing and Suggesting once pages exist.
- The package ships no Mempipe styling ([00013 D2](../00013-editor-demo-redesign/spec.md)).

## Open questions

None.
