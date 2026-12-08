---
status: in-progress
---

# Keep zoom unavailable while opening

## Problem

[Issue #70](https://github.com/mempipe/docxify/issues/70) reports that Fit width, Zoom out and Zoom in still appear available when a document is loading or has failed to open. They cannot act without pages. The status bar can show the previous document's zoom.

Pipeline 00020 addressed the editing toolbar, not the status bar's zoom controls. The operator asked to start work on #70 on 2026-12-08. Acceptance remains with the operator.

## Proposed outcome

- Fit width, Zoom out and Zoom in communicate why they cannot act while loading and after a failed open.
- The status bar shows no measured zoom when there are no pages.
- The controls and the current document's actual zoom are shown once its pages appear, including after recovery from a failed open.
- A browser check covers these states.

## Affected users and systems

People opening documents in the browser editor in any mode, including view-only. The editor's status bar.

## Constraints

- Preserve normal zoom behavior when there are pages.
- Use the existing document availability state and the existing disabled-control explanation pattern.
- Do not change the mode switch or document open lifecycle.

## Open questions

None.
