---
status: in-progress
---

# The caret beside hidden text

## Problem

Word hides text formatted as hidden, and so does docxify's page. The caret did not match what the page shows. [Issue #10](https://github.com/mempipe/docxify/issues/10) reproduced this on docxify main at `ada50c7`, in headless Chrome:

- Inside a hidden run at a line wrap, the caret was painted on the paragraph's first line.
- Crossing a hidden run took one arrow press per hidden character. The caret did not visibly move during those presses.

On 2026-12-02 the operator started work on issue #10 and added: "for anything to decide, can u check word behavior first and see if can resolve that way?" This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- The caret beside or inside a hidden run is painted beside the run, on the line where the run sits.
- This holds for a run at a line wrap and a run inside a line, arrowing in both directions.

## Affected users and systems

People editing a document with hidden text in the browser editor, `@mempipe/docxify-editor`, and the demo that uses it.

## Constraints

- Where the behavior is a choice, follow Word.

## Open questions

- Decide whether the arrow keys should step over a hidden run in one press.
