---
status: in-progress
---

# Say the document is loading

## Problem

Until a document's pages are ready, the editor shows an empty scroller, and its status bar already reads "Page 1 of 1". Nothing says the document is loading. A reader sees what looks like a finished, empty document with one page. Issue #63 reports it.

The pages are drawn once `Surface.open` resolves, and that waits for every font the document uses. Fonts load first so that lines break where Word breaks them. In Mempipe's app, with fonts already cached, the scroller stayed empty for 512 ms. On a first open in the session it was still empty after 4 seconds.

On 2026-12-07 the operator asked to start work on #63. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- While a document's pages are not yet drawn, the scroller says the document is loading, where an open error is shown.
- The status bar gives no page count until the pages exist.
- Once the pages appear, the message is gone and the page count is back.
- A browser check holds a document's fonts, reads the editor while it waits, and fails without the change.

## Affected users and systems

People who open a document in `@mempipe/docxify-editor`, first in Mempipe's app. The editor's interface, and the demo that uses it.

## Constraints

- Painting a first layout before the fonts load is out of scope.
- The package ships no Mempipe styling ([00013 D2](../00013-editor-demo-redesign/spec.md)).

## Open questions

None.
